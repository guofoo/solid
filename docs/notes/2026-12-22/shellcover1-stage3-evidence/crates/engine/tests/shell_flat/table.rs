//! N-559. Exercise the triangle construction even when the exact route
//! would rescue a bad preview. Numbering follows the measurement table.
use solid_engine::{
    shown_step, BoolMode, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, Segment,
    Solid,
};

#[path = "hand.rs"]
pub(super) mod hand;
#[path = "stocks.rs"]
pub(super) mod stocks;
use super::try_input;
fn as_input(s: Solid) -> Solid {
    try_input(s).expect("valid shell recipe")
}

const SHAPES: [&str; 13] = [
    "one", "adj", "opp", "three", "four", "vert", "lip", "cut", "six", "eight", "draft", "L", "T",
];
const RATIOS: [f64; 14] = [
    0.2, 0.4, 0.5, 0.55, 0.58, 0.59, 0.6, 0.7, 0.8, 1., 1.2, 1.5, 2., 3.,
];
const WALLS: [f64; 4] = [0.5, 1., 2., 5.];

pub(super) fn check(mesh: &Mesh, (v, a): (f64, f64), case: &str) {
    println!("HAND\t{v}\t{a}\t{case}");
    for (label, reading, expected) in [
        ("volume", mesh.shown_volume(0.), v),
        ("area", mesh.shown_area(0.), a),
    ] {
        assert!(
            (reading.value / expected - 1.).abs() <= 1e-6,
            "{case} raw {label} {} expected {expected}",
            reading.value
        );
        let step = shown_step(reading.error);
        // A positive value rounded to zero is suppressed by Properties.
        assert_eq!(reading.readable(None).is_some(), reading.shown() > 0.);
        let written = format!("{:.3}", reading.shown()).parse::<f64>().unwrap();
        assert!(
            (written - expected).abs() <= step + 1e-9,
            "{case} written {label} {written} expected {expected} step {step}"
        );
    }
}

#[test]
fn solid_stock_1390_and_partly_hollow_1139() {
    for (id, kind, g, t, n, v) in [
        (1390, "four", 1., 1., 1, 17025.141),
        (1139, "three", 0.1, 0.5, 2, 55.628),
    ] {
        let expected = hand::figures(kind, g, t, t, n);
        assert!((expected.0 - v).abs() < 0.0005);
        for mut e in [
            MeshEngine::mesh_only(),
            MeshEngine::for_command(),
            MeshEngine::new(),
        ] {
            let m = e.record(&as_input(stocks::make(kind, t, t, n, g))).unwrap();
            check(&m, expected, &format!("cell {id}"));
        }
    }
}

#[test]
fn flat_stocks_by_wall_bevel_and_openings() {
    let mut engine = MeshEngine::mesh_only();
    let mut id = 0;
    // The small block can run out of stock, lose its opening or have
    // overlapping finishes. Check every success, and guard against new refusals.
    for (kind, small) in SHAPES
        .into_iter()
        .zip([69, 68, 68, 68, 61, 52, 36, 84, 82, 80, 66, 58, 58])
    {
        for scale in [1., 0.1, 10.] {
            let mut built = 0;
            for t in WALLS {
                for ratio in RATIOS {
                    for n in [1, 2] {
                        let c = t * ratio;
                        engine.begin_batch();
                        let case =
                            format!("cell {id} {kind} scale={scale} wall={t} c={c} open={n}");
                        let Some(stock) = try_input(stocks::make(kind, t, c, n, scale)) else {
                            // A sketch can reject collapsed and self-crossing sections
                            // before they become stock. No such row may hide a success.
                            assert!(
                                scale == 0.1
                                    && t >= 2.
                                    && ((kind == "six" && c >= 5.) || (kind == "eight" && c > 3.)),
                                "{case}"
                            );
                            id += 1;
                            continue;
                        };
                        // The lip loses its lower opening. On the draft the second
                        // opening vanishes even though the first still reaches air.
                        let covered = matches!(id, 2176 | 2177 | 3525)
                            || ((3533..=3549).contains(&id) && id % 2 == 1);
                        match engine.record(&stock) {
                            Ok(_) if covered => panic!("{case} built a covered opening"),
                            Err(e) if covered => assert_eq!(
                                e.message,
                                "A picked face is still covered. Try a thinner wall or choose another opening.",
                                "{case}"
                            ),
                            Ok(mesh) => {
                                check(&mesh, hand::figures(kind, scale, t, c, n), &case);
                                built += 1;
                            }
                            Err(e) => assert!(
                                scale == 0.1 || (scale == 1. && kind == "lip" && c == 15.),
                                "{case} {}",
                                e.message
                            ),
                        }
                        id += 1;
                    }
                }
            }
            if scale == 0.1 {
                assert!(built >= small, "{kind} built {built} of {small}")
            }
        }
    }
}

#[test]
fn flat_plane_controls_including_vanishing_partners() {
    // One and two open caps. Include the acute wedge and the original
    // four-edge pick order, as well as arms that cannot fit a cavity.
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::for_command()] {
        for kind in ["edge", "top", "oct", "wedge", "draft", "L", "T"] {
            for t in WALLS {
                for ratio in RATIOS {
                    for n in [1, 2] {
                        let c = t * ratio;
                        let shape = match kind {
                            "top" => "four",
                            "oct" => "eight",
                            k => k,
                        };
                        engine.begin_batch();
                        let mesh = engine
                            .record(&as_input(stocks::make(kind, t, c, n, 1.)))
                            .unwrap();
                        check(
                            &mesh,
                            hand::figures(shape, 1., t, c, n),
                            &format!("{kind} wall={t} c={c} open={n}"),
                        );
                    }
                }
            }
        }
    }
}

fn refused(stock: Solid, id: usize) {
    let result = MeshEngine::mesh_only().record(&as_input(stock));
    let Err(e) = result else {
        panic!("cell {id} returned a body")
    };
    assert_eq!(
        e.message,
        if id == 6630 {
            "The shell did not leave the requested walls and cavity. Try another thickness."
        } else {
            "A picked face is still covered. Try a thinner wall or choose another opening."
        },
        "cell {id}"
    );
}

#[test]
fn fallback_at_a_lip_must_leave_the_cavity() {
    for (first, t, c, scale) in [
        (2170, 1., 0.7, 0.1),
        (2126, 5., 15., 1.),
        (2154, 0.5, 1.5, 0.1),
        (2166, 1., 0.59, 0.1),
        (2168, 1., 0.6, 0.1),
        (2172, 1., 0.8, 0.1),
        (2174, 1., 1., 0.1),
        (2178, 1., 1.5, 0.1),
    ] {
        for n in [1, 2] {
            refused(stocks::make("lip", t, c, n, scale), first + n - 1)
        }
    }
}

#[test]
fn rounded_lip_6630_must_leave_the_cavity() {
    refused(stocks::make("lipR", 0.5, 0.75, 1, 10.), 6630);
}

#[test]
fn through_prisms_keep_the_whole_section_at_large_sizes() {
    // P(u) = P(0) - 2ku. The section lost to walls is the exact
    // integral of that perimeter from zero to t. The two rims each
    // contribute one such section, even if the outline is re-entrant.
    let root = 2_f64.sqrt();
    let five = 5_f64.sqrt();
    for (name, path, p, k, sizes) in [
        (
            "triangle",
            vec![[-2., -2.], [2., -2.], [-2., 2.]],
            2. + root,
            3. + 2. * root,
            vec![(1e8, 0.05), (1e8, 0.06), (1e9, 0.1), (1e9, 1.)],
        ),
        (
            "hexagon",
            vec![
                [-2., 0.],
                [-1., -2.],
                [1., -2.],
                [2., 0.],
                [1., 2.],
                [-1., 2.],
            ],
            1. + five,
            2. * five - 1.,
            vec![(1e8, 0.05), (1e8, 0.06)],
        ),
        (
            "L",
            vec![
                [-2., -2.],
                [2., -2.],
                [2., 0.],
                [0., 0.],
                [0., 2.],
                [-2., 2.],
            ],
            4.,
            4.,
            vec![(1e9, 0.05), (1e9, 0.06), (1e9, 0.1), (1e9, 1.)],
        ),
    ] {
        for (s, t) in sizes {
            let points = path.iter().map(|p| p.map(|x| x * s / 4.)).collect();
            let solid = Solid::Extrude {
                profile: stocks::profile(points),
                plane: Plane::Xz,
                height: s,
                both: true,
            };
            let open = [1., -1.]
                .map(|sign| FacePick {
                    point: [-s / 4., sign * s / 2., s / 4.],
                    normal: [0., sign, 0.],
                })
                .to_vec();
            let recipe = Solid::Shell {
                solid: Box::new(solid),
                thickness: t,
                open,
            };
            let mesh = MeshEngine::mesh_only().record(&as_input(recipe)).unwrap();
            let rim = t * (p * s - k * t);
            check(
                &mesh,
                (rim * s, 2. * ((p * s - k * t) * s + rim)),
                &format!("{name} s={s} t={t}"),
            );
        }
    }
}

use crate::Record as _;
