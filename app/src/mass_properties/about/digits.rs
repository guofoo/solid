//! N-425. Rebuild BU's inputs from their dimensions. No dependency on the
//! reviewer's scratch files. Each column is read from the actual writer.
use super::*;
use crate::{parts::PickedPart, Tool};
use solid_viewport::Part as Surface;

fn loft([x, y, z]: [f64; 3], circle: bool) -> (Document, ItemId) {
    let mut d = Document::new();
    let ids = [0., y / 2., y].map(|h| {
        let i = d.add_sketch_placed(Plane::Xz, [0., h, 0.], [0.; 3]).unwrap();
        d.sketch_add(
            i,
            if circle {
                Outline::Circle {
                    center: [0.; 2],
                    radius: x / 2.,
                }
            } else {
                Outline::Rect {
                    center: [0.; 2],
                    size: [x, z],
                }
            },
        )
        .unwrap();
        i
    });
    let i = d.loft(&ids).unwrap();
    (d, i)
}

fn bevel(size: [f64; 3], r: f64) -> (Document, ItemId) {
    let (mut d, mut i) = loft(size, false);
    if r > 0. {
        i = d.chamfer(i, r, vec![[0., size[1], size[2] / 2.]]).unwrap();
    }
    (d, i)
}

fn build((d, i): (Document, ItemId)) -> [String; 3] {
    let mesh = MeshEngine::mesh_only().build(&d.tagged_solid_of(i).unwrap()).unwrap();
    read(d, i, mesh)
}

#[test]
fn openings_at_three_scales() {
    let mut bad = vec![];
    for k in [0.01, 1., 100.] {
        let p = |x, y, z| [x * k, y * k, z * k];
        for primitive in [true, false] {
            for wall in [0.1, 1.] {
                for n in 1..=3 {
                    let (mut d, i) = if primitive {
                        let mut d = Document::new();
                        let i = d.add(ShapeKind::Box);
                        d.set_shape(
                            i,
                            Shape::Box {
                                width: 20. * k,
                                height: 24. * k,
                                depth: 12. * k,
                            },
                        );
                        d.set_position(i, p(0., 12., 0.));
                        (d, i)
                    } else {
                        loft(p(20., 24., 12.), false)
                    };
                    let offset = if primitive {12.} else {0.};
                    let faces = vec![
                        FacePick {
                            point: p(2., 24.-offset, 2.),
                            normal: [0., 1., 0.],
                        },
                        FacePick {
                            point: p(2., -offset, 2.),
                            normal: [0., -1., 0.],
                        },
                        FacePick {
                            point: p(10., 11.-offset, 2.),
                            normal: [1., 0., 0.],
                        },
                    ];
                    let id = d.shell_faces(i, k * wall, faces[..n].to_vec()).unwrap();
                    // 20*24*12 minus the inner prism. At k=.01 and wall=.1
                    // both ends give .00015264, both ends and +X .00012432.
                    let w = 20. - if n == 3 { wall } else { 2. * wall };
                    let h = if n == 1 { 24. - wall } else { 24. };
                    let truth = (5760. - w * h * (12. - 2. * wall)) * k.powi(3);
                    for mesh in [false, true] {
                        let mut engine = if mesh {
                            MeshEngine::mesh_only()
                        } else {
                            MeshEngine::new()
                        };
                        let name = format!("box={primitive} k={k} wall={wall} openings={n} mesh={mesh}");
                        let budget = Duration::from_secs(
                            include_str!("../../../../tools/gate/hang-seconds")
                                .trim()
                                .parse()
                                .unwrap(),
                        );
                        match engine.build_within(&d.tagged_solid_of(id).unwrap(), budget) {
                            Ok(m) if (m.volume - truth).abs() <= truth * 1e-10 => {
                                if truth < 0.0005 {
                                    let line = BodyMeasures::from_mesh(&m, 0.).size_and_volume();
                                    if !line.ends_with("volume unavailable") {
                                        bad.push(format!("{name} {line}"));
                                    }
                                }
                            }
                            Ok(m) => bad.push(format!("{name} {} vs {truth}", m.volume)),
                            Err(e) => bad.push(format!("{name} {truth}: {}", e.message)),
                        }
                    }
                }
            }
        }
    }
    verify(bad);
}

#[test]
fn volume_mass_area_and_coordinates() {
    // 20*24*12 = 5760, A=2(480+288+240). A bevel removes 20*r²/2
    // at (0,24-r/3,6-r/3), replacing two 20r strips by 20r√2.
    // Face (r=5) has V=5510, M=5.51, A=1932.42, C=(0,11.531,-.197).
    // At scale .05, r=.575, V=.5546875, C=(0,.478305,-.032286).
    let mut bad = vec![];
    for (r, k, expected) in [
        (
            0.,
            1.,
            [
                "about 20 x 24 x 12 mm, about 5760 mm3",
                "Mass about 5.76 g",
                "about 2016 mm2, centre (0, 12, 0) (approximate)",
            ],
        ),
        (
            5.,
            1.,
            [
                "about 20 x 24 x 12 mm, about 6000 mm3",
                "Mass about 6 g",
                "about 2000 mm2, centre (0, 10, 0) (approximate)",
            ],
        ),
        (11.5, 1., ["about 20 x 24 x 12 mm, volume unavailable", "", ""]),
        (
            11.5,
            0.05,
            [
                "about 1 x 1.2 x 0.6 mm, about 1 mm3",
                "Mass about 0.001 g",
                "area unavailable, centre unavailable (approximate)",
            ],
        ),
    ] {
        let lines = build(bevel([20. * k, 24. * k, 12. * k], r * k));
        for (actual, want) in lines.iter().zip(expected) {
            if actual != want {
                bad.push(format!("r={r} scale={k}: {actual:?} vs {want:?}"));
            }
        }
    }
    verify(bad);
}

#[test]
fn each_side_keeps_only_positive_digits() {
    let mut bad = vec![];
    for axis in 0..3 {
        for (w, text) in [(0.0004, "unavailable"), (0.0011, "0.001"), (1.234, "1.234")] {
            let mut size = [10.; 3];
            size[axis] = w;
            let mut d = Document::new();
            let i = d.add(ShapeKind::Box);
            d.set_shape(
                i,
                Shape::Box {
                    width: size[0],
                    height: size[1],
                    depth: size[2],
                },
            );
            let [line, _, _] = build((d, i));
            if line.split_whitespace().nth(1 + axis * 2) != Some(text) {
                bad.push(format!("{axis} {w} {line}"));
            }
        }
    }
    let d = Document::from_json(include_str!(
        "../../../../crates/model/tests/builds-as-tag/flat-1000-by-1.1e-7-extruded.solid"
    ))
    .unwrap();
    let i = d.roots()[0].id;
    let [line, mass, _] = build((d, i));
    if !line.contains("1000 x unavailable x 10 mm") || !mass.is_empty() {
        bad.push(format!("{line} {mass}"));
    }
    verify(bad);
}

#[test]
fn centre_uses_the_written_step_on_each_world_axis() {
    let mut bad = vec![];
    for (name, k, want) in [
        ("second", 2., "centre unavailable"),  // symmetric rims, (0,24,0), step 100
        ("filcirc", 1., "centre unavailable"), // four copies about (32,0,0)
        ("lin40", 1., "centre (1000, unavailable, unavailable)"), // X=39*32/2, step 1000
    ] {
        // Integrating the roundover gives Y=11.943543 for one and its copies.
        let (mut d, i) = loft([16. * k, 24. * k, 16. * k], true);
        let f = d.fillet(i, k * 1.5, vec![[0., 24. * k, 8. * k]]).unwrap();
        let id = match name {
            "second" => d.fillet(f, k * 1.5, vec![[0., 0., -8. * k]]).unwrap(),
            _ => {
                let shape = if name == "filcirc" {
                    PatternKind::Circular {
                        axis: Axis::Y,
                        center: [32., 0., 0.],
                        angle: 360.,
                        count: 4,
                    }
                } else {
                    PatternKind::Linear {
                        axis: Axis::X,
                        spacing: 32.,
                        count: 40,
                    }
                };
                let row = d.pattern(f, shape).unwrap();
                d.set_whole_body(row, true);
                row
            }
        };
        let [_, _, note] = build((d, id));
        if !note.contains(want) {
            bad.push(format!("{name} {note} vs {want}"));
        }
    }
    // V=20000-50. Cy=(1e6-50*(100-1/3))/19950. Step 10.
    for (angle, want) in [
        (0., "centre (0, 50, unavailable)"),
        (90., "centre (0, unavailable, 50)"),
    ] {
        let (mut d, i) = bevel([100., 100., 2.], 1.);
        d.set_rotation(i, [angle, 0., 0.]);
        let [_, _, note] = build((d, i));
        if !note.contains(want) {
            bad.push(format!("plate {angle} {note} vs {want}"));
        }
    }
    // Same step as the depth. Equality loses that axis too.
    let [_, _, note] = build(bevel([100., 100., 10.], 2.));
    if !note.contains("centre (0, 50, unavailable)") {
        bad.push(format!("equal {note}"));
    }
    verify(bad);
}

#[test]
fn picked_face_and_selection_total() {
    let mut bad = vec![];
    // Top area 20*(12-r). At r=1 its step is 100, at r=5 it is 1000.
    for (r, caption, total) in [
        (0., "about 240 mm2", "about 240 mm2 in all"),
        (1., "about 200 mm2", "about 200 mm2 in all"),
        (5., "area unavailable", "area unavailable"),
    ] {
        let (d, i) = bevel([20., 24., 12.], r);
        let mut s = State::default();
        s.doc = d;
        s.tool = Tool::Select;
        let m = MeshEngine::mesh_only()
            .build(&s.doc.tagged_solid_of(i).unwrap())
            .unwrap();
        s.accept_body(i, Ok(m.clone()));
        let pick = |area: f64| {
            let (index, face) = m
                .face_info
                .iter()
                .enumerate()
                .find(|(_, f)| (f.area - area).abs() < 1e-7)
                .unwrap();
            PickedPart {
                body: i,
                part: Surface::Face(index as u32),
                point: face.middle,
                normal: face.normal.unwrap(),
            }
        };
        let hit = pick(20. * (12. - r));
        s.pick_part(Some(hit), false);
        let text = s.part_caption(&hit).unwrap().0;
        let all = s.picked_note().unwrap();
        if !text.ends_with(caption) {
            bad.push(format!("r={r}: {text} vs {caption}"));
        }
        if !all.ends_with(total) {
            bad.push(format!("r={r}: {all} vs {total}"));
        }
        if r == 1. {
            // Large rear face (480) plus the narrow bevel (20√2).
            // 508.284 at a combined step of 1000 still has a digit.
            let large = pick(480.);
            let small = pick(20. * 2_f64.sqrt());
            s.pick_part(Some(large), false);
            s.pick_part(Some(small), true);
            for (got, want) in [
                (s.part_caption(&large).unwrap().0, "about 500 mm2"),
                (s.part_caption(&small).unwrap().0, "area unavailable"),
                (s.picked_note().unwrap(), "2 faces, about 1000 mm2 in all"),
            ] {
                if !got.ends_with(want) {
                    bad.push(format!("{got} vs {want}"));
                }
            }
        }
    }
    verify(bad);
}
