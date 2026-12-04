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
    ends: &[f64],
    entries: &[FacePick],
    seed: Option<FacePick>,
    along: bool,
    stop: &dyn Fn() -> bool,
) -> Result<crate::hole_shape::Cutters, BuildError> {
    let entries = entries.to_vec();
    let ends = ends.to_vec();
    worker.read_body_cancellable(steps, Some(stop), move |k, b| {
        let bounds = makepad_csg_brep::query::api_queries::brep_bounding_box(k, b, true)?;
        let bounds = [bounds.min().to_array(), bounds.max().to_array()];
        let faces = p1::faces(b, None)?
            .into_iter()
            .map(|f| {
                let planar = makepad_csg_brep_model::tess::face_kind(k, b, f)?.1;
                Ok::<_, BrepError>((f, planar))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let body = std::cell::RefCell::new(b);
        Ok(shape.cutters_at(
            diameter,
            depth,
            &ends,
            &entries,
            seed,
            along,
            bounds,
            |p, n, along| {
                let hits = intersections(k, &mut body.borrow_mut(), &faces, p, n).map_err(|e| {
                    crate::approximation::unsupported(format!(
                        "the hole entry could not be verified: {e}"
                    ))
                })?;
                let outward = hits.iter().filter(|(_, s, _)| dot(s.normal, n) > 1e-10);
                // An axis (N-083) starts where the line first enters the part from outside.
                let &(t, surface, planar) = if along {
                    outward.max_by(|a, b| a.0.total_cmp(&b.0))
                } else {
                    outward.min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
                }
                .ok_or_else(|| BuildError::new("The hole axis no longer meets the body."))?;
                if !along && t.abs() > crate::finish::DRILL_AXIAL_TOLERANCE
                    && !(t > 0.
                        && t <= crate::finish::DRILL_INSIDE_TOLERANCE
                        && !hits
                            .iter()
                            .any(|(d, s, _)| *d >= 0. && *d <= t && dot(s.normal, n) < -1e-10))
                {
                    return Err(BuildError::new(
                        "The face is no longer at the stored point. Pick it again.",
                    ));
                }
                // A plain drill may enter a round face (N-083); a seat needs a flat one.
                if !planar && (!along || shape != HoleShape::Straight) {
                    return Err(crate::approximation::unsupported(
                        "a hole on a curved face needs a flat entry for an exact cut",
                    ));
                }
                Ok(surface)
            },
            // Every crossing of a flat-face copy's axis line (`hole_copies::begins`).
            |p, n| {
                let hits = intersections(k, &mut body.borrow_mut(), &faces, p, n).map_err(|e| {
                    crate::approximation::unsupported(format!(
                        "the hole entry could not be verified: {e}"
                    ))
                })?;
                Ok(hits.into_iter().map(|(t, surface, _)| (t, surface)).collect())
            },
            &|| false,
        ))
    })?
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
            let point = b
                .face(id)?
                .surface
                .as_ref()
                .unwrap()
                .evaluate_point(k, uv)?
                .to_array();
            let outward = match normal {
                Some(v) => v,
                None => match unit(
                    makepad_csg_brep_model::tess::oriented_normal(k, b, id, uv)?.to_array(),
                ) {
                    Some(v) => v,
                    None => continue,
                },
            };
            hits.push((
                dot(sub(point, p), n),
                FacePick {
                    point,
                    normal: outward,
                },
                normal.is_some(),
            ));
        }
    }
    Ok(hits)
}
