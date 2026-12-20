//! Measure material, not just the name or the volume. Main can make a
//! perfectly good 2 mm³ extrusion on the opposite side of the plate.
use solid_engine::{Mesh, MeshEngine, Outline, Plane, Plane3, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, sync::Arc};

fn mesh(doc: &Document, root: ItemId) -> Arc<Mesh> {
    let history = doc
        .build_history(root, &mut MeshEngine::new(), &|| false)
        .unwrap();
    for (id, row) in &history.rows {
        assert!(row.failure.is_none(), "row {id} failed: {:?}", row.reason());
    }
    let m = history.rows[&root].mesh.clone().unwrap();
    assert!(m.exact);
    m
}

fn material(doc: &Document, body: ItemId, root: ItemId, volume: f64, delta: f64, expected: P3) {
    let before = mesh(doc, body);
    let after = mesh(doc, root);
    assert!(
        (after.volume - volume).abs() < 1e-5,
        "volume {} expected {volume}",
        after.volume
    );
    let dv = after.volume - before.volume;
    assert!((dv - delta).abs() < 1e-5, "material {dv} expected {delta}");
    let at =
        [0, 1, 2].map(|i| (after.volume * after.centre[i] - before.volume * before.centre[i]) / dv);
    assert!(
        (0..3).all(|i| (at[i] - expected[i]).abs() < 0.001),
        "material at {at:?}, expected {expected:?}"
    );
}

fn square(doc: &mut Document, body: ItemId, p: P3, size: f64, height: f64) -> ItemId {
    let m = mesh(doc, body);
    let face = m.face_at(p, [0., 0., 1.]).unwrap();
    let (name, grid, plane) = m.sketch_support(face as usize).unwrap();
    let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let (u, v, _) = frame.axes();
    let center = [u, v].map(|a| (0..3).map(|i| a[i] * (p[i] - frame.position[i])).sum());
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(
        sketch,
        body,
        name,
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    doc.try_sketch_add(
        sketch,
        Outline::Rect {
            center,
            size: [size; 2],
        },
    )
    .unwrap();
    doc.extrude_on_body(CombineMode::Union, body, sketch, height)
        .unwrap()
        .0
}

fn boss() -> (Document, ItemId) {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(
        s,
        Outline::Rect {
            center: [0.; 2],
            size: [100.; 2],
        },
    )
    .unwrap();
    let base = doc.extrude(s, 10.).unwrap();
    let b = square(&mut doc, base, [-20., -15., 10.], 10., 10.);
    (doc, b)
}

fn mirrored(keep: bool) -> (Document, ItemId, ItemId) {
    let (mut doc, b) = boss();
    let mirror = doc
        .mirror_with_mode(b, Plane3::Yz, 0., keep, false)
        .unwrap();
    let root = square(&mut doc, mirror, [20., -15., 20.], 1., 2.);
    (doc, mirror, root)
}

fn toggle(keep: bool) {
    let (doc, mirror, root) = mirrored(keep);
    let text = doc.to_json();
    let mut reopened = Document::from_json(&text).unwrap();
    assert_eq!(reopened.to_json(), text);
    for next in [!keep, keep] {
        assert!(reopened.set_mirror(mirror, Plane3::Yz, 0., next));
        material(
            &reopened,
            mirror,
            root,
            if next { 102002. } else { 101002. },
            2.,
            [20., -15., 21.],
        );
    }
    assert_eq!(reopened.to_json(), text);
}

#[test]
fn unticking_keep_leaves_the_new_extrusion_on_the_copy() {
    toggle(true)
}
#[test]
fn ticking_keep_leaves_the_new_extrusion_on_the_copy() {
    toggle(false)
}

#[test]
fn the_new_extrusion_follows_the_repeat() {
    let (mut doc, mirror, root) = mirrored(true);
    assert!(doc.set_mirror(mirror, Plane3::Yz, 1., true));
    material(&doc, mirror, root, 102002., 2., [22., -15., 21.]);
    let (mut doc, b) = boss();
    let pat = |spacing| PatternKind::Linear {
        axis: Axis::X,
        spacing,
        count: 3,
    };
    let repeat = doc.pattern(b, pat(20.)).unwrap();
    if doc.item(repeat).unwrap().kind.whole_body() == Some(true) {
        assert!(doc.set_whole_body(repeat, false));
    }
    let root = square(&mut doc, repeat, [20., -15., 20.], 1., 2.);
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    assert!(doc.set_pattern(repeat, pat(21.)));
    material(&doc, repeat, root, 103002., 2., [22., -15., 21.]);
}

#[test]
fn legacy_main_documents_keep_their_open_and_toggle_results() {
    // Saved by main before version 46. The two bosses jump, while the
    // mirrored drill floor uses its unreflected maker even with Keep off.
    for (file, keep, drill) in [
        (include_str!("copy_frames/drill.solid"), false, true),
        (
            include_str!("copy_frames/boss-keep-true.solid"),
            true,
            false,
        ),
        (
            include_str!("copy_frames/boss-keep-false.solid"),
            false,
            false,
        ),
    ] {
        let mut doc = Document::from_json(file).unwrap();
        for changed in [false, true] {
            let on = keep ^ changed;
            if changed {
                assert!(doc.set_mirror(if drill { 4 } else { 6 }, Plane3::Yz, 0., on));
            }
            if drill {
                let volume = 200000. - 200. * PI * if on { 2. } else { 1. } - 2.;
                material(&doc, 4, 7, volume, -2., [20., -15., 11.]);
            } else {
                let at = if changed {
                    [-20., 15., 21.]
                } else {
                    [20., -15., 21.]
                };
                material(&doc, 6, 9, if on { 102002. } else { 101002. }, 2., at);
            }
            if !changed {
                assert_eq!(doc.to_json(), file);
            }
            assert!(!doc.to_json().contains("fixed_to"));
        }
    }
}

#[test]
fn the_mark_belongs_to_the_picked_copy_even_in_a_duplicate() {
    let (mut doc, mirror, root) = mirrored(true);
    let text = doc.to_json();
    let mark = format!(r#""fixed_to":[{mirror}]"#);
    assert!(text.contains(&mark) && text.contains(r#""version": 46"#));
    // A damaged face name invokes the existing saved-plane recovery with a notice.
    for bad in [r#""fixed_to":[]"#, r#""fixed_to":[1]"#] {
        let damaged = Document::from_json(&text.replace(&mark, bad)).unwrap();
        assert!(damaged
            .open_notes()
            .iter()
            .any(|s| s.contains("uses its saved plane")));
    }
    let copy = doc.duplicate(&[root])[0];
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    let names: Vec<_> = reopened
        .items()
        .iter()
        .flat_map(|i| i.pick_names.iter().flatten())
        .filter(|n| !n.fixed_to.is_empty())
        .collect();
    assert_eq!(names.len(), 2);
    assert_ne!(names[0].fixed_to, names[1].fixed_to);
    assert!((mesh(&reopened, copy).volume - 102002.).abs() < 1e-5);
}

#[test]
fn a_point_and_a_repeat_can_both_name_a_drill_floor() {
    let mut doc = Document::new();
    let base = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(
        base,
        Outline::Rect {
            center: [0.; 2],
            size: [100.; 2],
        },
    )
    .unwrap();
    let body = doc.extrude(base, 20.).unwrap();
    let points = doc
        .add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3])
        .unwrap();
    for y in [-15., 15.] {
        doc.sketch_add_point(points, [-20., y], &[]).unwrap();
    }
    let holes = doc
        .hole_at_sketch_points(body, points, Default::default(), 10., Some(8.))
        .unwrap();
    let floor = |mesh: &Mesh, x| {
        let face = mesh.face_at([x, -15., 12.], [0., 0., 1.]).unwrap();
        mesh.sketch_support(face as usize).unwrap().0
    };
    let name = floor(&mesh(&doc, holes), -20.);
    assert!(name.fixed_to.is_empty());
    let mirror = doc
        .mirror_with_mode(holes, Plane3::Yz, 0., false, false)
        .unwrap();
    let name = floor(&mesh(&doc, mirror), 20.);
    let slots = name.faces[0].slots();
    assert!(slots.iter().any(|&(item, _)| item == holes), "{slots:?}");
    assert_eq!(name.fixed_to, [mirror]);
    let root = square(&mut doc, mirror, [20., -15., 12.], 1., 2.);
    let damaged = doc.to_json().replace(
        &format!(r#""fixed_to":[{mirror}]"#),
        &format!(r#""fixed_to":[{holes}, {mirror}]"#),
    );
    let recovered = Document::from_json(&damaged).unwrap();
    assert_eq!(
        recovered.open_notes(),
        ["Sketch 3 uses its saved plane because its face name could not be read"]
    );
    assert!(doc.set_mirror(mirror, Plane3::Yz, 1., true));
    material(
        &doc,
        mirror,
        root,
        200002. - 800. * PI,
        2.,
        [22., -15., 13.],
    );
}

#[test]
fn the_angular_zero_of_a_radial_hole_stays_on_the_copy() {
    use solid_engine::{MeshHit, MeshPart};
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(
        s,
        Outline::Circle {
            center: [-20., 0.],
            radius: 6.,
        },
    )
    .unwrap();
    let body = doc.extrude(s, 20.).unwrap();
    let m = doc
        .mirror_with_mode(body, Plane3::Yz, 0., true, true)
        .unwrap();
    let base = mesh(&doc, m);
    let point = [26., 0., 10.];
    let normal = [1., 0., 0.];
    let part = MeshPart::Face(base.face_at(point, normal).unwrap());
    let pick = base
        .cylinder_hole_pick(MeshHit {
            part,
            point,
            normal,
        })
        .unwrap()
        .unwrap();
    let root = doc.hole_on_cylinder(m, pick, 2.).unwrap();
    assert!(doc.set_hole(root, 2., Some(3.)));
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    assert!(doc.set_mirror(m, Plane3::Yz, 0., false));
    // Integrate the chord 2 sqrt(1-y²) times depth sqrt(36-y²)-3, -1 ≤ y ≤ 1.
    let removed = 9.359099;
    material(
        &doc,
        m,
        root,
        720. * PI - removed,
        -removed,
        [24.48962, 0., 10.],
    );
}

#[test]
fn a_nested_copy_moves_in_recipe_order() {
    // Translate -20 to -5, reflect across X = 10 to 25. Shortening the
    // translation by 2 moves the outer image right by 2.
    let (mut doc, b) = boss();
    let pat = |spacing| PatternKind::Linear {
        axis: Axis::X,
        spacing,
        count: 2,
    };
    let inner = doc.pattern(b, pat(15.)).unwrap();
    let outer = doc
        .mirror_with_mode(inner, Plane3::Yz, 10., true, false)
        .unwrap();
    let root = square(&mut doc, outer, [25., -15., 20.], 1., 2.);
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    assert!(doc.set_pattern(inner, pat(13.)));
    material(&doc, outer, root, 104002., 2., [27., -15., 21.]);
    assert!(doc.set_mirror(outer, Plane3::Yz, 10., false));
    material(&doc, outer, root, 102002., 2., [27., -15., 21.]);
}

#[test]
fn the_hole_anchor_uses_the_resolved_face_mirror() {
    use solid_engine::FacePick;
    let (mut doc, b) = boss();
    let seed = mesh(&doc, b);
    let side = seed.face_at([-15., -15., 15.], [1., 0., 0.]).unwrap();
    let mirror = doc
        .mirror_on_face(b, seed.face_name(side as usize).unwrap().clone())
        .unwrap();
    assert!(doc.set_mirror(mirror, Plane3::Yz, 15., true));
    let base = mesh(&doc, mirror);
    let at = FacePick {
        point: [21., -15., 20.],
        normal: [0., 0., 1.],
    };
    let face = base.face_at(at.point, at.normal).unwrap();
    let (entry, name) = base
        .anchored_hole_entry(base.face_name(face as usize).unwrap(), at)
        .unwrap();
    let root = doc.hole(mirror, 2., Some(2.), entry).unwrap();
    doc.set_pick_names(root, vec![Some(name)]);
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    assert!(doc.set_mirror(mirror, Plane3::Yz, 16., false));
    material(
        &doc,
        mirror,
        root,
        101000. - 2. * PI,
        -2. * PI,
        [23., -15., 19.],
    );
}

fn attach(doc: &mut Document, body: ItemId, sketch: ItemId, at: P3) {
    let m = mesh(doc, body);
    let i = m.face_at(at, [0., 0., 1.]).unwrap();
    let (name, grid, plane) = m.sketch_support(i as usize).unwrap();
    let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    doc.attach_sketch(
        sketch,
        body,
        name,
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
}

#[test]
fn removing_the_last_copy_reference_restores_the_old_file_bytes() {
    let old = include_str!("copy_frames/boss-keep-true.solid");
    let mut control = Document::from_json(old).unwrap();
    let mut updated = Document::from_json(old).unwrap();
    attach(&mut updated, 6, 7, [20., -15., 20.]);
    assert!(updated.to_json().contains(r#""version": 46,"#));
    for doc in [&mut control, &mut updated] {
        attach(doc, 6, 7, [-20., -15., 20.]);
    }
    let bytes = updated.to_json();
    assert!(bytes.contains(r#""version": 16,"#) && !bytes.contains("fixed_to"));
    assert_eq!(bytes, control.to_json());

    // A new Hole on the copy versus a hole made without a captured name.
    // Delete the Hole on both sides so next_id and the surviving tree agree.
    let (mut seed, b) = boss();
    let r = seed
        .mirror_with_mode(b, Plane3::Yz, 0., true, false)
        .unwrap();
    let make = |named| {
        let mut d = Document::from_json(&seed.to_json()).unwrap();
        let m = mesh(&d, r);
        let at = solid_engine::FacePick {
            point: [20., -15., 20.],
            normal: [0., 0., 1.],
        };
        let f = m.face_at(at.point, at.normal).unwrap();
        let h = d.hole(r, 2., Some(2.), at).unwrap();
        if named {
            let (_, n) = m
                .anchored_hole_entry(m.face_name(f as usize).unwrap(), at)
                .unwrap();
            d.set_pick_names(h, vec![Some(n)]);
            assert!(d.to_json().contains(r#""version": 46,"#));
        }
        assert!(d.release(h));
        d.to_json()
    };
    let bytes = make(true);
    assert_eq!(bytes, make(false));
    assert!(!bytes.contains("fixed_to") && bytes.contains(r#""version": 16,"#));
}

#[test]
fn damaged_copy_marks_report_an_unreadable_name() {
    use solid_model::{PlaneFace, PlaneSupport, ReferencePlane};
    let (mut seed, b) = boss();
    let inner = seed
        .pattern(
            b,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 15.,
                count: 2,
            },
        )
        .unwrap();
    let outer = seed
        .mirror_with_mode(inner, Plane3::Yz, 10., true, false)
        .unwrap();
    let p = [25., -15., 20.];
    let m = mesh(&seed, outer);
    let face = m.face_at(p, [0., 0., 1.]).unwrap() as usize;
    let mark = format!(r#""fixed_to":[{inner}, {outer}]"#);
    for row in ["Sketch", "Hole", "Plane"] {
        let mut doc = Document::from_json(&seed.to_json()).unwrap();
        let (n, grid, plane) = m.sketch_support(face).unwrap();
        let root = match row {
            "Sketch" => square(&mut doc, outer, p, 1., 2.),
            "Hole" => {
                let at = solid_engine::FacePick {
                    point: p,
                    normal: [0., 0., 1.],
                };
                let (_, name) = m
                    .anchored_hole_entry(m.face_name(face).unwrap(), at)
                    .unwrap();
                let h = doc.hole(outer, 2., Some(2.), at).unwrap();
                doc.set_pick_names(h, vec![Some(name)]);
                h
            }
            _ => doc
                .add_reference_plane(
                    ReferencePlane {
                        support: PlaneSupport::Face(PlaneFace {
                            target: outer,
                            grid,
                            plane,
                        }),
                        offset: 3.,
                    },
                    vec![n],
                )
                .unwrap(),
        };
        let text = doc.to_json();
        assert!(text.contains(&mark));
        let reversed = text.replace(&mark, &format!(r#""fixed_to":[{outer}, {inner}]"#));
        let good = Document::from_json(&reversed).unwrap();
        assert!(good.open_notes().is_empty());
        assert_eq!(good.to_json(), reversed);
        for bad in [
            "[6]", "[7]", "[1,6,7]", "[]", "[1]", "[999]", "[6,6]", "[6,7,7]", r#"["6"]"#, "[-1]",
            "[6.5]", "{}", "null", "v45",
        ] {
            let damaged = if bad == "v45" {
                text.replace(r#""version": 46"#, r#""version": 45"#)
            } else {
                text.replace(&mark, &format!(r#""fixed_to":{bad}"#))
            };
            let result = Document::from_json(&damaged);
            if row == "Plane" {
                let refusal = format!(
                    "This Solid document is damaged: item {root} needs a name for each of its plane faces."
                );
                assert_eq!(result.err(), Some(refusal), "{bad}");
            } else {
                let opened = result.unwrap();
                let notice = if row == "Sketch" {
                    "Sketch 3 uses its saved plane because its face name could not be read"
                } else {
                    "Hole 1 uses its stored point for a pick whose name could not be read"
                };
                assert_eq!(opened.open_notes(), [notice], "{row} {bad}");
                assert!(!opened.to_json().contains("fixed_to"));
                if row == "Sketch" {
                    material(&opened, outer, root, 104002., 2., [25., -15., 21.])
                } else {
                    material(
                        &opened,
                        outer,
                        root,
                        104000. - 2. * PI,
                        -2. * PI,
                        [25., -15., 19.],
                    )
                }
            }
        }
    }
}

// Exercise a repeat beneath a later feature. Resolution lowers SketchHoles
// to Holes and ExtrudeUntil to Boolean before the final mesh is named.
#[test]
fn the_copy_grid_reaches_through_later_features() {
    let (mut seed, b) = boss();
    let mirror = seed
        .mirror_with_mode(b, Plane3::Yz, 0., true, false)
        .unwrap();
    for kind in [
        "Hole",
        "SketchHoles",
        "ExtrudeUntil",
        "Chamfer",
        "Fillet",
        "Shell",
    ] {
        let mut doc = Document::from_json(&seed.to_json()).unwrap();
        let body = match kind {
            "Hole" => doc
                .hole(
                    mirror,
                    3.,
                    Some(3.),
                    solid_engine::FacePick {
                        point: [0., 25., 10.],
                        normal: [0., 0., 1.],
                    },
                )
                .unwrap(),
            "SketchHoles" => {
                let s = doc
                    .add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3])
                    .unwrap();
                for x in [0., 10.] {
                    doc.sketch_add_point(s, [x, 25.], &[]).unwrap();
                }
                doc.hole_at_sketch_points(mirror, s, Default::default(), 3., Some(3.))
                    .unwrap()
            }
            "ExtrudeUntil" => {
                let s = doc
                    .add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3])
                    .unwrap();
                doc.try_sketch_add(
                    s,
                    Outline::Rect {
                        center: [0., 25.],
                        size: [4.; 2],
                    },
                )
                .unwrap();
                let cut = doc
                    .extrude_on_body(CombineMode::Cut, mirror, s, -3.)
                    .unwrap()
                    .0;
                doc.set_extrusion_end(cut, solid_model::ExtrusionEnd::ThroughAll, None)
                    .unwrap();
                cut
            }
            "Chamfer" => doc.chamfer(mirror, 1., vec![[50., 50., 5.]]).unwrap(),
            "Fillet" => doc.fillet(mirror, 1., vec![[50., 50., 5.]]).unwrap(),
            "Shell" => doc
                .shell(
                    mirror,
                    2.5,
                    Some(solid_engine::FacePick {
                        point: [0.; 3],
                        normal: [0., 0., -1.],
                    }),
                )
                .unwrap(),
            _ => unreachable!(),
        };
        let expected = match kind {
            "Hole" => 101000. - 6.75 * PI,
            "SketchHoles" => 101000. - 13.5 * PI,
            "ExtrudeUntil" => 101000. - 160.,
            "Chamfer" => 101000. - 5.,
            "Fillet" => 101000. - 10. * (1. - PI / 4.),
            "Shell" => 101000. - 95. * 95. * 7.5 - 5. * 5. * 10.,
            _ => unreachable!(),
        };
        let root = square(&mut doc, body, [20., -15., 20.], 1., 2.);
        assert!(
            doc.to_json().contains("fixed_to"),
            "{kind} lost the repeat path"
        );
        assert!(doc.set_mirror(mirror, Plane3::Yz, 1., false));
        material(&doc, body, root, expected + 2., 2., [22., -15., 21.]);
    }
}
