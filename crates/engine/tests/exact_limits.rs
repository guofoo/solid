use solid_engine::*;
use std::f64::consts::{PI, TAU};
use std::time::{Duration, Instant};

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

fn cases(n: u32) -> Vec<(&'static str, Solid, f64)> {
    let block = Solid::Box { size: [2.; 3] };
    let row = Solid::Pattern {
        solid: block.clone().into(),
        step: PatternStep::Linear([4., 0., 0.]),
        count: n,
    };
    let plate = Solid::Box {
        size: [100., 4., 100.],
    };
    let points: Vec<_> = (0..n)
        .map(|i| {
            let angle = TAU * f64::from(i) / f64::from(n);
            [30. * angle.cos(), 2., 30. * angle.sin()]
        })
        .collect();
    let picks: Vec<_> = points
        .iter()
        .map(|&point| FacePick {
            point,
            normal: [0., 1., 0.],
        })
        .collect();
    let drilled = Solid::Holes {
        layout: Default::default(),
        shape: Default::default(),
        solid: plate.clone().into(),
        diameter: 2.,
        depth: None,
        seed: Some(picks[0]),
        ends: vec![],
        picks,
    };
    let mut outlines = vec![Outline::Rect {
        center: [0.; 2],
        size: [100.; 2],
    }];
    outlines.extend(points.iter().map(|p| Outline::Circle {
        center: [p[0], p[2]],
        radius: 1.,
    }));
    let extruded = Solid::Extrude {
        profile: Profile { outlines },
        plane: Plane::Xz,
        height: 4.,
        both: true,
    };
    let cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: plate.into(),
        tools: points
            .iter()
            .map(|p| Solid::Placed {
                solid: block.clone().into(),
                position: [p[0], 1., p[2]],
                rotation: [0.; 3],
            })
            .collect(),
    };
    vec![
        ("copies", row, 8. * f64::from(n)),
        ("tools", cut, 40000. - 8. * f64::from(n)),
        ("sketch holes", extruded, 40000. - 4. * PI * f64::from(n)),
        ("bolt holes", drilled, 40000. - 4. * PI * f64::from(n)),
    ]
}

#[test]
fn ordinary_rows_bolt_circles_and_perforated_plates_finish_exactly() {
    for n in [
        9,
        10,
        12,
        EXACT_GROUP_LIMIT as u32,
        EXACT_GROUP_LIMIT as u32 + 1,
    ] {
        for (kind, solid, volume) in cases(n) {
            let start = Instant::now();
            let mesh = MeshEngine::new().build_within(&solid, hang()).unwrap();
            eprintln!("{kind} {n}: {:?}, exact {}", start.elapsed(), mesh.exact);
            // Since v0.31 a row of drilled holes is cut in groups of at most
            // EXACT_GROUP_LIMIT, one after another, and stays exact.
            assert_eq!(mesh.exact, n as usize <= EXACT_GROUP_LIMIT || kind == "bolt holes", "{kind} {n}");
            if mesh.exact {
                assert!(
                    (mesh.volume - volume).abs() < 1e-4,
                    "{kind} {n}: {}",
                    mesh.volume
                );
            } else {
                let limited = match kind {
                    "sketch holes" => "tools in the sketch",
                    "bolt holes" => "hole entries",
                    label => label,
                };
                let reason = format!("more than {EXACT_GROUP_LIMIT} {limited}");
                assert_eq!(mesh.approximation_reason(), Some(reason.as_str()));
            }
        }
    }
}

#[test]
fn the_wall_of_each_hole_in_a_single_extrusion_names_its_sketch_circle() {
    let holes = Solid::Extrude {
        plane: Plane::Xy,
        height: 4.,
        both: true,
        profile: Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [20., 10.],
                },
                Outline::Circle {
                    center: [-4., 0.],
                    radius: 2.,
                },
                Outline::Circle {
                    center: [4., 0.],
                    radius: 1.,
                },
            ],
        },
    };
    let mut tag = NodeTag::new(1, "Extrude 1");
    tag.loops = vec![
        (1..=4).map(|c| (c, format!("Line {c}"))).collect(),
        vec![(5, "Circle 1".into())],
        vec![(6, "Circle 2".into())],
    ];
    let mesh = MeshEngine::new().build(&holes.tagged(tag)).unwrap();
    assert!(mesh.exact);
    for (x, id) in [(-4., 5), (4., 6)] {
        let at = mesh
            .face_info
            .iter()
            .position(|f| f.normal.is_none() && (f.middle[0] - x).abs() < 2.01)
            .unwrap();
        assert_eq!(mesh.face_name(at).unwrap().faces[0].curve, Some(id));
    }
}
