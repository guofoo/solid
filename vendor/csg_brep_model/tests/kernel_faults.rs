//! The kernel's own faults, each as its smallest case against a closed form (kernel1, decision
//! N-109). Fault 1: a body placed by a scale of -1 on some axes (a half turn or a mirror) was
//! made of B-splines whose trims were fitted anew, and measured and written off; it is now
//! made as a turn or a mirror and holds its closed form; a scale that differs by axis is
//! refused. Faults 2 to 4 are not repaired: their cases are kept, ignored, with today's miss.
use makepad_csg_brep::curve::curve::p2::CurveKind;
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep_model::ops::{self, Body};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, BrepError, CancelToken};
use makepad_csg_cad::{Shape, Sketch};
use std::f64::consts::PI;

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    let worker = std::thread::Builder::new().stack_size(stack_size());
    worker.spawn(move || guard::guarded(stack_size(), &CancelToken::new(), None, f).unwrap()).unwrap().join().unwrap();
}

/// K(k) and E(k), the complete elliptic integrals of modulus k, by the arithmetic-geometric mean.
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let (mut sum, mut power) = (k * k / 2., 1.);
    for _ in 0..40 {
        let c = (a - b) / 2.;
        (a, b) = ((a + b) / 2., (a * b).sqrt());
        power *= 2.;
        sum += power * c * c / 2.;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4. } else { 2. } * f(a + i as f64 * h);
    }
    s * h / 3.
}

/// What a body is made of, as a STEP file writes it: each face's surface kind, and each edge's
/// curve kind with 21 points along it.
struct Made {
    faces: Vec<&'static str>,
    edges: Vec<(&'static str, Vec<[f64; 3]>)>,
}

fn curve_kind(b: &Body, e: makepad_csg_brep::EdgeId) -> &'static str {
    match makepad_csg_brep::topology::edge::curve(b, e).ok().flatten().map(|c| c.kind()) {
        Some(CurveKind::Line(_)) => "line",
        Some(CurveKind::Ellipse(_)) => "conic",
        Some(CurveKind::BSpline(_)) => "b-spline",
        Some(_) => "other",
        None => "none",
    }
}

fn made(k: &Kernel, b: &mut Body) -> Result<Made, BrepError> {
    let mut faces = Vec::new();
    for f in makepad_csg_brep::topology::brep::p1::faces(b, None)? {
        faces.push(makepad_csg_brep_model::tess::face_kind(k, b, f)?.0);
    }
    let mut edges = Vec::new();
    for e in makepad_csg_brep::topology::brep::p1::edges(b, None)? {
        edges.push((curve_kind(b, e), query::sampled(k, b, e, 20)?.unwrap_or_default()));
    }
    Ok(Made { faces, edges })
}

/// The kinds of body of the table, each built about the origin and moved to (3, 4, 5): its
/// volume, area and centre by formula.
const KINDS: [&str; 7] = ["plane", "cylinder (sketch)", "cylinder", "cone", "sphere", "torus", "fillet"];

fn build(k: &mut Kernel, kind: &str) -> Result<(Body, f64, f64, [f64; 3]), BrepError> {
    let (mut b, volume, area, centre) = match kind {
        "plane" => (ops::make_box(k, [10., 20., 30.])?, 6000., 2200., [0.; 3]),
        "cylinder (sketch)" => {
            let circle = Sketch::new(vec![Shape::Circle { center: [0., 0.], r: 10. }]);
            let frame = Frame { origin: [0.; 3], u: [1., 0., 0.], v: [0., 1., 0.] };
            (ops::extrude(k, &circle, &frame, [0., 0., 1.], 10.)?, 1000. * PI, 400. * PI, [0., 0., 5.])
        }
        "cylinder" => (ops::make_cylinder(k, 5., 20.)?, 500. * PI, 50. * PI + 200. * PI, [0.; 3]),
        "cone" => {
            // r 5 at y = -10 to r 2 at y = 10; its centroid 20 (25 + 20 + 12) / (4 * 39) above its base
            let side = PI * 7. * (400f64 + 9.).sqrt();
            (ops::make_cone(k, 5., 2., 20.)?, PI * 20. / 3. * 39., side + 29. * PI, [0., 20. * 57. / 156. - 10., 0.])
        }
        "sphere" => (ops::make_sphere(k, 10.)?, 4000. / 3. * PI, 400. * PI, [0.; 3]),
        "torus" => (ops::make_torus(k, 20., 5.)?, 2. * PI * PI * 20. * 25., 4. * PI * PI * 100., [0.; 3]),
        _ => {
            // A block 40 x 20 x 30, its edge along x at y = 10, z = 15 filleted 2: the sliver
            // taken off is r^2 (1 - pi/4) in section, its centroid d = r (5/6 - pi/4) / (1 - pi/4)
            // in from each face.
            let mut b = ops::make_box(k, [40., 20., 30.])?;
            let edge = query::edges(k, &mut b)?.into_iter().find(|e| (e.mid[1] - 10.).abs() < 1e-9 && (e.mid[2] - 15.).abs() < 1e-9).unwrap().id;
            ops::fillet(k, &mut b, &[edge], 2.)?;
            let r: f64 = 2.;
            let sliver = r * r * (1. - PI / 4.) * 40.;
            let d = r * (5. / 6. - PI / 4.) / (1. - PI / 4.);
            let volume = 24000. - sliver;
            let area = 5200. - 2. * r * 40. + PI * r / 2. * 40. - 2. * r * r * (1. - PI / 4.);
            (b, volume, area, [0., -sliver * (10. - d) / volume, -sliver * (15. - d) / volume])
        }
    };
    ops::place(k, &mut b, [3., 4., 5.], [0.; 3])?;
    Ok((b, volume, area, [centre[0] + 3., centre[1] + 4., centre[2] + 5.]))
}

/// The transforms of the table: a scale, or a quarter turn about z as a placement.
const TRANSFORMS: [(&str, [f64; 3]); 10] = [
    ("identity", [1., 1., 1.]),
    ("half turn about x", [1., -1., -1.]),
    ("half turn about y", [-1., 1., -1.]),
    ("half turn about z", [-1., -1., 1.]),
    ("mirror in x", [-1., 1., 1.]),
    ("mirror in y", [1., -1., 1.]),
    ("mirror in z", [1., 1., -1.]),
    ("quarter turn about z", [0.; 3]),
    ("scale 2", [2., 2., 2.]),
    ("scale (1, 2, 1)", [1., 2., 1.]),
];

fn map(s: [f64; 3], p: [f64; 3]) -> [f64; 3] {
    if s == [0.; 3] { [-p[1], p[0], p[2]] } else { [s[0] * p[0], s[1] * p[1], s[2] * p[2]] }
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// Fault 1, generated from the two lists: every kind of face by every transform, its volume,
/// area and centre against their closed forms, and what a STEP file of it carries (the kernel's
/// surfaces and curves, which the writer writes as they are): each face's surface of the same
/// kind as untransformed, each edge's curve of the same kind, its points the images of the
/// untransformed points to 1e-9 mm (a mirror's kinds as the Mirror feature makes them). A scale
/// that differs by axis is refused with words.
#[test]
fn every_kind_of_face_under_every_turn_mirror_and_scale_holds_its_closed_form() {
    run(|| {
        let mut k = new_kernel();
        let mut wrong = Vec::new();
        for kind in KINDS {
            let (mut before, ..) = build(&mut k, kind)?;
            let original = made(&k, &mut before)?;
            for (name, s) in TRANSFORMS {
                let (mut b, volume, area, centre) = build(&mut k, kind)?;
                let done = if s == [0.; 3] { ops::place(&mut k, &mut b, [0.; 3], [0., 0., 90.]) } else { ops::scale(&mut k, &mut b, s) };
                let uniform = s == [0.; 3] || (s[0].abs() == s[1].abs() && s[0].abs() == s[2].abs());
                if !uniform {
                    match done {
                        Err(BrepError::Input(words)) if words.contains("not the same on every axis") => eprintln!("{kind:18} {name:22} refused: {words}"),
                        other => wrong.push(format!("{kind} {name}: built ({other:?}), not refused")),
                    }
                    continue;
                }
                done?;
                let m = if s == [0.; 3] { 1. } else { s[0].abs() };
                let (v, a) = query::volume_area(&k, &mut b, 1e-10)?;
                let c = query::measure(&k, &mut b)?.centroid;
                let (v0, a0, c0) = (volume * m * m * m, area * m * m, map(s, centre));
                let now = made(&k, &mut b)?;
                let faces = now.faces == original.faces;
                let mut curves = now.edges.len() == original.edges.len();
                let mut off = 0f64;
                for ((kind_now, points), (kind_then, then)) in now.edges.iter().zip(&original.edges) {
                    curves &= kind_now == kind_then;
                    let image: Vec<[f64; 3]> = then.iter().map(|p| map(s, *p)).collect();
                    let along = points.iter().zip(&image).map(|(p, q)| far(*p, *q)).fold(0., f64::max);
                    let back = points.iter().zip(image.iter().rev()).map(|(p, q)| far(*p, *q)).fold(0., f64::max);
                    off = off.max(along.min(back));
                }
                eprintln!("{kind:18} {name:22} volume {:+.1e} area {:+.1e} centre {:.1e} faces {} curves {} points {off:.1e}",
                    v - v0, a - a0, far(c, c0), if faces { "same" } else { "CHANGED" }, if curves { "same" } else { "CHANGED" });
                // A mirror is made as the Mirror feature makes it: its lines and conics become the
                // B-splines of the same points, and a torus a surface of revolution.
                let mirror = s != [0.; 3] && s.iter().filter(|x| **x < 0.).count() % 2 == 1;
                if !faces || !curves {
                    let kinds = |m: &Made| format!("{:?} {:?}", m.faces, m.edges.iter().map(|e| e.0).collect::<Vec<_>>());
                    eprintln!("    was {}\n    now {}", kinds(&original), kinds(&now));
                }
                let fine = (v - v0).abs() <= 1e-9 * v0 + 2e-6 && (a - a0).abs() <= 1e-9 * a0 + 2e-6 && far(c, c0) <= 1e-8 && (mirror || faces && curves) && off <= 1e-9;
                if !fine {
                    wrong.push(format!("{kind} {name}: volume {v} for {v0}, area {a} for {a0}, centre {c:?} for {c0:?}, faces {faces}, curves {curves}, points {off:e}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{} cells wrong:\n{}", wrong.len(), wrong.join("\n"));
        Ok(())
    });
}

/// A uniform scale with a sign in it (-2: twice the size, through the centre) is that scale and
/// a mirror: it holds its closed form as the two do.
#[test]
fn a_negative_uniform_scale_holds_its_closed_form() {
    run(|| {
        let mut k = new_kernel();
        let (mut b, volume, area, centre) = build(&mut k, "cylinder (sketch)")?;
        ops::scale(&mut k, &mut b, [-2., -2., -2.])?;
        let (v, a) = query::volume_area(&k, &mut b, 1e-10)?;
        let c = query::measure(&k, &mut b)?.centroid;
        assert!((v - 8. * volume).abs() < 1e-6 && (a - 4. * area).abs() < 1e-6, "{v} for {}, {a} for {}", 8. * volume, 4. * area);
        assert!(far(c, centre.map(|x| -2. * x)) < 1e-8, "{c:?}");
        Ok(())
    });
}

/// The crossed bore: a cylinder r 10 by 40 (axis y) less a drill r 2 through its axis along z,
/// x, or at 45 degrees; the closed form 4000 pi - 8 R/3 ((R^2 + r^2) E - (R^2 - r^2) K), K and E
/// of modulus r/R = 0.2.
fn crossed_bore_miss(rotation: [f64; 3]) -> f64 {
    let (kk, ee) = elliptic(0.2);
    let truth = 4000. * PI - 80. / 3. * (104. * ee - 96. * kk);
    let miss = std::sync::Arc::new(std::sync::Mutex::new(0.));
    let out = miss.clone();
    run(move || {
        let mut k = new_kernel();
        let stock = ops::make_cylinder(&mut k, 10., 40.)?;
        let mut drill = ops::make_cylinder(&mut k, 2., 40.)?;
        ops::place(&mut k, &mut drill, [0.; 3], rotation)?;
        let mut b = ops::boolean(&mut k, ops::BoolMode::Difference, stock, drill)?;
        *out.lock().unwrap() = query::volume_area(&k, &mut b, 1e-11)?.0 - truth;
        Ok(())
    });
    let miss = *miss.lock().unwrap();
    miss
}

/// Fault 2 (not repaired): the edges where the drill meets the stock are B-splines fitted 2.3e-6
/// mm off both cylinders, and the integral over the trims fitted with them misses the closed
/// form by 2.9e-4 mm3 along z (1.4e-4 at 45 degrees). Ignored until the intersection is held to
/// a tolerance the measure knows.
#[test]
#[ignore = "fault 2, not repaired: a cylinder through a cylinder is fitted 2.3e-6 mm off"]
fn a_cylinder_drilled_across_holds_its_closed_form() {
    for (axis, rotation) in [("z", [90., 0., 0.]), ("x", [0., 0., 90.]), ("45 degrees", [90., 45., 0.])] {
        let miss = crossed_bore_miss(rotation);
        assert!(miss.abs() < 1e-6, "drilled along {axis}: {miss:+e} mm3 off");
    }
}

/// Fault 4 (not repaired): the integral is of z n_z, so the same fitted trims count by how far
/// the drill's faces lean towards z: the same bore along x misses by 4e-8, along z by 2.9e-4.
#[test]
#[ignore = "fault 4, not repaired: the miss of a fitted trim counts by z n_z"]
fn the_crossed_bore_misses_alike_in_every_direction() {
    let (z, x) = (crossed_bore_miss([90., 0., 0.]), crossed_bore_miss([0., 0., 90.]));
    assert!((z - x).abs() < 1e-6, "along z {z:+e}, along x {x:+e}");
}

/// Fault 3 (not repaired): a frustum (r 10 at y = -10 to r 5 at y = 10, along y) less the half
/// space x > 3 or x > 6. The plane meets the cone in a hyperbola, which the kernel fits as a
/// B-spline 0.6 to 1.7e-6 mm off, and the volume misses its integral (over y, the disc's segment
/// beyond the plane) by 1.8e-4 to 1.9e-4 mm3.
#[test]
#[ignore = "fault 3, not repaired: a plane through a cone is fitted, not a hyperbola"]
fn a_frustum_cut_along_its_axis_holds_its_closed_form() {
    run(|| {
        let mut k = new_kernel();
        for d in [3., 6.] {
            let cone = ops::make_cone(&mut k, 10., 5., 20.)?;
            let mut slab = ops::make_box(&mut k, [40., 40., 40.])?;
            ops::place(&mut k, &mut slab, [20. + d, 0., 0.], [0.; 3])?;
            let mut b = ops::boolean(&mut k, ops::BoolMode::Difference, cone, slab)?;
            let segment = |y: f64| {
                let r: f64 = 7.5 - y / 4.;
                if r <= d { 0. } else { r * r * (d / r).acos() - d * (r * r - d * d).sqrt() }
            };
            let truth = PI * 20. / 3. * 175. - simpson(segment, -10., 10., 200_000);
            let miss = query::volume_area(&k, &mut b, 1e-11)?.0 - truth;
            let curves: Vec<&str> = makepad_csg_brep::topology::brep::p1::edges(&b, None)?.into_iter().map(|e| curve_kind(&b, e)).collect();
            assert!(miss.abs() < 1e-6 && !curves.contains(&"b-spline"), "cut at x = {d}: {miss:+e} mm3 off; curves {curves:?}");
        }
        Ok(())
    });
}

/// A block 40 x 20 x 30 (y from 0 to 20) less a slot 2 x 22 whose top lies on the block's top and
/// whose floor lies `d` below the block's bottom: the volume, less its closed form 24000 - 880,
/// and the least y of the body's box. `turn` gives the slot a half turn about X first, as the
/// engine builds a cut going into the part (digits3).
fn slot_past_the_floor(d: f64, turn: bool) -> (f64, f64) {
    let out = std::sync::Arc::new(std::sync::Mutex::new((0., 0.)));
    let found = out.clone();
    run(move || {
        let mut k = new_kernel();
        let mut block = ops::make_box(&mut k, [40., 20., 30.])?;
        ops::place(&mut k, &mut block, [0., 10., 0.], [0.; 3])?;
        let mut slot = ops::make_box(&mut k, [2., 20. + d, 22.])?;
        ops::place(&mut k, &mut slot, [0., (20. - d) / 2., 0.], [if turn { 180. } else { 0. }, 0., 0.])?;
        let mut b = ops::boolean(&mut k, ops::BoolMode::Difference, block, slot)?;
        let volume = query::volume_area(&k, &mut b, 1e-11)?.0;
        let bounds = makepad_csg_brep::query::api_queries::brep_bounding_box(&k, &b, true)?;
        *found.lock().unwrap() = (volume - 23120., bounds.min().y);
        Ok(())
    });
    let result = *out.lock().unwrap();
    result
}

/// Fault 6 (not repaired; through1, by-hand session 10): a cut whose floor lies a hair past the
/// face it leaves by. Up to twice the zone tolerance (2e-5 mm here) the kernel keeps the cut's
/// walls down to its floor: the body's box reaches the floor, 5e-6 to 2e-5 below the block, with
/// or without the half turn; from 3e-5 it ends at the block. The facade's volume of that body
/// reads exact; the engine's measure of the same cut on the designer's box read 23119.999 for
/// 23120 (the two walls facing z, 2 x 2 x 11 x 2e-5 = 8.8e-4 mm3). The engine ends a tool it
/// is free to end clear of the band (`reach_past` in `crates/engine/src/extrusion_end.rs`); a
/// Blind depth typed within it still meets it.
#[test]
#[ignore = "fault 6, not repaired: a cut's floor 2e-5 mm past a face keeps its walls down to the floor"]
fn a_cut_whose_floor_lies_a_hair_past_the_far_face_ends_at_that_face() {
    let wrong: Vec<String> = [false, true]
        .into_iter()
        .flat_map(|turn| [5e-6, 1e-5, 2e-5, 3e-5, 4e-5, 1e-4, 1e-2].map(|d| (turn, d)))
        .map(|(turn, d)| {
            let (miss, low) = slot_past_the_floor(d, turn);
            let line = format!("floor {d:e} mm past (half turn: {turn}): {miss:+e} mm3 off, the body reaches y = {low:e}");
            println!("{line}");
            (miss.abs() > 1e-6 || low < -1e-9).then_some(line)
        })
        .flatten()
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Fault 7 (not repaired; step3, decision N-141): the ball-fit gate on a seam refined to the
/// kernel's tolerance. A box 60 x 40 x 20, its top edge at y = 40 rounded r5, then its top edge
/// at x = 60 rounded r3 (the kernel's `ball_fit_tests`): the r3 round ends on the r5 round, and
/// the seam between them is cut by `CalcFilletIntSideFace` (blend/fillet_geom/p5.rs) and fitted
/// at the fillet solver's tolerance (4e-5 mm). Measured after its fit to the kernel's own (5e-6),
/// it takes 8 points more (11 to 19), and the ball-fit gate (`ball_fits_its_faces`,
/// blend/fillet_solver/ball_fit.rs) then solves none of its nine sections along the seam, where
/// it solves one on the seam as fitted (the first, at (59.9816, 39.4229, 17.3320), where the r5
/// face is narrower than an r3.1 ball). A section it cannot solve judges nothing (ball_fit.rs:
/// `if !ops.point_on_plane_solve(..)? { continue; }`), so an r3.1 round of the seam passed the
/// gate and failed later at its corner (VertexProblem) instead of NoRoom. That cut is held to
/// the solver's tolerance after its fit (`SurfaceIntersector::fit_to_trace_tolerance`), so the
/// seam is as on main: it lies 1.975e-5 mm off its rounds (2001 points, each round in closed
/// form), over the 1e-5 a STEP file states. The switch is inside the kernel; this test cannot
/// turn it, and holds the seam to the kernel's tolerance, which it is not.
#[test]
#[ignore = "fault 7, not repaired: a corner's side-face cut is fitted to 4e-5 mm, as the ball-fit gate needs"]
fn a_corner_seam_between_two_rounds_lies_on_both_within_the_kernels_tolerance() {
    run(|| {
        let mut k = new_kernel();
        let mut b = ops::make_box(&mut k, [60., 40., 20.])?;
        ops::place(&mut k, &mut b, [30., 20., 10.], [0.; 3])?;
        // the top edge along x at y = 40, then the top edge along y at x = 60 (by then shortened
        // by the first round)
        for (along, r) in [([0., 40., 20.], 5.), ([60., 0., 20.], 3.)] {
            let on = |m: [f64; 3]| (0..3).all(|i| along[i] == 0. || (m[i] - along[i]).abs() < 1e-6);
            let e = query::edges(&k, &mut b)?.into_iter().find(|e| on(e.mid)).map(|e| e.id);
            let e = e.ok_or_else(|| BrepError::Kernel(format!("no edge along {along:?}")))?;
            ops::fillet(&mut k, &mut b, &[e], r)?;
        }
        // the r5 round about the line y = 35, z = 15 (along x); the r3 round about x = 57,
        // z = 17 (along y)
        let off5 = |p: [f64; 3]| ((p[1] - 35.).hypot(p[2] - 15.) - 5.).abs();
        let off3 = |p: [f64; 3]| ((p[0] - 57.).hypot(p[2] - 17.) - 3.).abs();
        let mut seams = Vec::new();
        for e in query::edges(&k, &mut b)? {
            let Some(points) = query::sampled(&k, &b, e.id, 2000)? else { continue };
            if points.iter().all(|&p| off5(p) < 1e-3 && off3(p) < 1e-3) {
                let worst = points.iter().map(|&p| off5(p).max(off3(p))).fold(0., f64::max);
                println!("the seam {:.4?} -> {:.4?} ({}) lies {worst:.3e} mm off its rounds", points[0], points[2000], curve_kind(&b, e.id));
                seams.push(worst);
            }
        }
        assert_eq!(seams.len(), 1, "seams {seams:?}");
        assert!(seams[0] <= 5e-6, "the seam lies {:.3e} mm off its rounds", seams[0]);
        Ok(())
    });
}

/// The cell "a boss {boss} flush against a 10 degree wall" of kernel_fitted_edges.rs (a plate
/// 80 x 60 x 6, a boss of radius `boss` on its edge y = 30, 4 above it, cut by a wall through
/// that edge at the plate's top leaning 10 degrees), placed by one of `PLACEMENTS`, and its
/// foot inside the plate rounded `radius`: whether the fillet builds, or the kernel's words.
fn slanted_boss(boss: f64, radius: f64, placement: usize) -> Result<Result<(), String>, BrepError> {
    let mut k = new_kernel();
    let rect = |size: [f64; 2]| Sketch::new(vec![Shape::Rect { center: [0., 0.], size, corner: 0., chamfer: 0. }]);
    let at = |z0: f64| Frame { origin: [0., 0., z0], u: [1., 0., 0.], v: [0., 1., 0.] };
    let plate = ops::extrude(&mut k, &rect([80., 60.]), &at(-3.), [0., 0., 1.], 6.)?;
    let post = ops::extrude(&mut k, &Sketch::new(vec![Shape::Circle { center: [0., 30.], r: boss }]), &at(-3.), [0., 0., 1.], 10.)?;
    let body = ops::boolean(&mut k, ops::BoolMode::Union, plate, post)?;
    let lean = 10f64.to_radians();
    let wall = Frame { origin: [0., 30., 3.], u: [1., 0., 0.], v: [0., -lean.sin(), lean.cos()] };
    let cutter = ops::extrude(&mut k, &rect([200., 200.]), &wall, [0., lean.cos(), lean.sin()], 100.)?;
    let mut body = ops::boolean(&mut k, ops::BoolMode::Difference, body, cutter)?;
    let (shift, turn, to) = PLACEMENTS[placement].1;
    ops::place(&mut k, &mut body, shift, turn)?;
    // the boss's foot inside the plate, its middle at (0, 30 - boss, 3) as built
    let foot = to([0., 30. - boss, 3.]);
    let edge = query::edges(&k, &mut body)?.into_iter().find(|e| far(e.mid, foot) < 1e-6).map(|e| e.id);
    let edge = edge.ok_or_else(|| BrepError::Kernel(format!("no edge at {foot:?}")))?;
    Ok(ops::fillet(&mut k, &mut body, &[edge], radius).map_err(|e| e.to_string()))
}

/// Where the body stands: its name, and the move and the turn (`ops::place`), with what they do
/// to a point.
type Placement = (&'static str, ([f64; 3], [f64; 3], fn([f64; 3]) -> [f64; 3]));
const PLACEMENTS: [Placement; 4] = [
    ("as built", ([0.; 3], [0.; 3], |p| p)),
    ("moved by (7, -5, 11)", ([7., -5., 11.], [0.; 3], |p| [p[0] + 7., p[1] - 5., p[2] + 11.])),
    ("turned 90 degrees about z", ([0.; 3], [0., 0., 90.], |p| [-p[1], p[0], p[2]])),
    ("turned -90 degrees about x", ([0.; 3], [-90., 0., 0.], |p| [p[0], p[2], -p[1]])),
];

/// Each radius's answer in every placement: the placements that built and those refused.
fn answers(boss: f64, radius: f64) -> Result<(Vec<&'static str>, Vec<String>), BrepError> {
    let (mut built, mut refused) = (Vec::new(), Vec::new());
    for (i, (name, _)) in PLACEMENTS.iter().enumerate() {
        match slanted_boss(boss, radius, i)? {
            Ok(()) => built.push(*name),
            Err(words) => refused.push(format!("{name} ({words})")),
        }
    }
    Ok((built, refused))
}

/// Fault 8 (not repaired; step3, review AH, decision N-152): one body, the boss of radius 15
/// flush against the 10 degree slanted wall, gets different answers to one fillet by where it
/// stands in space. As the table places it, R1, R2 and R3 are all refused ("Fillet Merge
/// Failure: Result Is Not A Closed Manifold Solid"); moved by (7, -5, 11) it builds R3; turned 90
/// degrees about z it builds R1; turned -90 degrees about x (as a document made with Y up places
/// it) it builds R1 and R3. R2 is refused in every placement. The same on main's kernel.
#[test]
#[ignore = "fault 8, not repaired: a fillet at a boss on a slanted wall builds or is refused by where the part stands"]
fn a_fillet_gets_one_answer_wherever_the_part_stands() {
    run(|| {
        let mut wrong = Vec::new();
        for radius in [1., 2., 3.] {
            let (built, refused) = answers(15., radius)?;
            let line = format!("boss 15 R{radius}: built {built:?}; refused {refused:?}");
            println!("{line}");
            if !built.is_empty() && !refused.is_empty() {
                wrong.push(line);
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        Ok(())
    });
}

/// Fault 8's control: the boss of radius 10 on the same wall builds its R1 in every placement.
#[test]
fn a_fillet_at_a_smaller_boss_builds_wherever_the_part_stands() {
    run(|| {
        let (built, refused) = answers(10., 1.)?;
        assert!(refused.is_empty(), "boss 10 R1: built {built:?}; refused {refused:?}");
        Ok(())
    });
}
