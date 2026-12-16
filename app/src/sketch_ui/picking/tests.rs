use super::*;

#[test]
fn alignment_applies_on_a_line_or_the_second_point_then_stays_ready() {
    use solid_engine::Constraint;
    for (tool, along) in [(Relation::Horizontal, 1), (Relation::Vertical, 0)] {
        let (mut cx, mut app, sketch) = scene();
        let first = app.s.doc.sketch_add_point(sketch, [8., 9.], &[]).unwrap();
        let second = app.s.doc.sketch_add_point(sketch, [18., 19.], &[]).unwrap();
        let Pick::Curve(segment) = line(&mut app.s.doc, sketch, [-20., -10.], [-5., -3.]) else { unreachable!() };
        press(&mut app, &mut cx, SketchCommand::Constrain(tool));
        let before = app.s.doc.revision();
        click(&mut app, &mut cx, Pick::Point(first));
        assert_eq!(app.s.doc.revision(), before);
        assert!(app.sketch_pick_prompt().unwrap().contains("second point"));
        click(&mut app, &mut cx, Pick::Point(second));
        assert!(app.s.doc.revision() > before);
        let geometry = app.s.doc.sketch_geometry(sketch).unwrap();
        let at = |id| dimensions::lookup(&geometry.points, id).unwrap();
        assert!((at(first)[along] - at(second)[along]).abs() < 1e-6);
        assert!(app.sketch_pick_prompt().unwrap().contains("Click a line"));
        click(&mut app, &mut cx, Pick::Curve(segment));
        assert!(app.s.doc.sketch_geometry(sketch).unwrap().constraints.iter().any(|(_, c)|
            *c == if along == 1 { Constraint::Horizontal(segment) } else { Constraint::Vertical(segment) }));
        let text = app.s.doc.to_json();
        assert!(text.contains(r#""version": 35"#));
        assert_eq!(Document::from_json(&text).unwrap().to_json(), text);
    }
}
use dimensions::Pick;
use solid_engine::{Curve, Engine, MeshEngine, Outline, Segment};
use solid_model::{SketchDatum, SketchPatternLayout};

fn scene() -> (Cx, App, ItemId) {
    let (cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    (cx, app, id)
}

fn press(app: &mut App, cx: &mut Cx, command: SketchCommand) {
    assert!(app.command(cx, Command::Sketch(command)));
}

fn select(app: &mut App, picks: &[Pick]) {
    for &pick in picks { app.s.select_sketch(Some(pick), true); }
}

fn click(app: &mut App, cx: &mut Cx, pick: Pick) {
    let extends = app.s.editor.as_ref().unwrap().extends_pick_set();
    let message = app.s.select_sketch(Some(pick), extends);
    app.complete_sketch_pick(cx, message, true);
}

fn enter(app: &mut App, cx: &mut Cx) {
    assert!(app.sketch_key(cx, KeyCode::ReturnKey, false));
}

#[test]
fn fillet_first_rounds_four_corners_in_four_clicks_with_one_undo_each() {
    let (mut cx, mut app, id) = scene();
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [0.; 2], size: [100., 70.] }).unwrap();
    let original = app.s.doc.to_json();
    let fillet = SketchCommand::Fillet;
    press(&mut app, &mut cx, fillet);
    // The caption keeps "Size" and its room (N-370); the field's hint says it takes a radius.
    assert_eq!(app.ui.label(&cx, ids!(sketch_size_label)).text(), "Size");
    assert_eq!(app.ui.text_input(&cx, ids!(sketch_size)).empty_text(), "radius: 3");
    assert!(!app.ui.widget(&cx, ids!(sketch_pick_apply)).visible());
    app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, "8");
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert_eq!(app.s.doc.to_json(), original);

    press(&mut app, &mut cx, fillet);
    app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, "8");
    click(&mut app, &mut cx, Pick::Curve(1));
    assert_eq!(app.s.doc.to_json(), original);
    let mut before_clicks = Vec::new();
    for corner in 1..=4 {
        before_clicks.push(app.s.doc.items().to_vec());
        click(&mut app, &mut cx, Pick::Point(corner));
        let sketch = features::sketch(&app.s.doc, id).unwrap();
        assert_eq!(sketch.curves.iter().filter(|(_, c)| matches!(c, Curve::Arc { .. })).count(), corner as usize);
        assert_eq!(sketch.constraints.iter().filter(|(_, c)| matches!(c, solid_engine::Constraint::Radius(_, r) if *r == 8.)).count(), corner as usize);
        assert!(app.ui.label(&cx, ids!(status)).text().contains("Corner rounded at 8 mm. Pick a corner"));
        assert!(app.s.editor.as_ref().unwrap().gathering_picks());
    }
    press(&mut app, &mut cx, fillet);
    assert!(!app.s.editor.as_ref().unwrap().gathering_picks());
    for before in before_clicks.into_iter().rev() {
        assert!(app.s.doc.undo());
        assert_eq!(app.s.doc.items(), before);
    }
    app.s.doc = Document::from_json(&original).unwrap();
    app.s.enter_editor(id, SketchTool::Pick, Vec::new());
    select(&mut app, &[Pick::Point(1), Pick::Point(2), Pick::Point(3), Pick::Point(4)]);
    app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, "8");
    press(&mut app, &mut cx, fillet);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("4 corners rounded at 8 mm"));
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), Document::from_json(&original).unwrap().items());
}

#[test]
fn sketch_copies_collect_ordered_picks_and_share_the_select_first_result() {
    for (tool, count, extra, size) in [
        (CopyTool::Mirror, 1, Some(Pick::Datum(SketchDatum::VerticalAxis)), ""),
        (CopyTool::Offset, 1, None, "3"),
        (CopyTool::Row, 19, None, ""),
        (CopyTool::Ring, 3, Some(Pick::Datum(SketchDatum::Origin)), ""),
    ] {
        let (mut cx, mut app, id) = scene();
        app.s.doc.try_sketch_add(id, Outline::Circle { center: [20., 20.], radius: 4. }).unwrap();
        let original = app.s.doc.to_json();
        let selections = [Some(Pick::Curve(1)), extra].into_iter().flatten().collect::<Vec<_>>();
        let apply = |app: &mut App, cx: &mut Cx| {
            if tool == CopyTool::Row {
                for (path, value) in [(ids!(copy_count), "5"), (ids!(copy_spacing), "10"),
                    (ids!(copy_second_count), "4"), (ids!(copy_second_spacing), "11")] {
                    app.ui.text_input(cx, path).set_text(cx, value);
                }
                app.ui.check_box(cx, ids!(copy_grid)).set_active(cx, true, Animate::No);
            }
            enter(app, cx);
        };
        press(&mut app, &mut cx, SketchCommand::Copy(tool));
        assert!(app.s.editor.as_ref().unwrap().gathering_picks());
        app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, size);
        for &pick in &selections { click(&mut app, &mut cx, pick); }
        if matches!(tool, CopyTool::Row | CopyTool::Ring) {
            assert_eq!(app.s.doc.to_json(), original);
            apply(&mut app, &mut cx);
        }
        assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), count + 1, "{tool:?}");
        let result = app.s.doc.to_json();
        assert_eq!(app.s.editor.as_ref().unwrap().gathering_picks(), tool == CopyTool::Offset);
        if tool == CopyTool::Row {
            let sk = features::sketch(&app.s.doc, id).unwrap();
            let pattern = sk.sketch_pattern(1).unwrap();
            assert!(matches!(pattern.layout, SketchPatternLayout::Row { count: [5, 4], .. }));
        }
        app.s.doc = Document::from_json(&original).unwrap();
        app.s.enter_editor(id, SketchTool::Pick, Vec::new());
        select(&mut app, &selections);
        app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, size);
        press(&mut app, &mut cx, SketchCommand::Copy(tool));
        if matches!(tool, CopyTool::Row | CopyTool::Ring) { apply(&mut app, &mut cx); }
        assert_eq!(app.s.doc.to_json(), result, "{tool:?}");
    }
}

fn line(doc: &mut Document, id: ItemId, a: [f64; 2], b: [f64; 2]) -> Pick {
    Pick::Curve(doc.sketch_add_path(id, a, &[Segment::Line { to: b }], &[]).unwrap()[0])
}

#[test]
fn sketch_relations_wait_for_missing_operands_and_match_selection_first() {
    use Relation::*;
    for relation in [Horizontal, Vertical, Parallel, Perpendicular, Equal, Coincident, Midpoint, Tangent] {
        let (mut cx, mut app, id) = scene();
        let doc = &mut app.s.doc;
        let base = line(doc, id, [4., 10.], [14., 10.]);
        let picks = match relation {
            Horizontal => vec![base, line(doc, id, [-2., 24.], [8., 24.])],
            Vertical => vec![line(doc, id, [20., 2.], [20., 12.]), line(doc, id, [30., 2.], [30., 12.])],
            Parallel | Equal => vec![base, line(doc, id, [4., 22.], [14., 22.])],
            Perpendicular => vec![base, line(doc, id, [20., 2.], [20., 12.])],
            Coincident => vec![Pick::Point(doc.sketch_add_point(id, [0.; 2], &[]).unwrap()), Pick::Datum(SketchDatum::Origin)],
            Midpoint => vec![Pick::Point(doc.sketch_add_point(id, [9., 10.], &[]).unwrap()), base],
            Tangent => {
                let outline = doc.try_sketch_add(id, Outline::Circle { center: [8., 6.], radius: 4. }).unwrap();
                vec![base, Pick::Curve(features::sketch(doc, id).unwrap().outlines.iter().find(|o| o.0 == outline).unwrap().1[0])]
            }
            _ => unreachable!(),
        };
        let original = doc.to_json();
        let command = SketchCommand::Constrain(relation);
        // A missing operand starts the same gesture even with one item already picked.
        let count = usize::from(!matches!(relation, Horizontal | Vertical));
        select(&mut app, &picks[..count]);
        press(&mut app, &mut cx, command);
        assert!(app.s.editor.as_ref().unwrap().gathering_picks(), "{relation:?}");
        enter(&mut app, &mut cx);
        assert_eq!(app.s.doc.to_json(), original);
        for (index, &pick) in picks[count..].iter().enumerate() {
            let before = app.s.doc.revision();
            click(&mut app, &mut cx, pick);
            assert_ne!(app.s.doc.revision(), before, "{relation:?} click {index}");
            assert!(app.s.editor.as_ref().unwrap().gathering_picks());
            assert!(app.s.editor.as_ref().unwrap().picked.is_empty());
        }
        let result = app.s.doc.to_json();
        assert_ne!(result, original, "{relation:?}: {}", app.ui.label(&cx, ids!(status)).text());
        app.s.doc = Document::from_json(&original).unwrap();
        app.s.enter_editor(id, SketchTool::Pick, Vec::new());
        select(&mut app, &picks);
        press(&mut app, &mut cx, command);
        let opened = Document::from_json(&result).unwrap();
        let constraints = &features::sketch(&opened, id).unwrap().constraints;
        assert_eq!(&features::sketch(&app.s.doc, id).unwrap().constraints, constraints, "{relation:?}");
    }
}

#[test]
fn trim_clicks_apply_immediately_and_each_undo_recovers_one_piece() {
    let (mut cx, mut app, id) = scene();
    app.s.doc.try_sketch_add(id, Outline::Circle { center: [0., 0.], radius: 20. }).unwrap();
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [28., 0.], size: [24., 48.] }).unwrap();
    line(&mut app.s.doc, id, [-5., 50.], [5., 50.]);
    let before = app.s.doc.to_json();
    let trim = SketchCommand::Tool(SketchTool::Trim);
    let effect = |at| Effect::Trim(at, 0.5);
    press(&mut app, &mut cx, trim);
    app.drawing_effect(&mut cx, effect([16., 12.]));
    let said = app.ui.label(&cx, ids!(status)).text();
    assert!(said.contains("away from the place where the curves meet"), "{said}");
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert_eq!(app.s.doc.to_json(), before);

    press(&mut app, &mut cx, trim);
    app.drawing_effect(&mut cx, effect([20., 0.]));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Trimmed Circle 1 between"));
    let once = app.s.doc.items().to_vec();
    assert_ne!(once, Document::from_json(&before).unwrap().items());
    app.drawing_effect(&mut cx, effect([0., 50.]));
    assert_eq!(app.s.doc.items(), once);
    app.drawing_effect(&mut cx, effect([16., 0.]));
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), 1);
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Trim);
    press(&mut app, &mut cx, trim);
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Pick);
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), once);
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), Document::from_json(&before).unwrap().items());
}

#[test]
fn convert_first_and_convert_after_picking_use_the_same_named_support_edges() {
    let (mut cx, mut app, id) = scene();
    let stock = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    app.s.doc.attach_sketch(id, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
    app.s.part_sketches.insert(id, part_sketch::Support::on_face(&mesh, &name, frame).unwrap());
    let edges = app.s.part_sketches[&id].edges.iter().filter(|e| e.boundary).take(2).cloned().collect::<Vec<_>>();
    let before = app.s.doc.to_json();
    let convert = SketchCommand::Part(part_sketch::Action::Convert);
    press(&mut app, &mut cx, convert);
    assert!(app.s.editor.as_ref().unwrap().gathering_support());
    assert_eq!(app.s.doc.to_json(), before);
    for (n, edge) in edges.iter().enumerate() {
        app.s.editor.as_mut().unwrap().source_picks = vec![edge.clone()];
        app.complete_sketch_pick(&mut cx, "Picked an edge".into(), true);
        assert_eq!(features::sketch(&app.s.doc, id).unwrap().part_curves.len(), n + 1);
        assert!(app.s.editor.as_ref().unwrap().gathering_support());
    }
    let result = app.s.doc.to_json();
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().part_curves.len(), 2);
    app.s.doc = Document::from_json(&before).unwrap();
    app.s.enter_editor(id, SketchTool::Pick, Vec::new());
    app.s.editor.as_mut().unwrap().source_picks = edges;
    press(&mut app, &mut cx, convert);
    assert_eq!(app.s.doc.to_json(), result);
}


#[test]
fn a_mirror_waits_for_seeds_and_accepts_an_ordinary_line_on_apply() {
    let (mut cx, mut app, id) = scene();
    let axis = line(&mut app.s.doc, id, [2., 2.], [9., 9.]);
    app.s.doc.try_sketch_add(id, Outline::Circle { center: [16., 10.], radius: 2. }).unwrap();
    let seed = Pick::Curve(features::sketch(&app.s.doc, id).unwrap().outlines[0].1[0]);
    let original = app.s.doc.to_json();
    let mirror = SketchCommand::Copy(CopyTool::Mirror);
    press(&mut app, &mut cx, mirror);
    click(&mut app, &mut cx, seed);
    click(&mut app, &mut cx, axis);
    assert_eq!(app.s.doc.to_json(), original);
    enter(&mut app, &mut cx);
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), 2);
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), Document::from_json(&original).unwrap().items());
}

#[test]
fn offset_click_copies_the_entire_outline_and_a_late_distance_is_applied_once() {
    let (mut cx, mut app, id) = scene();
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [0., 0.], size: [20., 14.] }).unwrap();
    let before = app.s.doc.to_json();
    let offset = SketchCommand::Copy(CopyTool::Offset);
    press(&mut app, &mut cx, offset);
    click(&mut app, &mut cx, Pick::Curve(2));
    assert_eq!(app.s.doc.to_json(), before);
    app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, "2");
    enter(&mut app, &mut cx);
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), 2);
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().curves.len(), 8);
    click(&mut app, &mut cx, Pick::Curve(5));
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), 3);
    press(&mut app, &mut cx, SketchCommand::Tool(SketchTool::Line));
    assert!(!app.s.editor.as_ref().unwrap().gathering_picks());
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Line);
    for _ in 0..2 { assert!(app.s.doc.undo()); }
    assert_eq!(app.s.doc.items(), Document::from_json(&before).unwrap().items());
}

#[test]
fn a_relation_uses_the_second_valid_pick_and_stays_ready_for_another_pair() {
    let (mut cx, mut app, id) = scene();
    let curves = [10., 20., 30., 40.].map(|y| line(&mut app.s.doc, id, [4., y], [14., y]));
    let point = Pick::Point(app.s.doc.sketch_add_point(id, [0.; 2], &[]).unwrap());
    let before = app.s.doc.revision();
    press(&mut app, &mut cx, SketchCommand::Constrain(Relation::Parallel));
    click(&mut app, &mut cx, point);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("first of two lines"));
    click(&mut app, &mut cx, curves[0]);
    click(&mut app, &mut cx, point);
    assert_eq!(app.s.doc.revision(), before);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("second line"));
    click(&mut app, &mut cx, curves[1]);
    assert_ne!(app.s.doc.revision(), before);
    click(&mut app, &mut cx, curves[2]);
    click(&mut app, &mut cx, curves[3]);
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().constraints.len(), 2);
    assert!(app.command(&mut cx, Command::Undo));
    assert!(app.s.editor.as_ref().unwrap().gathering_picks());
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().constraints.len(), 1);
    click(&mut app, &mut cx, curves[2]);
    click(&mut app, &mut cx, curves[3]);
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().constraints.len(), 2);
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
}

/// Review H, ruling 1, the other side: a sketch tool left for a feature command drops its picks,
/// and the feature does what it does with no sketch tool open.
#[test]
fn a_sketch_tool_left_for_a_feature_command_drops_its_picks() {
    for feature in [Feature::Extrude, Feature::Cut, Feature::Revolve] {
        let outcome = |held: bool| {
            let (mut cx, mut app, id) = scene();
            app.s.doc.try_sketch_add(id, Outline::Rect { center: [0.; 2], size: [40., 30.] }).unwrap();
            if held {
                press(&mut app, &mut cx, SketchCommand::Constrain(Relation::Coincident));
                click(&mut app, &mut cx, Pick::Point(1));
                assert!(app.s.editor.as_ref().unwrap().gathering_picks());
            }
            press(&mut app, &mut cx, SketchCommand::Feature(feature));
            assert!(app.s.editor.as_ref().is_none_or(|e| !e.gathering_picks() && e.picked.is_empty()), "{feature:?}");
            (app.s.doc.to_json(), app.ui.label(&cx, ids!(status)).text(), app.s.pending_extrusion.is_some())
        };
        assert_eq!(outcome(true), outcome(false), "{feature:?}");
    }
}
