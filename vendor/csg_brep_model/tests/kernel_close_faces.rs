//! Fault 5 (kernel1, decision N-109): a cut whose face lies close to a face of the body it cuts.
//! Generated from two lists: four kinds of near face (two parallel cylinders, two parallel planes,
//! a cylinder near tangent to a plane, two concentric cylinders) by six separations. Above the
//! kernel's tolerance (1e-5 mm) the Boolean builds the body asked for; at or below it the two
//! faces may be one, and the body then differs by no more than the sliver. A cell is refused
//! only where [`EXPECTED_REFUSED`] lists it, in its words (none today): any other refusal, and
//! a listed cell that builds, fails the table.
//!
//! Before the repair, two bores of radius 5 a separation of 1e-4 or 3e-5 apart came back as the
//! block with one bore (the sliver of 0.2 or 0.06 mm³ gone, without a word), and the kernel did so
//! up to about 5e-4: the end face classified the second bore's arc as outside it (a hole's loop
//! read as the face's outer loop, `query::face::p3::sector_classify_curve_on`), and the clean-up
//! made the two cylinders one face when they lay within five tolerances
//! (`boolean::merge::p1`, `is_topological`'s gain of 10).
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, BrepError, CancelToken};
use std::f64::consts::PI;

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    let worker = std::thread::Builder::new().stack_size(stack_size());
    worker.spawn(move || guard::guarded(stack_size(), &CancelToken::new(), None, f).unwrap()).unwrap().join().unwrap();
}

/// The kernel's tolerance (`geom::tol::ZONE_TOL_3D`): faces this close may be one face.
const TOLERANCE: f64 = 1e-5;

const KINDS: [&str; 4] = ["parallel cylinders", "parallel planes", "cylinder near tangent to a plane", "concentric cylinders"];

/// The cells the table expects refused: kind, separation and the words of the refusal. None.
const EXPECTED_REFUSED: &[(&str, f64, &str)] = &[];

fn cylinder(k: &mut Kernel, r: f64, at: [f64; 3]) -> Result<Body, BrepError> {
    let mut c = ops::make_cylinder(k, r, 300.)?;
    ops::place(k, &mut c, at, [0.; 3])?;
    Ok(c)
}

/// The block 30 x 200 x 30 (y along its 200) with the first cut made, the second cut a
/// separation `d` from the first cut's face (the parallel bore offset along `slant`), and the
/// closed forms of the volume with the first cut alone and with both.
fn case(k: &mut Kernel, kind: &str, d: f64, slant: [f64; 2]) -> Result<(Body, Body, f64, f64), BrepError> {
    let (r, h) = (5., 200.);
    let block = ops::make_box(k, [30., h, 30.])?;
    Ok(match kind {
        "parallel cylinders" => {
            // a second bore of the same radius, its axis d from the first's: it takes the lens
            // h (2 r² asin(d / 2r) + d √(r² − d²/4)) more
            let one = cylinder(k, r, [0.; 3])?;
            let first = ops::boolean(k, BoolMode::Difference, block, one)?;
            let seed = 180000. - PI * r * r * h;
            let lens = h * (2. * r * r * (d / (2. * r)).asin() + d * (r * r - d * d / 4.).sqrt());
            (first, cylinder(k, r, [d * slant[0], 0., d * slant[1]])?, seed, seed - lens)
        }
        "parallel planes" => {
            // a box taking 5 off the top, then one taking d more: 30 h d more
            let mut top = ops::make_box(k, [40., 300., 10.])?;
            ops::place(k, &mut top, [0., 0., 15.], [0.; 3])?;
            let first = ops::boolean(k, BoolMode::Difference, block, top)?;
            let mut more = ops::make_box(k, [40., 300., 10.])?;
            ops::place(k, &mut more, [0., 0., 15. - d], [0.; 3])?;
            (first, more, 30. * h * 25., 30. * h * (25. - d))
        }
        "cylinder near tangent to a plane" => {
            // the top face at z = 15, a cylinder of r 5 along y dipping d below it: the segment
            // r² acos((r − d) / r) − (r − d) √(r² − (r − d)²), times h
            let dip = cylinder(k, r, [0., 0., 15. + r - d])?;
            let a = r - d;
            (block, dip, 180000., 180000. - h * (r * r * (a / r).acos() - a * (r * r - a * a).sqrt()))
        }
        _ => {
            // a bore of radius r + d on the same axis: π ((r + d)² − r²) h more
            let one = cylinder(k, r, [0.; 3])?;
            let first = ops::boolean(k, BoolMode::Difference, block, one)?;
            let seed = 180000. - PI * r * r * h;
            (first, cylinder(k, r + d, [0.; 3])?, seed, seed - PI * ((r + d) * (r + d) - r * r) * h)
        }
    })
}

/// Every kind by every separation: the cells whose body differs from the closed form by more
/// than is allowed (above `TOLERANCE` a hundredth of the sliver, at or below it the sliver), or
/// that are refused where [`EXPECTED_REFUSED`] does not list them in those words (or built
/// where it does), and the table as read.
fn wrong_cells(kinds: &[&str], separations: &[f64], slant: [f64; 2]) -> Result<Vec<String>, BrepError> {
    let mut wrong = Vec::new();
    for kind in kinds {
        for &d in separations {
            let mut k = new_kernel();
            let (first, tool, seed, truth) = case(&mut k, kind, d, slant)?;
            let sliver = seed - truth;
            let expected = EXPECTED_REFUSED.iter().find(|&&(c, s, _)| c == *kind && s == d).map(|&(_, _, words)| words);
            match ops::boolean(&mut k, BoolMode::Difference, first, tool) {
                Ok(_) if expected.is_some() => {
                    wrong.push(format!("{kind} {d:e}: built, where the list expects it refused with {:?}", expected.unwrap_or_default()));
                }
                Ok(mut b) => {
                    let v = query::volume_area(&k, &mut b, 1e-11)?.0;
                    let faces = makepad_csg_brep::topology::brep::p1::faces(&b, None)?.len();
                    eprintln!("{kind:32} {d:8.1e}: {faces:2} faces, {v:.6} for {truth:.6}, off {:+.3e} (the sliver {sliver:.3e})", v - truth);
                    let allowed = if d > TOLERANCE { 0.01 * sliver } else { sliver } + 1e-6;
                    if (v - truth).abs() > allowed {
                        wrong.push(format!("{kind} {d:e}: {faces} faces, {v} for {truth} (off {:e}, allowed {allowed:e})", v - truth));
                    }
                }
                Err(e) => {
                    eprintln!("{kind:32} {d:8.1e}: refused: {e:?}");
                    if !expected.is_some_and(|words| format!("{e}").contains(words)) {
                        wrong.push(format!("{kind} {d:e}: refused ({e}), where the list expects {}", expected.map_or("the body".into(), |w| format!("the words {w:?}"))));
                    }
                }
            }
        }
    }
    Ok(wrong)
}

#[test]
fn a_cut_close_to_a_face_holds_its_closed_form() {
    run(|| {
        let wrong = wrong_cells(&KINDS, &[1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 1e-6], [1., 0.])?;
        assert!(wrong.is_empty(), "{} cells are not as the list says:\n{}", wrong.len(), wrong.join("\n"));
        Ok(())
    });
}

/// A step to the side: the separations between the table's 1e-4 and 3e-5 that lie above the
/// kernel's intersection tolerance (two zone tolerances, 2e-5).
#[test]
fn a_cut_a_few_tolerances_from_a_face_holds_its_closed_form() {
    run(|| {
        let wrong = wrong_cells(&KINDS, &[8e-5, 5e-5, 4e-5, 2.5e-5], [1., 0.])?;
        assert!(wrong.is_empty(), "{} cells are not as the list says:\n{}", wrong.len(), wrong.join("\n"));
        Ok(())
    });
}

/// Known, not repaired: the second bore offset on a slant (0.6, 0.8) at 3e-5 crosses the first
/// bore's edge where a vertex of it lies 1.8e-5 from the new circle, inside the kernel's
/// intersection tolerance (2e-5); that span of the end face's arc is classified outside and a
/// tenth of the sliver is lost (8 faces). Between 1e-5 and 2e-5 every kind is made one face.
#[test]
#[ignore = "fault 5, not repaired: a cut within 2e-5 mm of an edge or vertex over a span"]
fn a_cut_on_a_slant_close_to_a_face_holds_its_closed_form() {
    run(|| {
        let wrong = wrong_cells(&KINDS[..1], &[1e-3, 3e-4, 1e-4, 3e-5], [0.6, 0.8])?;
        assert!(wrong.is_empty(), "{} cells are not as the list says:\n{}", wrong.len(), wrong.join("\n"));
        Ok(())
    });
}
