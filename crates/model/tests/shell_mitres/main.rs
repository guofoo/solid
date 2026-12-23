//! Law M. Classify every document on each entry, including the six
//! known exact misses. A changed outcome cannot hide behind a total.
mod cases;
mod document;
mod planes;

use cases::{Case, Stock};
use solid_engine::{shown_step, MeshEngine};
use std::time::Duration;

#[derive(Debug, PartialEq)]
enum End {
    Exact,
    Triangles,
    Refused,
    // Written volume and area at a step of 0.001, pending shellflush1.
    ExactMiss([f64; 2]),
}

fn expected(case: &Case, mesh_only: bool) -> End {
    use End::*;
    match (case.name.as_str(), mesh_only) {
        ("loft_flush_0.05", false) => return ExactMiss([2099.787, 83981.642]),
        ("loft_flush_3.95", false) => return ExactMiss([155037.951, 80902.633]),
        ("wedge_flush_0.05", false) => return ExactMiss([2190.177, 87588.534]),
        ("wedge_flush_3.95", false) => return Exact,
        _ => {}
    }
    if case.layout == "flush" && case.stock == Stock::Loft {
        return Triangles; // sampled
    }
    if matches!(case.layout, "f7_rib" | "f7_pocket" | "f8_pyramid") && !mesh_only {
        return Exact;
    }
    if case.wall >= case.first_event || case.layout == "flush" {
        Refused
    } else if !mesh_only && matches!(case.stock, Stock::Loft | Stock::Wedge) {
        Exact
    } else {
        Triangles
    }
}

const CORNERS: &str = "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.";

fn table(rows: Vec<Case>, totals: [usize; 3]) {
    let mut counts = [0; 3];
    let mut failures = vec![];
    for case in rows {
        let recipe = document::recipe(&case);
        let hand = planes::figures(&case);
        for (entry, mut engine) in [
            ("new", MeshEngine::new()),
            ("cmd", MeshEngine::for_command()),
            ("mesh", MeshEngine::mesh_only()),
        ] {
            let want = expected(&case, entry == "mesh");
            let label = format!("{} {entry}", case.name);
            let got = match engine.build_within(&recipe, Duration::from_secs(120)) {
                Err(e) => {
                    counts[2] += 1;
                    if e.message != CORNERS {
                        failures.push(format!("{label} unexpected refusal: {}", e.message));
                    }
                    End::Refused
                }
                Ok(m) => {
                    let readings = [m.shown_volume(0.), m.shown_area(0.)];
                    let steps = readings.map(|r| shown_step(r.error));
                    let written = readings.map(|r| {
                        format!("{:.3}", r.readable(None).expect(&label))
                            .parse::<f64>()
                            .unwrap()
                    });
                    let inside = (0..2).all(|i| (written[i] - hand[i]).abs() <= steps[i] + 1e-9);
                    if inside {
                        counts[0] += 1;
                        if m.exact {
                            End::Exact
                        } else {
                            End::Triangles
                        }
                    } else {
                        counts[1] += 1;
                        if m.exact && steps == [0.001; 2] {
                            End::ExactMiss(written)
                        } else {
                            failures.push(format!(
                                "{label} wrote {written:?} step {steps:?}, planes {hand:?}"
                            ));
                            End::Triangles
                        }
                    }
                }
            };
            if got != want {
                failures.push(format!("{label} got {got:?}, expected {want:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "within/outside/refused {counts:?}\n{}",
        failures.join("\n")
    );
    assert_eq!(counts, totals, "within/outside/refused");
}

#[test]
fn reviewed_corners() {
    table(cases::reviewed(), [24, 0, 42]);
}

fn drafts(sign: f64) -> Vec<Case> {
    cases::generated(
        [2., 5., 15., 30.]
            .into_iter()
            .map(|a| {
                let degrees = a * sign;
                (
                    format!("draft{degrees}"),
                    Stock::Draft(degrees.to_radians().tan()),
                )
            })
            .collect(),
    )
}

#[test]
fn inward() {
    table(drafts(1.), [144, 0, 300]);
}

#[test]
fn outward() {
    table(drafts(-1.), [144, 0, 252]);
}

#[test]
fn loft_and_wedge() {
    table(
        cases::generated(vec![
            ("loft".into(), Stock::Loft),
            ("wedge".into(), Stock::Wedge),
        ]),
        [82, 6, 134],
    );
}

#[test]
fn square_stock_keeps_a_filled_rib() {
    // A straight Loft reaches the erosion route after the Rib fills.
    let case = Case {
        name: "square".into(),
        stock: Stock::StraightLoft,
        steps: vec![cases::Step(cases::StepKind::Rib, [0., 0.], [16., 8.], 12.)],
        open: false,
        wall: 4.05,
        layout: "one",
        first_event: 4.,
    };
    let m = MeshEngine::mesh_only()
        .build_within(&document::recipe(&case), Duration::from_secs(120))
        .unwrap();
    let [volume, area] = planes::figures(&case);
    assert!((m.volume - volume).abs() < 0.001 && (m.area - area).abs() < 0.001);
}
