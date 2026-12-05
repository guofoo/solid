//! Resolve a remembered drill axis on trimmed B-rep faces before making its tools.
use crate::display::{dot, sub, unit};
use crate::{BuildError, FacePick, HoleShape, P3};
use makepad_csg_brep::{
    kernel::Kernel,
    math::{Point2, Point3, Vec3},
    topology::{brep::p1, brep_cache::CacheObject, face, FaceId},
};
use makepad_csg_brep_model::{Body, BrepError};

pub(super) fn cutters(
    worker: &makepad_csg_brep_model::engine::Engine,
    steps: Vec<makepad_csg_graph::BrepStep>,
    shape: HoleShape,
    diameter: f64,
    depth: Option<f64>,
    at: FacePick,
    stop: &dyn Fn() -> bool,
) -> Result<crate::hole_shape::Cutters, BuildError> {
    let at = FacePick { normal: crate::finish::normal(at)?, ..at };
    worker.read_body_cancellable(steps, Some(stop), move |k, b| {
        let bounds = makepad_csg_brep::query::api_queries::brep_bounding_box(k, b, true)?;
        let span = (bounds.max() - bounds.min()).length();
        let faces = p1::faces(b, None)?
            .into_iter()
            .map(|f| {
                let planar = makepad_csg_brep_model::tess::face_kind(k, b, f)?.1;
                Ok::<_, BrepError>((f, planar))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let n = at.normal;
        let hits = intersections(k, b, &faces, at.point, n)?;
        let answer = (|| {
            let &(t, face, planar) = hits
                .iter()
                .filter(|(_, s, _)| dot(s.normal, n) > 1e-10)
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
                .ok_or_else(|| BuildError::new("The hole axis no longer meets the body."))?;
            if t.abs() > crate::finish::DRILL_AXIAL_TOLERANCE
                && !(t > 0.
                    && t <= crate::finish::DRILL_INSIDE_TOLERANCE
                    && !hits.iter().any(|(d, s, _)| *d >= 0. && *d <= t && dot(s.normal, n) < -1e-10))
            {
                return Err(BuildError::new("The face is no longer at the stored point. Pick it again."));
            }
            if !planar {
                return Err(crate::approximation::unsupported(
                    "a hole on a curved face needs a flat entry for an exact cut",
                ));
            }
            shape.single(diameter, depth, at, face, span)
        })();
        Ok(answer)
    })?
}

impl super::Exact {
    pub(crate) fn material_volume(
        &self,
        solid: &crate::Solid,
        stop: &dyn Fn() -> bool,
    ) -> Result<f64, BuildError> {
        let mut graph = makepad_csg_graph::Graph::new();
        let root = super::recipe::lower(&mut graph, &self.worker, solid, stop, 0, &mut Default::default())?;
        Ok(self.worker.volume_cancellable(makepad_csg_graph::eval::brep_steps(&graph, root), stop)?)
    }

    /// Crossings of the *trimmed* stock faces, in stock coordinates. Resolve all axes
    /// against one kernel body before constructing or subtracting any drill.
    pub(crate) fn drill_lines(
        &self,
        stock: &crate::Solid,
        axes: Vec<FacePick>,
        stop: &dyn Fn() -> bool,
    ) -> Result<Vec<Vec<(f64, FacePick, bool)>>, BuildError> {
        let mut graph = makepad_csg_graph::Graph::new();
        let root = super::recipe::lower(&mut graph, &self.worker, stock, stop, 0, &mut Default::default())?;
        let steps = makepad_csg_graph::eval::brep_steps(&graph, root);
        Ok(self.worker.read_body_cancellable(steps, Some(stop), move |k, body| {
            let faces = p1::faces(body, None)?
                .into_iter()
                .map(|id| Ok::<_, BrepError>((id, makepad_csg_brep_model::tess::face_kind(k, body, id)?.1)))
                .collect::<Result<Vec<_>, _>>()?;
            axes.iter().map(|a| intersections(k, body, &faces, a.point, a.normal)).collect()
        })?)
    }
}

impl super::Exact {
    /// A trimmed curved edge or a plane divided among faces. External edges of the
    /// plane separate material from air; internal seams cancel in pairs.
    pub(crate) fn seat(
        &self,
        stock: &crate::Solid,
        ring: crate::hole_copies::SeatRing,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<crate::hole_copies::SeatOn>, BuildError> {
        use crate::hole_copies::SeatOn;
        use makepad_csg_brep::curve::curve::p1::GlobalPointSolveOptions;
        use makepad_csg_brep::geom::global_solver::{SolutionRequested, SolverOperation};
        let mut graph = makepad_csg_graph::Graph::new();
        let root = super::recipe::lower(&mut graph, &self.worker, stock, stop, 0, &mut Default::default())?;
        let steps = makepad_csg_graph::eval::brep_steps(&graph, root);
        Ok(self.worker.read_body_cancellable(steps, Some(stop), move |k, body| {
            let mut faces = Vec::new();
            let mut outside = std::collections::HashSet::new();
            for id in p1::faces(body, None)? {
                let Some(normal) = makepad_csg_brep_model::tess::face_kind(k, body, id)?.1 else { continue };
                let f = body.face(id)?;
                let Some(surface) = &f.surface else { continue };
                let point = surface.evaluate_point(k, f.uv_domain.mid())?.to_array();
                if !ring.on_plane(FacePick { point, normal }) {
                    continue;
                }
                faces.push((id, Some(normal)));
                for edge in face::p4::edges(body, id, None, false, None)? {
                    if !outside.insert(edge) {
                        outside.remove(&edge);
                    }
                }
            }
            let radial = |p| {
                let r = ring.radial(p);
                dot(r, r).sqrt()
            };
            for id in outside {
                let edge = body.edge(id)?;
                let Some(curve) = &edge.curve else { return Ok(None) };
                let endpoints = [edge.interval.min(), edge.interval.max()];
                if matches!(curve.kind(), makepad_csg_brep::curve::curve::CurveKind::Line(_)) {
                    let [a, b] = endpoints;
                    let line = [curve.evaluate_point(k, a)?.to_array(), curve.evaluate_point(k, b)?.to_array()];
                    if ring.crosses_segment(line) {
                        return Ok(Some(SeatOn::Part));
                    }
                    continue;
                }
                if let makepad_csg_brep::curve::curve::CurveKind::Ellipse(e) = curve.kind() {
                    // The complete projected ellipse encloses this trimmed arc's range.
                    // Concentric circular arcs have constant radius and no isolated extremum.
                    let frame = e.position();
                    let distance = radial(frame.origin().to_array());
                    let minor = e.x_radius().min(e.y_radius()) * dot(frame.z_axis().to_array(), ring.axis).abs();
                    let major = e.x_radius().max(e.y_radius());
                    if (distance - major).max(minor - distance) >= ring.mouth || distance + major <= ring.shaft {
                        continue;
                    }
                }
                // Projection is linear. Every projected point of the trim is
                // inside the componentwise bounds of its eight projected box corners.
                let bounds = curve.calculate_tight_bounding_box(k, &edge.interval)?;
                let corners = bounds.corners().map(|p| ring.radial(p.to_array()));
                let mut min2 = 0.;
                let mut max2 = 0.;
                for i in 0..3 {
                    let lo = corners.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
                    let hi = corners.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
                    min2 += lo.max(-hi).max(0.).powi(2);
                    max2 += lo.abs().max(hi.abs()).powi(2);
                }
                if min2 >= ring.mouth.powi(2) || max2 <= ring.shaft.powi(2) {
                    continue;
                }
                let mut low = f64::INFINITY;
                let mut high = 0.0_f64;
                let mut include = |t| -> Result<(), BrepError> {
                    let d = radial(curve.evaluate_point(k, t)?.to_array());
                    low = low.min(d);
                    high = high.max(d);
                    Ok(())
                };
                for t in endpoints {
                    include(t)?;
                }
                let axis = [Vec3::from_array(ring.axis)];
                let options =
                    GlobalPointSolveOptions::<CacheObject> { opt_vectors: Some(&axis), ..Default::default() };
                let precision = 64. * f64::EPSILON * ring.mouth.max(1.);
                for op in [SolverOperation::ProjectedMinimize, SolverOperation::ProjectedMaximize] {
                    let solutions = curve.global_point_solve(
                        k,
                        &edge.interval,
                        op,
                        Point3::from_array(ring.center),
                        precision,
                        SolutionRequested::Single,
                        &options,
                    )?;
                    let Some(solution) = solutions.get(0) else { return Ok(None) };
                    include(solution.start.param(0)?)?;
                }
                if low < ring.mouth - precision && high > ring.shaft + precision {
                    return Ok(Some(SeatOn::Part));
                }
            }
            let inside = !intersections(k, body, &faces, ring.witness(), ring.axis)?.is_empty();
            Ok(Some(if inside { SeatOn::Whole } else { SeatOn::Nothing }))
        })?)
    }
}

fn intersections(
    k: &Kernel,
    b: &mut Body,
    faces: &[(FaceId, Option<P3>)],
    p: P3,
    n: P3,
) -> Result<Vec<(f64, FacePick, bool)>, BrepError> {
    let mut hits = Vec::new();
    for &(id, normal) in faces {
        makepad_csg_brep::limits::probe();
        if normal.is_some_and(|v| dot(v, n).abs() < 1e-12) {
            continue;
        }
        let domain = b.face(id)?.uv_domain;
        let solutions = face::p4::global_line_intersect(
            k,
            b,
            id,
            CacheObject::Surface(id),
            &domain,
            Point3::from_array(p),
            Vec3::from_array(n),
            None,
            false,
            1e-8,
        )?;
        for s in solutions.as_slice() {
            let uv = Point2::new(s.start.parameters[1], s.start.parameters[2]);
            let point = b.face(id)?.surface.as_ref().unwrap().evaluate_point(k, uv)?.to_array();
            let outward = match normal {
                Some(v) => v,
                None => match unit(makepad_csg_brep_model::tess::oriented_normal(k, b, id, uv)?.to_array()) {
                    Some(v) => v,
                    None => continue,
                },
            };
            hits.push((dot(sub(point, p), n), FacePick { point, normal: outward }, normal.is_some()));
        }
    }
    Ok(hits)
}
