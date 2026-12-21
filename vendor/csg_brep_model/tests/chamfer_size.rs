//! Exact Chamfer size tables (decisions N-412, N-445):
//! Law C: on every constant-angle edge, both rails land at `Size` along their adjacent faces
//! and the exact volume matches the hand-calculated figure; on an edge whose angle varies
//! along its length, `ops::chamfer` refuses in plain words so the engine falls back to the
//! triangle build.
use makepad_csg_brep::geom::transform::Transform;
use makepad_csg_brep::surface::srf_in_volume::SrfInVolume;
use makepad_csg_brep::surface::surface::Surface;
use makepad_csg_brep::surface::volume::{Volume, VolumeKind};
use makepad_csg_brep::topology::{brep, edge, face, EdgeId};
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guarded, new_kernel, query, stack_size, tess, BrepError, CancelToken};
use makepad_csg_cad::{Shape, Sketch};

const VARYING_REFUSAL: &str =
    "an exact chamfer needs an edge whose angle stays the same along its length";
const CURVED_FACE_REFUSAL: &str =
    "an exact chamfer needs both faces to stay straight across the bevel";
const UNTARGETED_REFUSAL: &str =
    "an exact chamfer needs an edge between two measurable faces";

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(stack_size())
        .spawn(move || guarded(stack_size(), &CancelToken::new(), None, f).unwrap())
        .unwrap()
        .join()
        .unwrap();
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn unit3(a: [f64; 3]) -> [f64; 3] {
    let l = len3(a).max(1e-30);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Parallelogram prism in XZ (extruded +Y by `height`) with interior angle `angle_deg` at
/// `(0, y, 0)` between the face along `+X` (`z = 0`) and the face along `(cos a, 0, -sin a)`.
fn wedge_body(
    k: &mut makepad_csg_brep::kernel::Kernel,
    angle_deg: f64,
    side: f64,
    height: f64,
) -> Result<Body, BrepError> {
    let rad = angle_deg.to_radians();
    let pts = vec![
        [0.0, 0.0],
        [side, 0.0],
        [side + side * rad.cos(), side * rad.sin()],
        [side * rad.cos(), side * rad.sin()],
    ];
    let sk = Sketch::new(vec![Shape::Polygon { points: pts, fillet: 0.0 }]);
    let frame = Frame { origin: [0.0, 0.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, -1.0] };
    ops::extrude(k, &sk, &frame, [0.0, 1.0, 0.0], height)
}

/// Concave (reflex) prism in XZ (extruded +Y by `height`) with open notch angle `gap_deg`
/// (solid interior angle `360 - gap_deg`) at `(0, y, 0)` between `+X` and `(cos a, 0, -sin a)`.
fn concave_body(
    k: &mut makepad_csg_brep::kernel::Kernel,
    gap_deg: f64,
    arm: f64,
    thick: f64,
    height: f64,
) -> Result<Body, BrepError> {
    let rad = gap_deg.to_radians();
    let p0 = [0.0, 0.0];
    let p1 = [arm * rad.cos(), arm * rad.sin()];
    let p2 = [p1[0] - thick * rad.sin(), p1[1] + thick * rad.cos()];
    let p3 = [-thick, -thick];
    let p4 = [arm, -thick];
    let p5 = [arm, 0.0];
    let sk = Sketch::new(vec![Shape::Polygon {
        points: vec![p0, p1, p2, p3, p4, p5],
        fillet: 0.0,
    }]);
    let frame = Frame { origin: [0.0, 0.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, -1.0] };
    ops::extrude(k, &sk, &frame, [0.0, 1.0, 0.0], height)
}

/// Measure both rail distances from the original vertical edge `(0, y, 0)` along the two
/// adjacent faces (`z = 0` along `+X`, and the ray `(cos a, 0, -sin a)`).
fn measure_vertical_rails(
    k: &makepad_csg_brep::kernel::Kernel,
    b: &Body,
    angle_deg: f64,
    convex: bool,
) -> Result<(f64, f64), BrepError> {
    let rad = angle_deg.to_radians();
    let dir1 = [1.0, 0.0, 0.0];
    let dir2 = [rad.cos(), 0.0, -rad.sin()];
    let sign = if convex { -1.0 } else { 1.0 };
    let bis = unit3([sign * (dir1[0] + dir2[0]), 0.0, sign * (dir1[2] + dir2[2])]);

    let cf = brep::p1::faces(b, None)?
        .into_iter()
        .max_by(|&a, &c| {
            let score = |fid| {
                let fd = b.face(fid).unwrap();
                let n = tess::oriented_normal(k, b, fid, fd.uv_domain.mid()).unwrap();
                dot3(unit3([n.x, n.y, n.z]), bis)
            };
            score(a).total_cmp(&score(c))
        })
        .expect("chamfer face");

    let mut d1s = Vec::new();
    let mut d2s = Vec::new();
    for eid in face::p4::edges(b, cf, None, false, None)? {
        let ivl = b.edge(eid)?.interval;
        let crv = (*edge::curve(b, eid)?.expect("edge curve")).clone();
        for frac in [0.0, 0.5, 1.0] {
            let t = ivl.min() + (ivl.max() - ivl.min()) * frac;
            let p = crv.evaluate_point(k, t)?;
            let pxz = [p.x, 0.0, p.z];
            let perp1 = pxz[2].abs();
            let proj2 = dot3(pxz, dir2);
            let perp2 = len3(sub3(pxz, [dir2[0] * proj2, 0.0, dir2[2] * proj2]));
            if perp1 < 1e-6 && pxz[0] > 1e-6 {
                d1s.push(pxz[0]);
            }
            if perp2 < 1e-6 && proj2 > 1e-6 {
                d2s.push(proj2);
            }
        }
    }
    assert!(!d1s.is_empty() && !d2s.is_empty(), "missing rails at {angle_deg} deg");
    let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let (d1, d2) = (avg(&d1s), avg(&d2s));
    for &x in &d1s {
        assert!((x - d1).abs() < 1e-6, "non-constant rail 1 at {angle_deg} deg: {d1s:?}");
    }
    for &x in &d2s {
        assert!((x - d2).abs() < 1e-6, "non-constant rail 2 at {angle_deg} deg: {d2s:?}");
    }
    Ok((d1, d2))
}

#[test]
fn flat_faces_convex_and_concave_put_rails_at_size_and_match_hand_volume() {
    run(|| {
        // Hand figures for Size = 2 mm, H = 20 mm:
        // dV = 1/2 * s^2 * sin(a) * H = 40 * sin(a)
        //   60 deg:  20 * sqrt(3) = 34.641016151
        //   90 deg:  40           = 40.000000000
        //   120 deg: 20 * sqrt(3) = 34.641016151
        //   135 deg: 20 * sqrt(2) = 28.284271247
        let cases: &[(f64, f64)] = &[
            (60.0, 34.641016151),
            (90.0, 40.000000000),
            (120.0, 34.641016151),
            (135.0, 28.284271247),
        ];
        let size = 2.0;
        let height = 20.0;
        let mut k = new_kernel();

        for &(angle_deg, hand_dv) in cases {
            // Convex
            let mut b = wedge_body(&mut k, angle_deg, 30.0, height)?;
            let (v0, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let target = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| e.mid[0].abs() < 1e-6 && e.mid[2].abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
                .expect("convex edge")
                .id;
            ops::chamfer(&mut k, &mut b, &[target], size)?;
            let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let dv = v0 - v1;
            let (d1, d2) = measure_vertical_rails(&k, &b, angle_deg, true)?;
            assert!((d1 - size).abs() < 1e-6, "convex {angle_deg}° rail1 = {d1:.9}, want {size}");
            assert!((d2 - size).abs() < 1e-6, "convex {angle_deg}° rail2 = {d2:.9}, want {size}");
            assert!((dv - hand_dv).abs() < 1e-6, "convex {angle_deg}° dV = {dv:.9}, want {hand_dv:.9}");

            // Concave
            let mut cb = concave_body(&mut k, angle_deg, 25.0, 12.0, height)?;
            let (cv0, _) = query::volume_area(&k, &mut cb, 1e-9)?;
            let ctarget = query::edges(&k, &mut cb)?
                .into_iter()
                .find(|e| e.mid[0].abs() < 1e-6 && e.mid[2].abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
                .expect("concave edge")
                .id;
            ops::chamfer(&mut k, &mut cb, &[ctarget], size)?;
            let (cv1, _) = query::volume_area(&k, &mut cb, 1e-9)?;
            let cdv = cv1 - cv0;
            let (cd1, cd2) = measure_vertical_rails(&k, &cb, angle_deg, false)?;
            assert!((cd1 - size).abs() < 1e-6, "concave {angle_deg}° rail1 = {cd1:.9}, want {size}");
            assert!((cd2 - size).abs() < 1e-6, "concave {angle_deg}° rail2 = {cd2:.9}, want {size}");
            assert!((cdv - hand_dv).abs() < 1e-6, "concave {angle_deg}° dV = {cdv:.9}, want {hand_dv:.9}");
        }
        Ok(())
    });
}

/// `ops::chamfer_as_before` is the build of a Chamfer before it kept Size (decision N-640):
/// one rolling ball of radius Size, which sets each rail back Size / tan(a/2), so the bevel
/// removes 1/2 (Size / tan(a/2))^2 sin(a) H; and it answers the angle it read along the edge.
#[test]
fn a_chamfer_as_before_sets_back_size_over_tan_half_the_angle() {
    run(|| {
        let size = 2.0;
        let height = 20.0;
        let mut k = new_kernel();
        for angle_deg in [60.0f64, 90.0, 120.0, 135.0] {
            let a = angle_deg.to_radians();
            let setback = size / (a / 2.0).tan();
            let hand_dv = 0.5 * setback * setback * a.sin() * height;
            let mut b = wedge_body(&mut k, angle_deg, 30.0, height)?;
            let (v0, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let target = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| e.mid[0].abs() < 1e-6 && e.mid[2].abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
                .expect("convex edge")
                .id;
            let angles = ops::chamfer_as_before(&mut k, &mut b, &[target], size)?;
            let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
            assert!((v0 - v1 - hand_dv).abs() < 1e-6, "{angle_deg}°: dV = {:.9}, want {hand_dv:.9}", v0 - v1);
            assert!((angles.least - a).abs() < 1e-9 && (angles.most - a).abs() < 1e-9, "{angle_deg}°: angles {angles:?}");
        }
        Ok(())
    });
}

/// `ops::chamfer_as_before` builds only on edges read whole (decision N-640): a cylinder's top
/// rim (read whole, 90 degrees) picked with its seam (which separates no two faces) is refused
/// before the bevel, in plain words, and the body is left as it was.
#[test]
fn a_chamfer_as_before_refuses_an_edge_it_cannot_read() {
    run(|| {
        let mut k = new_kernel();
        let mut cyl = ops::make_cylinder(&mut k, 10.0, 20.0)?;
        let (v0, _) = query::volume_area(&k, &mut cyl, 1e-9)?;
        let (mut seam, mut rim) = (None, None);
        for e in brep::p1::edges(&cyl, None)? {
            let Some(c) = edge::curve(&cyl, e)? else { continue };
            let ivl = cyl.edge(e)?.interval;
            let p0 = c.evaluate_point(&k, ivl.min())?;
            let p1 = c.evaluate_point(&k, ivl.max())?;
            if (p0.y - p1.y).abs() > 10.0 {
                seam = Some(e);
            } else if (p0.y - 10.0).abs() < 1e-6 && (p1.y - 10.0).abs() < 1e-6 {
                rim = Some(e);
            }
        }
        let (seam, rim) = (seam.expect("seam"), rim.expect("top rim"));
        let err = ops::chamfer_as_before(&mut k, &mut cyl, &[rim, seam], 2.0).expect_err("rim + seam must be refused");
        assert!(err.to_string().contains(UNTARGETED_REFUSAL), "rim + seam err = {err}");
        let (v1, _) = query::volume_area(&k, &mut cyl, 1e-9)?;
        assert!((v1 - v0).abs() < 1e-9, "the body changed: {v0} to {v1}");
        Ok(())
    });
}

/// `Engine::chamfer_as_before` keeps nothing under any key (decision N-640): on a frustum's top
/// rim (116.57 degrees), where the Chamfer's own step cuts at Size and the rolling ball sets
/// back less, the read answers the ball's volume, and after it the stock still answers its own
/// volume and the Chamfer's own step the volume at Size.
#[test]
fn a_chamfer_read_as_before_keeps_nothing() {
    use makepad_csg_brep_model::engine::Engine;
    use makepad_csg_graph::edges::{EdgeFilter, EdgeSel};
    use makepad_csg_graph::{BrepOp, BrepStep};
    let engine = Engine::default();
    let key = |n: u8| { let mut k = [0u8; 32]; k[0] = n; k };
    let frustum = BrepStep { key: key(1), op: BrepOp::Cylinder { radius: 20.0, top_radius: 10.0, height: 20.0 }, inputs: vec![] };
    let rim = EdgeSel { any: vec![EdgeFilter { near: Some([10.0, 10.0, 0.0]), ..Default::default() }], named: vec![] };
    let stock = vec![frustum.clone()];
    let own = vec![frustum, BrepStep { key: key(2), op: BrepOp::Chamfer { size: 2.0, edges: rim.clone() }, inputs: vec![key(1)] }];
    // pi h / 3 (R^2 + R r + r^2); the rim at Size (the cone test above's Pappus figure); the
    // ball's setback 2 / tan(a/2), a = 180 - atan(2) degrees, the same triangle scaled.
    let v0 = std::f64::consts::PI * 20.0 / 3.0 * (400.0 + 200.0 + 100.0);
    let at_size = 108.254932147;
    let none = || false;
    let read = engine.chamfer_as_before(stock.clone(), rim, 2.0, 0.05, None).expect("the read");
    let a = std::f64::consts::PI - 2f64.atan();
    assert!((read.angles.least - a).abs() < 1e-9 && (read.angles.most - a).abs() < 1e-9, "{:?}", read.angles);
    let removed = v0 - read.volume;
    assert!(removed > 0.0 && removed < at_size * 0.9, "the ball removed {removed}, at Size {at_size}");
    let stock_after = engine.volume_cancellable(stock, &none).expect("the stock");
    assert!((stock_after - v0).abs() < 1e-6, "the stock answers {stock_after}, not {v0}");
    let own_after = engine.volume_cancellable(own, &none).expect("the Chamfer's own step");
    assert!((v0 - own_after - at_size).abs() < 1e-6, "the Chamfer's own step removes {}, not {at_size}", v0 - own_after);
}

#[test]
fn cone_rims_put_both_rails_at_size_and_match_hand_volume() {
    run(|| {
        // Frustum: r_bot = 20 at y = -10, r_top = 10 at y = +10, height = 20, Size = 2.
        // Slope generator: dr = -10, dy = 20 => cos(a) = 1/sqrt(5), sin(a) = 2/sqrt(5).
        // Bottom rim (3.1, a = atan(2) = 63.434949°):
        //   plane rail: r = 18, y = -10  (dist = 2)
        //   cone rail:  r = 20 - 2/sqrt(5) = 19.105572809, y = -10 + 4/sqrt(5) = -8.211145618 (dist = 2)
        //   Pappus dV = (8*pi / (3*sqrt(5))) * (58 - 2/sqrt(5)) = 213.949903516
        // Top rim (3.2, a = 180° - atan(2) = 116.565051°):
        //   plane rail: r = 8, y = +10   (dist = 2)
        //   cone rail:  r = 10 + 2/sqrt(5) = 10.894427191, y = 10 - 4/sqrt(5) = 8.211145618 (dist = 2)
        //   Pappus dV = (8*pi / (3*sqrt(5))) * (28 + 2/sqrt(5)) = 108.254932147
        let size = 2.0;
        let cases: &[(&str, f64, f64, f64, f64, f64, f64)] = &[
            // label, rim_y, rim_r, plane_r, cone_r, cone_y, hand_dv
            ("3.1 bottom rim", -10.0, 20.0, 18.0, 19.105572809, -8.211145618, 213.949903516),
            ("3.2 top rim", 10.0, 10.0, 8.0, 10.894427191, 8.211145618, 108.254932147),
        ];
        let mut k = new_kernel();
        for &(label, rim_y, rim_r, want_plane_r, want_cone_r, want_cone_y, hand_dv) in cases {
            let mut b = ops::make_cone(&mut k, 20.0, 10.0, 20.0)?;
            let (v0, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let rim = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| (e.mid[1] - rim_y).abs() < 1e-6 && !e.smooth)
                .expect("cone rim")
                .id;
            ops::chamfer(&mut k, &mut b, &[rim], size)?;
            let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let dv = v0 - v1;
            assert!((dv - hand_dv).abs() < 1e-6, "{label}: dV = {dv:.9}, want {hand_dv:.9}");

            // Check both new circular rails on the chamfered body.
            let mut saw_plane_rail = false;
            let mut saw_cone_rail = false;
            for e in query::edges(&k, &mut b)? {
                let r = e.mid[0].hypot(e.mid[2]);
                let y = e.mid[1];
                if (y - rim_y).abs() < 1e-6 && (r - want_plane_r).abs() < 1e-6 {
                    let dist = (r - rim_r).hypot(y - rim_y);
                    assert!((dist - size).abs() < 1e-6, "{label} plane rail dist = {dist:.9}");
                    saw_plane_rail = true;
                }
                if (y - want_cone_y).abs() < 1e-6 && (r - want_cone_r).abs() < 1e-6 {
                    let dist = (r - rim_r).hypot(y - rim_y);
                    assert!((dist - size).abs() < 1e-6, "{label} cone rail dist = {dist:.9}");
                    saw_cone_rail = true;
                }
            }
            assert!(saw_plane_rail, "{label}: plane rail at r={want_plane_r}, y={rim_y} not found");
            assert!(saw_cone_rail, "{label}: cone rail at r={want_cone_r}, y={want_cone_y} not found");
        }

        // Cylinder rim (R=20, H=40, y in [-20, 20], Size=2):
        //   plane rail:    r = 18, y = 20 (distance 2 along top plane)
        //   cylinder rail: r = 20, y = 18 (distance 2 along cylinder wall)
        //   Pappus dV = 2*pi*(20 - 2/3) * (1/2 * 2 * 2) = 232*pi/3 = 242.949831940
        {
            let mut b = ops::make_cylinder(&mut k, 20.0, 40.0)?;
            let (v0, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let rim = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| (e.mid[1] - 20.0).abs() < 1e-6 && !e.smooth)
                .expect("cylinder top rim")
                .id;
            ops::chamfer(&mut k, &mut b, &[rim], size)?;
            let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let dv = v0 - v1;
            let hand_dv = 232.0 * std::f64::consts::PI / 3.0;
            assert!((dv - hand_dv).abs() < 1e-6, "cylinder rim: dV = {dv:.9}, want {hand_dv:.9}");

            let mut saw_plane_rail = false;
            let mut saw_wall_rail = false;
            for eid in brep::p1::edges(&b, None)? {
                let ivl = b.edge(eid)?.interval;
                let Some(crv) = edge::curve(&b, eid)?.cloned() else { continue };
                let mid = crv.evaluate_point(&k, ivl.mid())?;
                let r = mid.x.hypot(mid.z);
                if (mid.y - 20.0).abs() < 1e-6 && (r - 18.0).abs() < 1e-6 {
                    for i in 0..=64 {
                        let t = ivl.min() + (ivl.max() - ivl.min()) * i as f64 / 64.0;
                        let p = crv.evaluate_point(&k, t)?;
                        let d = (p.x.hypot(p.z) - 20.0).hypot(p.y - 20.0);
                        assert!((d - size).abs() < 1e-6, "cylinder plane rail dist = {d:.9}");
                    }
                    saw_plane_rail = true;
                }
                if (mid.y - 18.0).abs() < 1e-6 && (r - 20.0).abs() < 1e-6 {
                    for i in 0..=64 {
                        let t = ivl.min() + (ivl.max() - ivl.min()) * i as f64 / 64.0;
                        let p = crv.evaluate_point(&k, t)?;
                        let d = (p.x.hypot(p.z) - 20.0).hypot(p.y - 20.0);
                        assert!((d - size).abs() < 1e-6, "cylinder wall rail dist = {d:.9}");
                    }
                    saw_wall_rail = true;
                }
            }
            assert!(saw_plane_rail, "cylinder rim: plane rail at r=18, y=20 not found");
            assert!(saw_wall_rail, "cylinder rim: wall rail at r=20, y=18 not found");
        }
        Ok(())
    });
}

#[test]
fn narrow_60_degree_wedge_3_9_now_builds_exact() {
    run(|| {
        // Case 3.9: 60° rhombus wedge of side 3 mm, H = 20 mm, Size = 2 mm.
        // V0 = 3 * 3 * sin(60°) * 20 = 90 * sqrt(3) = 155.884572681
        // dV = 1/2 * 2^2 * sin(60°) * 20 = 20 * sqrt(3) = 34.641016151
        // V1 = 70 * sqrt(3) = 121.243556530
        let mut k = new_kernel();
        let mut b = wedge_body(&mut k, 60.0, 3.0, 20.0)?;
        let target = query::edges(&k, &mut b)?
            .into_iter()
            .find(|e| e.mid[0].abs() < 1e-6 && e.mid[2].abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
            .expect("narrow 60 deg edge")
            .id;
        ops::chamfer(&mut k, &mut b, &[target], 2.0)?;
        let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
        let (d1, d2) = measure_vertical_rails(&k, &b, 60.0, true)?;
        assert!((d1 - 2.0).abs() < 1e-6, "3.9 rail1 = {d1:.9}");
        assert!((d2 - 2.0).abs() < 1e-6, "3.9 rail2 = {d2:.9}");
        assert!((v1 - 121.243556530).abs() < 1e-6, "3.9 volume = {v1:.9}, want 121.243556530");
        Ok(())
    });
}

#[test]
fn varying_angle_edges_are_refused_in_plain_words() {
    run(|| {
        let mut k = new_kernel();

        // 3.3: Cylinder (r=20, h=40) cut by 30° tilted plane (angle 60°..120°, spread 60°)
        {
            let cyl = ops::make_cylinder(&mut k, 20.0, 40.0)?;
            let mut cutter = ops::make_box(&mut k, [100.0, 40.0, 100.0])?;
            let (s30, c30) = (30.0_f64).to_radians().sin_cos();
            ops::place(&mut k, &mut cutter, [20.0 * s30, 20.0 * c30, 0.0], [0.0, 0.0, -30.0])?;
            let mut b = ops::boolean(&mut k, BoolMode::Difference, cyl, cutter)?;
            let ids: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| (e.mid[1] + 20.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
                .map(|e| e.id)
                .collect();
            assert!(!ids.is_empty());
            let err = ops::chamfer(&mut k, &mut b, &ids, 2.0).expect_err("3.3 must refuse");
            assert!(err.to_string().contains(VARYING_REFUSAL), "3.3 err = {err}");
        }

        // 3.4: Cone (r=25, top=8, h=34) cut by 15° tilted plane (angle 101.565°..131.565°, spread 30°)
        {
            let cone = ops::make_cone(&mut k, 25.0, 8.0, 34.0)?;
            let mut cutter = ops::make_box(&mut k, [100.0, 40.0, 100.0])?;
            let (s15, c15) = (15.0_f64).to_radians().sin_cos();
            ops::place(&mut k, &mut cutter, [20.0 * s15, 20.0 * c15 + 2.0, 0.0], [0.0, 0.0, -15.0])?;
            let mut b = ops::boolean(&mut k, BoolMode::Difference, cone, cutter)?;
            let ids: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| (e.mid[1] + 17.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
                .map(|e| e.id)
                .collect();
            assert!(!ids.is_empty());
            let err = ops::chamfer(&mut k, &mut b, &ids, 2.0).expect_err("3.4 must refuse");
            assert!(err.to_string().contains(VARYING_REFUSAL), "3.4 err = {err}");
        }

        // 3.5: Twisted square-to-square loft (20° twist; bottom edge angle 76.429°..99.594°, spread 23.165°)
        {
            let sk0 = Sketch::new(vec![Shape::Polygon {
                points: vec![[-15.0, -15.0], [15.0, -15.0], [15.0, 15.0], [-15.0, 15.0]],
                fillet: 0.0,
            }]);
            let f0 = Frame { origin: [0.0, 0.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0] };
            let (s20, c20) = (20.0_f64).to_radians().sin_cos();
            let rot = |p: [f64; 2]| [p[0] * c20 - p[1] * s20, p[0] * s20 + p[1] * c20];
            let sk1 = Sketch::new(vec![Shape::Polygon {
                points: vec![rot([-15.0, -15.0]), rot([15.0, -15.0]), rot([15.0, 15.0]), rot([-15.0, 15.0])],
                fillet: 0.0,
            }]);
            let f1 = Frame { origin: [0.0, 25.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0] };
            let mut b = ops::loft(&mut k, &[(sk0, f0), (sk1, f1)], 1)?;
            let bot = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| e.start[1].abs() < 1e-5 && e.end[1].abs() < 1e-5)
                .expect("3.5 bottom edge")
                .id;
            let err = ops::chamfer(&mut k, &mut b, &[bot], 2.0).expect_err("3.5 must refuse");
            assert!(err.to_string().contains(VARYING_REFUSAL), "3.5 err = {err}");
        }

        // 3.6: Unequal perpendicular cylinders union (r=15 & r=10; concave saddle gap 90°..131.810°, spread 41.810°)
        {
            let c1 = ops::make_cylinder(&mut k, 15.0, 40.0)?;
            let mut c2 = ops::make_cylinder(&mut k, 10.0, 40.0)?;
            ops::place(&mut k, &mut c2, [0.0, 0.0, 0.0], [0.0, 0.0, 90.0])?;
            let mut b = ops::boolean(&mut k, BoolMode::Union, c1, c2)?;
            let ids: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| !e.convex && !e.smooth && e.mid[0] > 0.0)
                .map(|e| e.id)
                .collect();
            assert!(!ids.is_empty());
            let err = ops::chamfer(&mut k, &mut b, &ids, 1.5).expect_err("3.6 must refuse");
            assert!(err.to_string().contains(VARYING_REFUSAL), "3.6 err = {err}");
        }

        // 3.10: Cylinder (r=20, h=80) cut by 50° tilted plane (angle 40°..140°, spread 100°)
        {
            let cyl = ops::make_cylinder(&mut k, 20.0, 80.0)?;
            let mut cutter = ops::make_box(&mut k, [120.0, 60.0, 120.0])?;
            let (s50, c50) = (50.0_f64).to_radians().sin_cos();
            ops::place(&mut k, &mut cutter, [30.0 * s50, 30.0 * c50, 0.0], [0.0, 0.0, -50.0])?;
            let mut b = ops::boolean(&mut k, BoolMode::Difference, cyl, cutter)?;
            let ids: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| (e.mid[1] + 40.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
                .map(|e| e.id)
                .collect();
            assert!(!ids.is_empty());
            let err = ops::chamfer(&mut k, &mut b, &ids, 2.0).expect_err("3.10 must refuse");
            assert!(err.to_string().contains(VARYING_REFUSAL), "3.10 err = {err}");
        }

        Ok(())
    });
}

#[test]
fn box_three_edge_corner_and_mixed_angle_two_edge_corners() {
    run(|| {
        let mut k = new_kernel();
        let size = 2.0;

        // 1) Three edges of a 20x20x20 box meeting at (10, 10, 10), Size = 2.
        //    Outside the corner cube [8,10]^3: 3 prisms of length 18, area 0.5*2^2 = 2 -> 108.
        //    Inside [8,10]^3: the three bevel planes x+y=s, y+z=s, z+x=s leave s^3/4 = 2,
        //    removing 3*s^3/4 = 6. Total removed = 114; remaining volume = 7886.0 (exact as on main).
        {
            let mut b = ops::make_box(&mut k, [20.0, 20.0, 20.0])?;
            let corner_edges: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| {
                    let touches = |p: [f64; 3]| (p[0] - 10.0).abs() < 1e-6 && (p[1] - 10.0).abs() < 1e-6 && (p[2] - 10.0).abs() < 1e-6;
                    touches(e.start) || touches(e.end)
                })
                .map(|e| e.id)
                .collect();
            assert_eq!(corner_edges.len(), 3);
            ops::chamfer(&mut k, &mut b, &corner_edges, size)?;
            let (v, _) = query::volume_area(&k, &mut b, 1e-9)?;
            assert!((v - 7886.0).abs() < 1e-9, "box 3-edge corner volume = {v:.12}, want 7886.0");
        }

        // 2) Two edges of different angles meeting at (0, 20, 0), both selected:
        //    vertical edge (angle a, H = 20) + top +X edge (angle 90°, L = 30), Size = 2.
        //    Hand removed volume: 0.5*s^2*sin(a)*H + 0.5*s^2*L - s^3*sin(a)*(0.5 - sin(a)/6)
        //      60° + 90°:  34.641016151 + 60 - 2.464101615 = 92.176914536
        //      120° + 90°: 34.641016151 + 60 - 2.464101615 = 92.176914536
        //      135° + 90°: 28.284271247 + 60 - 2.161760458 = 86.122510789
        let mixed: &[(f64, f64)] = &[
            (60.0, 92.176914536),
            (120.0, 92.176914536),
            (135.0, 86.122510789),
        ];
        for &(angle_deg, hand_dv) in mixed {
            let mut b = wedge_body(&mut k, angle_deg, 30.0, 20.0)?;
            let (v0, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let edges = query::edges(&k, &mut b)?;
            let vert = edges
                .iter()
                .find(|e| e.mid[0].abs() < 1e-6 && e.mid[2].abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
                .expect("vertical angled edge")
                .id;
            let top = edges
                .iter()
                .find(|e| (e.mid[0] - 15.0).abs() < 1e-6 && (e.mid[1] - 20.0).abs() < 1e-6 && e.mid[2].abs() < 1e-6)
                .expect("top 90 deg edge")
                .id;
            ops::chamfer(&mut k, &mut b, &[vert, top], size)?;
            let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let dv = v0 - v1;
            assert!((dv - hand_dv).abs() < 1e-6, "{angle_deg}°+90° dV = {dv:.9}, want {hand_dv:.9}");

            // Verify both rails on the angled vertical edge are at 2.0 mm.
            let (d1, d2) = measure_vertical_rails(&k, &b, angle_deg, true)?;
            assert!((d1 - size).abs() < 1e-6, "{angle_deg}°+90° vert rail1 = {d1:.9}");
            assert!((d2 - size).abs() < 1e-6, "{angle_deg}°+90° vert rail2 = {d2:.9}");

            // Verify both rails on the top 90° edge are at 2.0 mm (y = 18 on z = 0, and z = -2 on y = 20).
            let top_cf = brep::p1::faces(&b, None)?
                .into_iter()
                .max_by(|&a, &c| {
                    let score = |fid| {
                        let fd = b.face(fid).unwrap();
                        let n = tess::oriented_normal(&k, &b, fid, fd.uv_domain.mid()).unwrap();
                        dot3(unit3([n.x, n.y, n.z]), unit3([0.0, 1.0, 1.0]))
                    };
                    score(a).total_cmp(&score(c))
                })
                .expect("top chamfer face");
            let mut saw_front_rail = false;
            let mut saw_top_rail = false;
            for eid in face::p4::edges(&b, top_cf, None, false, None)? {
                let ivl = b.edge(eid)?.interval;
                let p = edge::curve(&b, eid)?.unwrap().evaluate_point(&k, ivl.mid())?;
                if p.z.abs() < 1e-6 && (20.0 - p.y - size).abs() < 1e-6 {
                    saw_front_rail = true;
                }
                if (p.y - 20.0).abs() < 1e-6 && (-p.z - size).abs() < 1e-6 {
                    saw_top_rail = true;
                }
            }
            assert!(saw_front_rail, "{angle_deg}°+90° top chamfer front rail not at 2 mm");
            assert!(saw_top_rail, "{angle_deg}°+90° top chamfer top rail not at 2 mm");
        }
        Ok(())
    });
}

#[test]
fn bumped_sweep_table_refuses_every_bump_and_keeps_plain_sweep_exact() {
    run(|| {
        // Review BY (F1, decision N-465): 20 x 20 square swept along a straight 128 mm path
        // with 129 path points and a raised-cosine scale bump.
        // Without a bump the long corner edge is 90° and removes 0.5 * 2^2 * 128 = 256.000 mm³
        // with both rails at 2.000000 mm along the whole 128 mm length.
        // Every bump (including those centred on a 17-sample station where slope = 0) must be
        // refused in plain words via knot-span sampling.
        let mut k = new_kernel();
        let n = 129usize;
        let path: Vec<[f64; 3]> = (0..n).map(|i| [0.0, i as f64, 0.0]).collect();
        let sk = Sketch::new(vec![Shape::Polygon {
            points: vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
            fillet: 0.0,
        }]);
        let cases: &[(f64, usize, usize, bool)] = &[
            (0.0, 64, 3, true),
            (0.01, 64, 3, false),
            (0.04, 64, 3, false),
            (0.1, 64, 3, false),
            (0.04, 64, 6, false),
            (0.04, 68, 3, false),
        ];

        for &(peak, centre, half, expect_exact) in cases {
            let scale: Vec<f64> = (0..n)
                .map(|i| {
                    let d = (i as f64 - centre as f64).abs() / (half as f64 + 1.0);
                    if d < 1.0 {
                        1.0 + peak * 0.5 * (1.0 + (std::f64::consts::PI * d).cos())
                    } else {
                        1.0
                    }
                })
                .collect();
            let mut b = ops::sweep(&mut k, &sk, &path, if peak == 0.0 { &[] } else { &scale })?;
            let (v0, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let long_edge = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| e.length > 100.0)
                .expect("long sweep corner edge")
                .id;

            let ivl = b.edge(long_edge)?.interval;
            let orig_curve = edge::curve(&b, long_edge)?.unwrap().clone();
            let before_edges: std::collections::HashSet<EdgeId> =
                brep::p1::edges(&b, None)?.into_iter().collect();

            if expect_exact {
                ops::chamfer(&mut k, &mut b, &[long_edge], 2.0)?;
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
                let dv = v0 - v1;
                assert!((dv - 256.0).abs() < 1e-6, "plain sweep dV = {dv:.9}, want 256.0");

                let orig_pts: Vec<[f64; 3]> = (0..=2000)
                    .map(|i| {
                        let t = ivl.min() + (ivl.max() - ivl.min()) * i as f64 / 2000.0;
                        let p = orig_curve.evaluate_point(&k, t).unwrap();
                        [p.x, p.y, p.z]
                    })
                    .collect();

                let mut long_rails = 0usize;
                for eid in brep::p1::edges(&b, None)? {
                    if before_edges.contains(&eid) {
                        continue;
                    }
                    let e_ivl = b.edge(eid)?.interval;
                    let crv = edge::curve(&b, eid)?.unwrap().clone();
                    let p_start = crv.evaluate_point(&k, e_ivl.min())?;
                    let p_end = crv.evaluate_point(&k, e_ivl.max())?;
                    if len3(sub3([p_end.x, p_end.y, p_end.z], [p_start.x, p_start.y, p_start.z])) < 100.0 {
                        continue;
                    }
                    long_rails += 1;
                    for i in 0..=2000 {
                        let t = e_ivl.min() + (e_ivl.max() - e_ivl.min()) * i as f64 / 2000.0;
                        let p = crv.evaluate_point(&k, t)?;
                        if p.y < 2.5 || p.y > 125.5 {
                            continue;
                        }
                        let j = ((p.y / 128.0) * 2000.0).round().clamp(0.0, 2000.0) as usize;
                        let mut d = f64::INFINITY;
                        for jj in j.saturating_sub(40)..=(j + 40).min(2000) {
                            d = d.min(len3(sub3([p.x, p.y, p.z], orig_pts[jj])));
                        }
                        assert!(
                            (d - 2.0).abs() < 1e-6,
                            "plain sweep rail distance = {d:.9} at y={:.2}, want 2.0",
                            p.y
                        );
                    }
                }
                assert_eq!(long_rails, 2, "plain sweep must produce two long chamfer rails");
            } else {
                let err = ops::chamfer(&mut k, &mut b, &[long_edge], 2.0).expect_err(&format!(
                    "bump peak={peak} centre={centre} half={half} must refuse"
                ));
                assert!(
                    err.to_string().contains(VARYING_REFUSAL),
                    "bump peak={peak} centre={centre} half={half}: err = {err}"
                );
            }
        }
        Ok(())
    });
}

#[test]
fn real_convex_to_concave_loft_edge_is_refused() {
    run(|| {
        // Loft a convex 4-gon (vertex at (12, 0), interior angle < 180°) to a concave dart
        // (same vertex pushed inward to (-4, 0), interior angle > 180°): the vertical edge
        // through that vertex turns from an outside corner to an inside corner along its length.
        let mut k = new_kernel();
        let f0 = Frame { origin: [0.0, 0.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0] };
        let f1 = Frame { origin: [0.0, 20.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0] };
        let sk0 = Sketch::new(vec![Shape::Polygon {
            points: vec![[12.0, 0.0], [0.0, 15.0], [-15.0, 0.0], [0.0, -15.0]],
            fillet: 0.0,
        }]);
        let sk1 = Sketch::new(vec![Shape::Polygon {
            points: vec![[-4.0, 0.0], [0.0, 15.0], [-15.0, 0.0], [0.0, -15.0]],
            fillet: 0.0,
        }]);
        let mut b = ops::loft(&mut k, &[(sk0, f0), (sk1, f1)], 1)?;
        let flipping = query::edges(&k, &mut b)?
            .into_iter()
            .find(|e| (e.mid[0] - 4.0).abs() < 1e-4 && e.mid[2].abs() < 1e-4 && (e.mid[1] - 10.0).abs() < 1e-4)
            .expect("convex-to-concave loft edge")
            .id;
        let err = ops::chamfer(&mut k, &mut b, &[flipping], 2.0)
            .expect_err("convex-to-concave loft edge must refuse");
        assert!(err.to_string().contains(VARYING_REFUSAL), "err = {err}");
        Ok(())
    });
}

#[test]
fn curved_across_bevel_cuts_are_refused_by_rail_measure() {
    run(|| {
        // Decision N-477 (F1, C(c)): a face that curves across the bevel moves the rolling-ball
        // rail away from Size even when the dihedral angle is constant along the edge.
        // All three cut cylinders (h = 10 -> 120°, h = -10 -> 60°, h = 0 -> 90°), cut spheres,
        // cut torus, and a bent sweep's start cap must be refused by the post-blend rail check.
        for h in [10.0_f64, -10.0, 0.0] {
            let mut k = new_kernel();
            let cyl = ops::make_cylinder(&mut k, 20.0, 40.0)?;
            let mut cutter = ops::make_box(&mut k, [160.0, 100.0, 160.0])?;
            ops::place(&mut k, &mut cutter, [80.0 + h, 0.0, 0.0], [0.0; 3])?;
            let mut b = ops::boolean(&mut k, BoolMode::Difference, cyl, cutter)?;
            let es: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| (e.mid[0] - h).abs() < 1e-6 && e.mid[1].abs() < 1e-6 && e.mid[2] > 0.0)
                .map(|e| e.id)
                .collect();
            assert_eq!(es.len(), 1, "cylinder cut h={h} straight axial edge");
            let err = ops::chamfer(&mut k, &mut b, &es, 2.0)
                .expect_err(&format!("cylinder cut h={h} must be refused by rail measure"));
            assert!(
                err.to_string().contains(CURVED_FACE_REFUSAL),
                "cylinder cut h={h} err = {err}"
            );
        }

        // Sphere (h = 10, -10) and Torus (h = 5) cut by a horizontal plane.
        for (is_torus, h, label) in [
            (false, 10.0_f64, "sphere h=10"),
            (false, -10.0, "sphere h=-10"),
            (true, 5.0, "torus h=5"),
        ] {
            let mut k = new_kernel();
            let base = if is_torus {
                ops::make_torus(&mut k, 30.0, 10.0)?
            } else {
                ops::make_sphere(&mut k, 20.0)?
            };
            let mut cutter = ops::make_box(&mut k, [160.0, 100.0, 160.0])?;
            ops::place(&mut k, &mut cutter, [0.0, 50.0 + h, 0.0], [0.0; 3])?;
            let mut b = ops::boolean(&mut k, BoolMode::Difference, base, cutter)?;
            let ids: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| (e.mid[1] - h).abs() < 1e-5 && (e.start[1] - h).abs() < 1e-5)
                .map(|e| e.id)
                .collect();
            assert!(!ids.is_empty(), "{label} cut edges");
            let err = ops::chamfer(&mut k, &mut b, &ids, 2.0)
                .expect_err(&format!("{label} must be refused by rail measure"));
            assert!(
                err.to_string().contains(CURVED_FACE_REFUSAL),
                "{label} err = {err}"
            );
        }

        // Bent sweep start cap: constant 90° dihedral angle along each edge, curved side across bevel.
        {
            let mut k = new_kernel();
            let sk = Sketch::new(vec![Shape::Polygon {
                points: vec![[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]],
                fillet: 0.0,
            }]);
            let path = vec![[0.0, 0.0, 0.0], [0.0, 20.0, 5.0], [0.0, 40.0, 20.0]];
            let mut b = ops::sweep(&mut k, &sk, &path, &[])?;
            let es: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| e.start[1].abs() < 2.0 && e.end[1].abs() < 2.0)
                .map(|e| e.id)
                .collect();
            assert_eq!(es.len(), 4, "bent sweep start cap loop");
            let err = ops::chamfer(&mut k, &mut b, &es, 1.0)
                .expect_err("bent sweep cap must be refused by rail measure");
            assert!(err.to_string().contains(CURVED_FACE_REFUSAL), "bent sweep err = {err}");
        }
        Ok(())
    });
}

#[test]
fn unknown_piece_surface_is_not_refused_up_front() {
    run(|| {
        // Decision N-477 (b): a face whose surface pieces the kernel cannot report
        // (`StepSurface`, `SrfInVolume` — both refused up front as `Unknown` by Round 2
        // Law (c)) is no longer refused by the early angle check. It proceeds directly
        // into `blend` (and would be verified by `verify_chamfer_rails` whenever `blend`
        // produces a body; `vendor/csg_brep`'s `fillet_solver` currently rejects
        // `StepSurface` and `SrfInVolume` inside `blend` itself).
        use makepad_csg_brep::surface::surface::StepSurface;

        for use_step in [true, false] {
            let mut k = new_kernel();
            let mut b = ops::make_box(&mut k, [20.0, 20.0, 20.0])?;
            let e = query::edges(&k, &mut b)?
                .into_iter()
                .find(|e| (e.mid[0] - 10.0).abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
                .expect("box top-right edge")
                .id;
            let f = makepad_csg_brep_model::names::edge_faces(&b, e)?[0];
            let s = b.face(f)?.surface.clone().unwrap();
            let wrapped = if use_step {
                Surface::from(StepSurface::new(s, true)?)
            } else {
                let vol = Volume::oriented(VolumeKind::Transform(Transform::IDENTITY), None);
                Surface::from(SrfInVolume::new(&k, s, false, vol, 0, 3)?)
            };
            b.face_mut(f)?.surface = Some(wrapped);
            match ops::chamfer(&mut k, &mut b, &[e], 2.0) {
                Ok(()) => {
                    let (v1, _) = query::volume_area(&k, &mut b, 1e-9)?;
                    assert!((8000.0 - v1 - 40.0).abs() < 1e-6, "dV = {:.9}", 8000.0 - v1);
                }
                Err(err) => {
                    let msg = err.to_string();
                    assert!(
                        !msg.contains(VARYING_REFUSAL),
                        "unknown-piece surface (use_step={use_step}) must not be refused up front as varying angle; got {msg}"
                    );
                }
            }
        }
        Ok(())
    });
}

#[test]
fn many_bump_sweep_exits_early_and_refuses() {
    run(|| {
        // Review CB probe (f): 1,041-station Sweep with 64 bumps (previously 28,747 angle samples
        // with no early stop). Must refuse cleanly on the first differing angle.
        let mut k = new_kernel();
        let n = 1040usize;
        let sk = Sketch::new(vec![Shape::Polygon {
            points: vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
            fillet: 0.0,
        }]);
        let path: Vec<[f64; 3]> = (0..=n).map(|i| [0.0, i as f64, 0.0]).collect();
        let bumps: Vec<(f64, f64, f64)> = (1..=64).map(|i| (0.04, 16.0 * i as f64, 3.0)).collect();
        let scale: Vec<f64> = (0..=n)
            .map(|i| {
                1.0 + bumps
                    .iter()
                    .map(|&(h, c, w)| {
                        let t = ((i as f64 - c) / (w + 1.0)).abs().min(1.0);
                        h * (std::f64::consts::FRAC_PI_2 * t).cos().powi(2)
                    })
                    .sum::<f64>()
            })
            .collect();
        let mut b = ops::sweep(&mut k, &sk, &path, &scale)?;
        let long_edge = query::edges(&k, &mut b)?
            .into_iter()
            .find(|e| e.length > 500.0)
            .expect("long 1040mm sweep edge")
            .id;
        let err = ops::chamfer(&mut k, &mut b, &[long_edge], 2.0)
            .expect_err("64-bump sweep must refuse");
        assert!(err.to_string().contains(VARYING_REFUSAL), "err = {err}");
        Ok(())
    });
}

#[test]
fn untargeted_edges_are_refused_in_plain_words() {
    run(|| {
        // Decisions N-497, N-501 (item 1): no target, no exact Chamfer. An edge that does not
        // separate two measurable faces (a cylinder seam, a sheet boundary, or a face missing
        // its surface) must be refused in plain words before `blend` instead of being dropped
        // from rail verification.
        let mut k = new_kernel();

        // 1) Cylinder vertical seam edge (one material face on both edgeuses).
        {
            let mut cyl = ops::make_cylinder(&mut k, 10.0, 20.0)?;
            let seam = brep::p1::edges(&cyl, None)?
                .into_iter()
                .find(|&e| {
                    let Some(c) = edge::curve(&cyl, e).ok().flatten() else { return false };
                    let ivl = cyl.edge(e).unwrap().interval;
                    let p0 = c.evaluate_point(&k, ivl.min()).unwrap();
                    let p1 = c.evaluate_point(&k, ivl.max()).unwrap();
                    (p0.y - p1.y).abs() > 10.0
                })
                .expect("cylinder vertical seam edge");
            let err = ops::chamfer(&mut k, &mut cyl, &[seam], 2.0)
                .expect_err("cylinder seam edge must be refused");
            assert!(
                err.to_string().contains(UNTARGETED_REFUSAL),
                "cylinder seam err = {err}"
            );
        }

        // 2) Cylinder top rim + vertical seam selected together: must still refuse in plain words.
        {
            let mut cyl = ops::make_cylinder(&mut k, 10.0, 20.0)?;
            let mut seam = None;
            let mut rim = None;
            for e in brep::p1::edges(&cyl, None)? {
                let Some(c) = edge::curve(&cyl, e)? else { continue };
                let ivl = cyl.edge(e)?.interval;
                let p0 = c.evaluate_point(&k, ivl.min())?;
                let p1 = c.evaluate_point(&k, ivl.max())?;
                if (p0.y - p1.y).abs() > 10.0 {
                    seam = Some(e);
                } else if (p0.y - 10.0).abs() < 1e-6 && (p1.y - 10.0).abs() < 1e-6 {
                    rim = Some(e);
                }
            }
            let (seam, rim) = (seam.expect("seam"), rim.expect("top rim"));
            let err = ops::chamfer(&mut k, &mut cyl, &[rim, seam], 2.0)
                .expect_err("rim + seam must be refused");
            assert!(
                err.to_string().contains(UNTARGETED_REFUSAL),
                "rim + seam err = {err}"
            );
        }

        // 3) Open sheet body boundary edge (only one adjacent material face).
        {
            use makepad_csg_brep::curve::curve::Curve;
            use makepad_csg_brep::math::{Point3, Vec3};
            use makepad_csg_brep::primitive::api_curves;
            use makepad_csg_brep::sweep::api_brep::create_linear_sweep;

            let seg = Curve::from(api_curves::create_line_segment(
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(10.0, 0.0, 0.0),
            )?);
            let mut sheet = create_linear_sweep(&mut k, &[Some(&seg)], Vec3::new(0.0, 1.0, 0.0), 10.0, false)?;
            let e0 = brep::p1::edges(&sheet, None)?[0];
            let err = ops::chamfer(&mut k, &mut sheet, &[e0], 2.0)
                .expect_err("sheet boundary edge must be refused");
            assert!(
                err.to_string().contains(UNTARGETED_REFUSAL),
                "sheet boundary err = {err}"
            );
        }

        // 4) Box edge whose adjacent face has no surface (way 5).
        {
            let mut b = ops::make_box(&mut k, [20.0, 20.0, 20.0])?;
            let e = query::edges(&k, &mut b)?[0].id;
            let f = makepad_csg_brep_model::names::edge_faces(&b, e)?[0];
            b.face_mut(f)?.surface = None;
            let err = ops::chamfer(&mut k, &mut b, &[e], 2.0)
                .expect_err("edge with missing face surface must be refused");
            assert!(
                err.to_string().contains(UNTARGETED_REFUSAL),
                "missing surface err = {err}"
            );
        }

        Ok(())
    });
}

#[test]
fn continued_bevels_stay_exact_with_rails_at_size_and_hand_volume() {
    run(|| {
        // Decision N-501 (item 3): removing the padded AABB in `matches_old_face` and using
        // symmetric unpadded-box containment (`p_after in old_box` or `old.p_int in after_box`,
        // tolerance `MATCH_DIST`) keeps every continued bevel exact while still matching growing
        // concave end faces. Every row asserts exact build, hand volume, and both rails at Size.
        let notched_block = |k: &mut makepad_csg_brep::kernel::Kernel,
                             w_tot: f64,
                             w_notch: f64,
                             l1: f64|
         -> Result<Body, BrepError> {
            let mut blk = ops::make_box(k, [w_tot, 20.0, 20.0])?;
            ops::place(k, &mut blk, [w_tot * 0.5, 10.0, 10.0], [0.0; 3])?;
            let mut cut = ops::make_box(k, [w_notch, 12.0, 12.0])?;
            ops::place(k, &mut cut, [l1 + w_notch * 0.5, 0.0, 20.0], [0.0; 3])?;
            ops::boolean(k, BoolMode::Difference, blk, cut)
        };

        let pick_edges = |k: &makepad_csg_brep::kernel::Kernel,
                          b: &mut Body,
                          pred: &dyn Fn([f64; 3]) -> bool|
         -> Result<Vec<EdgeId>, BrepError> {
            Ok(query::edges(k, b)?
                .into_iter()
                .filter(|e| pred(e.mid))
                .map(|e| e.id)
                .collect())
        };

        // Measure both rails of a bevel along the top-front line `(y = 0, z = 20)` inside x in [x0, x1].
        let assert_top_front_rails = |k: &makepad_csg_brep::kernel::Kernel,
                                      b: &mut Body,
                                      x0: f64,
                                      x1: f64,
                                      size: f64,
                                      label: &str|
         -> Result<(), BrepError> {
            let mut saw_top = false;
            let mut saw_front = false;
            for e in query::edges(k, b)? {
                if e.mid[0] < x0 - 1e-4 || e.mid[0] > x1 + 1e-4 {
                    continue;
                }
                if (e.mid[2] - 20.0).abs() < 1e-6 && (e.mid[1] - size).abs() < 1e-6 {
                    assert!((e.start[1] - size).abs() < 1e-6 && (e.end[1] - size).abs() < 1e-6, "{label} top rail");
                    saw_top = true;
                }
                if e.mid[1].abs() < 1e-6 && (20.0 - e.mid[2] - size).abs() < 1e-6 {
                    assert!((20.0 - e.start[2] - size).abs() < 1e-6 && (20.0 - e.end[2] - size).abs() < 1e-6, "{label} front rail");
                    saw_front = true;
                }
            }
            assert!(saw_top, "{label}: top rail at y={size}, z=20 missing in [{x0}, {x1}]");
            assert!(saw_front, "{label}: front rail at y=0, z={} missing in [{x0}, {x1}]", 20.0 - size);
            Ok(())
        };

        // (a) Ten notched-block rows (same Size and different Sizes; long and short pieces)
        // plus (b)(2) narrow notch (w = 0.5 < Size = 2).
        let notch_rows: &[(&str, f64, f64, f64, f64, f64, f64)] = &[
            ("notch_w6_long_same_2_2", 40.0, 6.0, 17.0, 17.0, 2.0, 2.0),
            ("notch_w6_long_diff_2_3", 40.0, 6.0, 17.0, 17.0, 2.0, 3.0),
            ("notch_w2_long_same_2_2", 40.0, 2.0, 19.0, 19.0, 2.0, 2.0),
            ("notch_w2_long_diff_2_3", 40.0, 2.0, 19.0, 19.0, 2.0, 3.0),
            ("notch_w2_short2_same_2_2", 25.0, 2.0, 19.0, 4.0, 2.0, 2.0),
            ("notch_w2_short2_diff_2_3", 25.0, 2.0, 19.0, 4.0, 2.0, 3.0),
            ("notch_w2_short2_diff_2_1", 25.0, 2.0, 19.0, 4.0, 2.0, 1.0),
            ("notch_w1_short_same_2_2", 12.0, 1.0, 5.5, 5.5, 2.0, 2.0),
            ("notch_w1_short_diff_2_3", 12.0, 1.0, 5.5, 5.5, 2.0, 3.0),
            ("notch_w1_short_diff_2_1", 12.0, 1.0, 5.5, 5.5, 2.0, 1.0),
            ("notch_narrow_w0.5_long_s2", 20.0, 0.5, 9.75, 9.75, 2.0, 2.0),
            ("notch_narrow_w0.5_short_s2", 10.0, 0.5, 4.75, 4.75, 2.0, 2.0),
        ];
        for &(name, w_tot, w_notch, l1, l2, s1, s2) in notch_rows {
            let mut k = new_kernel();
            let mut b = notched_block(&mut k, w_tot, w_notch, l1)?;
            let e1 = pick_edges(&k, &mut b, &|m| {
                m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5 && m[0] < l1
            })?;
            assert_eq!(e1.len(), 1, "{name} e1");
            ops::chamfer(&mut k, &mut b, &e1, s1)?;
            let e2 = pick_edges(&k, &mut b, &|m| {
                m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5 && m[0] > l1 + w_notch
            })?;
            assert_eq!(e2.len(), 1, "{name} e2");
            ops::chamfer(&mut k, &mut b, &e2, s2)?;
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let hand_v = w_tot * 400.0 - w_notch * 36.0 - 0.5 * s1 * s1 * l1 - 0.5 * s2 * s2 * l2;
            assert!((vol - hand_v).abs() < 1e-6, "{name}: vol={vol:.9}, hand={hand_v:.9}");
            assert_top_front_rails(&k, &mut b, 0.0, l1, s1, name)?;
            assert_top_front_rails(&k, &mut b, l1 + w_notch, w_tot, s2, name)?;
        }

        // (b)(1) Edge split at a vertex with no notch: blend propagates across the smooth vertex
        // in feature 1, building one bevel face spanning [0, 20].
        {
            let mut k = new_kernel();
            let sk = Sketch::new(vec![Shape::Polygon {
                points: vec![[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]],
                fillet: 0.0,
            }]);
            let frame = Frame { origin: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
            let mut b = ops::extrude(&mut k, &sk, &frame, [0.0, 0.0, 1.0], 20.0)?;
            let e1 = pick_edges(&k, &mut b, &|m| {
                m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5 && (m[0] - 5.0).abs() < 1e-4
            })?;
            assert_eq!(e1.len(), 1);
            ops::chamfer(&mut k, &mut b, &e1, 2.0)?;
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            assert!((vol - 7960.0).abs() < 1e-6, "split no-notch vol={vol:.9}");
            assert_top_front_rails(&k, &mut b, 0.0, 20.0, 2.0, "split_no_notch")?;
        }

        // (b)(3) Three collinear pieces chamfered in three features, Size = 2.
        {
            let mut k = new_kernel();
            let mut b = ops::make_box(&mut k, [20.0, 20.0, 20.0])?;
            ops::place(&mut k, &mut b, [10.0, 10.0, 10.0], [0.0; 3])?;
            for cx in [6.5, 13.5] {
                let mut cut = ops::make_box(&mut k, [1.0, 12.0, 12.0])?;
                ops::place(&mut k, &mut cut, [cx, 0.0, 20.0], [0.0; 3])?;
                b = ops::boolean(&mut k, BoolMode::Difference, b, cut)?;
            }
            for (x0, x1) in [(0.0, 6.0), (7.0, 13.0), (14.0, 20.0)] {
                let e = pick_edges(&k, &mut b, &|m| {
                    m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5 && m[0] > x0 && m[0] < x1
                })?;
                assert_eq!(e.len(), 1);
                ops::chamfer(&mut k, &mut b, &e, 2.0)?;
            }
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            assert!((vol - 7892.0).abs() < 1e-6, "three_collinear vol={vol:.9}");
            for (x0, x1) in [(0.0, 6.0), (7.0, 13.0), (14.0, 20.0)] {
                assert_top_front_rails(&k, &mut b, x0, x1, 2.0, "three_collinear")?;
            }
        }

        // (b)(4) Second Chamfer on orthogonal edge at the same corner, trimming the first bevel.
        for &(name, s1, s2, hand_v) in &[
            ("corner_ortho_2_2", 2.0, 2.0, 8000.0 - 80.0 + 8.0 / 3.0),
            ("corner_ortho_2_3", 2.0, 3.0, 8000.0 - 40.0 - 90.0 + 14.0 / 3.0),
        ] {
            let mut k = new_kernel();
            let mut b = ops::make_box(&mut k, [20.0, 20.0, 20.0])?;
            ops::place(&mut k, &mut b, [10.0, 10.0, 10.0], [0.0; 3])?;
            let e1 = pick_edges(&k, &mut b, &|m| m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5)?;
            ops::chamfer(&mut k, &mut b, &e1, s1)?;
            let e2 = pick_edges(&k, &mut b, &|m| (m[0] - 20.0).abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5)?;
            ops::chamfer(&mut k, &mut b, &e2, s2)?;
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            assert!((vol - hand_v).abs() < 1e-6, "{name}: vol={vol:.9}, hand={hand_v:.9}");
            // Verify both rails of the second (top-right, x=20, z=20) bevel stand at s2.
            let mut saw_top = false;
            let mut saw_right = false;
            for e in query::edges(&k, &mut b)? {
                if (e.mid[2] - 20.0).abs() < 1e-6 && (20.0 - e.mid[0] - s2).abs() < 1e-6 {
                    saw_top = true;
                }
                if (e.mid[0] - 20.0).abs() < 1e-6 && (20.0 - e.mid[2] - s2).abs() < 1e-6 {
                    saw_right = true;
                }
            }
            assert!(saw_top && saw_right, "{name}: missing rails at s2={s2}");
        }

        // (b)(5) Two halves of a circular rim as two features (slotted R=10 s=2 and R=3 s=1.5)
        // plus adjacent 90° quadrants on R=5 s=2.
        {
            let a_circle_outside = |r: f64, a: f64| -> f64 {
                r * r * (std::f64::consts::PI - 2.0 * (a / r).asin()) - 2.0 * a * (r * r - a * a).sqrt()
            };
            for &(name, rad, size) in &[
                ("circular_rim_R10_halves_s2", 10.0_f64, 2.0_f64),
                ("circular_rim_R3_halves_s1.5", 3.0_f64, 1.5_f64),
            ] {
                let mut k = new_kernel();
                let mut cyl = ops::make_cylinder(&mut k, rad, 20.0)?;
                ops::place(&mut k, &mut cyl, [0.0, 0.0, 10.0], [90.0, 0.0, 0.0])?;
                let mut slot = ops::make_box(&mut k, [2.0 * rad + 4.0, 1.0, 12.0])?;
                ops::place(&mut k, &mut slot, [0.0, 0.0, 20.0], [0.0; 3])?;
                let mut b = ops::boolean(&mut k, BoolMode::Difference, cyl, slot)?;
                let e1 = pick_edges(&k, &mut b, &|m| (m[2] - 20.0).abs() < 1e-5 && m[1] > 1.0)?;
                ops::chamfer(&mut k, &mut b, &e1, size)?;
                let e2 = pick_edges(&k, &mut b, &|m| (m[2] - 20.0).abs() < 1e-5 && m[1] < -1.0)?;
                ops::chamfer(&mut k, &mut b, &e2, size)?;
                let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
                // Exact Simpson integral of removed bevel volume outside |y| <= 0.5
                let n_int = 1000usize;
                let h_step = size / n_int as f64;
                let mut rem = 0.0;
                for i in 0..=n_int {
                    let dz = i as f64 * h_step;
                    let r_in = rad - dz;
                    let area = a_circle_outside(rad, 0.5) - a_circle_outside(r_in, 0.5);
                    let w = if i == 0 || i == n_int { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 };
                    rem += w * area;
                }
                rem *= h_step / 3.0;
                let slot_vol = 6.0 * (std::f64::consts::PI * rad * rad - a_circle_outside(rad, 0.5));
                let hand_v = 20.0 * std::f64::consts::PI * rad * rad - slot_vol - rem;
                assert!((vol - hand_v).abs() < 1e-3, "{name}: vol={vol:.6}, hand={hand_v:.6}");
                // Both halves' top-plane rails (r = rad - size, z = 20) and wall rails (r = rad, z = 20 - size)
                let (mut top_cnt, mut wall_cnt) = (0usize, 0usize);
                for e in query::edges(&k, &mut b)? {
                    let r = e.mid[0].hypot(e.mid[1]);
                    if (e.mid[2] - 20.0).abs() < 1e-6 && (r - (rad - size)).abs() < 1e-6 {
                        top_cnt += 1;
                    }
                    if (e.mid[2] - (20.0 - size)).abs() < 1e-6 && (r - rad).abs() < 1e-6 {
                        wall_cnt += 1;
                    }
                }
                assert_eq!(top_cnt, 2, "{name}: expected 2 top circular rails at r={}", rad - size);
                assert_eq!(wall_cnt, 2, "{name}: expected 2 wall circular rails at z={}", 20.0 - size);
            }
        }

        // (b)(6) Concave edge continued (inside of an L broken by a central web), where end faces grow.
        for &(name, w_web) in &[
            ("concave_L_web_w2_s2", 2.0_f64),
            ("concave_L_web_w1_s2", 1.0_f64),
        ] {
            let mut k = new_kernel();
            let sk = Sketch::new(vec![Shape::Polygon {
                points: vec![[0.0, 0.0], [12.0, 0.0], [12.0, -8.0], [-8.0, -8.0], [-8.0, 12.0], [0.0, 12.0]],
                fillet: 0.0,
            }]);
            let frame = Frame { origin: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
            let l_body = ops::extrude(&mut k, &sk, &frame, [0.0, 0.0, 1.0], 12.0)?;
            let mut web = ops::make_box(&mut k, [4.0, 4.0, w_web])?;
            ops::place(&mut k, &mut web, [2.0, 2.0, 6.0], [0.0; 3])?;
            let mut b = ops::boolean(&mut k, BoolMode::Union, l_body, web)?;
            let l_each = 6.0 - 0.5 * w_web;
            let e1 = pick_edges(&k, &mut b, &|m| m[0].abs() < 1e-5 && m[1].abs() < 1e-5 && m[2] < l_each)?;
            ops::chamfer(&mut k, &mut b, &e1, 2.0)?;
            let e2 = pick_edges(&k, &mut b, &|m| m[0].abs() < 1e-5 && m[1].abs() < 1e-5 && m[2] > 12.0 - l_each)?;
            ops::chamfer(&mut k, &mut b, &e2, 2.0)?;
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let hand_v = 256.0 * 12.0 + 16.0 * w_web + 2.0 * (2.0 * l_each);
            assert!((vol - hand_v).abs() < 1e-6, "{name}: vol={vol:.9}, hand={hand_v:.9}");
            let (mut x_rails, mut y_rails) = (0usize, 0usize);
            for e in query::edges(&k, &mut b)? {
                if (e.mid[0] - 2.0).abs() < 1e-6 && e.mid[1].abs() < 1e-6 {
                    x_rails += 1;
                }
                if e.mid[0].abs() < 1e-6 && (e.mid[1] - 2.0).abs() < 1e-6 {
                    y_rails += 1;
                }
            }
            assert_eq!(x_rails, 2, "{name}: expected 2 x=2 concave rails");
            assert_eq!(y_rails, 2, "{name}: expected 2 y=2 concave rails");
        }

        // (b)(7) Chamfer beside a Fillet on the neighbouring collinear piece.
        for &(name, w_tot, w_notch, l1, l2) in &[
            ("chamfer_beside_fillet_w1_s2", 12.0, 1.0, 5.5, 5.5),
            ("chamfer_beside_fillet_w2_s2", 25.0, 2.0, 19.0, 4.0),
        ] {
            let mut k = new_kernel();
            let mut b = notched_block(&mut k, w_tot, w_notch, l1)?;
            let e1 = pick_edges(&k, &mut b, &|m| {
                m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5 && m[0] < l1
            })?;
            ops::fillet(&mut k, &mut b, &e1, 2.0)?;
            let e2 = pick_edges(&k, &mut b, &|m| {
                m[1].abs() < 1e-5 && (m[2] - 20.0).abs() < 1e-5 && m[0] > l1 + w_notch
            })?;
            ops::chamfer(&mut k, &mut b, &e2, 2.0)?;
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let hand_v = w_tot * 400.0
                - w_notch * 36.0
                - (4.0 - std::f64::consts::PI) * l1
                - 2.0 * l2;
            assert!((vol - hand_v).abs() < 1e-5, "{name}: vol={vol:.9}, hand={hand_v:.9}");
            assert_top_front_rails(&k, &mut b, l1 + w_notch, w_tot, 2.0, name)?;
        }

        Ok(())
    });
}

#[test]
fn shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d() {
    run(|| {
        // Decision N-511 (Law C (d1), (d2), (d3)):
        // (d1) Shrunk-to-vertex rail on a Fillet tangent chain at Size == R measures exact with 0 unmeasured.
        // (d2) Passing BOTH collinear pieces of a split edge (as the app's tangent chain does) measures
        //      exact as one merged bevel with 0 unmeasured.
        // (d3) When Size == face_width consumes an adjacent face, the missing rail stands unmeasured
        //      (returned count = 1) without refusing the exact Chamfer.
        let pi = std::f64::consts::PI;

        // (d1) Box [0,20]^3 + Fillet R on (10, 0, 20), then Chamfer on full 3-edge tangent chain on x = 20.
        let fillet_cases: &[(f64, &[f64])] = &[
            (1.0, &[0.5, 1.0]),
            (2.0, &[1.0, 2.0]),
            (3.0, &[1.0, 2.0, 3.0]),
            (5.0, &[2.0, 3.0, 5.0]),
        ];
        for &(r, sizes) in fillet_cases {
            let v_fil = 8000.0 - 20.0 * r * r * (1.0 - 0.25 * pi);
            for &s in sizes {
                let mut k = new_kernel();
                let mut b = ops::make_box(&mut k, [20.0, 20.0, 20.0])?;
                ops::place(&mut k, &mut b, [10.0, 10.0, 10.0], [0.0; 3])?;
                let fil_e: Vec<EdgeId> = query::edges(&k, &mut b)?
                    .into_iter()
                    .filter(|e| e.mid[1].abs() < 1e-5 && (e.mid[2] - 20.0).abs() < 1e-5)
                    .map(|e| e.id)
                    .collect();
                assert_eq!(fil_e.len(), 1);
                ops::fillet(&mut k, &mut b, &fil_e, r)?;

                // Select the exact 3-edge tangent chain on x = 20 that the app passes:
                // top-right straight, fillet arc, front-right straight.
                let chain: Vec<EdgeId> = query::edges(&k, &mut b)?
                    .into_iter()
                    .filter(|e| {
                        (e.mid[0] - 20.0).abs() < 1e-5
                            && ((e.mid[2] - 20.0).abs() < 1e-5
                                || e.mid[1].abs() < 1e-5
                                || (e.mid[1] < r + 1e-4 && e.mid[2] > 20.0 - r - 1e-4))
                    })
                    .map(|e| e.id)
                    .collect();
                assert_eq!(chain.len(), 3, "R={r} S={s}: expected 3-edge tangent chain");
                let unm = ops::chamfer_measured(&mut k, &mut b, &chain, s)?;
                assert_eq!(unm, 0, "R={r} S={s}: shrunk-vertex arc rail must be measured (unmeasured=0)");
                let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
                let hand = v_fil - s * s * (20.0 - r) - 0.25 * pi * (r * s * s - s * s * s / 3.0);
                assert!((vol - hand).abs() < 1e-6, "R={r} S={s}: vol={vol:.9}, hand={hand:.9}");
            }
        }

        // (d2) Split straight edge (symmetric x=10 and asymmetric x=2), passing BOTH pieces as the app does.
        for &(label, split_x, size) in &[
            ("split_sym_s2", 10.0_f64, 2.0_f64),
            ("split_asym_s2", 2.0, 2.0),
        ] {
            let mut k = new_kernel();
            let sk = Sketch::new(vec![Shape::Polygon {
                points: vec![[0.0, 0.0], [split_x, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]],
                fillet: 0.0,
            }]);
            let frame = Frame { origin: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
            let mut b = ops::extrude(&mut k, &sk, &frame, [0.0, 0.0, 1.0], 20.0)?;
            let both: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| e.mid[1].abs() < 1e-5 && (e.mid[2] - 20.0).abs() < 1e-5)
                .map(|e| e.id)
                .collect();
            assert_eq!(both.len(), 2, "{label}: expected 2 collinear pieces");
            let unm = ops::chamfer_measured(&mut k, &mut b, &both, size)?;
            assert_eq!(unm, 0, "{label}: merged bevel must measure both targets (unmeasured=0)");
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let hand = 8000.0 - 10.0 * size * size;
            assert!((vol - hand).abs() < 1e-6, "{label}: vol={vol:.9}, hand={hand:.9}");
        }

        // (d3) Size == face_width completely consumes one or both adjacent faces: stands exact
        // with unmeasured = 1 rather than refusing.
        {
            // Thin box 20 x 4 x 20, Size = 4 -> 1440.0
            let mut k = new_kernel();
            let mut b = ops::make_box(&mut k, [20.0, 4.0, 20.0])?;
            ops::place(&mut k, &mut b, [10.0, 2.0, 10.0], [0.0; 3])?;
            let e: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| e.mid[1].abs() < 1e-5 && (e.mid[2] - 20.0).abs() < 1e-5)
                .map(|e| e.id)
                .collect();
            assert_eq!(e.len(), 1);
            let unm = ops::chamfer_measured(&mut k, &mut b, &e, 4.0)?;
            assert_eq!(unm, 1, "thin_box_w4_s4: consumed face must report 1 unmeasured target");
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            assert!((vol - 1440.0).abs() < 1e-6, "thin_box_w4_s4 vol={vol:.9}");
        }
        {
            // Thin cylinder R=10, H=3, top rim Size = 3 -> 219*pi
            let mut k = new_kernel();
            let mut b = ops::make_cylinder(&mut k, 10.0, 3.0)?;
            let rim: Vec<EdgeId> = query::edges(&k, &mut b)?
                .into_iter()
                .filter(|e| (e.mid[1] - 1.5).abs() < 1e-5 && !e.smooth)
                .map(|e| e.id)
                .collect();
            assert_eq!(rim.len(), 1);
            let unm = ops::chamfer_measured(&mut k, &mut b, &rim, 3.0)?;
            assert_eq!(unm, 1, "cyl_thin_h3_s3: consumed wall must report 1 unmeasured target");
            let (vol, _) = query::volume_area(&k, &mut b, 1e-9)?;
            let hand = 219.0 * pi;
            assert!((vol - hand).abs() < 1e-6, "cyl_thin_h3_s3 vol={vol:.9}, hand={hand:.9}");
        }

        Ok(())
    });
}
