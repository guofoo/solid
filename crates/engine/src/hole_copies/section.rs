//! Whether a drill removes material from the stock as it stands when it is drilled: the
//! stock with every earlier drill of its row cut, together (decision N-104; review R's fourth
//! read, finding 1). Measured on the cross-section, without a solid Boolean.
//!
//! A Boolean of the stock less the earlier drills cannot always be built: a drill tangent to
//! a pocket's wall leaves the kernel without a closed solid, and the triangles then answer
//! that a later drill beside it removes nothing. Here the drills are parallel, begin on one
//! plane and are equally long, and every wall of the stock within reach is a plane along the
//! drill or across it. Between two consecutive heights at which the stock changes, the cross
//! section is the same: the new disk, less the earlier disks, within the material. Its area
//! is Green's integral around that region's boundary: the new circle's arcs over material
//! and outside every earlier disk, each earlier circle's arcs inside the new disk and over
//! material, and each wall's pieces inside the new disk and outside every earlier disk.
use super::{cross, dot, line_hits, perpendicular, sub, through_length, CutExtent};
use crate::Mesh;
use crate::P3;
use std::f64::consts::TAU;

type P2 = [f64; 2];

/// What the last drill removes from the stock less the earlier ones, in mm3; `None` when
/// the stock or the drills are not of the kind this measures.
pub(crate) fn removed_volume(
    mesh: &Mesh,
    prior: &[CutExtent],
    second: CutExtent,
    r: f64,
    recess: Option<crate::hole_shape::Recess>,
    stop: &dyn Fn() -> bool,
) -> Option<f64> {
    if recess.is_some() || second.clearance != 0. || !mesh.exact || mesh.face_boundaries.len() != mesh.face_info.len() {
        return None;
    }
    let axis = second.drill;
    let (u, v) = perpendicular(axis);
    let local = |p: P3| {
        let d = sub(p, second.from);
        (dot(d, axis), [dot(d, u), dot(d, v)])
    };
    let mut earlier = Vec::new();
    for first in prior {
        if first.clearance != 0. || first.drill != second.drill || first.length != second.length {
            return None;
        }
        let (h, c) = local(first.from);
        if h != 0. {
            return None;
        }
        if c != [0.; 2] {
            earlier.push(c);
        }
    }
    let length = second.length.unwrap_or_else(|| through_length(mesh, second.from, axis));
    let parallel = |n: P3| dot(n, axis).abs() <= 1e-12;
    let across = |n: P3| cross(n, axis) == [0.; 3] || dot(cross(n, axis), cross(n, axis)) <= 1e-24;
    let mut heights = vec![0., length];
    let mut walls: Vec<(P3, [(f64, P2); 3])> = Vec::new();
    for (id, tri) in mesh.face_triangles() {
        let pts = tri.map(local);
        if pts.iter().all(|(h, _)| *h <= 0.) || pts.iter().all(|(h, _)| *h >= length) {
            continue;
        }
        let [a, b, c] = pts.map(|(_, p)| [p[0], p[1], 0.]);
        let q = if dot(cross(sub(b, a), sub(c, a)), [0., 0., 1.]) == 0. {
            [[a, b], [b, c], [c, a]]
                .map(|[a, b]| makepad_csg_brep_model::query::on_segment([0.; 3], a, b))
                .into_iter()
                .min_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)))?
        } else {
            makepad_csg_brep_model::query::on_triangle([0.; 3], a, b, c)
        };
        if dot(q, q) >= r * r {
            continue;
        }
        let Some(n) = mesh.face_info[id as usize].normal else { return None };
        if across(n) {
            heights.extend(pts.iter().map(|(h, _)| *h).filter(|h| *h > 0. && *h < length));
        } else if parallel(n) && mesh.face_boundaries[id as usize].curved_trims.is_empty() {
            heights.extend(pts.iter().map(|(h, _)| *h).filter(|h| *h > 0. && *h < length));
            walls.push((n, pts));
        } else {
            return None;
        }
    }
    heights.sort_by(f64::total_cmp);
    heights.dedup();
    let mut volume = 0.;
    for layer in heights.windows(2) {
        crate::mesh_engine::check_cancelled(stop).ok()?;
        let (low, high) = (layer[0], layer[1]);
        if high <= low {
            continue;
        }
        let middle = (low + high) / 2.;
        let mut segments = Vec::new();
        for (n, pts) in &walls {
            let mut ends = Vec::new();
            for k in 0..3 {
                let ((h0, p0), (h1, p1)) = (pts[k], pts[(k + 1) % 3]);
                if (h0 < middle) != (h1 < middle) {
                    let t = (middle - h0) / (h1 - h0);
                    ends.push([p0[0] + t * (p1[0] - p0[0]), p0[1] + t * (p1[1] - p0[1])]);
                }
            }
            let [a, b] = ends[..] else { continue };
            // Material lies on the left of a wall's piece; its outward normal on the right.
            let n2 = [dot(*n, u), dot(*n, v)];
            let along = [-n2[1], n2[0]];
            let forward = (b[0] - a[0]) * along[0] + (b[1] - a[1]) * along[1] >= 0.;
            segments.push(if forward { [a, b] } else { [b, a] });
        }
        let material = |p: P2| {
            let at = std::array::from_fn(|i| second.from[i] + p[0] * u[i] + p[1] * v[i]);
            let mut hits = line_hits(mesh, at, axis);
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            hits.iter().take_while(|(t, _)| *t < middle).last().is_some_and(|(_, f)| dot(f.normal, axis) < 0.)
        };
        volume += (high - low) * area(r, &earlier, &segments, &material);
    }
    Some(volume)
}

/// The area of the disk of radius `r` at the origin, less the disks of radius `r` at
/// `earlier`, within the material bounded by `walls` (each with the material on its left).
fn area(r: f64, earlier: &[P2], walls: &[[P2; 2]], material: &dyn Fn(P2) -> bool) -> f64 {
    let inside = |p: P2, c: P2| (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) < r * r;
    let clear = |p: P2, except: Option<usize>| {
        earlier.iter().enumerate().all(|(j, &c)| Some(j) == except || !inside(p, c))
    };
    let mut circles = vec![([0.; 2], 1.)];
    circles.extend(earlier.iter().map(|&c| (c, -1.)));
    let mut total = 0.;
    for (k, &(c, sign)) in circles.iter().enumerate() {
        let mut angles = Vec::new();
        for (j, &(o, _)) in circles.iter().enumerate() {
            if j == k {
                continue;
            }
            let d = [o[0] - c[0], o[1] - c[1]];
            let dist = d[0].hypot(d[1]);
            if dist == 0. || dist > 2. * r {
                continue;
            }
            let base = d[1].atan2(d[0]);
            let spread = (dist / (2. * r)).min(1.).acos();
            angles.extend([base - spread, base + spread]);
        }
        for &[a, b] in walls {
            for t in line_circle(a, b, c, r) {
                let p = [a[0] + t * (b[0] - a[0]) - c[0], a[1] + t * (b[1] - a[1]) - c[1]];
                angles.push(p[1].atan2(p[0]));
            }
        }
        let mut angles: Vec<f64> = angles.into_iter().map(|a| a.rem_euclid(TAU)).collect();
        angles.sort_by(f64::total_cmp);
        angles.dedup();
        let pieces: Vec<(f64, f64)> = if angles.is_empty() {
            vec![(0., TAU)]
        } else {
            (0..angles.len())
                .map(|i| {
                    let start = angles[i];
                    let end = if i + 1 < angles.len() { angles[i + 1] } else { angles[0] + TAU };
                    (start, end - start)
                })
                .collect()
        };
        for (start, sweep) in pieces {
            if sweep <= 0. {
                continue;
            }
            let at = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
            let mid = at(start + sweep / 2.);
            let keep = if k == 0 {
                material(mid) && clear(mid, None)
            } else {
                inside(mid, [0.; 2]) && material(mid) && clear(mid, Some(k - 1))
            };
            if keep {
                let (p0, p1) = (at(start), at(start + sweep));
                total += sign * (r * r * sweep + c[0] * (p1[1] - p0[1]) - c[1] * (p1[0] - p0[0])) / 2.;
            }
        }
    }
    for &[a, b] in walls {
        let mut ts = vec![0., 1.];
        for &(c, _) in &circles {
            ts.extend(line_circle(a, b, c, r));
        }
        ts.sort_by(f64::total_cmp);
        ts.dedup();
        for w in ts.windows(2) {
            let point = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
            let mid = point((w[0] + w[1]) / 2.);
            if inside(mid, [0.; 2]) && clear(mid, None) {
                let (p, q) = (point(w[0]), point(w[1]));
                total += (p[0] * q[1] - p[1] * q[0]) / 2.;
            }
        }
    }
    total.max(0.)
}

/// Where the segment from `a` to `b` crosses the circle of radius `r` about `c`, as
/// fractions of the segment strictly between its ends.
fn line_circle(a: P2, b: P2, c: P2, r: f64) -> Vec<f64> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let f = [a[0] - c[0], a[1] - c[1]];
    let qa = d[0] * d[0] + d[1] * d[1];
    if qa == 0. {
        return Vec::new();
    }
    let qb = 2. * (f[0] * d[0] + f[1] * d[1]);
    let qc = f[0] * f[0] + f[1] * f[1] - r * r;
    let disc = qb * qb - 4. * qa * qc;
    if disc < 0. {
        return Vec::new();
    }
    let root = disc.sqrt();
    [(-qb - root) / (2. * qa), (-qb + root) / (2. * qa)].into_iter().filter(|t| *t > 0. && *t < 1.).collect()
}
