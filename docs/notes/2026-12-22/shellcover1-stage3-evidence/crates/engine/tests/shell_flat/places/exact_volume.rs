//! N-657. An exact integral rounds at the coordinates of the finished body,
//! even when the recipe didn't move it. Keep the step as well as the figure
//! under test. A larger allowance can hide a wrong digit by dropping it.
use super::*;
use solid_engine::{BoolMode, Bounded, SMALLEST_LENGTH};
use std::f64::consts::PI;

#[derive(Default)]
struct Table {
    rows: usize,
    failures: Vec<String>,
    centre_failures: Vec<String>,
}

// Replay fields::measure_text and show_number, including the trailing
// zeros they remove. A written integer has a last unit of one.
fn coordinate(value: f64, error: f64) -> (String, f64) {
    let v = Bounded { value, error }.readable(Some(f64::INFINITY)).unwrap();
    if v.abs() < SMALLEST_LENGTH {
        return ("0".into(), 1.);
    }
    let text = if v.abs() < 0.0005 { format!("{v:.6}") } else { format!("{v:.3}") };
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let decimals = text.split_once('.').map_or(0, |(_, digits)| digits.len());
    (text.into(), 10_f64.powi(-(decimals as i32)))
}

impl Table {
    // These are straight plane faces, except for the two circular controls.
    // The only move in a row, if any, is a single translation.
    fn check(&mut self, label: String, body: Solid, (volume, centre): (f64, V3), translation: f64, curved_area: f64) {
        let m = ask(MeshEngine::new, &body).unwrap_or_else(|e| panic!("{label}: {}", e.message));
        assert!(m.exact, "{label}: {:?}", m.approximation_reason());
        let [lo, hi] = m.exact_bounds.unwrap();
        let reach = lo.into_iter().chain(hi).map(f64::abs).fold(0., f64::max);
        let diagonal = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
        // A Shell lands each offset corner once, even on stock drawn in
        // place. Here a translation, when present, precedes the offset
        // and moves all three axes. Both land in the same bounding box.
        let end = [0, 1, 2].map(|k| lo[k].abs().max(hi[k].abs()));
        let landing = 0.5 * end.iter().map(|x| x * x).sum::<f64>().sqrt();
        let moved = if translation == 0. { 0. } else { landing };
        let offset = if matches!(body, Solid::Shell { .. }) { landing } else { 0. };
        let allowance = f64::EPSILON * (4. * reach + moved + offset) * m.area + 1e-11 * curved_area * diagonal;
        let prior = f64::EPSILON * (4. * reach + moved) * m.area + 1e-11 * curved_area * diagonal;
        println!("EXACT\t{label}\t{volume}\t{reach}\t{}\t{moved}\t{offset}\t{prior}\t{allowance}\t{}\t{}", m.area, shown_step(prior), shown_step(allowance));
        let reading = m.shown_volume(0.);
        let step = shown_step(reading.error);
        let written: f64 = format!("{:.3}", reading.shown()).parse().unwrap();
        self.rows += 1;

        // N-665. The window also counts the identity world transform.
        let (point, error) = m.shown_centre(0.);
        let far = point.map(f64::abs).into_iter().fold(0., f64::max);
        for (axis, value) in point.into_iter().enumerate() {
            let doubt = error + f64::EPSILON * (value.abs() + 4. * far);
            let (text, unit) = coordinate(value, doubt);
            let want = centre[axis];
            if (text.parse::<f64>().unwrap() - want).abs() > unit {
                self.centre_failures.push(format!(
                    "{label} axis {axis}: wrote {text} for {want}, last unit {unit}, raw {value} ± {doubt}"
                ));
            }
        }
        // On flat stock check the distance itself as well. At the 0.001
        // floor a missing term might never change the step.
        let distance_ok = curved_area > 0. || (reading.error - allowance).abs() <= 1e-12 * allowance;
        if !(distance_ok
            && step == shown_step(allowance)
            && (written - volume).abs() <= step
            && (reading.value - volume).abs() <= reading.error)
        {
            self.failures.push(format!(
                "{label}: wrote {written} for {volume}, step {step}, expected {}, raw {} ± {} (allowance {allowance})",
                shown_step(allowance),
                reading.value,
                reading.error
            ));
        }
    }
}

fn openings_on_box(size: V3, mask: usize) -> Vec<FacePick> {
    (0..6)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| {
            let mut normal = [0.; 3];
            normal[i / 2] = if i % 2 == 0 { 1. } else { -1. };
            FacePick {
                point: normal.map(|x| x * size[i / 2] / 2.),
                normal,
            }
        })
        .collect()
}

// Open both Z ends, then vary the open ends too on the largest boxes.
// Count the walls as disjoint slabs to avoid subtracting almost equal volumes.
fn boxes(table: &mut Table) {
    for w in [
        10., 100., 1000., 10000., 15000., 20000., 30000., 50000., 70000., 99998., 99999., 100000.,
    ] {
        for size in [[w, w, w], [w, w, w / 100.], [w, 1.2 * w, 0.6 * w]] {
            let [x, y, z] = size;
            if y > 100000. {
                continue;
            }
            let mut walls = vec![0.05];
            if w >= 1000. {
                walls.extend([0.1, 1.]);
            }
            if w >= 99998. {
                walls.push(0.06);
                if z < w {
                    walls.push(w / 10000.);
                }
            }
            for t in walls {
                // At large sizes a tiny residual on a symmetry plane can
                // show through. Include all 21 thin-wall opening patterns.
                let masks: &[usize] = if w >= 50000. && t <= 0.1 {
                    &[7, 13, 15, 19, 22, 23, 25, 27, 28, 29, 30, 37, 39, 45, 49, 51, 52, 53, 54, 57, 60]
                } else {
                    &[49, 51, 52, 53, 54, 57, 60]
                };
                for &mask in masks {
                    let wall = |i: usize| if mask & (1 << i) == 0 { t } else { 0. };
                    let [a, b, c] = [0, 2, 4].map(|i| wall(i) + wall(i + 1));
                    let volume = a * y * z + (x - a) * b * z + (x - a) * (y - b) * c;
                    // The centred outer box has zero moment. Subtract
                    // the cavity at the midpoint between its two walls.
                    let cavity = (x - a) * (y - b) * (z - c);
                    let centre = [0, 2, 4].map(|i| (wall(i) - wall(i + 1)) * 0.5 * cavity / volume);
                    let body = Solid::Shell {
                        solid: Box::new(Solid::Box { size }),
                        thickness: t,
                        open: openings_on_box(size, mask),
                    };
                    table.check(format!("{size:?} wall {t} mask {mask}"), body, (volume, centre), 0., 0.);
                }
            }
        }
    }
}

fn prism_reference(hand: Hand) -> (f64, V3) {
    let [volume, _, x, y, z] = hand.figures;
    (volume, [x, y, z])
}

fn profiles(table: &mut Table) {
    // The December prisms, open at both Y ends. Use the same trapezoid
    // construction as the translated stocks, with the section in XZ.
    for w in [100., 1000., 10000., 99998.] {
        for (name, points) in [
            ("triangle", &[[0., 0.], [4., 0.], [0., 4.]][..]),
            ("hexagon", &[[0., 2.], [1., 0.], [3., 0.], [4., 2.], [3., 4.], [1., 4.]]),
            ("L", &[[0., 0.], [4., 0.], [4., 2.], [2., 2.], [2., 4.], [0., 4.]]),
        ] {
            let profile = points.iter().map(|p| p.map(|x| (x - 2.) * w / 4.)).collect();
            let p = Prism {
                profile,
                h: w / 2.,
                map: [0, 2, 1],
                side: 1,
                below: false,
            };
            let t = w / 100.;
            let stock = Solid::Extrude {
                profile: outline(&p.profile),
                plane: Plane::Xz,
                height: w,
                both: true,
            };
            let mut open = openings_on_box([w; 3], 12);
            for f in &mut open {
                f.point[0] = -w / 4.;
                f.point[2] = w / 4.;
            }
            let body = Solid::Shell {
                solid: Box::new(stock),
                thickness: t,
                open,
            };
            // The XZ sketch's second coordinate runs towards negative Z.
            let (volume, [x, y, z]) = prism_reference(p.hand(t, 2, [0.; 3]).unwrap());
            table.check(format!("{name} width {w}"), body, (volume, [x, y, -z]), 0., 0.);
        }
    }
}

// All controls are symmetric about the origin on every axis.
fn controls(table: &mut Table) {
    let extrude = |outlines, height| Solid::Extrude {
        profile: Profile { outlines },
        height,
        both: true,
        plane: Plane::Xz,
    };
    let circle = |radius| Outline::Circle {
        center: [0.; 2],
        radius,
    };
    let square = |w| Outline::Rect {
        center: [0.; 2],
        size: [w; 2],
    };
    for w in [15000., 20000., 30000., 50000., 70000., 99998.] {
        for t in [0.05, 0.1, 1.] {
            let frame = Solid::Extrude {
                profile: Profile {
                    outlines: vec![square(w), square(w - 2. * t)],
                },
                plane: Plane::Xy,
                height: w,
                both: true,
            };
            table.check(format!("frame {w} {t}"), frame, (4. * t * (w - t) * w, [0.; 3]), 0., 0.);
        }
    }
    let (w, t) = (15000., 0.05);
    let slot = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Box { size: [w; 3] }),
        tools: vec![Solid::Box {
            size: [t, w + 1., w / 2.],
        }],
    };
    table.check("slot".into(), slot, (w * w * (w - t / 2.), [0.; 3]), 0., 0.);
    // Both caps of the pierced plate have a circular trim. On the tube
    // every face is cylindrical or bounded by circles.
    let r = 0.4 * w;
    let section = w * w - PI * r * r;
    table.check(
        "pierced plate".into(),
        extrude(vec![square(w), circle(r)], t),
        (section * t, [0.; 3]),
        0.,
        2. * section + 2. * PI * r * t,
    );
    let ring = PI * t * (w - t);
    table.check(
        "tube".into(),
        extrude(vec![circle(w / 2.), circle(w / 2. - t)], w),
        (ring * w, [0.; 3]),
        0.,
        2. * ring + 2. * PI * (w - t) * w,
    );
    let size = [34567.9, 30432.2, 0.3211];
    table.check("plate".into(), Solid::Box { size }, (size.iter().product(), [0.; 3]), 0., 0.);
}

#[test]
fn exact_volume_at_the_body_coordinates() {
    let mut table = Table::default();
    boxes(&mut table);
    profiles(&mut table);
    controls(&mut table);
    translated(&mut table);
    eprintln!("{} exact volumes, {} coordinates", table.rows, 3 * table.rows);
    assert!(
        table.centre_failures.is_empty(),
        "{} of {} written centre coordinates failed\n{}",
        table.centre_failures.len(),
        3 * table.rows,
        table.centre_failures.join("\n")
    );
    assert!(
        table.failures.is_empty(),
        "{} of {} exact volumes failed\n{}",
        table.failures.len(),
        table.rows,
        table.failures.join("\n")
    );
}

fn placed_shell(table: &mut Table, kind: &str, n: usize, t: f64, g: f64, shift: f64) {
    let (body, hand) = case(kind, n, t, g, [shift; 3], false);
    let (volume, mut centre) = prism_reference(hand.unwrap());
    // Use symmetry directly. A residual in a sum of hand moments can
    // otherwise push a reading exactly one last unit away over the limit.
    match kind {
        "six" if n < 3 => centre[0] = shift,
        "T" => centre[1] = shift,
        _ => {}
    }
    table.check(
        format!("{kind} open {n} wall {t} scale {g} shift {shift}"),
        body,
        (volume, centre),
        shift,
        0.,
    );
}

fn translated(table: &mut Table) {
    // Sample the two small scales at the origin and vary the place at
    // the two large scales of the exact sweeps. Both sweeps had the same
    // origin and 3 km shift, but used different lengths for the tenfold
    // shift. At the distant places only the thicker walls built exactly
    // for some stocks. Keep thin walls too on the longer tenfold shift
    // for six, L and edge.
    for t in WALLS {
        placed_shell(table, "six", 1, t, 1000., 0.);
    }
    for kind in ["Block", "six", "L", "T", "edge"] {
        let counts: &[usize] = match kind {
            "Block" => &[3],
            "six" | "edge" => &[2],
            "L" => &[2, 3],
            _ => &[1, 2, 3],
        };
        for &n in counts {
            for g in [1., 10.] {
                placed_shell(table, kind, n, 5., g, 0.);
            }
            for t in WALLS {
                placed_shell(table, kind, n, t, 1000., 0.);
                if t >= 0.5 {
                    for g in [100., 1000.] {
                        placed_shell(table, kind, n, t, g, 3e6);
                        let lengths: &[f64] = if kind == "Block" { &[1120.] } else { &[10400., 11600.] };
                        for &l in lengths {
                            placed_shell(table, kind, n, t, g, 10. * (l.sqrt() * g));
                        }
                    }
                } else if matches!(kind, "six" | "L" | "edge") {
                    placed_shell(table, kind, n, t, 1000., 10. * (11600_f64.sqrt() * 1000.));
                }
            }
        }
        if kind != "Block" {
            placed_shell(table, kind, 2, 5., 1., 1e5 * 10400_f64.sqrt());
        }
    }
    // A sketch can start far out without a Place in the recipe. At a
    // million lengths use a small box as the Shells take the triangle route.
    for (w, x) in [(4000., -20000.), (2., 2e6)] {
        let profile = Profile {
            outlines: vec![Outline::Rect {
                center: [x, 0.],
                size: [w; 2],
            }],
        };
        table.check(
            format!("sketched at {x}"),
            Solid::Extrude {
                profile,
                plane: Plane::Xy,
                height: w,
                both: true,
            },
            (w * w * w, [x, 0., 0.]),
            0.,
            0.,
        );
    }
}
