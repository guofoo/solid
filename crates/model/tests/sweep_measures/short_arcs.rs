//! N-576. In a chain of tangent arcs the two end legs recur at every
//! join. The hand integral is for the single, uninterrupted bend.
use super::*;

fn bend(count: usize, span: f64, radius: f64, shape: &str, ratio: f64) {
    let degrees = count as f64 * span;
    let (mut body, hand) = sweep(radius, &degrees.to_string(), shape, radius * ratio);
    let point = |i: f64| {
        let angle = (span * i).to_radians();
        [radius * angle.sin(), radius * (1. - angle.cos())]
    };
    let Solid::Sweep { path, .. } = &mut body else { unreachable!() };
    path.segments = (0..count)
        .map(|i| Segment::Arc { through: point(i as f64 + 0.5), to: point((i + 1) as f64) })
        .collect();
    for (route, mut engine) in routes() {
        let case = format!("{count}x{span}deg R{radius} {shape} {ratio} {route}");
        let m = engine.build(&body).unwrap_or_else(|e| panic!("{case} failed: {e:?}"));
        let volume = m.shown_volume(0.);
        let area = m.shown_area(0.);
        let (centre, error) = m.shown_centre(0.);
        for (j, axis) in ["x", "y", "z"].into_iter().enumerate() {
            check(&case, axis, centre[j], error, hand.centre[j]);
        }
        check(&case, "volume", volume.value, volume.error, hand.volume);
        check(&case, "area", area.value, area.error, hand.area);
    }
}

#[test]
fn six_degree_round_bar_centre() {
    bend(1, 6., 100., "round", 0.1);
}

#[test]
fn fifteen_six_degree_arcs_volume() {
    bend(15, 6., 5., "round", 0.5);
}

#[test]
fn single_arcs_and_tangent_chains() {
    for degrees in (1..=45).chain([60, 120, 150]) {
        for radius in [5., 15., 30., 100., 200.] {
            for ratio in [0.1, 0.3, 0.5] {
                for shape in ["square", "round", "in", "out", "tube"] {
                    bend(1, degrees as f64, radius, shape, ratio);
                }
            }
        }
    }
    for degrees in [90, 180] {
        for span in [2, 3, 5, 6, 9, 10] {
            for radius in [5., 30., 200.] {
                bend(degrees / span, span as f64, radius, "square", 1. / 3.);
                bend(degrees / span, span as f64, radius, "round", 0.5);
            }
        }
    }
}

// A thin bar can move more than the volume error times its box size
// suggests. With a diameter of 1 at R100 the 0.75° bend wrote y = 0.001
// for 0.002231 even with a volume allowance for the tangent crossing.
#[test]
fn short_thin_bars() {
    for degrees in [0.25, 0.5, 0.75, 1., 1.5, 2., 3., 4., 5., 6., 8., 9.] {
        for radius in [5., 30., 100., 200.] {
            for ratio in [0.01, 0.03, 0.05] {
                for shape in ["square", "round"] {
                    bend(1, degrees, radius, shape, ratio);
                }
            }
        }
    }
}
