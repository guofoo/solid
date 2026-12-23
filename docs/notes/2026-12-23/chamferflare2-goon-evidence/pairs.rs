//! Side Chamfer after bottom Fillet, with and without a through-hole.
use whole_run::flat_pair_trio_whole_run_hand;
use solid_engine::{FacePick, MeshEngine, Outline, Plane};
use solid_model::{Document, ItemId};

fn part(k: f64, saved: bool, middle: bool, drilled: bool) -> (Document, ItemId) {
    if saved {
        let input=include_str!("../../../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked");
        return (
            Document::from_json(input).unwrap(),
            if drilled { 7 } else { 6 },
        );
    }
    let mut d = Document::new();
    let mut sections = vec![];
    for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
        if !middle && y == 20. {
            continue;
        }
        let i = d
            .add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            i,
            Outline::Rect {
                center: [0.; 2],
                size: [r * 2. * k, r * k],
            },
        )
        .unwrap();
        sections.push(i);
    }
    let stock = d.loft(&sections).unwrap();
    let round = d.fillet(stock, 2. * k, vec![[0., 0., 4. * k]]).unwrap();
    let bevel = d
        .chamfer(round, k, vec![[11.5 * k, 20. * k, 5.75 * k]])
        .unwrap();
    let id = if drilled {
        d.hole(
            bevel,
            5. * k,
            None,
            FacePick {
                point: [0., 40. * k, 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap()
    } else {
        bevel
    };
    (d, id)
}

use solid_engine::shown_step;
use std::f64::consts::PI;
mod whole_run {
//! The flat Loft's Pair and Trio have one hand figure on both routes (N-725).
use solid_engine::Mesh;
use std::f64::consts::PI;

// Integrate the round stock before the side Chamfer. Clip the through-hole
// disk by the upper wall and the bottom round. Use arc angle to avoid the
// singular slope at y = 0.
fn filleted_stock(hole: Option<[f64; 2]>) -> [f64; 9] {
    let (a, b) = (7_f64 / 40., 3.5_f64 / 40.);
    let (u, w) = (a.hypot(1.), b.hypot(1.));
    let r = 2_f64;
    let yc = r;
    let zc = 4. + b * yc - r * w;
    let phi_max = PI / 2. - b.atan();
    let y_tan = yc - r * phi_max.cos();
    let y_exit = (5.5 - 4.) / b;

    let disk = |zmax: f64| -> (f64, f64, f64, f64, f64) {
        let Some([cx, cz]) = hole else {
            return (0., 0., 0., 0., 0.);
        };
        let hr = 2.5_f64;
        if zmax >= cz + hr {
            let area = PI * hr * hr;
            return (area, area * cx, area * cz, 2. * PI * hr, 0.);
        }
        if zmax <= cz - hr {
            return (0., 0., 0., 0., 0.);
        }
        let phi = ((zmax - cz) / hr).clamp(-1., 1.).acos();
        let (s, c) = (phi.sin(), phi.cos());
        let above = hr * hr * (phi - s * c);
        let zm_above = (2. / 3.) * hr.powi(3) * s.powi(3);
        let area = PI * hr * hr - above;
        (
            area,
            area * cx,
            area * cz - zm_above,
            2. * hr * (PI - phi),
            2. * hr * s,
        )
    };

    let (mut v, mut mx, mut my, mut mz, mut a_lat) = (0., 0., 0., 0., 0.);
    let n = 400_usize;

    let dp = phi_max / n as f64;
    for i in 0..=n {
        let phi = i as f64 * dp;
        let wt = if i == 0 || i == n {
            1.
        } else if i % 2 == 1 {
            4.
        } else {
            2.
        } * (dp / 3.);
        let y = yc - r * phi.cos();
        let dy = r * phi.sin();
        let zf = zc + r * phi.sin();
        let (x, z) = (8. + a * y, 4. + b * y);
        let rect = 2. * x * (zf + z);
        let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(zf);
        let area = rect - a_h;
        v += wt * area * dy;
        mx -= wt * ix_h * dy;
        my += wt * y * area * dy;
        mz += wt * (rect * 0.5 * (zf - z) - iz_h) * dy;
        a_lat += wt * ((2. * (zf + z) * u + 2. * x * w + arc_h) * dy + (2. * x - chord_h) * r);
    }
    for (y0, y1) in [(y_tan, y_exit), (y_exit, 40.)] {
        let h = (y1 - y0) / n as f64;
        for i in 0..=n {
            let y = y0 + i as f64 * h;
            let wt = if i == 0 || i == n {
                1.
            } else if i % 2 == 1 {
                4.
            } else {
                2.
            } * (h / 3.);
            let (x, z) = (8. + a * y, 4. + b * y);
            let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(z);
            let area = 4. * x * z - a_h;
            v += wt * area;
            mx -= wt * ix_h;
            my += wt * y * area;
            mz -= wt * iz_h;
            a_lat += wt * (4. * z * u + (4. * x - chord_h) * w + arc_h);
        }
    }
    let area = a_lat + 16. * (zc + 4.) - disk(zc).0 + 450. - disk(7.5).0;
    [30., 40., 15., v, v / 1000., area, mx / v, my / v, mz / v]
}

type V3 = [f64; 3];
fn add3(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul3(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit3(a: V3) -> V3 {
    mul3(a, 1. / dot3(a, a).sqrt())
}

/// The run the side Chamfer runs on in the window (decision N-630): its pick expands to the
/// tangent chain on the +X wall (x = 8 + 7y/40), the side +X/+Z edge, the bottom Fillet's
/// arc and the bottom +X edge, in that order from the top. Each piece: its point at a
/// parameter in [0, 1] and the normal of the face across the bevel from the +X wall.
fn flat_run() -> Vec<Box<dyn Fn(f64) -> (V3, V3)>> {
    let (a, b, r) = (7_f64 / 40., 3.5_f64 / 40., 2_f64);
    let zc = 4. + b * r - r * b.hypot(1.);
    let top_phi = 1f64.atan2(b);
    let arc = move |t: f64| {
        let phi = top_phi * (1. - t);
        let y = r - r * phi.cos();
        (
            [8. + a * y, y, zc + r * phi.sin()],
            [0., -phi.cos(), phi.sin()],
        )
    };
    let tangent = arc(0.).0;
    let (top, n_z) = ([15., 40., 7.5], unit3([0., -b, 1.]));
    let (b0, b1) = ([8., 0., zc], [8., 0., -4.]);
    vec![
        Box::new(move |t| (add3(top, mul3(sub3(tangent, top), t)), n_z)),
        Box::new(arc),
        Box::new(move |t| (add3(b0, mul3(sub3(b1, b0), t)), [0., -1., 0.])),
    ]
}

/// What the side Chamfer at Size `d` along each face, cut whole along [`flat_run`], removes
/// from the flat Loft with its bottom Fillet: volume, first moment and the change of area.
/// A section normal to the edge, between the edge and the two rails at `d` along each face
/// (each face taken flat across the bevel, the Fillet by its tangent plane, as the triangle
/// tool cuts it), sweeps dV = A (1 - kappa c . N) ds on the plane curve (kappa N its
/// curvature vector, c the section's centroid from the edge); a strip at offsets u in [0, l]
/// along a face sweeps (1 - kappa (t . N) u) ds. Where the run ends on a face that is not
/// normal to it (the top, y = 40, and the -Z wall, z = -4 - 7y/80) each strip runs on to that
/// face, and the end face loses the bevel's triangle there. Simpson's rule on 400 intervals
/// a piece.
pub(super) fn flat_run_removed(d: f64) -> (f64, V3, f64) {
    const N: usize = 400;
    let face = unit3([1., -7. / 40., 0.]);
    let run = flat_run();
    let frame = |e: V3, n2: V3| {
        let mut t1 = unit3(cross3(face, e));
        if dot3(t1, n2) > 0. {
            t1 = mul3(t1, -1.);
        }
        let mut t2 = unit3(cross3(n2, e));
        if dot3(t2, face) > 0. {
            t2 = mul3(t2, -1.);
        }
        (t1, t2)
    };
    let (mut volume, mut moment, mut area) = (0., [0.; 3], 0.);
    for piece in &run {
        let h = 1e-5;
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let w = if i == 0 || i == N {
                1.
            } else if i % 2 == 1 {
                4.
            } else {
                2.
            } / (3. * N as f64);
            let (tm, tp) = ((t - h).max(0.), (t + h).min(1.));
            let (pm, pp, mid) = (piece(tm).0, piece(tp).0, piece((tm + tp) / 2.).0);
            let d1 = mul3(sub3(pp, pm), 1. / (tp - tm));
            let d2 = mul3(
                add3(sub3(pp, mul3(mid, 2.)), pm),
                4. / ((tp - tm) * (tp - tm)),
            );
            let speed = dot3(d1, d1).sqrt();
            let e = mul3(d1, 1. / speed);
            let kappa = mul3(sub3(d2, mul3(e, dot3(d2, e))), 1. / (speed * speed));
            let (p, n2) = piece(t);
            let (t1, t2) = frame(e, n2);
            let section = 0.5 * d * d * dot3(t1, t2).clamp(-1., 1.).acos().sin();
            let c = mul3(add3(t1, t2), d / 3.);
            let dv = w * speed * section * (1. - dot3(kappa, c));
            volume += dv;
            moment = add3(moment, mul3(add3(p, c), dv));
            let width = dot3(sub3(t2, t1), sub3(t2, t1)).sqrt() * d;
            let strip = |t: V3| d * (1. - dot3(kappa, t) * d / 2.);
            area += w
                * speed
                * (width * (1. - dot3(kappa, mul3(add3(t1, t2), d / 2.))) - strip(t1) - strip(t2));
        }
    }
    // The two ends: the start of the side edge on the top face, the end of the bottom +X edge
    // on the -Z wall.
    for (end, m) in [(0usize, [0., 1., 0.]), (2, [0., 7. / 80., 1.])] {
        let piece = &run[end];
        let (t0, t1) = if end == 0 {
            (0., 1e-6)
        } else {
            (1. - 1e-6, 1.)
        };
        let e = unit3(sub3(piece(t1).0, piece(t0).0));
        let (p, n2) = piece(if end == 0 { 0. } else { 1. });
        let (u1, u2) = frame(e, n2);
        let section = 0.5 * d * d * dot3(u1, u2).clamp(-1., 1.).acos().sin();
        let run_to = |c: V3| -dot3(c, m) / dot3(e, m);
        let sign = if end == 0 { -1. } else { 1. };
        let c = mul3(add3(u1, u2), d / 3.);
        let dv = sign * section * run_to(c);
        volume += dv;
        moment = add3(moment, mul3(add3(p, c), dv));
        let width = dot3(sub3(u2, u1), sub3(u2, u1)).sqrt() * d;
        area += sign
            * (width * run_to(mul3(add3(u1, u2), d / 2.))
                - d * run_to(mul3(u1, d / 2.))
                - d * run_to(mul3(u2, d / 2.)));
        area -= section / dot3(e, unit3(m)).abs();
    }
    (volume, moment, area)
}

/// The flat Pair/Trio cells as the window builds them: the side Chamfer (d = 1) cut whole
/// along [`flat_run`], at Size along each face, from the Fillet body of
/// [`filleted_stock`] before the bevel.
pub(super) fn flat_pair_trio_whole_run_hand(hole: Option<[f64; 2]>, k: f64) -> [f64; 9] {
    let body = filleted_stock(hole);
    let (v, c) = (body[3], [body[6], body[7], body[8]]);
    let (dv, dm, da) = flat_run_removed(1.);
    let left = v - dv;
    let centre: V3 = std::array::from_fn(|i| (c[i] * v - dm[i]) / left);
    let vk = left * k.powi(3);
    [
        30. * k,
        40. * k,
        15. * k,
        vk,
        vk / 1000.,
        (body[5] + da) * k * k,
        centre[0] * k,
        centre[1] * k,
        centre[2] * k,
    ]
}

/// On both the kernel stock and the plain triangle stock, the bottom
/// face ends one Size in from x = 8k. The old side-only cut ended at 8k.
/// Every edge of [`flat_run`] cut along its length: no point of it (100 along each piece, k
/// scaled, farther than 0.3 Size from the run's two ends) is within 0.1 Size of the body's
/// triangles. It reads the whole run, from y = 0 to the top face at y = 40 k.
pub(super) fn assert_run_cut(name: &str, m: &Mesh, k: f64) {
    let bottom = m
        .positions
        .iter()
        .filter(|p| (p[1] as f64).abs() <= 1e-3 * k)
        .map(|p| p[0] as f64)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (bottom - 7. * k).abs() <= 1e-3 * k,
        "{name}: bottom reaches x = {bottom}, expected {}",
        7. * k
    );
    let size = k;
    let triangles: Vec<[V3; 3]> = m.face_triangles().map(|(_, t)| t).collect();
    let (start, end) = (mul3(flat_run()[0](0.).0, k), mul3(flat_run()[2](1.).0, k));
    let far = |a: V3, b: V3| dot3(sub3(a, b), sub3(a, b)).sqrt();
    for (piece, edge) in flat_run()
        .iter()
        .zip(["side +X/+Z", "Fillet arc", "bottom +X"])
    {
        let kept: Vec<V3> = (0..=100)
            .map(|i| mul3(piece(i as f64 / 100.).0, k))
            .filter(|p| far(*p, start) >= 0.3 * size && far(*p, end) >= 0.3 * size)
            .filter(|p| {
                triangles
                    .iter()
                    .any(|t| point_to_triangle(*p, t) <= 0.1 * size)
            })
            .collect();
        assert!(kept.is_empty(), "{name}: the {edge} edge is not cut along its length, the body still has {} of its points, the first {:?}", kept.len(), kept.first());
    }
}

/// Distance from `p` to the triangle `t` (Ericson, Real-Time Collision Detection 5.1.5).
fn point_to_triangle(p: V3, [a, b, c]: &[V3; 3]) -> f64 {
    let (a, b, c) = (*a, *b, *c);
    let (ab, ac, ap) = (sub3(b, a), sub3(c, a), sub3(p, a));
    let (d1, d2) = (dot3(ab, ap), dot3(ac, ap));
    let q = if d1 <= 0. && d2 <= 0. {
        a
    } else {
        let bp = sub3(p, b);
        let (d3, d4) = (dot3(ab, bp), dot3(ac, bp));
        if d3 >= 0. && d4 <= d3 {
            b
        } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0. && d1 >= 0. && d3 <= 0. {
                add3(a, mul3(ab, d1 / (d1 - d3)))
            } else {
                let cp = sub3(p, c);
                let (d5, d6) = (dot3(ab, cp), dot3(ac, cp));
                if d6 >= 0. && d5 <= d6 {
                    c
                } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0. && d2 >= 0. && d6 <= 0. {
                        add3(a, mul3(ac, d2 / (d2 - d6)))
                    } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. {
                            add3(b, mul3(sub3(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))))
                        } else {
                            let den = 1. / (va + vb + vc);
                            add3(a, add3(mul3(ab, vb * den), mul3(ac, vc * den)))
                        }
                    }
                }
            }
        }
    };
    far3(q, p)
}

fn far3(a: V3, b: V3) -> f64 {
    dot3(sub3(a, b), sub3(a, b)).sqrt()
}

// The rounded digits alone can hide a missed piece.
pub(super) fn assert_measures(name: &str, m: &Mesh, miss: f64, truth: [f64; 9]) {
    for (figure, shown, hand) in [
        ("volume", m.shown_volume(miss), truth[3]),
        ("area", m.shown_area(miss), truth[5]),
    ] {
        assert!(
            (shown.value - hand).abs() <= shown.error,
            "{name} {figure}: {shown:?} for {hand}"
        );
    }
}
 }
fn flat_pair_trio_picked_edge_only_hand(hole: Option<[f64; 2]>, k: f64, side_bevel: bool) -> [f64; 9] {
    let (a, b) = (7_f64 / 40., 3.5_f64 / 40.);
    let (u, w) = (a.hypot(1.), b.hypot(1.));
    let r = 2_f64;
    let yc = r;
    let zc = 4. + b * yc - r * w;
    let phi_max = PI / 2. - b.atan();
    let y_tan = yc - r * phi_max.cos();
    let sin_as = if side_bevel { (1. - ((a * b) / (u * w)).powi(2)).sqrt() } else { 0. };
    let bevel_factor = (w * w + (a * w + b * u).powi(2) + u * u).sqrt() / u.hypot(w);
    let phi_ch = (1. - sin_as / r).asin() - b.atan();
    let y_exit = (5.5 - 4.) / b;

    let disk = |zmax: f64| -> (f64, f64, f64, f64, f64) {
        let Some([cx, cz]) = hole else { return (0., 0., 0., 0., 0.) };
        let hr = 2.5_f64;
        if zmax >= cz + hr {
            let area = PI * hr * hr;
            return (area, area * cx, area * cz, 2. * PI * hr, 0.);
        }
        if zmax <= cz - hr {
            return (0., 0., 0., 0., 0.);
        }
        let phi = ((zmax - cz) / hr).clamp(-1., 1.).acos();
        let (s, c) = (phi.sin(), phi.cos());
        let above = hr * hr * (phi - s * c);
        let zm_above = (2. / 3.) * hr.powi(3) * s.powi(3);
        let area = PI * hr * hr - above;
        (area, area * cx, area * cz - zm_above, 2. * hr * (PI - phi), 2. * hr * s)
    };

    let (mut v, mut mx, mut my, mut mz, mut a_lat) = (0., 0., 0., 0., 0.);
    let n = 400_usize;
    for (p0, p1) in [(0., phi_ch), (phi_ch, phi_max)] {
        let dp = (p1 - p0) / n as f64;
        for i in 0..=n {
            let phi = p0 + i as f64 * dp;
            let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } * (dp / 3.);
            let y = yc - r * phi.cos();
            let dy = r * phi.sin();
            let zf = zc + r * phi.sin();
            let (x, z) = (8. + a * y, 4. + b * y);
            let rem = (sin_as - (z - zf) / w).max(0.);
            let (px, pz) = (u * rem, w * rem);
            let a_rect = (2. * x) * (zf + z);
            let iz_rect = a_rect * 0.5 * (zf - z);
            let a_ch = 0.5 * px * pz;
            let (ix_ch, iz_ch) = (a_ch * (x - px / 3.), a_ch * (zf - pz / 3.));
            let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(zf);
            let area = a_rect - a_ch - a_h;
            v += wt * area * dy;
            mx += wt * (-ix_ch - ix_h) * dy;
            my += wt * (y * area) * dy;
            mz += wt * (iz_rect - iz_ch - iz_h) * dy;
            a_lat += wt
                * ((((zf + z) * u + (zf + z - pz) * u + (2. * x) * w + px.hypot(pz) * bevel_factor + arc_h) * dy)
                    + (2. * x - px - chord_h) * r);
        }
    }
    for (y0, y1) in [(y_tan, y_exit), (y_exit, 40.)] {
        let h = (y1 - y0) / n as f64;
        for i in 0..=n {
            let y = y0 + i as f64 * h;
            let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } * (h / 3.);
            let (x, z) = (8. + a * y, 4. + b * y);
            let (px, pz) = (u * sin_as, w * sin_as);
            let a_rect = 4. * x * z;
            let a_ch = 0.5 * px * pz;
            let (ix_ch, iz_ch) = (a_ch * (x - px / 3.), a_ch * (z - pz / 3.));
            let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(z);
            let area = a_rect - a_ch - a_h;
            v += wt * area;
            mx += wt * (-ix_ch - ix_h);
            my += wt * (y * area);
            mz += wt * (-iz_ch - iz_h);
            a_lat += wt
                * ((2. * z) * u
                    + (2. * z - pz) * u
                    + (2. * x) * w
                    + (2. * x - px - chord_h) * w
                    + px.hypot(pz) * bevel_factor
                    + arc_h);
        }
    }
    let cap = |y: f64, zf: f64| {
        let (x, z) = (8. + a * y, 4. + b * y);
        let rem = (sin_as - (z - zf) / w).max(0.);
        (2. * x) * (zf + z) - 0.5 * u * w * rem * rem - disk(zf).0
    };
    let area = a_lat + cap(0., zc) + cap(40., 7.5);
    let vk = v * k.powi(3);
    [30. * k, 40. * k, 15. * k, vk, vk / 1000., area * k * k, mx / v * k, my / v * k, mz / v * k]
}


#[test]
fn measure(){
 for (saved,k) in [(false,1.),(false,2.),(true,1.)] {
  for drilled in [false,true] {
   let hole=drilled.then_some(if saved{[3.,3.]}else{[0.,0.]});
   let hand=flat_pair_trio_whole_run_hand(hole,k);
   let old=flat_pair_trio_picked_edge_only_hand(hole,k,true);
   for mode in ["mesh","kernelStock","ordinary"] {
    let (d,id)=part(k,saved,mode!="kernelStock",drilled);
    let mut engine=if mode=="mesh"{MeshEngine::mesh_only()}else{MeshEngine::new()};
    let m=engine.build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(120)).unwrap();
    let v=m.shown_volume(d.sketch_miss(id));
    let a=m.shown_area(d.sketch_miss(id));
    let x=m.positions.iter().filter(|p| (p[1] as f64).abs()<0.001*k).map(|p|p[0] as f64).fold(f64::NEG_INFINITY,f64::max);
    let values=[old[3],old[5],hand[3],hand[5],m.volume,m.area,v.value,v.error,shown_step(v.error),v.readable(None).unwrap_or(f64::NAN),a.value,a.error,shown_step(a.error),a.readable(None).unwrap_or(f64::NAN),x];
    println!("\nDATA\t{saved}\t{k}\t{drilled}\t{mode}\t{}\t{}\t{}",values.map(|x|x.to_string()).join("\t"),m.exact,m.approximation_reason().unwrap_or("-"));
   }
  }
 }
}
