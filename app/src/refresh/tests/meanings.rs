//! draft2: a typed value belongs to the field as it was when typed. When another control of
//! the panel changes what a field means, or whether it applies, the draft in the field is
//! dropped; a later Return, blur or Escape commits nothing stale and never undoes the other
//! control (finding N4 of review J2: depth 7 typed on a Blind Cut, End changed to Through
//! All, Return put Blind back and saved it).
//!
//! The table is generated from the panels as they are shown: for every panel below, every
//! row that is typed in (a property row with no list) is paired with every control of the
//! same panel (a row with a list, a check box of the panel, Other end of a Hole on a
//! cylinder). Each pair is run with Return, blur and Escape, with the held answer of a
//! failed build released before and after the control changes; then Save, and the file is
//! read back: it must hold the document as the control left it, never the typed text.
use super::*;
use crate::tests::{temp_place::TempPlace, wait_for_file};
use solid_engine::Engine;
use std::sync::mpsc;

fn field_action(app: &mut App, cx: &mut Cx, key: LiveId, action: TextInputAction) {
    let uid = app.ui.text_input(cx, &[key]).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, action));
    app.handle_actions(cx, &actions);
}

fn type_in(app: &App, cx: &mut Cx, key: LiveId, text: &str) {
    let input = app.ui.text_input(cx, &[key]);
    input.set_key_focus(cx);
    input.set_text(cx, text);
}

/// The failed history of Chamfer 1 at 15 mm, held at the window's mailbox.
fn take_failed_history(app: &mut App, cx: &mut Cx) -> history::EvaluatedPart {
    let limit = std::time::Instant::now() + worker_failures::GATE_WAIT;
    loop {
        if let Some(rx) = app.s.history.receive.take() {
            return rx.recv_timeout(worker_failures::GATE_WAIT).expect("waiting for the failed history");
        }
        assert!(std::time::Instant::now() < limit, "waiting for the failed root to request history");
        app.take_built(cx);
        std::thread::yield_now();
    }
}

fn deliver(app: &mut App, cx: &mut Cx, answer: history::EvaluatedPart) {
    let (tx, rx) = mpsc::channel();
    tx.send(answer).ok().unwrap();
    app.s.history.receive = Some(rx);
    round(app, cx);
}

/// The panels of the table: every kind of item whose properties panel has a control.
const PANELS: [&str; 11] = [
    "Extrude Cut on the part",
    "Extrude",
    "Hole at sketch points",
    "Hole on a cylinder",
    "Linear Pattern",
    "Linear Pattern in two directions",
    "Revolve",
    "Mirror",
    "Fillet",
    "Chamfer",
    AXIS_DIMENSION,
];

/// The item of the panel in the bracket, with what the bracket lacks added as a root of its
/// own (a Hole on a cylinder, a linear Pattern, a Revolve) and the round of builds over.
fn fixture(app: &mut App, cx: &mut Cx, panel: &str) -> ItemId {
    let doc = &mut app.s.doc;
    let id = match panel {
        "Extrude Cut on the part" => {
            // Cut 1 is Blind, as in the finding, so that every other End is a change.
            doc.set_extrusion_end(CUT, solid_model::ExtrusionEnd::Blind, None).unwrap();
            CUT
        }
        "Extrude" => 2,
        "Hole at sketch points" => 9,
        "Mirror" => 7,
        "Fillet" => FILLET,
        "Chamfer" => CHAMFER,
        AXIS_DIMENSION => 0,
        "Hole on a cylinder" => {
            let stock = doc.add(ShapeKind::Cylinder);
            doc.set_shape(stock, Shape::Cylinder { radius: 22.5, height: 40. });
            doc.set_position(stock, [0., 0., 200.]);
            let mesh = MeshEngine::new().build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
            let (point, normal) = ([22.5, 0., 0.], [1., 0., 0.]);
            let face = mesh.face_at(point, normal).unwrap();
            let hit = solid_engine::MeshHit { part: solid_engine::MeshPart::Face(face), point, normal };
            let place = mesh.cylinder_hole_pick(hit).unwrap().unwrap();
            let radial = doc.hole_on_cylinder(stock, place, 4.2).unwrap();
            app.s.accept_measure(stock, Ok(mesh));
            radial
        }
        "Linear Pattern" | "Linear Pattern in two directions" => {
            let seed = doc.add(ShapeKind::Box);
            doc.set_position(seed, [0., 0., -200.]);
            let linear = solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 45., count: 2 };
            let pattern = doc.pattern(seed, linear).unwrap();
            if panel != "Linear Pattern" {
                assert!(patterns::set_second_direction(doc, pattern, true).is_some());
            }
            pattern
        }
        "Revolve" => {
            let sketch = doc.add_sketch(Plane::Xy);
            doc.try_sketch_add(sketch, solid_engine::Outline::Rect { center: [5., 10.], size: [10., 20.] }).unwrap();
            let revolve = doc.revolve(sketch, 270.).unwrap();
            doc.set_position(revolve, [0., -300., 0.]);
            revolve
        }
        _ => panic!("{panel} is not a panel of the table"),
    };
    app.document_changed(cx);
    round(app, cx);
    id
}

/// The panel of a dimension to the sketch's own vertical line, with Measure as (Radius or
/// Diameter): it is made in the run, with the sketch open, so its id is not known before.
const AXIS_DIMENSION: &str = "Sketch dimension to an axis";

/// Show the panel: select the item, or for the dimension, draw it and pick it.
fn show(app: &mut App, cx: &mut Cx, panel: &str, id: ItemId) -> ItemId {
    if panel != AXIS_DIMENSION {
        app.pick(cx, Some(id), false);
        return id;
    }
    use dimensions::Pick::{Curve, Point};
    use solid_model::{LooseCurve, SketchPoint::At};
    let s = &mut app.s;
    s.new_sketch(Plane::Xy);
    let id = s.selection[0];
    let guide = s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([0., -10.]), b: At([0., 20.]) }).unwrap();
    s.doc.sketch_constrain(id, solid_engine::Constraint::Vertical(guide)).unwrap();
    let p = s.doc.sketch_add_point(id, [12., 3.], &[]).unwrap();
    s.editor.as_mut().unwrap().drawing.choose(sketch_tools::SketchTool::Dimension);
    s.dimension_click(Some(Point(p)), None, None, false);
    s.dimension_click(Some(Curve(guide)), None, None, false);
    s.dimension_click(None, Some(([8., 5.], 0.1)), None, false);
    assert!(matches!(s.editor.as_ref().unwrap().picked[..], [dimensions::Pick::Label(_)]));
    app.document_changed(cx);
    round(app, cx);
    id
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Control {
    /// A row chosen from a list, by the row's key, set to the list's entry of this number.
    List(LiveId, usize),
    /// A check box of the panel.
    Toggle(LiveId),
    /// Other end of a Hole on a cylinder.
    OtherEnd,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Exit {
    Return,
    Blur,
    Escape,
}

const ROW_VIEWS: [LiveId; 8] = [
    live_id!(param0_row), live_id!(param1_row), live_id!(param2_row), live_id!(param3_row),
    live_id!(param4_row), live_id!(param5_row), live_id!(param6_row), live_id!(param7_row),
];
const LABELS: [LiveId; 8] = [
    live_id!(param0_label), live_id!(param1_label), live_id!(param2_label), live_id!(param3_label),
    live_id!(param4_label), live_id!(param5_label), live_id!(param6_label), live_id!(param7_label),
];
const CHOICES: [LiveId; 6] = [
    live_id!(choice0), live_id!(choice1), live_id!(choice2), live_id!(choice3), live_id!(choice4), live_id!(choice5),
];

/// The panel as shown: its typed rows (key, caption) and its controls.
fn shown_panel(app: &App, cx: &Cx) -> (Vec<(LiveId, String)>, Vec<Control>) {
    let mut rows = Vec::new();
    let mut controls = Vec::new();
    for (i, key) in panel_text::ROWS.into_iter().enumerate() {
        if !app.ui.view(cx, &[ROW_VIEWS[i]]).visible() || !app.ui.widget(cx, &[key]).visible() {
            continue;
        }
        if CHOICES.get(i).is_some_and(|choice| app.ui.widget(cx, &[*choice]).visible()) {
            for (n, label) in list_labels(app, key).into_iter().enumerate() {
                if Some(&label) != app.s.shown_fields.iter().find(|(k, _, _)| *k == key).map(|(_, _, shown)| shown) {
                    controls.push(Control::List(key, n));
                }
            }
        } else {
            rows.push((key, app.ui.label(cx, &[LABELS[i]]).text()));
        }
    }
    for key in props_check_boxes() {
        if app.ui.widget(cx, &[key]).visible() {
            controls.push(Control::Toggle(key));
        }
    }
    if app.ui.widget(cx, ids!(cylinder_other_end)).visible() {
        controls.push(Control::OtherEnd);
    }
    (rows, controls)
}

/// Every check box of the properties panel, read from the panel's own layout.
fn props_check_boxes() -> Vec<LiveId> {
    let layout = include_str!("../../layout.rs");
    let props = &layout[layout.find("props := View{").unwrap()..];
    let props = &props[..props.find("readouts := View{").unwrap()];
    props.lines().filter_map(|line| {
        let (name, rest) = line.trim().split_once(" := ")?;
        rest.starts_with("CheckBox").then(|| LiveId::from_str(name))
    }).collect()
}

/// A value that the row accepts and that no row of the fixtures holds.
fn typed_for(caption: &str) -> &'static str {
    if caption.contains("Count") || caption == "Points" { "6" } else if caption.contains("Angle") { "33" } else { "7.25" }
}

/// The entries of a row's list, as its list shows them; at most four, so that a list of screw
/// sizes does not make the table a hundred rows longer.
fn list_labels(app: &App, key: LiveId) -> Vec<String> {
    let Some(id) = app.s.props_item else { return Vec::new() };
    let Some((_, field, shown)) = app.s.shown_fields.iter().find(|(k, _, _)| *k == key) else { return Vec::new() };
    let Some(kind) = field_choices::field_kind(&app.s.doc, id) else { return Vec::new() };
    let Some(choices) = field_choices::Choices::for_field(kind, *field) else { return Vec::new() };
    // Every End, depth rule, kind and Measure as; of a longer list (screw sizes, axes, planes),
    // the first two that differ from what is shown.
    use field_choices::Choices;
    let whole = matches!(choices, Choices::End(_) | Choices::HoleDepth | Choices::HoleKind | Choices::AxisMeasure);
    choices.labels(&app.s.doc, shown).into_iter().take(if whole { 5 } else { 3 }).collect()
}

/// Change the control as its widget does, leaving the focus in the typed row. Answers the
/// value the control took, or None when the document refused it.
fn change(app: &mut App, cx: &mut Cx, id: ItemId, control: Control) -> Option<String> {
    let before = app.s.doc.to_json();
    match control {
        Control::List(key, n) => {
            let label = list_labels(app, key).get(n)?.clone();
            app.choose_field_value(cx, id, key, label.clone());
            (app.s.doc.to_json() != before).then_some(label)
        }
        Control::Toggle(key) => {
            let check = app.ui.check_box(cx, &[key]);
            let value = !check.active(cx);
            let actions = cx.capture_actions(|cx| cx.widget_action(check.widget_uid(), CheckBoxAction::Change(value)));
            app.handle_actions(cx, &actions);
            (app.s.doc.to_json() != before).then(|| value.to_string())
        }
        Control::OtherEnd => {
            let button = app.ui.button(cx, ids!(cylinder_other_end));
            let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
            round(app, cx);
            (app.s.doc.to_json() != before).then(|| "the other end".to_owned())
        }
    }
}

enum Outcome {
    /// The control's value, which stands in the file.
    Held(String),
    /// The document refused this value of the control (Up to Face with no face picked).
    Refused,
    Failed(String),
}

/// One run of one pair.
fn run(panel: &str, id: ItemId, key: LiveId, caption: &str, control: Control, exit: Exit, answer_after: bool) -> Outcome {
    match run_once(panel, id, key, caption, control, exit, answer_after) {
        Ok(Some(value)) => Outcome::Held(value),
        Ok(None) => Outcome::Refused,
        Err(e) => Outcome::Failed(e),
    }
}

fn run_once(panel: &str, id: ItemId, key: LiveId, caption: &str, control: Control, exit: Exit, answer_after: bool) -> Result<Option<String>, String> {
    let (mut cx, mut app) = opened(BRACKET);
    assert_eq!(fixture(&mut app, &mut cx, panel), id);
    let folder = TempPlace::new("draft2-meanings");
    let path = folder.join("bracket.solid");
    app.s.path = Some(path.clone());
    type_size(&mut app, &mut cx, CHAMFER, "15");
    let answer = take_failed_history(&mut app, &mut cx);
    let id = show(&mut app, &mut cx, panel, id);
    let typed = typed_for(caption);
    let shown = app.ui.text_input(&cx, &[key]).text();
    if shown == typed {
        return Err(format!("the row already shows {typed}"));
    }
    type_in(&app, &mut cx, key, typed);
    let mut answer = Some(answer);
    if !answer_after {
        deliver(&mut app, &mut cx, answer.take().unwrap());
    }
    let Some(value) = change(&mut app, &mut cx, id, control) else { return Ok(None) };
    let left = app.s.doc.to_json();
    if let Some(answer) = answer {
        deliver(&mut app, &mut cx, answer);
    }
    let after_change = app.ui.text_input(&cx, &[key]).text();
    match exit {
        Exit::Return => {
            let text = app.ui.text_input(&cx, &[key]).text();
            field_action(&mut app, &mut cx, key, TextInputAction::Returned(text, Default::default()));
        }
        Exit::Blur => {
            app.ui.widget(&cx, ids!(viewport)).set_key_focus(&mut cx);
            field_action(&mut app, &mut cx, key, TextInputAction::KeyFocusLost);
        }
        Exit::Escape => field_action(&mut app, &mut cx, key, TextInputAction::Escaped),
    }
    round(&mut app, &mut cx);
    app.command(&mut cx, Command::Save);
    app.replay_deferred_input(&mut cx);
    wait_for_file(&mut cx, &mut app);
    let saved = Document::open(&path).map_err(|e| format!("open: {e}"))?;
    let expected = Document::from_json(&left).unwrap().to_json();
    if saved.to_json() != expected {
        return Err(format!("the file is not what the control left (control set to {value}; the row showed {after_change:?} after it; status {:?})",
            app.ui.label(&cx, ids!(status)).text()));
    }
    let row = ROW_VIEWS[panel_text::ROWS.iter().position(|k| *k == key).unwrap()];
    if after_change == typed && app.ui.view(&cx, &[row]).visible() && app.ui.widget(&cx, &[key]).visible() {
        return Err(format!("the row still shows the stale {typed} after the control changed"));
    }
    Ok(Some(value))
}

/// The panel's typed rows and its controls, as shown.
fn pairs_controls(panel: &str) -> (ItemId, Vec<Control>) {
    let (id, _, controls) = shown(panel);
    (id, controls)
}

fn shown(panel: &str) -> (ItemId, Vec<(LiveId, String)>, Vec<Control>) {
    let (mut cx, mut app) = opened(BRACKET);
    let id = fixture(&mut app, &mut cx, panel);
    let shown_id = show(&mut app, &mut cx, panel, id);
    assert!(panel == AXIS_DIMENSION || shown_id == id);
    let (rows, controls) = shown_panel(&app, &cx);
    (id, rows, controls)
}

/// The pairs of one panel, generated from the panel as shown.
fn pairs(panel: &str) -> (ItemId, Vec<(LiveId, String, Control)>) {
    let (id, rows, controls) = shown(panel);
    let pairs = rows.iter().flat_map(|(key, caption)| controls.iter().map(|c| (*key, caption.clone(), *c))).collect();
    (id, pairs)
}

/// Controls that cannot be changed in this test, and why: none so far.
const UNCHANGEABLE: [(&str, Control); 0] = [];

fn table(panel: &str) {
    let (id, pairs) = pairs(panel);
    assert!(!pairs.is_empty(), "{panel}: the panel shows no typed row with a control");
    let mut failures = Vec::new();
    let mut lines = Vec::new();
    let mut changed = std::collections::HashSet::new();
    'pairs: for (key, caption, control) in pairs {
        for exit in [Exit::Return, Exit::Blur, Exit::Escape] {
            for answer_after in [false, true] {
                let line = format!("{panel}: {caption} typed, {control:?} changed, answer {} the change, {exit:?}",
                    if answer_after { "after" } else { "before" });
                match run(panel, id, key, &caption, control, exit, answer_after) {
                    Outcome::Held(value) => {
                        changed.insert(match control { Control::List(key, _) => Control::List(key, 0), c => c });
                        lines.push(format!("{line}: control {value} stands, the file holds no typed value"));
                    }
                    Outcome::Refused => {
                        println!("MEANING {panel}: {caption} typed, {control:?}: the document refuses this value of the control; not a pair");
                        continue 'pairs;
                    }
                    Outcome::Failed(e) => failures.push(format!("{line}: {e}")),
                }
            }
        }
    }
    for line in &lines { println!("MEANING {line}"); }
    assert!(failures.is_empty(), "{} of {} runs failed:\n{}", failures.len(), failures.len() + lines.len(), failures.join("\n"));
    // Every control of the panel was changed in at least one run.
    let (_, controls) = pairs_controls(panel);
    for control in controls {
        let control = match control { Control::List(key, _) => Control::List(key, 0), c => c };
        assert!(changed.contains(&control) || UNCHANGEABLE.contains(&(panel, control)), "{panel}: {control:?} was never changed");
    }
}

#[test]
fn every_check_box_of_the_properties_panel_is_a_control_of_its_rows() {
    let boxes = props_check_boxes();
    assert!(boxes.len() >= 8, "{boxes:?}");
    for key in boxes {
        assert!(panel_text::TOGGLES.contains(&key), "{key} is a check box of the properties panel and not in panel_text::TOGGLES");
    }
}

#[test]
fn a_typed_value_belongs_to_the_extrude_cut_as_it_was() { table("Extrude Cut on the part"); }
#[test]
fn a_typed_value_belongs_to_the_extrude_as_it_was() { table("Extrude"); }
#[test]
fn a_typed_value_belongs_to_the_sketch_hole_as_it_was() { table("Hole at sketch points"); }
#[test]
fn a_typed_value_belongs_to_the_cylinder_hole_as_it_was() { table("Hole on a cylinder"); }
#[test]
fn a_typed_value_belongs_to_the_pattern_as_it_was() { table("Linear Pattern"); }
#[test]
fn a_typed_value_belongs_to_the_pattern_in_two_directions_as_it_was() { table("Linear Pattern in two directions"); }
#[test]
fn a_typed_value_belongs_to_the_revolve_as_it_was() { table("Revolve"); }
#[test]
fn a_typed_value_belongs_to_the_mirror_as_it_was() { table("Mirror"); }
#[test]
fn a_typed_value_belongs_to_the_fillet_as_it_was() { table("Fillet"); }
#[test]
fn a_typed_value_belongs_to_the_chamfer_as_it_was() { table("Chamfer"); }
#[test]
fn a_typed_value_belongs_to_the_axis_dimension_as_it_was() { table("Sketch dimension to an axis"); }

/// Every panel of the table has a test of its own above.
#[test]
fn every_panel_of_the_table_is_run() {
    let source = include_str!("meanings.rs");
    for panel in PANELS {
        assert!(source.contains(&format!("{{ table(\"{panel}\"); }}")), "{panel} has no test");
    }
}
