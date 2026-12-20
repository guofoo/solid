#[path = "support/display_final.rs"]
mod display_final;
use display_final::FinalSession;
use solid_engine::{
    Constraint, FacePick, Mesh, Plane3, ProjectedCurve, ProjectedEdge,
    RoundDistanceFrom, RoundMeasure, P2,
};
#[path = "old_files/mod.rs"]
mod old_files;
use solid_model::{Document, ItemId, Shape, ShapeKind};
use std::sync::Arc;

fn query(doc: &Document, sketch: ItemId, session: &mut FinalSession) -> Arc<Mesh> {
    session
        .build(
            doc.sketch_plane_query(sketch).unwrap(),
            &format!("sketch {sketch} plane query"),
        )
        .unwrap()
}

fn attach(doc: &mut Document, body: ItemId, mesh: &Mesh, pick: FacePick) -> ItemId {
    let face = mesh.face_at(pick.point, pick.normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let id = doc.add_sketch(plane);
    doc.attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    id
}

fn dimension(
    doc: &mut Document, sketch: ItemId, from: RoundDistanceFrom, edge: &ProjectedEdge,
) -> u32 {
    doc.edit_on_part(sketch, None, |doc| {
        let rim = doc.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        let c = doc.sketch_geometry(sketch).unwrap().dimension_to_round(from, rim, RoundMeasure::Centre)
            .expect("analytic centre distance");
        doc.sketch_constrain_dimension(sketch, c, None)
    }).unwrap()
}

fn xy(mesh: &Mesh, point: u32) -> P2 {
    assert!(mesh.sketch_error.is_none(), "{:?}", mesh.sketch_error);
    mesh.sketch_geometry.as_ref().unwrap().points.iter().find(|row| row.0 == point).unwrap().1
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

#[test]
fn the_hub_keyway_holds_its_nearest_side_clearance_through_resize_save_and_undo() {
    let source = include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub.solid");
    let mut doc = Document::from_json(source).unwrap();
    // The saved hub already has its final diameter 25. Start from the earlier
    // diameter 20 and the same 2.8 mm depth into the material.
    doc.sketch_set_dimension(1, 14, 10.).unwrap();
    doc.sketch_set_dimension(5, 12, 12.8).unwrap();
    assert!(doc.sketch_unconstrain(5, 12));
    let sketch = 5;
    let mut session = FinalSession::new();
    let mesh = query(&doc, sketch, &mut session);
    let rim = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Circle { radius, .. }) if (radius - 10.).abs() < 1e-6
    )).unwrap_or_else(|| panic!("missing bore rim: {:?}", mesh.sketch_edges));
    let gap = dimension(&mut doc, sketch, RoundDistanceFrom::Line(3), rim);
    assert_eq!(doc.sketch_round_measure(sketch, gap), Some(RoundMeasure::Centre));
    let label = doc.sketch_constraint_name(sketch, gap).unwrap();
    assert!(label.contains("the centre of the rim of Revolve 1's bore"), "{label}");
    let round = |v: f64| (v * 1e6).round() / 1e6;
    doc.sketch_set_round_measure(sketch, gap, RoundMeasure::Nearest, round).unwrap();
    let label = doc.sketch_constraint_name(sketch, gap).unwrap();
    assert!(label.contains("nearest side") && label.ends_with("2.8 mm"), "{label}");
    let before = doc.to_json();
    assert!(before.contains(r#""measure": "nearest_outside""#));
    near(xy(&query(&doc, sketch, &mut session), 3)[1], 12.8);
    doc.sketch_set_dimension(1, 14, 12.5).unwrap();
    let after = doc.to_json();
    near(xy(&query(&doc, sketch, &mut session), 3)[1], 15.3);
    near(xy(&query(&doc, sketch, &mut session), 3)[0], 3.);
    let rebuilt = session.build(doc.tagged_solid_of(7).unwrap(), "hub keyway body 7").unwrap();
    assert!(rebuilt.exact);
    let opened = Document::from_json(&after).unwrap();
    assert_eq!(opened.to_json(), after);
    near(xy(&query(&opened, sketch, &mut session), 3)[1], 15.3);
    assert!(doc.undo());
    assert_eq!(doc.to_json(), before);
    near(xy(&query(&doc, sketch, &mut session), 3)[1], 12.8);
    assert!(doc.redo());
    assert_eq!(doc.to_json(), after);
    near(xy(&query(&doc, sketch, &mut session), 3)[1], 15.3);
}

fn two_holes() -> (Document, ItemId, ItemId) {
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Box);
    d.set_shape(stock, Shape::Box { width: 80., height: 10., depth: 60. });
    let first = d.hole(stock, 10., None, FacePick { point: [6., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    let second = d.hole(first, 12., None, FacePick { point: [22., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    (d, first, second)
}

#[test]
fn the_far_rim_is_named_and_losing_it_keeps_the_sketch_where_it_was() {
    let (mut doc, first, second) = two_holes();
    let mut session = FinalSession::new();
    let body = session.build(doc.tagged_solid_of(second).unwrap(), "two holes stock").unwrap();
    let sketch = attach(&mut doc, second, &body, FacePick { point: [0., 5., 12.], normal: [0., 1., 0.] });
    let p = doc.sketch_add_point(sketch, [13., 0.], &[]).unwrap();
    let mesh = query(&doc, sketch, &mut session);
    let far = mesh.sketch_edges.iter().find(|e| !e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Circle { center, radius }) if (center[0] - 6.).abs() < 1e-6 && (radius - 5.).abs() < 1e-6
    )).unwrap();
    let label = dimension(&mut doc, sketch, RoundDistanceFrom::Point(p), far);
    let name = doc.sketch_constraint_name(sketch, label).unwrap();
    assert!(name.contains("the rim of Hole 1"), "{name}");
    doc.sketch_set_round_measure(sketch, label, RoundMeasure::Farthest, |v| v).unwrap();
    near(xy(&query(&doc, sketch, &mut session), p)[0], 13.);
    let authored = doc.sketch_geometry(sketch).unwrap();
    let rolled = doc.drawing_plane_in_history(sketch, &doc.rolled_back_rows(first)).unwrap();
    let rolled = session.build(rolled, "rolled drawing plane").unwrap();
    assert!(rolled.sketch_error.as_ref().unwrap().message.contains("the rim of Hole 1 is gone"));
    assert_eq!(doc.sketch_geometry(sketch).unwrap(), authored);
    assert!(doc.set_suppressed(first, true));
    let lost = query(&doc, sketch, &mut session);
    let reason = &lost.sketch_error.as_ref().unwrap().message;
    // The repair is named by the model, from where the sketch is (delete4, ruling 2).
    assert!(reason.contains("the rim of Hole 1 is gone") && lost.sketch_error.as_ref().unwrap().is_lost_curve(), "{reason}");
    assert_eq!(doc.sketch_geometry(sketch).unwrap(), authored);
    let data = doc.to_json();
    assert_eq!(Document::from_json(&data).unwrap().to_json(), data);
    assert!(doc.undo());
    near(xy(&query(&doc, sketch, &mut session), p)[0], 13.);
}

#[test]
fn the_named_rim_of_a_mirrored_hole_keeps_its_own_location() {
    let (mut doc, first, second) = two_holes();
    let mirror = doc.mirror(second, Plane3::Yz, -50., true).unwrap();
    let mut session = FinalSession::new();
    let body = session.build(doc.tagged_solid_of(mirror).unwrap(), "mirrored two holes").unwrap();
    assert!(body.exact);
    let face = body.face_names.iter().enumerate().find_map(|(index, name)| {
        let face = &body.face_info[index];
        (face.normal == Some([0., 1., 0.])
            && name.as_ref()?.faces.iter().any(|f| f.slots().contains(&(mirror, 1))))
            .then_some(face)
    }).expect("named top of the reflected copy");
    let sketch = attach(&mut doc, mirror, &body, FacePick { point: face.middle, normal: face.normal.unwrap() });
    let mesh = query(&doc, sketch, &mut session);
    let rim = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Circle { radius, .. }) if (radius - 5.).abs() < 1e-6
    ) && e.name.faces.iter().any(|f| f.slots().contains(&(mirror, 1)))).unwrap();
    let centre = rim.curve.unwrap().center().unwrap();
    let p = doc.sketch_add_point(sketch, [centre[0], centre[1] + 8.], &[]).unwrap();
    let gap = dimension(&mut doc, sketch, RoundDistanceFrom::Point(p), rim);
    doc.sketch_set_round_measure(sketch, gap, RoundMeasure::Nearest, |v| v).unwrap();
    let words = doc.sketch_constraint_name(sketch, gap).unwrap();
    assert!(words.contains("Hole 1") && words.contains("Mirror 1"), "{words}");
    assert!(doc.set_hole(first, 14., None));
    let moved = xy(&query(&doc, sketch, &mut session), p);
    near(moved[0], centre[0]);
    near(moved[1], centre[1] + 10.);
}

#[test]
fn an_older_version_cannot_read_the_new_relation() {
    let source = include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub.solid");
    let mut doc = Document::from_json(source).unwrap();
    // Version 35 and the original centre distance remain as authored. An old file (N-122):
    // opening settles its sketches by less than the tolerance (N-119), so its save is its own
    // text but for those numbers.
    let ((saved, moved), (stored, was)) = (old_files::split(&doc.to_json()), old_files::split(source));
    assert_eq!(saved, stored);
    assert!(moved.iter().all(|(k, v)| (v - was[k]).abs() < 1e-6));
    assert!(doc.sketch_unconstrain(5, 12));
    let mut session = FinalSession::new();
    let mesh = query(&doc, 5, &mut session);
    let rim = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Circle { radius, .. }) if (radius - 12.5).abs() < 1e-6
    )).unwrap();
    dimension(&mut doc, 5, RoundDistanceFrom::Line(3), rim);
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 39"));
    assert!(Document::from_json(&saved.replace("\"version\": 39", "\"version\": 38")).is_err());
}

#[test]
fn the_inside_clearance_to_a_fillet_arc_survives_a_new_radius() {
    let mut doc = Document::new();
    let base = doc.add(ShapeKind::Box);
    doc.set_shape(base, Shape::Box { width: 60., height: 10., depth: 40. });
    let fillet = doc.fillet(base, 3., vec![[30., 0., 20.]]).unwrap();
    let mut session = FinalSession::new();
    let body = session.build(doc.tagged_solid_of(fillet).unwrap(), "filleted base").unwrap();
    let sketch = attach(&mut doc, fillet, &body, FacePick { point: [0., 5., 0.], normal: [0., 1., 0.] });
    let mesh = query(&doc, sketch, &mut session);
    let arc = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Arc { .. }))).unwrap();
    let centre = arc.curve.unwrap().center().unwrap();
    let p = doc.sketch_add_point(sketch, [centre[0] + 1., centre[1]], &[]).unwrap();
    let label = dimension(&mut doc, sketch, RoundDistanceFrom::Point(p), arc);
    doc.sketch_set_round_measure(sketch, label, RoundMeasure::Nearest, |v| v).unwrap();
    let nearest = doc.sketch_geometry(sketch).unwrap().constraints.into_iter().find(|r| r.0 == label).unwrap().1;
    let Constraint::DistanceToRound(spec, value) = nearest else { panic!("{nearest:?}"); };
    assert!(spec.inside);
    near(value, 2.);
    assert!(doc.set_fillet(fillet, 5.));
    let changed = query(&doc, sketch, &mut session);
    let g = changed.sketch_geometry.as_ref().expect("fillet arc still resolves");
    let [point, witness] = g.round_distance_witnesses(spec).unwrap();
    near((point[0] - witness[0]).hypot(point[1] - witness[1]), 2.);
    doc.sketch_set_round_measure(sketch, label, RoundMeasure::Farthest, |v| v).unwrap();
    assert_eq!(doc.sketch_round_measure(sketch, label), Some(RoundMeasure::Farthest));
}

// A converted rim occupies slot 1, alongside the still-live sketch support.
// Both the dimension label and the rebuild error use round_edge_description.
#[test]
fn a_dimension_to_a_removed_copy_keeps_the_picked_rim() {
    use solid_model::{Axis, PatternKind};
    let mut faults = vec![];
    let mut cells = 0;
    for state in ["current", "old", "renamed"] {
        let (mut doc, first, second) = two_holes();
        assert!(doc.release(second));
        let row = doc.pattern(first, PatternKind::Linear { axis: Axis::X, spacing: 16., count: 2 }).unwrap();
        let mut session = FinalSession::new();
        let body = session.build(doc.tagged_solid_of(row).unwrap(), "patterned hole stock").unwrap();
        let top = doc.item(first).unwrap().position[1] + 5.;
        let sketch = attach(&mut doc, row, &body, FacePick { point: [0., top, 12.], normal: [0., 1., 0.] });
        let p = doc.sketch_add_point(sketch, [13., 0.], &[]).unwrap();
        let mesh = query(&doc, sketch, &mut session);
        let rim = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
            Some(ProjectedCurve::Circle { center, .. }) if (center[0] - 22.).abs() < 1e-6
        )).unwrap();
        let id = dimension(&mut doc, sketch, RoundDistanceFrom::Point(p), rim);
        if state == "old" {
            let mut names = doc.item(sketch).unwrap().pick_names.clone();
            names[1].as_mut().unwrap().description = "the rim of Hole 1, copy 202 of Linear Pattern 1".into();
            doc.set_pick_names(sketch, names);
        }
        let label = if state == "renamed" {
            doc.rename_row(row, "Locating lugs").unwrap();
            "Locating lugs"
        } else { "Linear Pattern 1" };
        let before = doc.to_json();
        let live = format!("the rim of Hole 1, copy 2 of {label}");
        let kept = "the rim of Hole 1";
        for stage in ["standing", "removed", "undo", "redo", "reopened"] {
            match stage {
                "standing" => (),
                "removed" => assert!(doc.release(row)),
                "undo" => { assert!(doc.undo()); assert_eq!(doc.to_json(), before); }
                "redo" => assert!(doc.redo()),
                "reopened" => doc = Document::from_json(&doc.to_json()).unwrap(),
                _ => unreachable!(),
            }
            let standing = matches!(stage, "standing" | "undo");
            let text = doc.sketch_constraint_name(sketch, id).unwrap();
            let why = query(&doc, sketch, &mut session).sketch_error.as_ref().map(|e| e.message.clone()).unwrap_or_default();
            cells += 2;
            let want = if standing { &live } else { kept };
            let expected = format!("Distance Point 1 to the centre of {want} = 9 mm");
            let notice = if standing { String::new() } else { format!("Sketch 1: {kept} is gone.") };
            if text != expected { faults.push(format!("{state}, {stage}: {text:?}, expected {expected:?}")); }
            if why != notice { faults.push(format!("{state}, {stage}: {why:?}, expected {notice:?}")); }
        }
    }
    assert_eq!(cells, 30);
    assert!(faults.is_empty(), "{} of {cells} cells say otherwise:\n{}", faults.len(), faults.join("\n"));
}
