//! How wide the face beside a fillet's edges is, as the facade measures it and says it in a
//! refusal ("does not fit: a face beside the selected edges is 3 mm wide"): the exact body's
//! figure, or none (kernel2, the architect's review of the facade's sentence: a figure measured
//! on chords read 2.999 and 2.993 for a face 3 mm wide, and told a 3 mm fillet it did not fit).
//! Generated from lists: the neighbouring edge's shape (straight and parallel, slanted, an arc
//! about the same centre at radius 5, 18, 100 and 1000, an arc about another centre), the face's
//! width (the size less 1e-3, the size, the size plus 1e-3) and the size (1 and 3). Every cell
//! is a real body: a round boss on a pad whose straight side it touches, so that the kernel
//! cannot close the corner where the boss's foot meets itself there; the foot picked, the pad's
//! top the face beside it. Every width measured equals the hand figure to 1e-9, every figure said
//! equals it to 1e-6, and no cell at or over the size is told it does not fit.
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::EdgeId;
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, BrepError, CancelToken};
use makepad_csg_cad::{Seg, Shape, Sketch};

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    let worker = std::thread::Builder::new().stack_size(stack_size());
    worker.spawn(move || guard::guarded(stack_size(), &CancelToken::new(), None, f).unwrap()).unwrap().join().unwrap();
}

/// The pad is 4 high, the boss 10.
const PAD: f64 = 4.;

#[derive(Clone, Copy, Debug)]
enum Neighbour {
    /// The pad's far edge a straight line parallel to the tangent at the top of the boss.
    Straight,
    /// The pad's far edge a straight line at a slope of 1 in 10.
    Slanted,
    /// The pad's far edge an arc of this radius about the boss's axis.
    SameCentre(f64),
    /// The pad's far edge an arc about a centre 5 below the boss's axis (boss radius 15).
    OtherCentre,
}

const NEIGHBOURS: [Neighbour; 7] = [
    Neighbour::Straight,
    Neighbour::Slanted,
    Neighbour::SameCentre(5.),
    Neighbour::SameCentre(18.),
    Neighbour::SameCentre(100.),
    Neighbour::SameCentre(1000.),
    Neighbour::OtherCentre,
];
/// The face's width against the size.
const WIDTH: [f64; 3] = [-1e-3, 0., 1e-3];
const SIZES: [f64; 2] = [1., 3.];

fn prism(k: &mut Kernel, shape: Shape, height: f64) -> Result<Body, BrepError> {
    ops::extrude(k, &Sketch::new(vec![shape]), &Frame { origin: [0., 0., 0.], u: [1., 0., 0.], v: [0., 1., 0.] }, [0., 0., 1.], height)
}

/// The body of a cell, and the boss's foot edges to pick: a round boss of radius `r` about
/// (0, r), 10 high, on a pad 4 high whose straight side y = 0 it touches at the origin, and whose
/// far edge is `width` from the boss's foot at its nearest.
fn cell(k: &mut Kernel, n: Neighbour, width: f64) -> Result<(Body, Vec<EdgeId>), BrepError> {
    let r = match n {
        Neighbour::SameCentre(rho) => rho - width,
        _ => 15.,
    };
    let pad = match n {
        Neighbour::Straight | Neighbour::Slanted => {
            // the far edge y = s x + c, at `width` from the boss's circle; the sides 5 further out
            let s: f64 = if matches!(n, Neighbour::Slanted) { 0.1 } else { 0. };
            let c = r + (r + width) * (1. + s * s).sqrt();
            let a = r + width + 5.;
            Shape::Path { start: [-a, 0.], segs: vec![Seg::Line([a, 0.]), Seg::Line([a, s * a + c]), Seg::Line([-a, -s * a + c]), Seg::Line([-a, 0.])] }
        }
        Neighbour::SameCentre(rho) => {
            let x0 = (rho * rho - r * r).sqrt();
            Shape::Path { start: [-x0, 0.], segs: vec![Seg::Line([x0, 0.]), Seg::ArcThrough { through: [0., r + rho], to: [-x0, 0.] }] }
        }
        Neighbour::OtherCentre => {
            // about (0, r - 5), of radius r + 5 + width: nearest the boss at its top
            let (cy, rr) = (r - 5., r + 5. + width);
            let x0 = (rr * rr - cy * cy).sqrt();
            Shape::Path { start: [-x0, 0.], segs: vec![Seg::Line([x0, 0.]), Seg::ArcThrough { through: [0., cy + rr], to: [-x0, 0.] }] }
        }
    };
    let pad = prism(k, pad, PAD)?;
    let boss = prism(k, Shape::Circle { center: [0., r], r }, 10.)?;
    let mut body = ops::boolean(k, BoolMode::Union, pad, boss)?;
    let picks = query::edges(k, &mut body)?
        .into_iter()
        .filter(|e| (e.mid[2] - PAD).abs() < 1e-7 && ((e.mid[0].powi(2) + (e.mid[1] - r).powi(2)).sqrt() - r).abs() < 1e-6)
        .map(|e| e.id)
        .collect();
    Ok((body, picks))
}

#[test]
fn the_width_of_the_face_beside_a_fillet_is_the_exact_bodys() {
    run(|| {
        let mut wrong = Vec::new();
        let (mut told, mut built, mut other) = (0, 0, 0);
        for n in NEIGHBOURS {
            for size in SIZES {
                for dw in WIDTH {
                    let width = size + dw;
                    let name = format!("{n:?} width {width} size {size}");
                    let mut k = new_kernel();
                    let (mut b, picks) = cell(&mut k, n, width)?;
                    if picks.is_empty() {
                        wrong.push(format!("{name}: no edge at the boss's foot"));
                        continue;
                    }
                    match query::face_width_beside(&k, &b, &picks)? {
                        Some(w) if (w - width).abs() <= 1e-9 => {}
                        w => wrong.push(format!("{name}: measured {w:?}")),
                    }
                    match ops::fillet(&mut k, &mut b, &picks, size) {
                        Ok(()) => {
                            built += 1;
                            eprintln!("{name}: built");
                        }
                        Err(e) => {
                            let said = format!("{e}");
                            eprintln!("{name}: {said}");
                            if let Some(rest) = said.split("a face beside the selected edges is ").nth(1) {
                                told += 1;
                                let figure: f64 = rest.split(" mm wide").next().unwrap_or("").parse().unwrap_or(f64::NAN);
                                if width >= size || !((figure - width).abs() <= 1e-6) {
                                    wrong.push(format!("{name}: {said}"));
                                }
                            } else {
                                other += 1;
                                if said.contains("does not fit") && width >= size {
                                    wrong.push(format!("{name}: {said}"));
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("{} cells: {built} built, {told} told the face is narrower than the size, {other} refused in other words", NEIGHBOURS.len() * SIZES.len() * WIDTH.len());
        assert!(wrong.is_empty(), "{} cells are wrong:\n{}", wrong.len(), wrong.join("\n"));
        Ok(())
    });
}
