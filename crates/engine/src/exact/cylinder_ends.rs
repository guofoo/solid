//! A height on a cylinder has no interior extremum. Its range is the range of
//! the trimmed B-rep edges projected onto the axis, including periodic seams.
use super::*;
use crate::{
    display::{dot, sub},
    radial_hole::CylinderFrame,
    P3,
};
use makepad_csg_brep::{
    curve::curve::CurveKind,
    kernel::Kernel,
    topology::{brep, face, Brep, FaceId},
};

pub(super) fn complete(
    frames: &mut [Option<CylinderFrame>],
    worker: &makepad_csg_brep_model::engine::Engine,
    steps: Vec<graph::BrepStep>,
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    let queries: Vec<_> = frames
        .iter()
        .map(|f| f.as_ref().and_then(CylinderFrame::missing_limits))
        .collect();
    if queries.iter().all(Option::is_none) {
        return Ok(());
    }
    let limits = worker.read_body_cancellable(steps, Some(stop), move |k, b| {
        let faces = brep::p1::faces(b, None)?;
        Ok(queries
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let (axis, center) = (*q)?;
                bounds(k, b, *faces.get(i)?, axis, center)
            })
            .collect::<Vec<_>>())
    })?;
    for (f, limits) in frames.iter_mut().zip(limits) {
        if let (Some(frame), Some(limits)) = (f, limits) {
            frame.use_limits(limits);
        }
    }
    Ok(())
}

fn bounds(k: &Kernel, body: &Brep, face: FaceId, axis: P3, center: P3) -> Option<[f64; 2]> {
    use makepad_csg_brep::nurbs::{
        math::NOW,
        nurbs_crv::{create_bez_segments, crv_trim},
    };
    let height = |p| dot(sub(p, center), axis);
    let mut range = [f64::INFINITY, f64::NEG_INFINITY];
    for id in face::p4::edges(body, face, None, false, None).ok()? {
        makepad_csg_brep::limits::probe();
        let edge = body.edge(id).ok()?;
        let curve = edge.curve.as_ref()?;
        let iv = edge.interval;
        let at = |t| curve.evaluate_point(k, t).ok().map(|p| p.to_array());
        let (a, b) = (at(iv.min())?, at(iv.max())?);
        include(&mut range, height(a));
        include(&mut range, height(b));
        match curve.kind() {
            CurveKind::Line(_) => {}
            CurveKind::Ellipse(e) => {
                let f = e.position();
                let o = f.origin().to_array();
                let (x, y) = (f.x_axis().to_array(), f.y_axis().to_array());
                let angle = |p| {
                    let v = sub(p, o);
                    (dot(v, y) / e.y_radius()).atan2(dot(v, x) / e.x_radius())
                };
                let (start, end, mid) = (angle(a), angle(b), angle(at(iv.mid())?));
                let turn = std::f64::consts::TAU;
                let ccw = (mid - start).rem_euclid(turn) <= (end - start).rem_euclid(turn);
                let (u, v) = (e.x_radius() * dot(axis, x), e.y_radius() * dot(axis, y));
                for sign in [-1., 1.] {
                    let t = (sign * v).atan2(sign * u);
                    if sub(a, b).iter().all(|d| d.abs() < 1e-10)
                        || ((t - start).rem_euclid(turn) <= (end - start).rem_euclid(turn)) == ccw
                    {
                        include(&mut range, height(o) + sign * u.hypot(v));
                    }
                }
            }
            CurveKind::BSpline(s) => {
                let mut s = s.clone();
                let trimmed = crv_trim(s.get_or_create_gw_nurb().ok()?, iv.min(), iv.max()).ok()?;
                for span in create_bez_segments(&trimmed).ok()? {
                    let mut poles = Vec::new();
                    for p in span.cpts() {
                        let w = if p.w == NOW { 1. } else { p.w };
                        if !(w > 0.) {
                            return None;
                        }
                        poles.push([w * height(p.to_euclid().to_array()), w]);
                    }
                    bezier_range(&mut range, poles, 0)?;
                }
            }
            _ => return None,
        }
    }
    (range[0] < range[1]).then_some(range)
}

fn include(range: &mut [f64; 2], x: f64) {
    range[0] = range[0].min(x);
    range[1] = range[1].max(x);
}

// Positive-weight rational Bezier curves stay inside their control hull.
// Bisect only where that hull can extend an extremum by a written digit.
fn bezier_range(range: &mut [f64; 2], mut p: Vec<[f64; 2]>, depth: u32) -> Option<()> {
    let value = |p: &[f64; 2]| p[0] / p[1];
    include(range, value(p.first()?));
    include(range, value(p.last()?));
    if p.iter()
        .all(|p| (range[0] - 1e-10..=range[1] + 1e-10).contains(&value(p)))
    {
        return Some(());
    }
    if depth == 54 {
        return None;
    }
    let mut left = vec![p[0]];
    let mut right = vec![*p.last()?];
    while p.len() > 1 {
        for i in 0..p.len() - 1 {
            p[i] = [0, 1].map(|k| 0.5 * (p[i][k] + p[i + 1][k]));
        }
        p.pop();
        left.push(p[0]);
        right.push(*p.last()?);
    }
    right.reverse();
    bezier_range(range, left, depth + 1)?;
    bezier_range(range, right, depth + 1)
}
