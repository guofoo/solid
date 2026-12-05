//! draft2: a typed value belongs to the field as it was when typed. When another control of
//! the panel changes what a field means, or whether it applies, the draft in the field is
//! dropped; a later Return, blur or Escape commits nothing stale and never undoes the other
//! control (finding N4 of review J2: depth 7 typed on a Blind Cut, End changed to Through
//! All, Return put Blind back and saved it).
//!
//! The table is generated from the panels as they are shown: for every panel below, every
//! row that is typed in (a property row with no list) is paired with every control of the
//! same panel (a row with a list, a check box of the panel, Other end of a Hole on a
//! cylinder). Each pair is run with Return; the first pair of a panel also with blur, with
//! Escape and with the held answer of a failed build released after the control changes.
//! Then Save, and the file is read back. Where the row depends on the control (as the panel
//! describes it, `panel_text::depends_on`), the file holds the document as the control left
//! it and never the typed text; where it does not, the file holds the typed value and the
//! control's value both.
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
    let id = s.inputs().rows()[0];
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
    /// The control's value, which stands in the file, and whether the typed value was taken.
    Held(String, bool),
    /// The document refused this value of the control (Up to Face with no face picked).
    Refused,
    Failed(String),
}

/// One panel's window, opened once and put back between runs.
struct Bench {
    cx: Cx,
    app: App,
    id: ItemId,
    base: String,
    path: std::path::PathBuf,
    _folder: TempPlace,
}

impl Bench {
    fn open(panel: &str) -> Self {
        let (mut cx, mut app) = opened(BRACKET);
        let id = fixture(&mut app, &mut cx, panel);
        let folder = TempPlace::new("draft2-meanings");
        let path = folder.join("bracket.solid");
        app.s.path = Some(path.clone());
        let base = app.s.doc.to_json();
        Bench { cx, app, id, base, path, _folder: folder }
    }

    /// Undo back to the panel's document, the focus out of every field.
    fn reset(&mut self) -> bool {
        let Bench { cx, app, .. } = self;
        app.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        for _ in 0..6 {
            if app.s.doc.to_json() == self.base { break; }
            if !app.command(cx, Command::Undo) { break; }
            round(app, cx);
        }
        // A draft left by a refused control is not carried into the next run.
        app.pick(cx, None, false);
        app.refresh_panels(cx);
        app.s.doc.to_json() == self.base
    }
}

/// One run of one pair: type, change the control, leave the field by `exit`, Save, read the
/// file. `answer_after`: the failed history of Chamfer 1 at 15 mm is held while the value is
/// typed and the control changed, and released after.
fn run(bench: &mut Bench, panel: &str, key: LiveId, caption: &str, control: Control, exit: Exit, answer_after: bool) -> Outcome {
    match run_once(bench, panel, key, caption, control, exit, answer_after) {
        Ok(Some((value, taken))) => Outcome::Held(value, taken),
        Ok(None) => Outcome::Refused,
        Err(e) => Outcome::Failed(e),
    }
}

fn run_once(bench: &mut Bench, panel: &str, key: LiveId, caption: &str, control: Control, exit: Exit, answer_after: bool)
    -> Result<Option<(String, bool)>, String> {
    if !bench.reset() || answer_after || panel == AXIS_DIMENSION {
        *bench = Bench::open(panel);
    }
    let Bench { cx, app, path, .. } = bench;
    let mut answer = None;
    if answer_after {
        type_size(app, cx, CHAMFER, "15");
        answer = Some(take_failed_history(app, cx));
    }
    let id = show(app, cx, panel, bench.id);
    let typed = typed_for(caption);
    let shown = app.ui.text_input(cx, &[key]).text();
    if shown == typed {
        return Err(format!("the row already shows {typed}"));
    }
    type_in(app, cx, key, typed);
    let field = app.s.shown_fields.iter().find(|(k, _, _)| *k == key).map(|(_, f, _)| *f).ok_or("the row has no field")?;
    let Some(value) = change(app, cx, id, control) else { return Ok(None) };
    // What the row depends on, as the panel describes it after the change.
    let index = panel_text::ROWS.iter().position(|k| *k == key).unwrap();
    let depends = app.s.panel_text.meaning.rows.get(index).and_then(|(_, d)| *d);
    let control_key = match control { Control::List(key, _) | Control::Toggle(key) => key, Control::OtherEnd => live_id!(cylinder_other_end) };
    let depends = depends.is_none_or(|d| d.contains(&control_key));
    let left = app.s.doc.to_json();
    let control_shown = match control {
        Control::List(key, _) => app.s.shown_fields.iter().find(|(k, _, _)| *k == key).map(|(_, _, t)| t.clone()),
        _ => None,
    };
    if let Some(answer) = answer {
        deliver(app, cx, answer);
    }
    let after_change = app.ui.text_input(cx, &[key]).text();
    match exit {
        Exit::Return => {
            let text = app.ui.text_input(cx, &[key]).text();
            field_action(app, cx, key, TextInputAction::Returned(text, Default::default()));
        }
        Exit::Blur => {
            app.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            field_action(app, cx, key, TextInputAction::KeyFocusLost);
        }
        Exit::Escape => field_action(app, cx, key, TextInputAction::Escaped),
    }
    round(app, cx);
    app.command(cx, Command::Save);
    app.replay_deferred_input(cx);
    wait_for_file(cx, app);
    let saved = Document::open(&*path).map_err(|e| format!("open: {e}"))?;
    let status = app.ui.label(cx, ids!(status)).text();
    if depends || exit == Exit::Escape {
        // The draft is dropped: the file holds what the control left.
        let expected = Document::from_json(&left).unwrap().to_json();
        if saved.to_json() != expected {
            return Err(format!("the file is not what the control left (control set to {value}; the row showed {after_change:?} after it; status {status:?})"));
        }
        let row = ROW_VIEWS[index];
        if depends && after_change == typed && app.ui.view(cx, &[row]).visible() && app.ui.widget(cx, &[key]).visible() {
            return Err(format!("the row still shows the stale {typed} after the control changed"));
        }
        return Ok(Some((value, false)));
    }
    // The control does not change what the row means: the typed value is taken, and the
    // control's value stands beside it. Both are read from the file, shown in a new window.
    let (mut cx2, mut app2) = crate::tests::widget_tree_without_a_window();
    app2.s.doc = saved;
    app2.document_changed(&mut cx2);
    app2.pick(&mut cx2, Some(id), false);
    let read = app2.s.shown_fields.iter().find(|(_, f, _)| *f == field).map(|(_, _, t)| t.clone());
    if read.as_deref() != Some(typed) {
        return Err(format!("the typed {typed} was not taken: the file shows {read:?} (control set to {value}; the row showed {after_change:?}; status {status:?})"));
    }
    let left_doc = Document::from_json(&left).unwrap();
    let stands = match control {
        Control::List(key, _) => app2.s.shown_fields.iter().any(|(k, _, t)| *k == key && Some(t) == control_shown.as_ref()),
        Control::Toggle(key) => app2.ui.check_box(&cx2, &[key]).active(&cx2).to_string() == value,
        Control::OtherEnd => app2.s.doc.cylinder_hole(id).map(|c| c.upper) == left_doc.cylinder_hole(id).map(|c| c.upper),
    };
    if !stands {
        return Err(format!("the control's {value} does not stand in the file"));
    }
    Ok(Some((value, true)))
}

/// The panel's typed rows and its controls, as shown.
fn shown(bench: &mut Bench, panel: &str) -> (Vec<(LiveId, String)>, Vec<Control>) {
    let Bench { cx, app, id, .. } = bench;
    let shown_id = show(app, cx, panel, *id);
    assert!(panel == AXIS_DIMENSION || shown_id == *id);
    shown_panel(app, cx)
}

/// Controls that cannot be changed in this test, and why: none so far.
const UNCHANGEABLE: [(&str, Control); 0] = [];

/// Every pair of the panel (typed row, control value) is run once with Return. One pair,
/// the first, is run again with blur, with Escape, and with the held answer released after
/// the control changes. A control the row depends on drops the draft (the file holds what
/// the control left); one it does not depend on leaves it, and Return takes it.
fn table(panel: &str) {
    let mut bench = Bench::open(panel);
    let (rows, controls) = shown(&mut bench, panel);
    let pairs: Vec<_> = rows.iter().flat_map(|(key, caption)| controls.iter().map(|c| (*key, caption.clone(), *c))).collect();
    assert!(!pairs.is_empty(), "{panel}: the panel shows no typed row with a control");
    let mut failures = Vec::new();
    let mut lines = Vec::new();
    let mut changed = std::collections::HashSet::new();
    let mut extra_done = false;
    for (key, caption, control) in pairs {
        let mut runs = vec![(Exit::Return, false)];
        if !extra_done {
            runs.extend([(Exit::Blur, false), (Exit::Escape, false), (Exit::Return, true)]);
        }
        let mut refused = false;
        for (exit, answer_after) in runs {
            if refused { break; }
            let line = format!("{panel}: {caption} typed, {control:?} changed, {exit:?}{}",
                if answer_after { ", the answer released after the change" } else { "" });
            match run(&mut bench, panel, key, &caption, control, exit, answer_after) {
                Outcome::Held(value, taken) => {
                    extra_done = true;
                    changed.insert(match control { Control::List(key, _) => Control::List(key, 0), c => c });
                    lines.push(format!("{line}: control {value} stands, {}", if taken { "the typed value is taken" } else { "the file holds no typed value" }));
                }
                Outcome::Refused => {
                    println!("MEANING {panel}: {caption} typed, {control:?}: the document refuses this value of the control; not a pair");
                    refused = true;
                }
                Outcome::Failed(e) => {
                    extra_done = true;
                    failures.push(format!("{line}: {e}"));
                }
            }
        }
    }
    for line in &lines { println!("MEANING {line}"); }
    assert!(failures.is_empty(), "{} of {} runs failed:\n{}", failures.len(), failures.len() + lines.len(), failures.join("\n"));
    // Every control of the panel was changed in at least one run.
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

/// The other side: a typed Offset on Mirror 1 is kept through what changes nothing it
/// depends on (review K): a rename of another row, another part's build answering, and an
/// Undo of an edit made in another field. Return, Save: the file holds the typed Offset.
#[test]
fn a_typed_value_is_kept_through_what_does_not_change_its_meaning() {
    type Interpose = fn(&mut App, &mut Cx);
    let rename: Interpose = |app, cx| {
        let message = crate::fields::apply_field(&mut app.s.doc, 1, Field::Name, "Base sketch");
        app.status(cx, &message);
        app.document_changed(cx);
    };
    let other_part: Interpose = |app, cx| {
        let other = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(other, [0., 300., 0.]);
        app.document_changed(cx);
        round(app, cx);
    };
    let undo: Interpose = |app, cx| { app.command(cx, Command::Undo); };
    for (case, before, interpose) in [
        ("a rename of another row", None, rename),
        ("another part built and answering", None, other_part),
        ("Undo of a rename made in the Name field before typing", Some("Mirror of the lugs"), undo),
    ] {
        let mut bench = Bench::open("Mirror");
        let Bench { cx, app, path, .. } = &mut bench;
        if let Some(text) = before {
            let message = crate::fields::apply_field(&mut app.s.doc, 7, Field::Name, text);
            app.status(cx, &message);
            app.document_changed(cx);
            round(app, cx);
        }
        app.pick(cx, Some(7), false);
        let key = live_id!(param1);
        assert_eq!(app.ui.label(cx, ids!(param1_label)).text(), "Offset");
        type_in(app, cx, key, "7.25");
        interpose(app, cx);
        let shown = app.ui.text_input(cx, &[key]).text();
        let text = shown.clone();
        field_action(app, cx, key, TextInputAction::Returned(text, Default::default()));
        round(app, cx);
        app.command(cx, Command::Save);
        app.replay_deferred_input(cx);
        wait_for_file(cx, app);
        let saved = Document::open(&*path).unwrap();
        let offset = match saved.item(7).map(|i| &i.kind) { Some(solid_model::Kind::Mirror { offset, .. }) => *offset, _ => f64::NAN };
        let name = saved.item(7).map(|i| i.name.clone()).unwrap_or_default();
        println!("KEPT? {case}: the field shows {shown:?} after it; the file holds Offset {offset}, Mirror named {name:?}");
        assert_eq!(offset, 7.25, "{case}: the typed Offset was lost");
    }
}
