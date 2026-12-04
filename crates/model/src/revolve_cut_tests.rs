//! Revolve Cut (decision N-093): a closed profile turned about an axis and removed from the
//! part that Extrude Cut would cut for the same sketch. Every volume is checked against a
//! formula, on the exact body.
use crate::*;
use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment};
use std::f64::consts::PI;

/// The designer's shaft of the seventh by-hand session before its groove: Revolve 1 and its
/// Chamfer, with the groove's section (Sketch 2) drawn and not yet used.
const SHAFT: &str = include_str!("../../../demos/fixtures/v034-shaft.solid");

fn exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> f64 {
    let mesh = engine.build(&doc.solid_of(id).unwrap()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh.volume
}

fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-6 * b.abs().max(1.) }

fn root(doc: &Document) -> ItemId {
    let roots: Vec<_> = doc.roots().into_iter().filter(|i| i.is_body()).map(|i| i.id).collect();
    assert_eq!(roots.len(), 1, "one part");
    roots[0]
}

fn revolve_cut(doc: &mut Document, sketch: ItemId, axis: RevolveAxis, engine: &mut MeshEngine) -> Result<(ItemId, ItemId), String> {
    let draft = doc.draft_automatic_cut(sketch, None)?.with_turn(axis, 360.)?;
    let edit = draft.build(engine, &|| false).map_err(|e| e.message)?;
    assert!(edit.mesh().exact);
    doc.commit_extrusion(edit)
}

/// A solid shaft of radius 10 from x = -50 to 55 on the sketch's Horizontal axis.
fn shaft(doc: &mut Document) -> ItemId {
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Rect { center: [2.5, 5.], size: [105., 10.] }).unwrap();
    doc.revolve_on(sketch, RevolveAxis::Horizontal, 360.).unwrap()
}

fn groove_sketch(doc: &mut Document, outline: Outline) -> ItemId {
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, outline).unwrap();
    sketch
}

#[test]
fn the_designers_groove_removes_pi_times_r_squared_difference_times_width_and_follows_its_bottom() {
    let mut doc = Document::from_json(SHAFT).unwrap();
    let mut engine = MeshEngine::new();
    let part = root(&doc);
    // pi (R^2 - r^2) w for the journal of 20, the groove 1.5 wide and 18 at its bottom.
    let before = exact(&mut engine, &doc, part);
    assert_eq!(format!("{before:.3}"), "60879.877");
    let sketch = doc.items().iter().find(|i| i.name == "Sketch 2").unwrap().id;
    let (cut, tool) = revolve_cut(&mut doc, sketch, RevolveAxis::Horizontal, &mut engine).unwrap();
    assert_eq!(doc.item(cut).unwrap().name, "Cut 1");
    assert!(matches!(doc.item(tool).unwrap().kind, Kind::Revolve { angle: 360., .. }));
    assert_eq!(doc.revolve_feature_inputs(cut), Some((part, tool)));
    let after = exact(&mut engine, &doc, root(&doc));
    assert!(close(before - after, PI * (100. - 81.) * 1.5), "{}", before - after);
    assert_eq!(format!("{after:.3}"), "60790.341");
    // The groove's bottom diameter changed from 18 to 17 by its dimension: the volume follows.
    let bottom = doc.item(sketch).unwrap().sketch().unwrap().constraints.iter()
        .find(|(_, c)| matches!(c, solid_engine::Constraint::DistanceToLine(_, _, d) if *d == 9.)).map(|(k, _)| *k).unwrap();
    doc.sketch_set_dimension(sketch, bottom, 8.5).unwrap();
    let deeper = exact(&mut engine, &doc, root(&doc));
    assert!(close(before - deeper, PI * (100. - 72.25) * 1.5), "{}", before - deeper);
    // A file saved and opened builds the same part.
    let text = doc.to_json();
    let opened = Document::from_json(&text).unwrap();
    assert_eq!(opened.to_json(), text);
    assert_eq!(exact(&mut engine, &opened, root(&opened)), deeper);
    // One Undo takes the dimension back, another the whole Revolve Cut.
    assert!(doc.undo());
    assert!(doc.undo());
    assert!(doc.item(cut).is_none() && doc.item(tool).is_none());
    assert!(close(exact(&mut engine, &doc, root(&doc)), before));
}

#[test]
fn v_round_partial_and_stepped_bore_grooves_remove_their_formulas() {
    let mut engine = MeshEngine::new();
    let full = PI * 100. * 105.;
    // A V: a triangle 2 wide and 2 deep, by Pappus 2 pi ybar A with ybar = 28/3, A = 2.
    let v = Outline::Path { start: [-1., 11.], segments: vec![
        Segment::Line { to: [1., 11.] }, Segment::Line { to: [1., 10.] }, Segment::Line { to: [0., 8.] }, Segment::Line { to: [-1., 10.] },
    ] };
    // A round bottom: a half disc of radius 1 under the surface, half a torus: pi^2 (10 - 4/(3 pi)).
    let round = Outline::Path { start: [9., 11.], segments: vec![
        Segment::Line { to: [9., 10.] }, Segment::Arc { through: [10., 9.], to: [11., 10.] }, Segment::Line { to: [11., 11.] },
    ] };
    // A bore opened from the end at x = 55: 6 across for 10 deep, then 8 across for 5.
    let bore = Outline::Path { start: [45., 0.], segments: vec![
        Segment::Line { to: [56., 0.] }, Segment::Line { to: [56., 4.] }, Segment::Line { to: [50., 4.] },
        Segment::Line { to: [50., 3.] }, Segment::Line { to: [45., 3.] },
    ] };
    let square = Outline::Rect { center: [20.75, 10.], size: [1.5, 2.] };
    for (name, outline, angle, removed) in [
        ("V", v, 360., 2. * PI * 28. / 3. * 2.),
        ("round", round, 360., PI * PI * (10. - 4. / (3. * PI))),
        ("quarter", square, 90., PI * 19. * 1.5 / 4.),
        ("bore", bore, 360., PI * 9. * 10. + PI * 7. * 5.),
    ] {
        let mut doc = Document::new();
        shaft(&mut doc);
        let sketch = groove_sketch(&mut doc, outline);
        let (cut, tool) = revolve_cut(&mut doc, sketch, RevolveAxis::Horizontal, &mut engine).unwrap();
        if angle != 360. { assert!(doc.set_revolve(tool, angle)); }
        let after = exact(&mut engine, &doc, cut);
        assert!(close(full - after, removed), "{name}: removed {} for {removed}", full - after);
    }
}

#[test]
fn a_groove_about_a_centreline_away_from_the_origin_and_on_one_of_two_parts() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    // A shaft about a centreline 30 above the origin, and a second shaft on the Horizontal axis.
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Rect { center: [0., 35.], size: [60., 10.] }).unwrap();
    let line = doc.sketch_add_curve(sketch, LooseCurve::Line { a: SketchPoint::At([-40., 30.]), b: SketchPoint::At([40., 30.]) }).unwrap();
    let high = doc.revolve_on(sketch, RevolveAxis::Line(line), 360.).unwrap();
    let low = shaft(&mut doc);
    let groove = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(groove, Outline::Rect { center: [0.75, 40.], size: [1.5, 2.] }).unwrap();
    let axis = doc.sketch_add_curve(groove, LooseCurve::Line { a: SketchPoint::At([-40., 30.]), b: SketchPoint::At([40., 30.]) }).unwrap();
    let before = exact(&mut engine, &doc, high);
    // Extrude Cut's rule: the one part the cut meets is the part cut.
    let (cut, _) = revolve_cut(&mut doc, groove, RevolveAxis::Line(axis), &mut engine).unwrap();
    assert_eq!(doc.inputs_of(cut)[0].id, high);
    assert!(close(before - exact(&mut engine, &doc, cut), PI * 19. * 1.5));
    assert!(doc.parent_of(low).is_none());

    // A groove on the common axis that meets both parts is refused in Extrude Cut's words.
    let mut doc = Document::new();
    shaft(&mut doc);
    let other = shaft(&mut doc);
    doc.set_position(other, [200., 0., 0.]);
    let both = groove_sketch(&mut doc, Outline::Rect { center: [100., 10.], size: [300., 2.] });
    let before = doc.to_json();
    let refused = revolve_cut(&mut doc, both, RevolveAxis::Horizontal, &mut engine).unwrap_err();
    assert!(refused.starts_with("The cut meets Part 1, Part 2. Shift-select the part to cut and press Revolve Cut again."), "{refused}");
    assert_eq!(doc.to_json(), before);
}

#[test]
fn what_revolve_cut_refuses_changes_nothing() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    shaft(&mut doc);
    // Across its axis: Revolve's words.
    let across = groove_sketch(&mut doc, Outline::Rect { center: [0., 0.], size: [2., 4.] });
    let before = doc.to_json();
    let refused = doc.draft_automatic_cut(across, None).unwrap().with_turn(RevolveAxis::Horizontal, 360.).err().unwrap();
    assert_eq!(refused, "The whole profile must lie on one side of the revolve axis.");
    // Off the part: the cut removes nothing, and nothing is made.
    let off = groove_sketch(&mut doc, Outline::Rect { center: [200., 10.], size: [2., 4.] });
    let before_off = doc.to_json();
    let refused = revolve_cut(&mut doc, off, RevolveAxis::Horizontal, &mut engine).unwrap_err();
    assert!(refused.starts_with("The cut removes no material"), "{refused}");
    assert_eq!(doc.to_json(), before_off);
    assert_ne!(before, before_off);
}

#[test]
fn a_groove_moved_off_the_part_passes_the_shaft_on() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let part = shaft(&mut doc);
    let full = exact(&mut engine, &doc, part);
    let sketch = groove_sketch(&mut doc, Outline::Rect { center: [0., 10.], size: [1.5, 2.] });
    let (cut, _) = revolve_cut(&mut doc, sketch, RevolveAxis::Horizontal, &mut engine).unwrap();
    // Moved past the end of the shaft, the groove removes nothing: the body is the shaft's,
    // and the build says so, as for an Extrude Cut (the window's notice reads it).
    doc.set_position(sketch, [100., 0., 0.]);
    let mesh = engine.build(&doc.solid_of(cut).unwrap()).unwrap();
    assert!(mesh.exact && close(mesh.volume, full));
    assert_eq!(mesh.combination.unwrap().unchanged_tool, Some(0));
}


#[test]
fn a_groove_repeats_as_a_cut_three_at_a_pitch_of_four_and_mirrored() {
    let mut engine = MeshEngine::new();
    let full = PI * 100. * 105.;
    let groove = PI * 19. * 1.5;
    let mut doc = Document::new();
    shaft(&mut doc);
    let sketch = groove_sketch(&mut doc, Outline::Rect { center: [-44.25, 10.], size: [1.5, 2.] });
    let (cut, _) = revolve_cut(&mut doc, sketch, RevolveAxis::Horizontal, &mut engine).unwrap();
    // A Cut repeats as a feature by default, as an Extrude Cut does.
    let row = doc.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 4., count: 3 }).unwrap();
    assert_eq!(doc.item(row).unwrap().kind.whole_body(), Some(false));
    let three = exact(&mut engine, &doc, row);
    assert!(close(full - three, 3. * groove), "{}", full - three);
    // Mirrored across Right, the row of three is cut near the other end as well.
    let mirror = doc.mirror_with_mode(row, Plane3::Yz, 0., true, false).unwrap();
    let six = exact(&mut engine, &doc, mirror);
    assert!(close(full - six, 6. * groove), "{}", full - six);
    let text = doc.to_json();
    assert_eq!(exact(&mut engine, &Document::from_json(&text).unwrap(), mirror), six);
}


/// The `next_ids` the file writes for a sketch: what its id allocators hand out next.
fn saved_ids(doc: &Document, sketch: ItemId) -> String {
    let text = doc.to_json();
    let name = &doc.item(sketch).unwrap().name;
    let at = text.find(&format!(r#""name": "{name}""#)).unwrap();
    let ids = &text[at..][text[at..].find(r#""next_ids": "#).unwrap()..];
    ids[..ids.find(']').unwrap() + 1].to_owned()
}

#[test]
fn a_sketch_turned_about_a_fresh_axis_can_be_edited_at_once_and_keeps_its_ids_through_delete_and_undo() {
    // Review I3, finding 8: a Revolve Cut about the sketch's own Horizontal axis made the
    // axis's guide line aside and committed it without the sketch's id allocator, so the next
    // point, line, circle or dimension in that sketch was refused as a duplicate.
    let mut engine = MeshEngine::new();
    for (command, axis) in [("Revolve Cut", RevolveAxis::Horizontal), ("Revolve Cut", RevolveAxis::Vertical), ("Revolve", RevolveAxis::Horizontal)] {
        let mut doc = Document::new();
        shaft(&mut doc);
        let (sketch, feature) = if command == "Revolve" {
            let s = groove_sketch(&mut doc, Outline::Rect { center: [0., 30.], size: [4., 4.] });
            (s, doc.revolve_on(s, axis, 360.).unwrap())
        } else {
            let center = if axis == RevolveAxis::Vertical { [9., 0.] } else { [0., 10.] };
            let s = groove_sketch(&mut doc, Outline::Rect { center, size: [1.5, 2.] });
            (s, revolve_cut(&mut doc, s, axis, &mut engine).unwrap().0)
        };
        doc.sketch_add_point(sketch, [40., 40.], &[]).unwrap_or_else(|e| panic!("{command} {axis:?}: point: {e}"));
        let line = doc.sketch_add_curve(sketch, LooseCurve::Line { a: SketchPoint::At([40., 30.]), b: SketchPoint::At([44., 30.]) })
            .unwrap_or_else(|e| panic!("{command} {axis:?}: line: {e}"));
        doc.try_sketch_add(sketch, Outline::Circle { center: [50., 50.], radius: 1. }).unwrap_or_else(|e| panic!("{command} {axis:?}: circle: {e}"));
        doc.sketch_constrain(sketch, solid_engine::Constraint::Length(line, 4.)).unwrap_or_else(|e| panic!("{command} {axis:?}: dimension: {e}"));
        let ids = saved_ids(&doc, sketch);
        let before = doc.to_json();
        doc.delete_rows(&[feature], &Default::default()).unwrap();
        assert!(doc.undo());
        assert_eq!(doc.to_json(), before, "{command} {axis:?}: Delete and Undo");
        assert_eq!(saved_ids(&doc, sketch), ids);
        let opened = Document::from_json(&before).unwrap();
        assert_eq!(opened.to_json(), before);
        assert_eq!(saved_ids(&opened, sketch), ids, "{command} {axis:?}: saved and opened");
    }
}
