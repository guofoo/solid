use super::*;
use solid_engine::{Outline, Plane};
use solid_model::SketchDatum;

fn panel() -> (Cx, App, ItemId) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    app.s.doc.sketch_add(id, Outline::Circle { center: [15., 10.], radius: 2. }).unwrap();
    app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1)];
    app.document_changed(&mut cx);
    (cx, app, id)
}

fn click(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let button = app.ui.button(cx, path);
    let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

fn enter(app: &mut App, cx: &mut Cx, path: &[LiveId], text: &str) {
    let field = app.ui.text_input(cx, path);
    field.set_text(cx, text);
    let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
        TextInputAction::Returned(text.into(), Default::default())));
    app.handle_actions(cx, &actions);
}

#[test]
fn row_has_named_inputs_and_keeps_them_and_the_picks_after_a_refusal() {
    let (mut cx, mut app, _) = panel();
    let rev = app.s.doc.revision();
    click(&mut app, &mut cx, ids!(sketch_row));
    assert!(app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
    for (id, text) in [(ids!(copy_count_label), "Count"), (ids!(copy_spacing_label), "Spacing"),
                       (ids!(copy_direction_label), "Direction")] {
        assert_eq!(app.ui.label(&cx, id).text(), text);
    }
    for (id, value) in [(ids!(copy_count), "2+3"), (ids!(copy_spacing), "0,8 cm"), (ids!(copy_direction), "Z")] {
        app.ui.text_input(&cx, id).set_text(&mut cx, value);
    }
    click(&mut app, &mut cx, ids!(copy_apply));
    assert_eq!(app.s.doc.revision(), rev);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("direction"));
    assert_eq!(app.ui.text_input(&cx, ids!(copy_spacing)).text(), "0,8 cm");
    app.ui.text_input(&cx, ids!(copy_direction)).set_text(&mut cx, "Y");
    click(&mut app, &mut cx, ids!(copy_apply));
    assert_eq!(app.s.doc.undo_description().as_deref(), Some("Sketch Row"));
    assert_eq!(app.s.editor.as_ref().unwrap().picked.len(), 4);
    assert!(!app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
}

#[test]
fn row_return_advances_fields_and_selecting_the_seed_or_a_copy_shows_the_saved_values() {
    let (mut cx, mut app, id) = panel();
    let rev = app.s.doc.revision();
    click(&mut app, &mut cx, ids!(sketch_row));
    enter(&mut app, &mut cx, ids!(copy_count), "5");
    assert_eq!(app.s.doc.revision(), rev, "Count applied the row");
    enter(&mut app, &mut cx, ids!(copy_spacing), "12");
    assert_eq!(app.s.doc.revision(), rev, "Spacing applied the row early");
    enter(&mut app, &mut cx, ids!(copy_direction), "X");
    assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(), 5);

    for (curve, count, spacing, next) in [(1, "5", "12", "6"), (2, "6", "8", "4")] {
        app.s.select_sketch(Some(Pick::Curve(curve)), false);
        app.document_changed(&mut cx);
        assert_eq!(app.ui.label(&cx, ids!(copy_heading)).text(), "Edit Sketch Row");
        assert_eq!(app.ui.text_input(&cx, ids!(copy_count)).text(), count);
        assert_eq!(app.ui.text_input(&cx, ids!(copy_spacing)).text(), spacing);
        let rev = app.s.doc.revision();
        enter(&mut app, &mut cx, ids!(copy_count), next);
        assert_eq!(app.s.doc.revision(), rev);
        enter(&mut app, &mut cx, ids!(copy_spacing), "8");
        assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(), next.parse::<usize>().unwrap());
    }
}

#[test]
fn a_row_explains_why_a_curve_centre_or_the_origin_is_not_a_point_seed() {
    let (mut cx, mut app, id) = panel();
    let rev = app.s.doc.revision();
    for (point, reason) in [(Pick::Point(1), "points that stand on their own"),
        (Pick::Datum(SketchDatum::Origin), "The origin is a datum")] {
        app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), point];
        click(&mut app, &mut cx, ids!(sketch_row));
        click(&mut app, &mut cx, ids!(copy_apply));
        assert_eq!(app.s.doc.revision(), rev);
        assert!(app.ui.label(&cx, ids!(status)).text().contains(reason), "{point:?}");
    }
    app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1)];
    click(&mut app, &mut cx, ids!(copy_apply));
    assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(), 2);
}

#[test]
fn a_curve_ring_refuses_a_free_standing_point_as_its_centre_without_losing_it() {
    let (mut cx, mut app, id) = panel();
    let point = app.s.doc.sketch_add_point(id, [2., 3.], &[]).unwrap();
    let rev = app.s.doc.revision();
    app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), Pick::Point(point)];
    click(&mut app, &mut cx, ids!(sketch_ring));
    click(&mut app, &mut cx, ids!(copy_apply));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Use the sketch origin or a curve point"));
    assert_eq!(app.s.doc.revision(), rev);
    assert_eq!(app.s.doc.sketch_hole_points(id), [(point, [2., 3.])]);
    app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), Pick::Datum(SketchDatum::Origin)];
    click(&mut app, &mut cx, ids!(copy_apply));
    assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(), 4);
    assert_eq!(app.s.doc.sketch_hole_points(id), [(point, [2., 3.])]);
}

#[test]
fn selecting_a_point_seed_or_copy_opens_the_row_for_editing() {
    let (mut cx, mut app, id) = panel();
    let point = app.s.doc.sketch_add_point(id, [2., 3.], &[]).unwrap();
    app.s.select_sketch(Some(Pick::Point(point)), false);
    click(&mut app, &mut cx, ids!(sketch_row));
    click(&mut app, &mut cx, ids!(copy_apply));
    let [Pick::Point(copy)] = app.s.editor.as_ref().unwrap().picked[..] else { panic!() };
    for p in [point, copy] {
        app.s.select_sketch(Some(Pick::Point(p)), false);
        app.document_changed(&mut cx);
        assert_eq!(app.ui.label(&cx, ids!(copy_heading)).text(), "Edit Sketch Row");
        assert_eq!(app.ui.text_input(&cx, ids!(copy_count)).text(), "2");
    }
    enter(&mut app, &mut cx, ids!(copy_count), "3");
    enter(&mut app, &mut cx, ids!(copy_spacing), "14");
    assert_eq!(app.s.doc.sketch_hole_points(id).iter().map(|&(_, point)| point).collect::<Vec<_>>(),
        [[2., 3.], [16., 3.], [30., 3.]]);
}

#[test]
fn selecting_a_legacy_row_copy_explains_why_count_and_spacing_are_unavailable() {
    let (mut cx, mut app, id) = panel();
    let copy = app.s.doc.sketch_row(id, &[1], 3, 12., SketchRowDirection::Y).unwrap()[0];
    let separate = app.s.doc.try_sketch_add(id, Outline::Circle { center: [40., 10.], radius: 3. }).unwrap();
    let separate_curve = features::sketch(&app.s.doc, id).unwrap().outlines.iter().find(|o| o.0 == separate).unwrap().1[0];
    let current = app.s.doc.to_json();
    let (prefix, rest) = current.split_once("\"patterns\": ").unwrap();
    let (_, sketch) = rest.split_once("\"next_ids\": ").unwrap();
    let legacy = format!("{prefix}\"next_ids\": {sketch}").replace("\"version\": 31", "\"version\": 21");
    app.s.doc = Document::from_json(&legacy).unwrap();
    app.s.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
    for (curve, notice) in [(copy, true), (1, true), (separate_curve, false)] {
        app.s.select_sketch(Some(Pick::Curve(curve)), false);
        app.document_changed(&mut cx);
        assert_eq!(app.ui.widget(&cx, ids!(legacy_row_note)).visible(), notice);
        assert!(!app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
    }
}

#[test]
fn ring_can_start_before_picking_and_uses_count_and_a_centre_without_row_fields() {
    let (mut cx, mut app, id) = panel();
    app.s.editor.as_mut().unwrap().picked.clear();
    let rev = app.s.doc.revision();
    click(&mut app, &mut cx, ids!(sketch_ring));
    assert_eq!(app.ui.label(&cx, ids!(copy_count_label)).text(), "Count");
    assert!(app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
    assert!(!app.ui.view(&cx, ids!(copy_row_fields)).visible());
    assert!(app.ui.label(&cx, ids!(copy_help)).text().contains("centre point"));
    click(&mut app, &mut cx, ids!(copy_apply));
    assert_eq!(app.s.doc.revision(), rev);
    app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), Pick::Datum(SketchDatum::Origin)];
    let field = app.ui.text_input(&cx, ids!(copy_count));
    field.set_text(&mut cx, "3");
    let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
        TextInputAction::Returned("3".into(), Default::default())));
    app.handle_actions(&mut cx, &actions);
    assert_eq!(app.s.doc.undo_description().as_deref(), Some("Sketch Ring"));
    assert_eq!(app.s.editor.as_ref().unwrap().picked.len(), 2);
    assert!(!app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
    app.s.select_sketch(Some(Pick::Curve(1)), false);
    app.document_changed(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(copy_heading)).text(), "Edit Sketch Ring");
    assert_eq!(app.ui.text_input(&cx, ids!(copy_count)).text(), "3");
    enter(&mut app, &mut cx, ids!(copy_count), "6");
    assert_eq!(app.s.doc.profile_of(id).unwrap().outlines.len(), 6);
    click(&mut app, &mut cx, ids!(sketch_row));
    click(&mut app, &mut cx, ids!(copy_cancel));
    assert!(app.s.editor.as_ref().unwrap().pending_copy.is_none());
}


#[test]
fn named_direction_uses_the_last_picked_line_and_accepts_signed_spacing() {
    let (mut cx, mut app, id) = panel();
    let dir = app.s.doc.sketch_add_path(id, [0., 0.],
        &[solid_engine::Segment::Line { to: [3., 4.] }], &[]).unwrap()[0];
    click(&mut app, &mut cx, ids!(sketch_row));
    app.ui.text_input(&cx, ids!(copy_direction)).set_text(&mut cx, "Line");
    app.ui.text_input(&cx, ids!(copy_spacing)).set_text(&mut cx, "-10");
    click(&mut app, &mut cx, ids!(copy_apply));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("direction line last"));
    app.s.editor.as_mut().unwrap().picked.push(Pick::Curve(dir));
    click(&mut app, &mut cx, ids!(copy_apply));
    let [Pick::Curve(copy)] = app.s.editor.as_ref().unwrap().picked[..] else { panic!() };
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let centre = dimensions::lookup(&g.curves, copy).unwrap().center().unwrap();
    assert_eq!(dimensions::lookup(&g.points, centre), Some([9., 2.]));
}
// Review E: the reviewer's probe of Sketch Row and Ring values, kept (N-029). S5: a spacing
// too small to tell the copies apart (1e-300 mm) is refused like 0, in words, in the named
// fields and in the compact entry.
#[test]
fn row_and_ring_values_are_refused_in_words_or_made_once() {
    let tiny = "Enter a spacing of at least 0.000001 mm for the row: a smaller one puts the copies on the original.";
    for (count, spacing, made) in [("1", "10", false), ("0", "10", false), ("1.5", "10", false), ("-3", "10", false),
        ("1e30", "10", false), ("3", "0", false), ("3", "-0", false), ("3", "8 mm", true), ("3", "1e-300", false),
        ("3", "-0.0000005", false), ("3", "0.000001", true), ("3", "1e30", false), ("201", "1", false)] {
        let (mut cx, mut app, _) = panel();
        let rev = app.s.doc.revision();
        click(&mut app, &mut cx, ids!(sketch_row));
        app.ui.text_input(&cx, ids!(copy_count)).set_text(&mut cx, count);
        app.ui.text_input(&cx, ids!(copy_spacing)).set_text(&mut cx, spacing);
        click(&mut app, &mut cx, ids!(copy_apply));
        let status = app.ui.label(&cx, ids!(status)).text();
        assert_eq!(app.s.doc.revision() != rev, made, "row {count} {spacing}: {status}");
        if made { assert!(status.starts_with("Created"), "{status}"); } else { assert!(!status.is_empty()); }
        if count == "3" && ["0", "-0", "1e-300", "-0.0000005"].contains(&spacing) { assert_eq!(status, tiny); }
    }
    for (size, made) in [("5,,8", false), ("5,,8 X", false), ("5 8mm X", true), ("5 0.8cm, X", true),
        ("3 1e-300 X", false), ("3,8,x", true)] {
        let (_cx, mut app, _) = panel();
        let rev = app.s.doc.revision();
        let status = app.s.copy_sketch_picks(CopyTool::Row, size);
        assert_eq!(app.s.doc.revision() != rev, made, "compact {size:?}: {status}");
        if size == "3 1e-300 X" { assert_eq!(status, tiny); }
    }
    for (count, made) in [("1", false), ("0", false), ("1.5", false), ("-2", false), ("3", true)] {
        let (mut cx, mut app, _) = panel();
        let rev = app.s.doc.revision();
        click(&mut app, &mut cx, ids!(sketch_ring));
        app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), Pick::Datum(SketchDatum::Origin)];
        app.ui.text_input(&cx, ids!(copy_count)).set_text(&mut cx, count);
        click(&mut app, &mut cx, ids!(copy_apply));
        assert_eq!(app.s.doc.revision() != rev, made, "ring {count}");
    }
    // Apply twice adds one row, Cancel after Apply keeps it, one Undo removes it.
    let (mut cx, mut app, id) = panel();
    let before = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut app, &mut cx, ids!(sketch_row));
    click(&mut app, &mut cx, ids!(copy_apply));
    let once = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut app, &mut cx, ids!(copy_apply));
    let twice = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut app, &mut cx, ids!(copy_cancel));
    let after_cancel = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    app.s.doc.undo();
    let undone = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    assert_eq!((once, twice, after_cancel, undone), (before + 1, before + 1, before + 1, before));
}

#[test]
fn refreshing_an_edited_sketch_row_keeps_its_focused_count_and_updates_spacing() {
    let (mut cx, mut app, sketch) = panel();
    click(&mut app, &mut cx, ids!(sketch_row));
    enter(&mut app, &mut cx, ids!(copy_count), "3");
    enter(&mut app, &mut cx, ids!(copy_spacing), "8");
    enter(&mut app, &mut cx, ids!(copy_direction), "X");
    app.s.select_sketch(Some(Pick::Curve(1)), false);
    app.document_changed(&mut cx);
    let count = app.ui.text_input(&cx, ids!(copy_count));
    assert_eq!(count.text(), "3");
    count.set_key_focus(&mut cx);
    app.type_into_field(&count, &mut cx, "2 + 3");
    let member = features::sketch(&app.s.doc, sketch).unwrap()
        .pattern_for_member(SketchPatternMember::Curve(1)).unwrap().id();
    app.s.doc.edit_sketch_pattern_members(sketch, member, SketchPatternLayout::Row {
        count: [4, 1], spacing: [13., 10.], direction: SketchRowDirection::X,
    }).unwrap();
    app.document_changed(&mut cx);
    assert_eq!(count.text(), "2 + 3");
    assert_eq!(app.ui.text_input(&cx, ids!(copy_spacing)).text(), "13");
    click(&mut app, &mut cx, ids!(copy_apply));
    assert_eq!(app.s.doc.profile_of(sketch).unwrap().outlines.len(), 5);
    assert_eq!(count.text(), "5");
}

/// N-370: while a Sketch Row asks for its own fields the size field gives way to them and its
/// room, saying where the numbers go, holds its place beside the caption; at Cancel the field
/// is back. (Where the room stands is the toolbar table's: `tests::toolbar_wrap`.)
#[test]
fn the_size_field_gives_way_to_a_rows_fields_and_its_room_holds_its_place() {
    let (mut cx, mut app, _) = panel();
    let room = app.ui.label(&cx, ids!(sketch_size_room));
    let size = app.ui.widget(&cx, ids!(sketch_size));
    assert!(size.visible() && !room.visible());
    click(&mut app, &mut cx, ids!(sketch_row));
    assert!(app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
    assert!(!size.visible() && room.visible());
    assert_eq!(room.text(), "in the panel");
    assert_eq!(app.ui.label(&cx, ids!(sketch_size_label)).text(), "Size");
    assert!(app.ui.widget(&cx, ids!(sketch_size_label)).visible());
    click(&mut app, &mut cx, ids!(copy_cancel));
    assert!(!app.ui.view(&cx, ids!(sketch_pattern_fields)).visible());
    assert!(size.visible() && !room.visible());
}
