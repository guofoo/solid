use super::*;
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

fn enter(app: &mut App, cx: &mut Cx) {
    assert!(app.sketch_key(cx, KeyCode::ReturnKey, false));
}

#[test]
fn fillet_first_collects_four_corners_and_escape_discards_even_a_typed_radius() {
    let (mut cx, mut app, id) = scene();
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [0.; 2], size: [100., 70.] }).unwrap();
    let original = app.s.doc.to_json();
    for cancel in [true, false] {
        press(&mut app, &mut cx, SketchCommand::Fillet);
        assert_eq!(app.ui.label(&cx, ids!(sketch_size_label)).text(), "Radius");
        assert!(app.ui.widget(&cx, ids!(sketch_pick_apply)).visible());
        app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, "8");
        select(&mut app, &[Pick::Point(1), Pick::Point(2), Pick::Point(3), Pick::Point(4)]);
        assert_eq!(app.s.doc.to_json(), original);
        if cancel {
            assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
            assert_eq!(app.s.doc.to_json(), original);
        } else {
            enter(&mut app, &mut cx);
            assert_eq!(app.s.doc.sketch_geometry(id).unwrap().curves.iter()
                .filter(|(_, curve)| matches!(curve, Curve::Arc { .. })).count(), 4);
            assert!(app.ui.label(&cx, ids!(status)).text().contains("4 corners rounded at 8 mm"));
            assert!(app.s.doc.undo());
            assert_eq!(app.s.doc.items(), Document::from_json(&original).unwrap().items());
        }
        assert!(!app.s.editor.as_ref().unwrap().gathering_picks());
    }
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
        select(&mut app, &selections);
        assert_eq!(app.s.doc.to_json(), original);
        app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, size);
        apply(&mut app, &mut cx);
        assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), count + 1, "{tool:?}");
        let result = app.s.doc.to_json();
        assert!(!app.s.editor.as_ref().unwrap().gathering_picks());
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
        select(&mut app, &picks[count..]);
        enter(&mut app, &mut cx);
        let result = app.s.doc.to_json();
        assert_ne!(result, original, "{relation:?}: {}", app.ui.label(&cx, ids!(status)).text());
        app.s.doc = Document::from_json(&original).unwrap();
        app.s.enter_editor(id, SketchTool::Pick, Vec::new());
        select(&mut app, &picks);
        press(&mut app, &mut cx, command);
        assert_eq!(app.s.doc.to_json(), result, "{relation:?}");
    }
}

#[test]
fn trim_stages_two_pieces_together_and_is_atomic_on_refusal() {
    let (mut cx, mut app, id) = scene();
    app.s.doc.try_sketch_add(id, Outline::Circle { center: [0., 0.], radius: 20. }).unwrap();
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [28., 0.], size: [24., 48.] }).unwrap();
    line(&mut app.s.doc, id, [-5., 50.], [5., 50.]);
    let before = app.s.doc.to_json();
    let trim = SketchCommand::Tool(SketchTool::Trim);
    press(&mut app, &mut cx, trim);
    assert!(app.stage_trim([20., 0.], 0.5).unwrap().contains("1 trim pick"));
    assert!(app.stage_trim([16., 12.], 0.5).unwrap().contains("away from the crossing"));
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert_eq!(app.s.doc.to_json(), before);
    press(&mut app, &mut cx, trim);
    app.stage_trim([20., 0.], 0.5).unwrap();
    app.stage_trim([0., 50.], 0.5).unwrap();
    enter(&mut app, &mut cx);
    assert_eq!(app.s.doc.to_json(), before);
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    press(&mut app, &mut cx, trim);
    app.stage_trim([20., 0.], 0.5).unwrap();
    app.stage_trim([16., 0.], 0.5).unwrap();
    enter(&mut app, &mut cx);
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().outlines.len(), 1);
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
    app.s.editor.as_mut().unwrap().source_picks.clone_from(&edges);
    assert_eq!(app.s.doc.to_json(), before);
    enter(&mut app, &mut cx);
    let result = app.s.doc.to_json();
    assert_eq!(features::sketch(&app.s.doc, id).unwrap().part_curves.len(), 2);
    app.s.doc = Document::from_json(&before).unwrap();
    app.s.enter_editor(id, SketchTool::Pick, Vec::new());
    app.s.editor.as_mut().unwrap().source_picks = edges;
    press(&mut app, &mut cx, convert);
    assert_eq!(app.s.doc.to_json(), result);
}
