//! N-425. Rebuild BU's inputs from their dimensions. No dependency on the
//! reviewer's scratch files. Each column is read from the actual writer.
use super::*;
use crate::{parts::PickedPart, Tool};
use solid_viewport::Part as Surface;

pub(super) fn loft([x, y, z]: [f64; 3], circle: bool) -> (Document, ItemId) {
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
                        let result=engine.build_within(&d.tagged_solid_of(id).unwrap(), budget);
                        if k*wall<0.05 {
                            let sentence=format!("A Shell wall must be 0.05 to 100000 mm. This wall is {} mm.", k*wall);
                            if result.err().map(|e|e.message)!=Some(sentence){bad.push(format!("{name} expected range refusal"))}
                            continue;
                        }
                        match result {
                            Ok(m) if (m.volume - truth).abs() <= truth * 1e-10 => {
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
        for (w, text) in [(0.0004, "—"), (0.0011, "0.001"), (1.234, "1.234")] {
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
    if !line.contains("1000 x — x 10 mm") || !mass.is_empty() {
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
        ("lin40", 1., "centre (1000, —, —)"), // X=39*32/2, step 1000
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
        (0., "centre (0, 50, —)"),
        (90., "centre (0, —, 50)"),
    ] {
        let (mut d, i) = bevel([100., 100., 2.], 1.);
        d.set_rotation(i, [angle, 0., 0.]);
        let [_, _, note] = build((d, i));
        if !note.contains(want) {
            bad.push(format!("plate {angle} {note} vs {want}"));
        }
    }
    // Either side of the 10 mm step. Equality depends on the construction.
    for (depth,want) in [(9.9,"centre (0, 50, —)"),(10.1,"centre (0, 50, 0)")]{
        let [_, _, note] = build(bevel([100., 100., depth], 2.));
        if !note.contains(want) {bad.push(format!("depth {depth} {note}"));}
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
        let pick = |point, normal| PickedPart {
            body: i,
            part: Surface::Face(m.face_at(point, normal).unwrap()),
            point,
            normal,
        };
        let hit = pick([0., 24., 0.], [0., 1., 0.]);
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
            let large = pick([0., 12., -6.], [0., 0., -1.]);
            let c = std::f64::consts::FRAC_1_SQRT_2;
            let small = pick([0., 23.5, 5.5], [0., c, c]);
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

#[test]
fn tiny_edge_and_total() {
    let mut s = State::default();
    let i = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(
        i,
        Shape::Box {
            width: 0.0004,
            height: 0.0004,
            depth: 0.0004,
        },
    );
    s.tool = Tool::Select;
    let m = MeshEngine::mesh_only()
        .build(&s.doc.tagged_solid_of(i).unwrap())
        .unwrap();
    s.accept_body(i, Ok(m));
    let hit = PickedPart {
        body: i,
        part: Surface::Edge(0),
        point: [0., 0.0002, 0.0002],
        normal: [0.; 3],
    };
    s.pick_part(Some(hit), false);
    let caption = s.part_caption(&hit).unwrap().0;
    let all = s.picked_note().unwrap();
    assert!(
        caption.ends_with("length unavailable") && all.ends_with("1 edge, length unavailable"),
        "{caption} / {all}"
    );
    s.pick_part(
        Some(PickedPart {
            part: Surface::Edge(1),
            ..hit
        }),
        true,
    );
    assert!(s
        .picked_note()
        .unwrap()
        .ends_with("2 edges, about 0.001 mm in all"));
}

#[test]
fn oblique_support_planes() {
    let mut d = Document::new();
    let ids = [0., 10., 20.].map(|z| {
        let j = d
            .add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3])
            .unwrap();
        d.sketch_add_path(
            j,
            [0., 0.],
            &[[10., 0.], [0., 10.], [0., 0.]].map(|to| Segment::Line { to }),
            &[],
        )
        .unwrap();
        j
    });
    let loft = d.loft(&ids).unwrap();
    let i = d.chamfer(loft, 3., vec![[0., 0., 10.]]).unwrap();
    // Prism between x+y=3 and x+y=10. Its centre is the difference
    // of the first moments of two right triangles divided by their area.
    let mut bad = vec![];
    for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
        let mesh = engine.build(&d.tagged_solid_of(i).unwrap()).unwrap();
        let mut s = State::default();
        s.doc = Document::from_json(&d.to_json()).unwrap();
        s.accept_body(i, Ok(mesh.clone()));
        assert_eq!(shown_step(mesh.shown_centre(0.).1), 10.);
        for axis in 0..3 {
            for angle in [0., 30., 45., 90., -45.] {
                for x in [0., 1000., -12.] {
                    let mut rotation = [0.; 3];
                    rotation[axis] = angle;
                    s.doc.set_rotation(i, rotation);
                    s.doc.set_position(i, [x, 0., 0.]);
                    let world = s.doc.world_matrix(i);
                    let cy = 139. / 39.;
                    let want = world.map(|[a, b, c, shift]| {
                        let points = [3. * a, 10. * a, 3. * b, 10. * b];
                        let span = points.into_iter().reduce(f64::max).unwrap()
                            - points.into_iter().reduce(f64::min).unwrap()
                            + 20. * c.abs();
                        if span <= 10. {
                            "—".to_string()
                        } else {
                            crate::show_number(
                                (((a + b) * cy + c * 10. + shift) / 10.).round() * 10.,
                            )
                        }
                    });
                    let note = s.mass_note(s.doc.item(i).unwrap()).unwrap();
                    let expected = format!("centre ({})", want.join(", "));
                    if !note.contains(&expected) {
                        bad.push(format!(
                            "axis={axis} angle={angle} x={x}: {note} vs {expected}"
                        ))
                    }
                }
            }
        }
    }
    verify(bad);
}

#[test]
fn slit_centres_and_doubt_below_display_precision() {
    let mut bad = vec![];
    for (w, h) in [(0.0004, 10.), (0.0005, 100.), (0.0009, 10.), (0.0011, 10.)] {
        let mut d = Document::new();
        let ids = [(0., h), (w, 2. * h)].map(|(x, size)| {
            let i = d.add(ShapeKind::Box);
            d.set_shape(
                i,
                Shape::Box {
                    width: 10.,
                    height: size,
                    depth: size,
                },
            );
            d.set_position(i, [x, 12., 0.]);
            i
        });
        let i = d.combine(CombineMode::Cut, &ids).unwrap();
        for forced in [false, true] {
            let mut engine = if forced {
                MeshEngine::mesh_only()
            } else {
                MeshEngine::new()
            };
            let m = engine
                .build_within(
                    &d.tagged_solid_of(i).unwrap(),
                    crate::worker_failures::GATE_WAIT,
                )
                .unwrap();
            assert_eq!(m.exact, !forced);
            if !forced && h == 100. {
                // Even a large numerical allowance on an exact thin slice
                // changes rounding only. It never exhausts the coordinate.
                let mut measures = BodyMeasures::from_mesh(&m, 0.);
                measures.centre.1 = 0.0004;
                let text = measures.area_and_centre(&d.world_matrix(i));
                assert!(text.contains("centre (-5, 12, 0)"), "{text}");
            }
            let [line, _, note] = read(Document::from_json(&d.to_json()).unwrap(), i, m);
            // Slice4 on the forced mesh has a .001 uncertainty step on X.
            if forced && h == 100. {
                assert!(note.contains("centre (—, 12, 0)"), "{note}");
                continue;
            }
            if !note.contains(if w < 0.001 { "centre (-5, 12, 0)" } else { "centre (-4.999, 12, 0)" })
                || w < 0.0005 && !line.contains("— x")
            {
                bad.push(format!("{w} {line} {note}"));
            }
        }
    }
    verify(bad)
}

#[test]
fn mixed_centre_fits_slot() {
    use crate::*;
    use makepad_widgets::ui_checks::UiCheckTarget;
    let mut bad = vec![];
    for (axis, z, want) in [
        (Axis::X, 0., "(1000, —, —)"),
        (Axis::Z, 10000000., "(—, —, 10001000)"),
    ] {
        let (mut d, i) = loft([16., 24., 16.], true);
        let f = d.fillet(i, 1.5, vec![[0., 24., 8.]]).unwrap();
        let id = d
            .pattern(
                f,
                PatternKind::Linear {
                    axis,
                    spacing: 32.,
                    count: 40,
                },
            )
            .unwrap();
        d.set_whole_body(id, true);
        d.set_position(id, [0., 0., z]);
        let m = MeshEngine::mesh_only()
            .build(&d.tagged_solid_of(id).unwrap())
            .unwrap();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = d;
        app.s.set_input_rows(vec![id]);
        app.s.accept_body(id, Ok(m));
        app.refresh_panels(&mut cx);
        let mut target = UiCheckTarget::new(&mut cx);
        let body = app.ui.widget(&cx, ids!(body));
        for width in [483., 760., 1320.] {
            for _ in 0..3 {
                target.draw(&mut cx, &body, dvec2(width, 1050.));
            }
            let label = app.ui.label(&cx, ids!(mass_note));
            let slot = app.ui.widget(&cx, ids!(mass_note_slot)).area().rect(&cx);
            let rect = label.area().rect(&cx);
            let text = label.text();
            let inner = label.borrow().unwrap();
            let width_left = slot.pos.x + slot.size.x - rect.pos.x;
            let laid = inner.draw_text.layout(
                &mut cx,
                0.,
                0.,
                Some(rect.size.x as f32),
                true,
                Align::default(),
                &text,
            );
            let overwide = laid.rows.iter().any(|row| {
                (row.width_without_hanging_in_lpxs() * inner.draw_text.font_scale) as f64 > width_left + 0.01
            });
            if !label
                .text()
                .ends_with(&format!("centre {want} (approximate)"))
                || rect.size.y <= 0.
                || rect.pos.y + rect.size.y > slot.pos.y + slot.size.y + 0.01
                || overwide
            {
                bad.push(format!(
                    "{width}: {} {rect:?} inside {slot:?}",
                    label.text()
                ));
            }
        }
    }
    verify(bad)
}
