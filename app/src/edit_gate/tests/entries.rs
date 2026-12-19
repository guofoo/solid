//! N-348: the table that enters where the window's inputs enter.
//!
//! Review BH's second read found that a refused input still changed something, by three routes
//! the table above could not see, because it entered behind them: it set the picks itself and
//! gave the view's click as `double: false`. Here every input is given, and every state made,
//! through the entry the window uses: a button pressed (with the focus of a field in hand lost in
//! the same batch, as the platform reports it), a click of the view whose press the view itself
//! counts (`press_view`: the platform's `Event::MouseDown`, at its time), the view's pick as
//! `viewport_actions` hands it to `sketch_pick`, a label clicked, a key in `sketch_key`, a field's
//! exit and the size bar's Return as their text inputs report them.
//!
//! The law each cell asserts (N-348): while the gate is closed an input that would change the
//! sketch is refused whole and first, and then (a) nothing in hand has changed (`in_hand`, the
//! file), and (b) the same input given again after the answer writes byte for byte the file of
//! a control that gave it once after the answer.
//!
//! The three findings are named cells with their hand figures (`a_refused_pick_*`,
//! `a_refused_field_exit_*` and `a_refused_click_*`); the reviewer's sweep (`second/matrix.rs`,
//! 37 states by the inputs) is `the_sweep_*`. Its states are made as the reviewer made them, in
//! the check that runs from Open with the gate opened for the making (`opened_for`), but through
//! the window's entries; a reference being chosen needs the part's edges, which a check has not,
//! so that state is made after the answer and the check started by Undo.
use super::*;

/// Review BH's `marked` with the closed triangle (Lines 7, 8 and 9 through Points 9, 10 and 11)
/// and the separate Line 10 (Points 12 and 13): the part of the first finding.
const PICKS_PART: &str = include_str!("../../../../docs/notes/2026-12-14/review-bh-evidence/second-read/finding1-input.solid.unchecked");
/// Places of the triangle and of Line 10 (mm in the sketch): a quarter along each line, its points.
const LINE_7: P2 = [-31.75, 44.];
const LINE_8: P2 = [-25.5, 41.5];
const LINE_10: P2 = [-15.5, 35.75];
const POINT_9: P2 = [-33., 45.];
const POINT_10: P2 = [-28., 41.];
const POINT_11: P2 = [-18., 43.];
const POINT_12: P2 = [-18., 37.];
/// Up the vertical axis, clear of the sketch.
const AXIS: P2 = [0., 52.];
/// A circle added for Tangent, clear of the rest: its right-hand point.
const ROUND: P2 = [-41., 33.];

thread_local! {
    /// The platform's clock for the presses a test gives (s): each press comes after the last.
    static CLOCK: std::cell::Cell<f64> = const { std::cell::Cell::new(0.) };
}

/// A press of the window at `at` (mm) as the platform gives it to the view: `Event::MouseDown`
/// at its place and time, `after` seconds after the last press. The view counts every press it
/// hears (its count of taps, N-360). The press comes marked as handled, so the view makes no hit
/// of it: a hit captures the press, and only the platform's own loop lets a capture go (a test
/// window that is drawn would keep it, and every build would wait for the release); and the
/// view's camera is not the test's projection. The caller gives the click the view would send
/// at the test's place. Whether the view takes the press as the second of a double click.
pub(super) fn press_view(app: &mut App, cx: &mut Cx, at: P2, after: f64) -> bool {
    let time = CLOCK.with(|c| { c.set(c.get() + after); c.get() });
    let px = dimensions::Projects::project(&Projection, at).unwrap();
    let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
    let view = app.ui.widget(cx, ids!(viewport));
    let handled = std::cell::Cell::new(view.area());
    let down = Event::MouseDown(MouseDownEvent {
        abs: dvec2(px[0], px[1]), button: MouseButton::PRIMARY, window_id, modifiers: Default::default(), handled, time,
    });
    view.handle_event(cx, &down, &mut Scope::empty());
    app.ui.solid_viewport(cx, ids!(viewport)).last_press_second()
}

/// Seconds between two presses the platform counts as one click after another (well inside its
/// double-click time), and a pause past it.
pub(super) const AT_ONCE: f64 = 0.1;
pub(super) const PAUSE: f64 = 2.;

/// The view's count of taps for a press at `at`: `count` 1 is a press after a pause, 2 a press
/// at once after the last (which the platform counts as its second when it was at this place).
fn tap(app: &mut App, cx: &mut Cx, at: P2, count: u32) -> bool {
    press_view(app, cx, at, if count >= 2 { AT_ONCE } else { PAUSE })
}

/// A click of the view at `at` (mm), as the view gives it: hovered, pressed (the platform's
/// press, which the view counts) and clicked, `double` as the view takes the press.
pub(super) fn view_click(app: &mut App, cx: &mut Cx, at: P2, count: u32) {
    viewport(app, cx, ViewportAction::SketchHover { point: at, snap: Snap::Free, reach: REACH });
    let double = tap(app, cx, at, count);
    viewport(app, cx, ViewportAction::SketchClick { point: at, raw: at, reach: REACH, snap: Snap::Free, additive: false, double });
}

/// A pick of the view at `at` (mm), as `viewport_actions` hands the view's pick to `sketch_pick`.
fn view_pick(app: &mut App, cx: &mut Cx, at: P2, count: u32, additive: bool) {
    let double = tap(app, cx, at, count);
    let px = dimensions::Projects::project(&Projection, at).unwrap();
    app.sketch_pick(cx, px, None, additive, double, &Projection);
}

/// A label of the drawing clicked, as the view reports it.
pub(super) fn label_click(app: &mut App, cx: &mut Cx, id: u32) {
    viewport(app, cx, ViewportAction::LabelClick { id: u64::from(id), additive: false, plane_hit: None });
}

/// A button pressed. A field that holds typed text loses the focus in the same batch, as the
/// platform reports a press elsewhere (`field`).
pub(super) fn press(app: &mut App, cx: &mut Cx, button: &[LiveId], field: Option<LiveId>) {
    let uid = app.ui.button(cx, button).widget_uid();
    let field = field.map(|key| app.ui.text_input(cx, &[key]).widget_uid());
    let actions = cx.capture_actions(|cx| {
        if let Some(field) = field { cx.widget_action(field, TextInputAction::KeyFocusLost); }
        cx.widget_action(uid, ButtonAction::Clicked(Default::default()));
    });
    app.handle_actions(cx, &actions);
}

/// The window drawn as the platform draws it (a test window of 1400 by 900 points): its widgets
/// have their places, so a key focus given names the widget that has it (`in_hand`).
pub(super) fn draw(app: &mut App, cx: &mut Cx) {
    for window in cx.windows.id_iter().collect::<Vec<_>>() {
        let geom = &mut cx.windows[window].window_geom;
        geom.inner_size = dvec2(1400., 900.);
        geom.dpi_factor = 1.;
    }
    cx.redraw_all();
    let event = Event::Draw(std::mem::take(&mut cx.new_draw_event));
    app.handle_event(cx, &event);
}

/// Text typed into a field: the window drawn, the field given the focus and the text, and it
/// says it changed.
pub(super) fn type_into(app: &mut App, cx: &mut Cx, path: &[LiveId], text: &str) {
    draw(app, cx);
    let input = app.ui.text_input(cx, path);
    input.set_key_focus(cx);
    app.type_into_field(&input, cx, text);
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Changed(text.into())));
    app.handle_actions(cx, &actions);
}

/// A field's Return (the numpad's Enter is reported the same), as its text input reports it.
pub(super) fn returned(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let input = app.ui.text_input(cx, path);
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Returned(input.text(), Default::default())));
    app.handle_actions(cx, &actions);
}

/// The button of a sketch command in the window.
fn button_of(command: SketchCommand) -> &'static [LiveId] {
    use dimensions::Command as R;
    match command {
        SketchCommand::Constrain(r) => match r {
            R::Horizontal => ids!(sketch_horizontal), R::Vertical => ids!(sketch_vertical),
            R::Parallel => ids!(sketch_parallel), R::Perpendicular => ids!(sketch_perpendicular),
            R::Tangent => ids!(sketch_tangent), R::Equal => ids!(sketch_equal), R::Coincident => ids!(sketch_coincident),
            R::Fix => ids!(sketch_fix), R::Dimension => ids!(sketch_dimension), R::Midpoint => ids!(sketch_midpoint),
        },
        SketchCommand::Fillet => ids!(sketch_fillet),
        SketchCommand::Copy(CopyTool::Mirror) => ids!(sketch_mirror),
        SketchCommand::Copy(CopyTool::Row) => ids!(sketch_row),
        SketchCommand::Copy(CopyTool::Ring) => ids!(sketch_ring),
        SketchCommand::Copy(CopyTool::Offset) => ids!(sketch_offset),
        // A copy's form applies by its Apply; a pick command's picks by the pick panel's Apply.
        SketchCommand::ApplyPattern(CopyTool::Row | CopyTool::Ring) => ids!(copy_apply),
        SketchCommand::ApplyPattern(_) => ids!(sketch_pick_apply),
        SketchCommand::Part(Action::Convert) => ids!(convert),
        SketchCommand::Part(Action::Replace) => ids!(replace_edge),
        SketchCommand::Part(Action::Release) => ids!(release_edge),
        SketchCommand::Tool(tool) => match tool {
            SketchTool::Line => ids!(sketch_line), SketchTool::Rectangle => ids!(sketch_rectangle),
            SketchTool::Circle => ids!(sketch_circle), SketchTool::Centreline => ids!(sketch_centreline),
            SketchTool::Slot => ids!(sketch_slot), SketchTool::Path => ids!(sketch_path), SketchTool::Pick => ids!(sketch_pick),
            // Dimension with nothing picked takes the Dimension tool.
            SketchTool::Dimension => ids!(sketch_dimension), SketchTool::CentreRectangle => ids!(sketch_centre_rect),
            SketchTool::Trim => ids!(sketch_trim), SketchTool::Point => ids!(sketch_point),
        },
        SketchCommand::Arc => ids!(sketch_arc),
        SketchCommand::Finish => ids!(finish_sketch),
        other => panic!("no button for {other:?}"),
    }
}

pub(super) fn command(app: &mut App, cx: &mut Cx, command: SketchCommand) {
    let field = typed_field(app, cx);
    press(app, cx, button_of(command), field);
}

/// The Properties field whose text is typed (not what it shows from the document), if any.
pub(super) fn typed_field(app: &App, cx: &Cx) -> Option<LiveId> {
    app.s.shown_fields.iter().find(|(key, _, shown)| app.ui.text_input(cx, &[*key]).text() != *shown).map(|(key, ..)| *key)
}

/// Length 1's Value field, shown once its label is picked.
pub(super) fn length_field(app: &mut App, cx: &mut Cx) -> LiveId {
    app.refresh_panels(cx);
    app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(LENGTH_1)).map(|(k, ..)| *k)
        .unwrap_or_else(|| panic!("Length 1's Value field; said {:?}", app.status_text()))
}

/// What is in hand (N-348 (a)), the file apart: the tool and its draft, the selection and a
/// command's gathered picks, the command, a copy waiting, a reference being chosen, a drag, the
/// size typed in the bar, every field's text, the support edges picked; and (N-360) the widget
/// the key focus is given to and the view's count of taps.
pub(super) fn in_hand(app: &App, cx: &Cx) -> String {
    let e = app.s.editor.as_ref().unwrap();
    let fields: Vec<String> = app.s.shown_fields.iter().map(|(k, _, shown)| format!("{:?}/{shown:?}", app.ui.text_input(cx, &[*k]).text())).collect();
    let taps = app.ui.solid_viewport(cx, ids!(viewport)).taps().map(|t| t.count());
    format!("{:?} {} picks {:?} command {:?} copy {:?} reference {} drag {} size {:?} fields {fields:?} sources {} focus {} taps {taps:?}",
        e.drawing.tool, e.drawing.draft_for_tests(), e.picked, e.pick_session.as_ref().map(|s| s.command()), e.pending_copy,
        e.choosing_reference, e.drag.is_some(), app.ui.text_input(cx, ids!(sketch_size)).text(), e.source_picks.len(), focus(app, cx))
}

/// The widget the key focus is given to, as the platform will give it (the next focus): a
/// field by what it shows, the size bar, the view, nothing, or another widget. A widget not drawn
/// since it was shown has no place, and a focus given to it reads as nothing.
pub(super) fn focus(app: &App, cx: &Cx) -> String {
    let next = cx.next_key_focus();
    if next.is_empty() { return "none".into(); }
    if let Some((_, _, shown)) = app.s.shown_fields.iter().find(|(k, ..)| app.ui.text_input(cx, &[*k]).area() == next) {
        return format!("the field showing {shown:?}");
    }
    let named: [(&[LiveId], &str); 3] = [(ids!(sketch_size), "size"), (ids!(viewport), "view"), (ids!(close_cancel), "prompt's Cancel")];
    named.iter().find(|(path, _)| app.ui.widget(cx, path).area() == next).map_or("another widget".into(), |(_, name)| (*name).into())
}

/// Whether a field has the focus, as the platform will give it (the next focus: a test window
/// is drawn by `draw`, but the platform's loop, which moves the focus, does not run). A field
/// with no place (not drawn) has not.
pub(super) fn focused(app: &App, cx: &Cx, key: LiveId) -> bool {
    let area = app.ui.text_input(cx, &[key]).area();
    !area.is_empty() && (cx.has_key_focus(area) || cx.next_key_focus() == area)
}

pub(super) fn refused_now() -> bool {
    edit_gate::REFUSED_WITH.with(|r| r.borrow_mut().take()).is_some()
}

/// Every new relation of the sketch as written.
fn added(before: &str, app: &App) -> Vec<Constraint> {
    let old = &features::sketch(&Document::from_json(before).unwrap(), SKETCH).unwrap().constraints.clone();
    features::sketch(&app.s.doc, SKETCH).unwrap().constraints.iter()
        .filter(|(k, _)| !old.iter().any(|o| o.0 == *k)).map(|(_, c)| *c).collect()
}

fn point_at(app: &App, id: u32) -> P2 {
    lookup(&app.s.doc.sketch_geometry(SKETCH).unwrap().points, id).unwrap()
}

// --- The first finding: a pick while a command waits for it. ---

/// Review BH's first finding's start: Sketch 3 checked, Length 1 made 14 through its field
/// (for Redo, undone and checked), the picks cleared; the command pressed with nothing
/// picked; then Undo (or Redo) pressed: the check runs, the command waits for its picks.
fn waiting(relation: SketchCommand, step: Step, round: bool) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let mut doc = Document::from_json(PICKS_PART).unwrap();
    if round {
        doc.sketch_add(SKETCH, Outline::Circle { center: [ROUND[0] - 4., ROUND[1]], radius: 4. }).unwrap();
        doc = Document::from_json(&doc.to_json()).unwrap();
    }
    app.s.doc = doc;
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    release_all(&mut app, &mut cx);
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    release_all(&mut app, &mut cx);
    label_click(&mut app, &mut cx, LENGTH_1);
    let key = length_field(&mut app, &mut cx);
    type_into(&mut app, &mut cx, &[key], "14");
    returned(&mut app, &mut cx, &[key]);
    release_all(&mut app, &mut cx);
    assert!(app.status_text().starts_with("Length 1 = 14 mm") || length_of(&app) == 14., "said {:?}", app.status_text());
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    if step == Step::Redo {
        press(&mut app, &mut cx, ids!(undo), None);
        release_all(&mut app, &mut cx);
    }
    command(&mut app, &mut cx, relation);
    assert!(app.s.editor.as_ref().unwrap().pick_session.is_some(), "{relation:?} waits for its picks: {:?}", app.status_text());
    hold_nested(&mut app);
    press(&mut app, &mut cx, if step == Step::Undo { ids!(undo) } else { ids!(redo) }, None);
    assert!(app.s.unchecked_editor().is_some(), "{relation:?} {step:?}: the check runs");
    assert!(app.s.editor.as_ref().unwrap().pick_session.is_some(), "{relation:?} {step:?}: still waiting");
    (cx, app)
}

pub(super) fn length_of(app: &App) -> f64 {
    dimensions::value(lookup(&features::sketch(&app.s.doc, SKETCH).unwrap().constraints, LENGTH_1).unwrap()).unwrap()
}

/// Escape, Finish Sketch, the part built: the file, and Extrude 3's volume.
pub(super) fn done(app: &mut App, cx: &mut Cx) -> (String, f64) {
    app.sketch_key(cx, KeyCode::Escape, false);
    let (file, _, volume) = finished(app, cx);
    (file, volume)
}

/// The first finding as the reviewer made it, with its hand figures: Horizontal waiting, a
/// click on Line 7 during the check refused with the selection untouched, then Line 10 after
/// the answer: Horizontal on Line 10 alone, Point 9 still at (-33, 45), and Extrude 3 at 3675 mm3
/// after Undo (Length 1 12: 100 x 12 x 3 and the triangle's 25 mm2 x 3), 4275 after Redo (14).
/// The same for Fix: Point 9 refused, Point 10 fixed alone. Each against its control.
#[test]
fn a_refused_pick_leaves_the_selection_and_the_next_pick_writes_one_relation() {
    let mut faults = Vec::new();
    let mut cells = 0;
    use dimensions::Command as R;
    for (relation, refused_at, then_at) in [(R::Horizontal, LINE_7, LINE_10), (R::Fix, POINT_9, POINT_10)] {
        for step in [Step::Undo, Step::Redo] {
            cells += 1;
            let mut wrong = Vec::new();
            let (mut cx, mut app) = waiting(SketchCommand::Constrain(relation), step, false);
            let before = app.s.doc.to_json();
            let hand = in_hand(&app, &cx);
            view_pick(&mut app, &mut cx, refused_at, 1, false);
            if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
            if in_hand(&app, &cx) != hand { wrong.push(format!("in hand {} for {hand}", in_hand(&app, &cx))); }
            if app.s.doc.to_json() != before { wrong.push("file CHANGED".into()); }
            release_all(&mut app, &mut cx);
            view_pick(&mut app, &mut cx, then_at, 1, false);
            let new = added(&before, &app);
            let point_9 = point_at(&app, 9);
            let (file, volume) = done(&mut app, &mut cx);
            let (mut cx, mut control) = waiting(SketchCommand::Constrain(relation), step, false);
            release_all(&mut control, &mut cx);
            view_pick(&mut control, &mut cx, then_at, 1, false);
            let (theirs, _) = done(&mut control, &mut cx);
            let one = match relation {
                R::Horizontal => matches!(new.as_slice(), [Constraint::Horizontal(10)]),
                _ => matches!(new.as_slice(), [Constraint::Fix(10)]),
            };
            if !one { wrong.push(format!("wrote {new:?}")); }
            if point_9 != POINT_9 { wrong.push(format!("Point 9 at {point_9:?}")); }
            let base = if step == Step::Undo { 100. * 12. * 3. } else { 100. * 14. * 3. };
            if (volume - (base + 75.)).abs() > 1e-6 { wrong.push(format!("{volume} mm3 for {}", base + 75.)); }
            if file != theirs { wrong.push("file not the control's".into()); }
            if !wrong.is_empty() { faults.push(format!("{relation:?} {step:?}: {}", wrong.join(", "))); }
            app.s.gate = None;
            control.s.gate = None;
        }
    }
    eprintln!("edit gate picks: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The reviewer's retried picks: each pick command waiting through Undo, its picks given during
/// the check (each refused, nothing in hand changed) and again after the answer, the first of
/// them at once at the same place (a press the platform counts as the second): the file is the
/// control's, which gave them once after the answer. Horizontal, Vertical and Coincident on two
/// points, Parallel on Lines 7 and 10, Perpendicular and Equal on Lines 7 and 8, Midpoint on
/// Point 12 and Line 8,
/// Fix on Point 9, Tangent on Line 7 and a circle, Mirror of Line 7 about the vertical axis,
/// Fillet at the corner Point 10.
#[test]
fn a_refused_pick_given_again_after_the_answer_is_the_controls() {
    use dimensions::Command as R;
    let rows: Vec<(SketchCommand, Vec<P2>)> = vec![
        (SketchCommand::Constrain(R::Horizontal), vec![POINT_9, POINT_10]),
        (SketchCommand::Constrain(R::Vertical), vec![POINT_9, POINT_10]),
        (SketchCommand::Constrain(R::Coincident), vec![POINT_12, POINT_11]),
        (SketchCommand::Constrain(R::Parallel), vec![LINE_7, LINE_10]),
        (SketchCommand::Constrain(R::Perpendicular), vec![LINE_7, LINE_8]),
        (SketchCommand::Constrain(R::Equal), vec![LINE_7, LINE_8]),
        (SketchCommand::Constrain(R::Midpoint), vec![POINT_12, LINE_8]),
        (SketchCommand::Constrain(R::Fix), vec![POINT_9]),
        (SketchCommand::Constrain(R::Tangent), vec![LINE_7, ROUND]),
        (SketchCommand::Copy(CopyTool::Mirror), vec![LINE_7, AXIS]),
        (SketchCommand::Fillet, vec![POINT_10]),
    ];
    let mut faults = Vec::new();
    let mut cells = 0;
    for (relation, picks) in rows {
        let round = matches!(relation, SketchCommand::Constrain(R::Tangent));
        cells += 1;
        let mut wrong = Vec::new();
        let (mut cx, mut app) = waiting(relation, Step::Undo, round);
        let before = app.s.doc.to_json();
        let hand = in_hand(&app, &cx);
        for &at in &picks {
            view_pick(&mut app, &mut cx, at, 1, false);
            if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
            if in_hand(&app, &cx) != hand { wrong.push(format!("in hand {} for {hand}", in_hand(&app, &cx))); }
        }
        if app.s.doc.to_json() != before { wrong.push("file CHANGED".into()); }
        release_all(&mut app, &mut cx);
        for (i, &at) in picks.iter().enumerate() {
            // A single pick given again is at the place of the refused one, at once.
            let again = i == 0 && picks.len() == 1;
            view_pick(&mut app, &mut cx, at, if again { 2 } else { 1 }, false);
        }
        let new = added(&before, &app).len() + features::sketch(&app.s.doc, SKETCH).unwrap().curves.len();
        let (file, _) = done(&mut app, &mut cx);
        let (mut cx, mut control) = waiting(relation, Step::Undo, round);
        release_all(&mut control, &mut cx);
        for &at in &picks { view_pick(&mut control, &mut cx, at, 1, false); }
        let theirs_new = added(&before, &control).len() + features::sketch(&control.s.doc, SKETCH).unwrap().curves.len();
        let (theirs, _) = done(&mut control, &mut cx);
        if file != theirs { wrong.push(format!("file not the control's ({new} relations and curves for {theirs_new})")); }
        if added(&before, &control).is_empty() && features::sketch(&control.s.doc, SKETCH).unwrap().curves.len() == 10 + usize::from(round) {
            wrong.push("the control wrote nothing: the cell proves nothing".into());
        }
        if !wrong.is_empty() { faults.push(format!("{relation:?}: {}", wrong.join(", "))); }
        app.s.gate = None;
        control.s.gate = None;
    }
    eprintln!("edit gate retried picks: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// --- The second finding: a field's typed text. ---

/// Review BH's second finding's start: Sketch 3 in Edit Sketch at once (the check runs from
/// Open), Length 1's label picked and 14 typed over 12.
pub(super) fn typed(large: bool) -> (Cx, App, LiveId) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(if large { LARGE } else { LOSS }).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    hold_nested(&mut app);
    app.document_changed(&mut cx);
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    closed_fixture(&mut app, &mut cx, false);
    assert!(app.s.unchecked_editor().is_some(), "the check runs from Open");
    label_click(&mut app, &mut cx, LENGTH_1);
    let key = length_field(&mut app, &mut cx);
    assert_eq!(app.ui.text_input(&cx, &[key]).text(), "12");
    type_into(&mut app, &mut cx, &[key], "14");
    (cx, app, key)
}

/// The large sketch's Value goes to the sketch worker (`start_dimension_edit`): its answer taken.
pub(super) fn settle_field(app: &mut App, cx: &mut Cx) {
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.dimension_edit.is_some() {
        assert!(std::time::Instant::now() < deadline, "waiting for the large sketch's dimension");
        app.finish_dimension_edit(cx);
        std::thread::yield_now();
    }
}

/// The nineteen buttons the reviewer pressed with 14 in hand.
fn nineteen() -> Vec<(&'static str, &'static [LiveId])> {
    vec![
        ("Horizontal", ids!(sketch_horizontal)), ("Vertical", ids!(sketch_vertical)), ("Coincident", ids!(sketch_coincident)),
        ("Parallel", ids!(sketch_parallel)), ("Perpendicular", ids!(sketch_perpendicular)), ("Tangent", ids!(sketch_tangent)),
        ("Equal", ids!(sketch_equal)), ("Fix", ids!(sketch_fix)), ("Dimension", ids!(sketch_dimension)),
        ("Sketch Fillet", ids!(sketch_fillet)), ("Midpoint", ids!(sketch_midpoint)), ("Sketch Ring", ids!(sketch_ring)),
        ("Sketch Row", ids!(sketch_row)), ("Offset", ids!(sketch_offset)), ("Sketch Mirror", ids!(sketch_mirror)),
        ("Convert", ids!(convert)), ("Replace Reference", ids!(replace_edge)), ("Release Reference", ids!(release_edge)),
        ("Delete", ids!(delete)),
    ]
}

/// The second finding as the reviewer made it, with its hand figures: Length 1 typed 14 over 12
/// while the edges are checked, Return (and the numpad's Enter, which the text input reports
/// the same) refused: the field keeps 14 and the focus, the file is as it was; Return again
/// after the answer: Length 1 = 14 and Extrude 3 at 100 x 14 x 3 = 4200 mm3, the control's file.
/// On the large sketch, whose Value goes to the sketch worker, the same file as its control.
/// And each of the nineteen buttons pressed with 14 in hand (the field's blur in the same
/// batch): refused whole, the field keeps 14 and the focus; pressed again after the answer, the
/// control's file.
#[test]
fn a_refused_field_exit_keeps_the_typed_text_and_takes_it_after_the_answer() {
    let mut faults = Vec::new();
    let mut cells = 0;
    for (name, large) in [("Return", false), ("numpad Enter", false), ("Return on the large sketch", true)] {
        cells += 1;
        let mut wrong = Vec::new();
        let (mut cx, mut app, key) = typed(large);
        let before = app.s.doc.to_json();
        let hand = in_hand(&app, &cx);
        returned(&mut app, &mut cx, &[key]);
        if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
        if in_hand(&app, &cx) != hand { wrong.push(format!("in hand {} for {hand}", in_hand(&app, &cx))); }
        if !focused(&app, &cx, key) { wrong.push("the focus not given back".into()); }
        if app.s.doc.to_json() != before { wrong.push("file CHANGED".into()); }
        release_all(&mut app, &mut cx);
        returned(&mut app, &mut cx, &[key]);
        settle_field(&mut app, &mut cx);
        let length = length_of(&app);
        // The large sketch is compared as written; the marked part is built.
        let (file, volume) = if large { (app.s.doc.to_json(), f64::NAN) } else { done(&mut app, &mut cx) };
        let (mut cx, mut control, key) = typed(large);
        release_all(&mut control, &mut cx);
        returned(&mut control, &mut cx, &[key]);
        settle_field(&mut control, &mut cx);
        let theirs = if large { control.s.doc.to_json() } else { done(&mut control, &mut cx).0 };
        if length != 14. { wrong.push(format!("Length 1 = {length}")); }
        if !large && (volume - 4200.).abs() > 1e-6 { wrong.push(format!("{volume} mm3 for 4200")); }
        if file != theirs { wrong.push("file not the control's".into()); }
        if !wrong.is_empty() { faults.push(format!("{name}: {}", wrong.join(", "))); }
        app.s.gate = None;
        control.s.gate = None;
    }
    for (name, button) in nineteen() {
        cells += 1;
        let mut wrong = Vec::new();
        let (mut cx, mut app, key) = typed(false);
        let before = app.s.doc.to_json();
        let hand = in_hand(&app, &cx);
        press(&mut app, &mut cx, button, Some(key));
        if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
        if in_hand(&app, &cx) != hand { wrong.push(format!("in hand {} for {hand}", in_hand(&app, &cx))); }
        if !focused(&app, &cx, key) { wrong.push("the focus not given back".into()); }
        if app.s.doc.to_json() != before { wrong.push("file CHANGED".into()); }
        release_all(&mut app, &mut cx);
        press(&mut app, &mut cx, button, Some(key));
        settle_field(&mut app, &mut cx);
        app.sketch_key(&mut cx, KeyCode::Escape, false);
        let file = app.s.doc.to_json();
        let (mut cx, mut control, key) = typed(false);
        release_all(&mut control, &mut cx);
        press(&mut control, &mut cx, button, Some(key));
        settle_field(&mut control, &mut cx);
        control.sketch_key(&mut cx, KeyCode::Escape, false);
        let theirs = control.s.doc.to_json();
        if file != theirs { wrong.push(format!("file not the control's (Length 1 {:?} for {:?})",
            features::sketch(&app.s.doc, SKETCH).and_then(|s| lookup(&s.constraints, LENGTH_1)),
            features::sketch(&control.s.doc, SKETCH).and_then(|s| lookup(&s.constraints, LENGTH_1)))); }
        if !wrong.is_empty() { faults.push(format!("{name}: {}", wrong.join(", "))); }
        app.s.gate = None;
        control.s.gate = None;
    }
    eprintln!("edit gate fields: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// --- The third finding: the count of taps. ---

/// A Line of `corners` drawn after the check (with Length 1 made 14, for Redo undone); then Undo
/// or Redo pressed: the check runs, the draft in hand, and `size` typed in the bar.
pub(super) fn drawn(step: Step, corners: &[P2], size: Option<&str>) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(LOSS).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    release_all(&mut app, &mut cx);
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    release_all(&mut app, &mut cx);
    label_click(&mut app, &mut cx, LENGTH_1);
    let key = length_field(&mut app, &mut cx);
    type_into(&mut app, &mut cx, &[key], "14");
    returned(&mut app, &mut cx, &[key]);
    release_all(&mut app, &mut cx);
    if step == Step::Redo {
        press(&mut app, &mut cx, ids!(undo), None);
        release_all(&mut app, &mut cx);
    }
    command(&mut app, &mut cx, SketchCommand::Tool(SketchTool::Line));
    for &at in corners { view_click(&mut app, &mut cx, at, 1); }
    assert!(app.s.editor.as_ref().unwrap().drawing.in_progress(), "the chain in hand");
    hold_nested(&mut app);
    press(&mut app, &mut cx, if step == Step::Undo { ids!(undo) } else { ids!(redo) }, None);
    assert!(app.s.unchecked_editor().is_some(), "{step:?}: the check runs");
    // Typing is not refused: the size is typed during the check, as the reviewer did.
    if let Some(size) = size { type_into(&mut app, &mut cx, ids!(sketch_size), size); }
    (cx, app)
}

/// The third finding as the reviewer made it, with its hand figures: three Line corners in hand,
/// the click on the first corner that closes the triangle refused, and given again at once at
/// the same place after the answer (a press the platform counts as the second): a single click,
/// which closes it, nine curves and 3675 mm3 after Undo (4275 after Redo), the control's file.
/// And two corners with 19 in Size, the click that takes the size refused and given again at
/// once: the segment of 19 mm written, the control's file.
#[test]
fn a_refused_click_is_not_a_tap_and_the_retry_at_once_is_a_single_click() {
    let mut faults = Vec::new();
    let mut cells = 0;
    for step in [Step::Undo, Step::Redo] {
        for sized in [false, true] {
            cells += 1;
            let mut wrong = Vec::new();
            let (corners, size, at): (&[P2], _, P2) = if sized { (&CORNERS[..2], Some("19"), CORNERS[2]) } else { (&CORNERS[..], None, CORNERS[0]) };
            let (mut cx, mut app) = drawn(step, corners, size);
            let before = app.s.doc.to_json();
            let hand = in_hand(&app, &cx);
            view_click(&mut app, &mut cx, at, 1);
            if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
            if in_hand(&app, &cx) != hand { wrong.push(format!("in hand {} for {hand}", in_hand(&app, &cx))); }
            if app.s.doc.to_json() != before { wrong.push("file CHANGED".into()); }
            release_all(&mut app, &mut cx);
            view_click(&mut app, &mut cx, at, 2);
            app.sketch_key(&mut cx, KeyCode::Escape, false);
            let (file, curves, volume) = finished(&mut app, &mut cx);
            // The segment taken with the size: a line 19 long, or a 19 mm driver.
            let g = app.s.doc.sketch_geometry(SKETCH).unwrap();
            let mut lengths: Vec<f64> = added(&before, &app).into_iter().filter_map(dimensions::value).collect();
            lengths.extend(g.curves.iter().filter_map(|&(_, c)| match c {
                Curve::Line { a, b } => { let (a, b) = (lookup(&g.points, a)?, lookup(&g.points, b)?); Some((b[0] - a[0]).hypot(b[1] - a[1])) }
                _ => None,
            }));
            let (mut cx, mut control) = drawn(step, corners, size);
            release_all(&mut control, &mut cx);
            view_click(&mut control, &mut cx, at, 1);
            control.sketch_key(&mut cx, KeyCode::Escape, false);
            let (theirs, ..) = finished(&mut control, &mut cx);
            let base = if step == Step::Undo { 100. * 12. * 3. } else { 100. * 14. * 3. };
            if !sized && (curves != 9 || (volume - (base + 75.)).abs() > 1e-6) {
                wrong.push(format!("{curves} curves, {volume} mm3 for 9 and {}", base + 75.));
            }
            if sized && !lengths.iter().any(|l| (l - 19.).abs() < 1e-6) { wrong.push(format!("{curves} curves, lengths {lengths:?}, no 19")); }
            if file != theirs { wrong.push("file not the control's".into()); }
            if !wrong.is_empty() { faults.push(format!("{step:?} {}: {}", if sized { "19 in Size" } else { "closing click" }, wrong.join(", "))); }
            app.s.gate = None;
            control.s.gate = None;
        }
    }
    eprintln!("edit gate taps: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// --- The reviewer's sweep, entering where the window's inputs enter. ---

#[derive(Clone, Copy, Debug)]
enum Hand {
    Tool(SketchTool), SecondSlot, Arc, Through, TangentArc, MoreLine, MorePath, Typed, Multiple,
    Rel(dimensions::Command), Copy(CopyTool), Property, Converting, Replacing, Fillet, Dragging,
}

fn hands() -> Vec<Hand> {
    TOOLS.into_iter().map(Hand::Tool).chain([
        Hand::SecondSlot, Hand::Arc, Hand::Through, Hand::TangentArc, Hand::MoreLine, Hand::MorePath, Hand::Typed,
        Hand::Multiple, Hand::Property, Hand::Converting, Hand::Replacing, Hand::Fillet, Hand::Dragging])
        .chain(RELATIONS.into_iter().filter(|r| *r != dimensions::Command::Dimension).map(Hand::Rel))
        .chain(COPIES.into_iter().map(Hand::Copy)).collect()
}

/// A place of a pick in the pose drawn: a point, a quarter along a line, a circle's right side.
fn place(app: &App, pick: Pick) -> P2 {
    let g = app.s.display_geometry(SKETCH).unwrap();
    let p = |id| lookup(&g.points, id).unwrap();
    match pick {
        Pick::Point(id) => p(id),
        Pick::Curve(id) => match lookup(&g.curves, id).unwrap() {
            Curve::Line { a, b } => { let (a, b) = (p(a), p(b)); [a[0] + (b[0] - a[0]) / 4., a[1] + (b[1] - a[1]) / 4.] }
            Curve::Circle { center, radius } => { let c = p(center); [c[0] + radius, c[1]] }
            Curve::Arc { .. } => panic!("no arc is picked here"),
        },
        other => panic!("no place for {other:?}"),
    }
}

/// A pick made through the view, and checked to be the one meant.
fn pick_through_view(app: &mut App, cx: &mut Cx, pick: Pick, additive: bool) {
    let at = place(app, pick);
    view_pick(app, cx, at, 1, additive);
    assert!(app.s.editor.as_ref().unwrap().picked.contains(&pick), "{pick:?} at {at:?}: picked {:?}, said {:?}",
        app.s.editor.as_ref().unwrap().picked, app.status_text());
}

/// The hand, made through the window's entries in the check from Open, with the gate opened for
/// the making as the reviewer did (`opened_for`); a reference being chosen after the answer,
/// the check then started by Undo.
fn hand_made(hand: Hand) -> (Cx, App, Free) {
    if let Hand::Replacing = hand {
        let (mut cx, mut app, f) = reach(Solved);
        label_click(&mut app, &mut cx, LENGTH_1);
        let key = length_field(&mut app, &mut cx);
        type_into(&mut app, &mut cx, &[key], "14");
        returned(&mut app, &mut cx, &[key]);
        release_all(&mut app, &mut cx);
        app.sketch_key(&mut cx, KeyCode::Escape, false);
        pick_through_view(&mut app, &mut cx, Pick::Curve(REAR), false);
        command(&mut app, &mut cx, SketchCommand::Part(Action::Replace));
        assert!(app.s.editor.as_ref().unwrap().choosing_reference, "Replace chooses: {:?}", app.status_text());
        hold_nested(&mut app);
        press(&mut app, &mut cx, ids!(undo), None);
        assert!(app.s.unchecked_editor().is_some(), "Replacing: the check runs");
        assert!(app.s.editor.as_ref().unwrap().choosing_reference, "Replacing: still choosing after Undo");
        return (cx, app, f);
    }
    let (mut cx, mut app, f) = reach(Opened);
    let cx_ = &mut cx;
    opened_for(&mut app, |a| {
        use Hand::*;
        match hand {
            Tool(t) => {
                command(a, cx_, SketchCommand::Tool(t));
                match t {
                    SketchTool::Pick => pick_through_view(a, cx_, Pick::Point(f.start), false),
                    SketchTool::Dimension => view_pick(a, cx_, place(a, Pick::Point(CORNER)), 1, false),
                    SketchTool::Trim | SketchTool::Point => {}
                    _ => view_click(a, cx_, P1, 1),
                }
            }
            SecondSlot | Arc | Through | TangentArc | MoreLine | MorePath | Typed => {
                let t = match hand { SecondSlot => SketchTool::Slot, MorePath => SketchTool::Path, _ => SketchTool::Line };
                command(a, cx_, SketchCommand::Tool(t));
                view_click(a, cx_, P1, 1);
                if matches!(hand, MoreLine | MorePath | SecondSlot | TangentArc) { view_click(a, cx_, P2_, 1); }
                if matches!(hand, Arc | Through | TangentArc) { command(a, cx_, SketchCommand::Arc); }
                if matches!(hand, Through) { view_click(a, cx_, P2_, 1); }
                if matches!(hand, Typed) { type_into(a, cx_, ids!(sketch_size), "13"); }
            }
            Multiple => {
                pick_through_view(a, cx_, Pick::Curve(f.line), false);
                pick_through_view(a, cx_, Pick::Curve(BOTTOM), true);
            }
            Rel(r) => {
                command(a, cx_, SketchCommand::Constrain(r));
                match r {
                    dimensions::Command::Fix => {}
                    dimensions::Command::Parallel | dimensions::Command::Perpendicular | dimensions::Command::Equal =>
                        pick_through_view(a, cx_, Pick::Curve(f.line), false),
                    _ => pick_through_view(a, cx_, Pick::Point(f.start), false),
                }
            }
            Copy(t) => {
                command(a, cx_, SketchCommand::Copy(t));
                pick_through_view(a, cx_, Pick::Curve(f.line), false);
            }
            Fillet => command(a, cx_, SketchCommand::Fillet),
            Converting => command(a, cx_, SketchCommand::Part(Action::Convert)),
            Property => {
                label_click(a, cx_, LENGTH_1);
                let key = length_field(a, cx_);
                type_into(a, cx_, &[key], "14");
            }
            Dragging => {
                let g = a.s.display_geometry(SKETCH).unwrap();
                let sk = features::sketch(&a.s.doc, SKETCH).unwrap();
                let index = g.points.iter().filter(|(id, _)| !sk.is_datum_point(*id)).position(|(id, _)| *id == f.start).unwrap();
                viewport(a, cx_, ViewportAction::SketchDragBegin { index });
            }
            Replacing => unreachable!(),
        }
    });
    assert!(app.s.unchecked_editor().is_some(), "{hand:?}: the check runs");
    (cx, app, f)
}

/// What an input needs typed before it is given: the size bar's text for its Return.
fn prepare(app: &mut App, cx: &mut Cx, row: Row) {
    if let Row::TypedSize = row {
        if app.ui.text_input(cx, ids!(sketch_size)).text().is_empty() { type_into(app, cx, ids!(sketch_size), "13"); }
    }
}

/// The input, through the window's entry. `count` is the platform's count of a click's press:
/// 2 for a click given again at once at the same place.
fn give(app: &mut App, cx: &mut Cx, f: Free, row: Row, count: u32) {
    let field = typed_field(app, cx);
    match row {
        Row::Relation(r) => press(app, cx, button_of(SketchCommand::Constrain(r)), field),
        Row::Fillet => press(app, cx, button_of(SketchCommand::Fillet), field),
        Row::Copy(t) => press(app, cx, button_of(SketchCommand::Copy(t)), field),
        Row::ApplyPattern(t) => press(app, cx, button_of(SketchCommand::ApplyPattern(t)), field),
        Row::Part(t) => press(app, cx, button_of(SketchCommand::Part(t)), field),
        Row::Delete => press(app, cx, ids!(delete), field),
        Row::Picks => press(app, cx, ids!(sketch_pick_apply), field),
        Row::Key(k) => { app.sketch_key(cx, k, false); }
        // A press on the view takes the key focus first, in a batch of its own: a typed field is
        // left by it, and a refused field ends the press, so its click never comes.
        Row::Click(_) if !press_leaves_field(app, cx, field) => {}
        // With Select or Dimension in hand the view hands a click to `sketch_pick`; with Select
        // it is given on a line, where a waiting command takes it or the selection does.
        Row::Click(SketchTool::Dimension) => view_pick(app, cx, [0., 31.], count, false),
        Row::Click(SketchTool::Pick) => {
            // A second point after one gathered (it completes a two-point relation), else a line.
            let one_point = matches!(app.s.editor.as_ref().unwrap().picked.as_slice(), [Pick::Point(_)]);
            let at = place(app, if one_point { Pick::Point(CORNER) } else { Pick::Curve(BOTTOM) });
            view_pick(app, cx, at, count, false)
        }
        Row::Click(t) => view_click(app, cx, if t == SketchTool::Trim { [36., 33.2] } else { P3 }, count),
        Row::Drag => drive(app, cx, f, row),
        Row::TypedSize => returned(app, cx, ids!(sketch_size)),
        Row::Field(_) => {
            let key = field.or_else(|| app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(LENGTH_1)).map(|(k, ..)| *k));
            returned(app, cx, &[key.expect("a field to leave")]);
        }
        Row::LargeField => unreachable!(),
    }
}

/// The view's press leaving a typed field, as the window delivers it (FingerDown takes the key
/// focus before the release is a click). Whether the press goes on: not when it was refused.
fn press_leaves_field(app: &mut App, cx: &mut Cx, field: Option<LiveId>) -> bool {
    let Some(key) = field else { return true };
    let uid = app.ui.text_input(cx, &[key]).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::KeyFocusLost));
    let was = edit_gate::REFUSED_WITH.with(|r| r.borrow().is_some());
    app.handle_actions(cx, &actions);
    was || !edit_gate::REFUSED_WITH.with(|r| r.borrow().is_some())
}

/// One hand by every input that applies to it. Returns the cells and the faults.
fn sweep(hand: Hand) -> (usize, Vec<String>) {
    let (cx, app, _) = hand_made(hand);
    let editor = app.s.editor.as_ref().unwrap();
    let tool = editor.drawing.tool;
    let applies = |row: &Row| match row {
        Row::Click(t) => *t == tool,
        // The view drags a point only when no command gathers picks (`set_point_dragging`).
        Row::Drag => tool == SketchTool::Pick && editor.drag.is_none() && !editor.gathering_picks(),
        Row::Picks => editor.pick_session.is_some(),
        Row::TypedSize => editor.drawing.reads_field(),
        Row::Field(f) => matches!(hand, Hand::Property) && *f == FieldRow::Dimension,
        Row::LargeField => false,
        Row::Relation(r) => edit_gate::Input::Command(SketchCommand::Constrain(*r)).edits(editor),
        _ => true,
    };
    // A pick of the view with Select in hand (not in the table's rows, whose clicks are the
    // drawing tools'): a waiting command's input, or a selection. None while a drag is held.
    let pick = (tool == SketchTool::Pick && editor.drag.is_none()).then_some(Row::Click(SketchTool::Pick));
    let inputs: Vec<Row> = rows().into_iter().filter(applies).chain(pick)
        .chain(edit_gate::KEYS.into_iter().filter(|k| *k != KeyCode::Delete
            && (edit_gate::Input::Key(*k).edits(editor) || editor.pick_session.is_some() && matches!(k, KeyCode::ReturnKey | KeyCode::NumpadEnter)))
            .map(Row::Key))
        .collect();
    drop(app);
    drop(cx);
    let mut faults = Vec::new();
    let mut refused = 0;
    let end_drag = |a: &mut App, cx: &mut Cx| if matches!(hand, Hand::Dragging) { viewport(a, cx, ViewportAction::SketchDragEnd); };
    for &row in &inputs {
        let (mut cx, mut a, f) = hand_made(hand);
        prepare(&mut a, &mut cx, row);
        let before = in_hand(&a, &cx);
        let file = a.s.doc.to_json();
        refused_now();
        let waiting = a.s.editor.as_ref().is_some_and(|e| e.gathering_picks() || e.choosing_reference);
        give(&mut a, &mut cx, f, row, 1);
        if !refused_now() {
            if a.s.doc.to_json() != file { faults.push(format!("{hand:?} {row:?}: taken while the edges are checked, the file CHANGED")); }
            // A pick a command is waiting for is that command's input: refused at entry, or the
            // selection it would have left is a loss (review BH, finding 1).
            let after = in_hand(&a, &cx);
            if waiting && matches!(row, Row::Click(SketchTool::Pick)) && after != before {
                faults.push(format!("{hand:?} {row:?}: a waiting command's pick taken while the edges are checked: in hand {after} for {before}"));
            }
            a.s.gate = None;
            continue;
        }
        refused += 1;
        let mut wrong = Vec::new();
        if a.status_text() != CHECKING { wrong.push(format!("said {:?}", a.status_text())); }
        let after = in_hand(&a, &cx);
        if after != before { wrong.push(format!("in hand {after} for {before}")); }
        if a.s.doc.to_json() != file { wrong.push("file CHANGED".into()); }
        end_drag(&mut a, &mut cx);
        release_all(&mut a, &mut cx);
        assert!(a.s.unchecked_editor().is_none());
        give(&mut a, &mut cx, f, row, 2);
        let retried = (in_hand(&a, &cx), a.s.doc.to_json());
        a.s.gate = None;
        let (mut cx, mut b, f) = hand_made(hand);
        prepare(&mut b, &mut cx, row);
        end_drag(&mut b, &mut cx);
        release_all(&mut b, &mut cx);
        give(&mut b, &mut cx, f, row, 1);
        let control = (in_hand(&b, &cx), b.s.doc.to_json());
        b.s.gate = None;
        if retried.1 != control.1 { wrong.push("file not the control's".into()); }
        if retried.0 != control.0 { wrong.push(format!("in hand after {} for the control's {}", retried.0, control.0)); }
        if !wrong.is_empty() { faults.push(format!("{hand:?} {row:?}: {}", wrong.join(", "))); }
    }
    eprintln!("edit gate sweep {hand:?}: {} inputs, {refused} refused, {} faults", inputs.len(), faults.len());
    (inputs.len(), faults)
}

fn sweep_lane(lane: usize) {
    let mut cells = 0;
    let mut faults = Vec::new();
    for hand in hands().into_iter().skip(lane).step_by(4) {
        let (n, f) = sweep(hand);
        cells += n;
        faults.extend(f);
    }
    eprintln!("edit gate sweep lane {lane}: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn the_sweep_by_the_windows_entries_0() { sweep_lane(0) }
#[test]
fn the_sweep_by_the_windows_entries_1() { sweep_lane(1) }
#[test]
fn the_sweep_by_the_windows_entries_2() { sweep_lane(2) }
#[test]
fn the_sweep_by_the_windows_entries_3() { sweep_lane(3) }
