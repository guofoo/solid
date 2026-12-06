//! Seven root shapes, four steps, three setbacks and one or two picked roots.
//! The plate has a boss or a pocket on each side. In the square case the end
//! faces bound a straight strip. All expected dimensions are from the drawing.
use super::*;
use solid_model::{CombineMode, Shape, ShapeKind};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Root {
    Open,
    Closed,
    Rounded,
    Chamfered,
    Cone,
    Square,
    Pocket,
}
const BOSS: f64 = 8.;
const RIM: f64 = 1.5;
const SLOPE: f64 = -0.125;
fn primitive(d: &mut Document, kind: ShapeKind, shape: Shape) -> u64 {
    let id = d.add(kind);
    d.set_shape(id, shape);
    d.set_position(id, [0.; 3]);
    id
}

fn geometry(root: Root, step: f64) -> (Document, u64, Vec<P3>, f64) {
    use Root::*;
    if root == Open {
        let mut d = Document::from_json(BUILT).unwrap();
        d.set_extrude(4, 10. + 2. * step, true);
        let volume = stock_volume(80., 15., 10.) + (2. * step - 6.) * (225. - 64.) * PI;
        let a = 0.5 * (5_f64 / 80.).acos();
        return (
            d,
            13,
            vec![
                [15. * a.cos(), 5., 15. * a.sin()],
                [15. * a.cos(), -5., 15. * a.sin()],
            ],
            volume,
        );
    }
    let mut d = Document::new();
    let plate = if root == Closed {
        primitive(
            &mut d,
            ShapeKind::Cylinder,
            Shape::Cylinder {
                radius: BOSS + 1.,
                height: 10.,
            },
        )
    } else {
        let width = if root == Square { 2. * BOSS } else { 50. };
        primitive(
            &mut d,
            ShapeKind::Box,
            Shape::Box {
                width,
                height: 10.,
                depth: 50.,
            },
        )
    };
    let h = if matches!(root, Rounded | Chamfered) {
        step + RIM
    } else {
        step
    };
    let plate_volume = match root {
        Closed => (BOSS + 1.).powi(2) * PI * 10.,
        Square => 2. * BOSS * 500.,
        _ => 25_000.,
    };
    let mut stock = plate;
    let mut picks = vec![];
    for side in [1., -1.] {
        // One millimetre of overlap makes the union/cut independent of a
        // coincident generator cap. The drawn support plane is at +/-5.
        let tall = h + 1.;
        let mut tool = match root {
            Square => primitive(
                &mut d,
                ShapeKind::Box,
                Shape::Box {
                    width: 2. * BOSS,
                    height: tall,
                    depth: 2. * BOSS,
                },
            ),
            Cone => primitive(
                &mut d,
                ShapeKind::Cone,
                Shape::Cone {
                    radius: BOSS - SLOPE,
                    top_radius: BOSS + SLOPE * h,
                    height: tall,
                },
            ),
            _ => primitive(
                &mut d,
                ShapeKind::Cylinder,
                Shape::Cylinder {
                    radius: BOSS,
                    height: tall,
                },
            ),
        };
        let top = vec![[BOSS, tall / 2., 0.]];
        if root == Rounded {
            tool = d.fillet(tool, RIM, top).unwrap();
        } else if root == Chamfered {
            tool = d.chamfer(tool, RIM, top).unwrap();
        }
        if side < 0. {
            d.set_rotation(tool, [180., 0., 0.]);
        }
        let center = if root == Pocket {
            5. + (1. - h) / 2.
        } else {
            5. + (h - 1.) / 2.
        };
        d.set_position(tool, [0., side * center, 0.]);
        stock = d
            .combine(
                if root == Pocket {
                    CombineMode::Cut
                } else {
                    CombineMode::Union
                },
                &[stock, tool],
            )
            .unwrap();
        let y = side * if root == Pocket { 5. - h } else { 5. };
        picks.push(if root == Square {
            [0., y, BOSS]
        } else {
            [BOSS, y, 0.]
        });
    }
    let one = match root {
        Square => 4. * BOSS * BOSS * h,
        Pocket => -PI * BOSS * BOSS * h,
        Cone => {
            let end = BOSS + h * SLOPE;
            PI * h * (BOSS * BOSS + BOSS * end + end * end) / 3.
        }
        Rounded | Chamfered => {
            let cap = integrate(RIM, |y| {
                let radius = if root == Rounded {
                    BOSS - RIM + (RIM * RIM - y * y).sqrt()
                } else {
                    BOSS - y
                };
                PI * radius * radius
            });
            PI * BOSS * BOSS * step + cap
        }
        _ => PI * BOSS * BOSS * h,
    };
    (d, stock, picks, plate_volume + 2. * one)
}

fn integrate(end: f64, f: impl Fn(f64) -> f64) -> f64 {
    let n = 20_000;
    (0..n)
        .map(|i| f((f64::from(i) + 0.5) * end / f64::from(n)))
        .sum::<f64>()
        * end
        / f64::from(n)
}

fn added(root: Root, r: f64) -> f64 {
    if root == Root::Open {
        return fillet_fill(80., 15., r);
    }
    if root == Root::Square {
        return 2. * BOSS * (1. - PI / 4.) * r * r;
    }
    // In a meridian section the tangent circle's centre is (BOSS+setback,r).
    // Rotate each horizontal slice of the filled corner around the boss axis.
    let m = if root == Root::Cone { SLOPE } else { 0. };
    let length = 1_f64.hypot(m);
    let setback = r * (length + m);
    let end = r * (1. + m / length);
    integrate(end, |y| {
        let width = setback - (y * (2. * r - y)).sqrt();
        if root == Root::Pocket {
            PI * (BOSS * BOSS - (BOSS - width).powi(2))
        } else {
            PI * ((BOSS + width).powi(2) - (BOSS + m * y).powi(2))
        }
    })
}

// Generate one test per shape so a kernel failure cannot hide the other roots.
macro_rules! roots {
    ($($name:ident => $root:ident),*) => {$(
        #[test]
        fn $name() { check_root(Root::$root); }
    )*};
}
roots!(open => Open, closed => Closed, rounded => Rounded, chamfered => Chamfered,
       cone => Cone, square => Square, pocket => Pocket);

fn check_root(root: Root) {
    let mut errors = Vec::new();
    let mut count = 0;
    for step in [0.5, 1., 2., 3.] {
        let (original, stock, picks, volume) = geometry(root, step);
        let mut display = DisplayBuild::new();
        let before = display.row(&original, stock).unwrap();
        assert_volume(&before, volume);
        let width = if root == Root::Closed {
            step.min(1.)
        } else if root == Root::Cone {
            step * 1_f64.hypot(SLOPE)
        } else {
            step
        };
        let factor = if root == Root::Cone {
            1_f64.hypot(SLOPE) + SLOPE
        } else {
            1.
        };
        for multiple in [0.75, 1., 1.25] {
            for n in [1, 2] {
                count += 1;
                let r = width * multiple / factor;
                let mut doc = Document::from_json(&original.to_json()).unwrap();
                let row = if root == Root::Open {
                    doc.apply_repick(14, &FinishPick::Edges(picks[..n].to_vec()), vec![]);
                    doc.set_fillet(14, r);
                    14
                } else {
                    doc.fillet(stock, r, picks[..n].to_vec()).unwrap()
                };
                let wanted = volume + n as f64 * added(root, r);
                let diagnostic = match display.row(&doc, row) {
                    Ok(m) if multiple <= 1. && m.exact && (m.volume - wanted).abs() < 0.001 => None,
                    Ok(m) => Some(format!(
                        "built exact={} volume={:.6}, hand {wanted:.6}",
                        m.exact, m.volume
                    )),
                    Err(e) if multiple > 1. && measured(&e, width, r, width * multiple) => None,
                    Err(e) => Some(e),
                };
                if let Some(d) = diagnostic {
                    errors.push(format!(
                        "{root:?} step {step} setback {multiple} pick {n}: {d}"
                    ));
                }
            }
        }
    }
    assert_eq!(count, 24);
    assert!(
        errors.is_empty(),
        "{} of {count} cells failed:\n{}",
        errors.len(),
        errors.join("\n")
    );
}

fn measured(s: &str, width: f64, r: f64, need: f64) -> bool {
    let words: Vec<_> = s.split_whitespace().collect();
    let numbers: Vec<f64> = words
        .windows(2)
        .filter(|a| a[1].trim_end_matches('.') == "mm")
        .filter_map(|a| a[0].parse().ok())
        .collect();
    s.contains(" beside this edge.")
        && numbers.len() == 3
        && numbers
            .iter()
            .zip([width, r, need])
            .all(|(a, b)| (a - b).abs() <= 1e-6)
}

#[test]
fn a_sufficient_wall_and_the_shorter_of_two_named_bosses() {
    let mut doc = Document::from_json(BUILT).unwrap();
    let small = [70., 5., 0.];
    doc.apply_repick(14, &FinishPick::Edges(vec![small]), vec![]);
    doc.set_fillet(14, 0.999);
    match build(&doc, 14) {
        Ok(body) => assert_volume(
            &body,
            stock_volume(80., 15., 10.) + tangent_fill(80., 10., 15., 0.999),
        ),
        Err(why) => assert!(
            why.starts_with("The exact kernel reports that ")
                && !why.contains(" beside this edge."),
            "{why}"
        ),
    }

    let angle = 0.5 * (5_f64 / 80.).acos();
    let large = [15. * angle.cos(), 5., 15. * angle.sin()];
    doc.apply_repick(14, &FinishPick::Edges(vec![small, large]), vec![]);
    doc.set_fillet(14, 3.);
    for (large, small, feature) in [(2., 2.5, "Extrude 2"), (2.5, 2., "Extrude 3")] {
        doc.set_extrude(4, 10. + 2. * large, true);
        doc.set_extrude(7, 10. + 2. * small, true);
        assert_eq!(
            build(&doc, 14).unwrap_err(),
            format!(
                "The wall of {feature} is 2 mm high beside this edge. A 3 mm fillet needs 3 mm."
            )
        );
    }
}

#[test]
fn two_picked_edges_can_consume_the_same_face() {
    for round in [true, false] {
        let mut doc = Document::new();
        let plate = primitive(
            &mut doc,
            ShapeKind::Box,
            Shape::Box {
                width: 40.,
                height: 10.,
                depth: 30.,
            },
        );
        for count in [1, 2] {
            let picks = [[0., 5., 15.], [0., -5., 15.]][..count].to_vec();
            let mut doc = doc.build_snapshot();
            let row = if round {
                doc.fillet(plate, 6., picks)
            } else {
                doc.chamfer(plate, 6., picks)
            }
            .unwrap();
            let built = build(&doc, row);
            if count == 1 {
                let cut = if round { 1. - PI / 4. } else { 0.5 };
                assert_volume(&built.unwrap(), 12000. - 40. * 36. * cut);
            } else {
                let tool = if round { "fillets" } else { "chamfers" };
                let err = built.unwrap_err();
                assert!(
                    err.contains(&format!(
                        "10 mm wide beside this edge. Two 6 mm {tool} need 12 mm."
                    )),
                    "{err}"
                );
            }
        }
    }
}
