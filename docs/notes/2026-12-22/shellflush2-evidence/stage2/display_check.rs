//! A step ending on a sloped wall splits a four-face vertex on the
//! inward offset. A volume can be right even when the edge is missing.
mod cases;
mod document;
mod planes;

use cases::{Case, Shape};
use solid_engine::{shown_step, Mesh, MeshEngine};
use std::time::Duration;

#[derive(Debug, PartialEq)]
enum Route {
    Exact,
    Triangles,
    Refused,
}

fn expected(c: Case) -> Route {
    match c.shape {
        Shape::Draft if c.wall == 1. => Route::Refused,
        Shape::Draft => Route::Triangles,
        Shape::Single if c.wall == 0.01 || c.slope == 0.05 => Route::Refused,
        Shape::Single if c.slope == 0.01 => Route::Triangles,
        _ => Route::Exact,
    }
}

// The kernel test integrates straight loops by triangle fans. Check the
// triangles actually emitted by the engine too, including the open rim.
fn check_geometry(case: Case, mesh: &Mesh, volume: f64, failures: &mut Vec<String>) {
    let planar = mesh.exact && case.shape != Shape::Cylinder;
    let mut six = 0.;
    let ends = planes::seam(case);
    let mut nearest = vec![f64::INFINITY; ends.len()];
    for (_, triangle) in mesh.face_triangles() {
        if planar {
            let [a, b, c] = triangle;
            six += a[0] * (b[1] * c[2] - b[2] * c[1])
                + a[1] * (b[2] * c[0] - b[0] * c[2])
                + a[2] * (b[0] * c[1] - b[1] * c[0]);
        }
        for p in triangle {
            for (q, best) in ends.iter().zip(&mut nearest) {
                let d2 = (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>();
                *best = best.min(d2);
            }
        }
    }
    if planar {
        let triangles = six / 6.;
        if !triangles.is_finite() || (triangles - volume).abs() > 1e-6 {
            failures.push(format!(
                "{case:?} triangle volume {triangles}, expected {volume}"
            ));
        }
    }
    for (p, d2) in ends.iter().zip(nearest) {
        // The whole-Draft triangle fallback approximates the lower corners
        // to 0.011 mm. Its upper ends and every intersection of the exact
        // route must land on vertices within the usual tolerance.
        let tolerance = if !mesh.exact && case.shape == Shape::Draft && p[2] == 40. - case.wall {
            0.011
        } else {
            1e-6
        };
        if !(d2.sqrt() <= tolerance) {
            failures.push(format!(
                "{case:?} missing {p:?}, nearest vertex {} mm away",
                d2.sqrt()
            ));
            break;
        }
    }
}

// Counts in order: exact within/miss, triangles within/miss, withheld, refused.
// Pin the route on each row too, so exchanged outcomes cannot cancel out.
fn check(cases: Vec<Case>, expected_counts: [usize; 6]) {
    let mut counts = [0; 6];
    let mut failures = Vec::new();
    for case in cases {
        let recipe = document::recipe(case);
        let hand = planes::figures(case);
        let route = match MeshEngine::new().build_within(&recipe, Duration::from_secs(120)) {
            Err(error) => {
                counts[5] += 1;
                if expected(case) != Route::Refused {
                    failures.push(format!("{case:?} refused: {}", error.message));
                }
                Route::Refused
            }
            Ok(mesh) => {
                let readings = [mesh.shown_volume(0.), mesh.shown_area(0.)];
                let steps = readings.map(|r| shown_step(r.error));
                let written = readings.map(|r| {
                    r.readable(None)
                        .map(|x| format!("{x:.3}").parse::<f64>().unwrap())
                });
                if let [Some(v), Some(a)] = written {
                    let miss = (0..2).any(|i| ([v, a][i] - hand[i]).abs() > steps[i] + 1e-9);
                    let first = if mesh.exact { 0 } else { 2 };
                    counts[first + usize::from(miss)] += 1;
                    if miss {
                        failures.push(format!(
                            "{case:?} wrote {v}, {a} at {steps:?}, expected {hand:?}"
                        ));
                    }
                } else {
                    counts[4] += 1;
                    failures.push(format!("{case:?} withheld a figure {written:?}"));
                }
                check_geometry(case, &mesh, hand[0], &mut failures);
                if mesh.exact {
                    Route::Exact
                } else {
                    Route::Triangles
                }
            }
        };
        if route != expected(case) {
            failures.push(format!(
                "{case:?} expected {:?}, got {route:?}",
                expected(case)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "counts {counts:?}\n{}",
        failures.join("\n")
    );
    assert_eq!(counts, expected_counts);
}

#[test]
fn a_step_at_a_slope() {
    check(cases::reduction(), [47, 0, 1, 0, 0, 2]);
}

#[test]
fn different_histories_and_related_corners() {
    check(cases::related(), [18, 0, 1, 0, 0, 1]);
}
