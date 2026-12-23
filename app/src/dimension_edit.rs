//! Keep the current sketch visible until a large dimension edit has solved.
use super::*;
use crate::fields::apply_field;
use solid_engine::SketchFillCache;
use solid_model::SketchEditResult;
use solid_viewport::math::M34;
use std::collections::HashMap;
use std::sync::mpsc::TryRecvError;

type AngleCorners = HashMap<(u32, u32), [bool; 2]>;
type Answer = (
    (String, Option<PreparedDisplay>),
    Option<SketchEditResult>,
    bool,
    // A drawing committed on the worker comes back with the draft it leaves (N-095).
    Option<Box<Drawing>>,
);

struct DisplayInput {
    matrix: M34,
    sketch_picks: Vec<dimensions::Pick>,
    show_marks: bool,
    fill: SketchFillCache,
}

pub(super) struct PreparedDisplay {
    pub id: ItemId,
    pub corners: AngleCorners,
    pub fill: SketchFillCache,
    pub display: dimensions::display::Display,
    pub readout: Option<String>,
}

impl DisplayInput {
    fn prepare(mut self, doc: &Document, id: ItemId) -> Option<PreparedDisplay> {
        let sketch = features::sketch(doc, id)?;
        let geometry = doc.sketch_geometry(id)?;
        let corners = geometry.angle_guide_reversals();
        let profile = doc.profile_of(id)?;
        let committed = (!solid_engine::sketch_trace::reference()).then_some(&profile);
        let display = dimensions::display::compose_with_corners(
            id,
            sketch,
            &geometry,
            doc.sketch_state(id)?,
            &self.sketch_picks,
            self.matrix,
            self.show_marks,
            &corners,
            committed,
            committed.map(|_| &mut self.fill),
        );
        let readout = committed.map(|profile| combine::sketch_area_note(profile, display.area));
        Some(PreparedDisplay {
            id,
            corners,
            fill: self.fill,
            display,
            readout,
        })
    }
}

pub(super) struct Pending {
    revision: u64,
    ready: solid_worker::Reply<Answer>,
    /// The field and the text a dimension edit was asked with; none for a drawing.
    pub(super) submitted: Option<(ItemId, Field, String)>,
    /// The ask whose value this is (N-393): its answer ends it, or is said first.
    ask: Option<dimensions::ask::Waiting>,
    /// The field whose Return asked, which keeps the keys if the answer refuses (law D).
    kept: Option<LiveId>,
}

impl Pending {
    pub(super) fn ask(&self) -> Option<dimensions::ask::Waiting> {
        self.ask
    }
}

// Keep ordinary dimension edits synchronous. The nonlinear solve grows
// substantially on large sketches, including ones with independent outlines.
const LARGE_SKETCH: usize = 64;

#[cfg(test)]
thread_local! {
    /// A test measures the drawing solved on the window's own thread, as before N-095.
    pub(super) static DRAW_HERE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn drawn_here() -> bool {
    #[cfg(test)]
    return DRAW_HERE.get();
    #[cfg(not(test))]
    false
}

/// A sketch whose edits are solved on the sketch worker.
pub(super) fn large(sketch: &solid_model::Sketch) -> bool {
    sketch.curves.len().max(sketch.constraints.len()) >= LARGE_SKETCH
}

#[cfg(test)]
thread_local! {
    pub(super) static EDITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static DRAWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl App {
    pub(super) fn start_dimension_edit(
        &mut self,
        cx: &mut Cx,
        owner: ItemId,
        field: Field,
        exit: &FieldExit,
        response: dimensions::ask::WorkerExit,
    ) -> bool {
        let visible_field = field;
        let use_pose = matches!(field, Field::Dimension(_) | Field::RoundMeasure(_) | Field::Outline(..) | Field::Point(..));
        let (id, field) = match field {
            Field::Driving(id, driver) => (id, driver.field()),
            field => (owner, field),
        };
        if !matches!(field, Field::Dimension(_) | Field::RoundMeasure(_) | Field::Outline(..) | Field::Point(..)) {
            return false;
        }
        let (FieldExit::Blur(text) | FieldExit::Return(text)) = exit else {
            return false;
        };
        use dimensions::ask::EditPath;
        let path = if features::sketch(&self.s.doc, id).is_some_and(large) {
            EditPath::Worker
        } else {
            EditPath::AtOnce
        };
        match path {
            EditPath::AtOnce => return false,
            EditPath::Worker => {}
        }
        // Refused by the editor's gate in `finish_displayed` (N-323).
        if self.s.edit_refusal(crate::edit_gate::Input::Field(visible_field)).is_some() {
            return false;
        }
        debug_assert!(self.dimension_edit.is_none());
        if self.s.already_solved(owner, visible_field, text) { return false; }
        let submitted = (owner, visible_field, text.clone(), response);
        let text = text.clone();
        let pose = use_pose.then(|| self.s.display_pose(id)).flatten();
        self.spawn_sketch_edit(cx, id, Some(submitted), move |doc| {
            let message = if let Some(pose) = pose {
                doc.edit_on_part(id, Some(&pose), |doc| Ok(apply_field(doc, id, field, &text)))
                    .unwrap_or_else(|error| error)
            } else {
                apply_field(doc, id, field, &text)
            };
            (message, None)
        });
        true
    }

    /// Solve an edit of sketch `id` on the sketch worker while input is held (a dimension of a
    /// large sketch, or a drawing committed in one, N-095); `finish_dimension_edit` takes the
    /// answer in the order it was asked.
    pub(super) fn spawn_sketch_edit(
        &mut self,
        cx: &mut Cx,
        id: ItemId,
        submitted: Option<(ItemId, Field, String, dimensions::ask::WorkerExit)>,
        edit: impl FnOnce(&mut Document) -> (String, Option<Box<Drawing>>) + Send + 'static,
    ) {
        let doc = self.s.doc.file_snapshot();
        let revision = self.s.doc.revision();
        let display = self
            .s
            .editor
            .as_ref()
            .filter(|editor| editor.id == id)
            .map(|editor| DisplayInput {
                matrix: self.s.sketch_matrix(id),
                sketch_picks: editor.picked.clone(),
                show_marks: self.s.show_marks,
                fill: std::mem::take(&mut self.sketch_fill),
            });
        #[cfg(test)]
        let gate = self.dimension_gate.take();
        let ready = solid_worker::spawn_reply(
            std::thread::Builder::new().name("solid-dimension".into()),
            move || {
                #[cfg(test)]
                assert_eq!(std::thread::current().name(), Some("solid-dimension"));
                #[cfg(test)]
                if let Some(gate) = gate {
                    gate.recv_timeout(worker_failures::GATE_WAIT)
                        .expect("waiting for the dimension test gate");
                }
                let ((message, drawing, prepared), result) = doc.edit_sketch(id, |doc| {
                    let revision = doc.revision();
                    let (message, drawing) = edit(doc);
                    let prepared = display
                        .filter(|_| revision != doc.revision())
                        .and_then(|input| input.prepare(doc, id));
                    (message, drawing, prepared)
                });
                ((message, prepared), result, sketch_timing::take_frame_request(), drawing)
            },
            SignalToUI::set_ui_signal,
        );
        match ready {
            Ok(ready) => {
                // N-450. Capture ownership before Save or a blur ends the
                // ask. A drawing submits no field and keeps its ordinary wait.
                let (submitted, ask, kept) = match submitted {
                    Some((owner, field, text, exit)) => {
                        let ask = self.ask().filter(|a| a.sketch == owner && self.ask_owns(field))
                            .map(|ask| dimensions::ask::Waiting { ask, exit });
                        let kept = match exit { dimensions::ask::WorkerExit::Keys(key) => Some(key), _ => None };
                        (Some((owner, field, text)), ask, kept)
                    }
                    None => (None, None, None),
                };
                self.dimension_edit = Some(Pending { revision, ready, submitted, ask, kept });
                self.status(cx, "Solving sketch");
                if let Some(waiting) = ask {
                    self.ask_on_worker(cx, waiting.exit);
                }
            }
            Err(error) => {
                self.status(cx, &format!("Could not start the sketch worker: {error}"));
                self.refresh_selection_panels(cx);
            }
        }
    }

    pub(super) fn finish_dimension_edit(&mut self, cx: &mut Cx) {
        let Some(pending) = &self.dimension_edit else {
            return;
        };
        let answer = match pending.ready.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(solid_worker::Exit::Stopped),
        };
        let pending = self.dimension_edit.take().unwrap();
        let drawing = pending.submitted.is_none();
        if self.s.doc.revision() != pending.revision {
            let message = if drawing && self.chain_waiting() {
                "The sketch changed. The chain is still open. The command was not carried out"
            } else if drawing {
                "The sketch changed. Draw it again"
            } else {
                "The sketch changed. Enter the dimension again"
            };
            self.status(cx, message);
            self.refresh_selection_panels(cx);
        } else {
            match answer {
                Ok(((message, prepared), edit, trace_frame, drawn)) => {
                    if trace_frame {
                        sketch_timing::arm_frame();
                    }
                    if let (Some(drawn), Some(e)) = (drawn, self.s.editor.as_mut()) {
                        e.drawing = *drawn;
                    }
                    if drawing {
                        let committed = edit.is_some_and(|edit| self.s.doc.commit_sketch_edit(edit));
                        // A resumed command can consume the answer and publish
                        // its own prompt. Keep the original for later presses.
                        self.sketch_status(cx, &message, None);
                        self.before_replay(message);
                        if committed { self.prepared_dimension_display = prepared; }
                        // A row press still has to make its selection. Publishing
                        // now would seal the wrong selection into Undo history.
                        if !self.s.editor.as_ref().is_some_and(|e| e.drawing.path_ready()) {
                            self.document_changed(cx);
                        }
                        return;
                    }
                    // N-393: the ask's answer from the worker, named whole; reached, it ends the ask
                    // once the value is in (law A); a click's answer heads the click's own (law 5).
                    self.status(cx, &message);
                    if edit.is_some_and(|edit| self.s.doc.commit_sketch_edit(edit)) {
                        if let Some((owner, field, text)) = &pending.submitted {
                            self.s.remember_outline(*owner, *field, text);
                        }
                        self.prepared_dimension_display = prepared;
                        self.document_changed(cx);
                    } else {
                        self.refresh_selection_panels(cx);
                        // Law D (N-656 round 3): the worker refused what Return gave it.
                        if let (Some(key), Some((_, _, text))) = (pending.kept, &pending.submitted) {
                            self.keep_refused_field(cx, key, text);
                        }
                    }
                    if let (Some(waiting), Some((_, _, text))) = (pending.ask, pending.submitted) {
                        self.ask_worker_answer(cx, waiting, &message, &text);
                    }
                }
                Err(exit) => {
                    self.status(
                        cx,
                        &format!("The sketch {exit} before solving the dimension"),
                    );
                    self.refresh_selection_panels(cx);
                }
            }
        }
        self.presses.field_moved = false;
    }
}

#[cfg(test)]
pub(crate) use tests::circle_sketch;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deferred_input::After;

    fn large_sketch() -> Document {
        circle_sketch(LARGE_SKETCH)
    }

    pub(crate) fn circle_sketch(count: usize) -> Document {
        use std::fmt::Write as _;
        let mut points = String::new();
        let mut curves = String::new();
        let mut dimensions = String::new();
        let mut outlines = String::new();
        for i in 1..=count {
            let delimiter = if i == 1 { "" } else { "," };
            write!(points, r#"{delimiter}{{"id":{i},"at":[{},0]}}"#, 5 * i).unwrap();
            write!(
                curves,
                r#"{delimiter}{{"id":{i},"number":{i},"type":"circle","center":{i},"radius":1}}"#
            )
            .unwrap();
            write!(
                dimensions,
                r#"{delimiter}{{"id":{i},"number":{i},"type":"diameter","curve":{i},"value":2}}"#
            )
            .unwrap();
            write!(outlines, r#"{delimiter}{{"id":{i},"curves":[{i}]}}"#).unwrap();
        }
        let next = count + 1;
        Document::from_json(&format!(
            r#"{{
            "format":"solid-document","version":31,"units":"mm","next_id":2,
            "items":[{{"id":1,"name":"Sketch 1","position":[0,0,0],"rotation":[0,0,0],
            "color":[138,160,186],"visible":true,"sketch":{{"plane":"xy",
            "points":[{points}],"curves":[{curves}],"constraints":[{dimensions}],
            "outlines":[{outlines}],"next_ids":[{next},{next},{next}]}}}}]
        }}"#
        ))
        .unwrap()
    }

    fn edit_sketch(app: &mut App, cx: &mut Cx) {
        app.s.set_input_rows(vec![1]);
        assert!(app.command(cx, Command::Sketch(SketchCommand::Edit)));
    }

    fn value(app: &App, id: u32, mm: &str) {
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, id).unwrap(),
            format!("Diameter {id} = {mm} mm")
        );
    }

    fn commit(app: &mut App, cx: &mut Cx, id: u32, value: &str) {
        let key = app
            .s
            .shown_fields
            .iter()
            .find(|(_, field, _)| *field == Field::Dimension(id))
            .unwrap()
            .0;
        app.type_into_field(&app.ui.text_input(cx, &[key]), cx, value);
        assert_eq!(app.commit_fields(cx, None), crate::commands::FieldCommit::Taken);
    }

    fn key(app: &mut App, cx: &mut Cx, key_code: KeyCode) {
        app.handle_event(
            cx,
            &Event::KeyDown(KeyEvent {
                key_code,
                ..Default::default()
            }),
        );
    }

    fn settle(app: &mut App, cx: &mut Cx) {
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.input_is_held() || app.s.file.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the dimension and its input queue"
            );
            crate::tests::frame_for_asked_field(cx, app);
            app.handle_signal(cx);
            app.replay_deferred_input(cx);
            std::thread::yield_now();
        }
    }

    #[test]
    fn large_outline_and_point_fields_use_the_sketch_worker() {
        for pick in [dimensions::Pick::Curve(1), dimensions::Pick::Point(1)] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = large_sketch();
            edit_sketch(&mut app, &mut cx);
            app.s.select_sketch(Some(pick), false);
            app.document_changed(&mut cx);
            let before = app.s.doc.to_json();
            let input = app.ui.text_input(&cx, ids!(param0));
            app.type_into_field(&input, &mut cx, "6");
            let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(),
                TextInputAction::Returned("6".into(), Default::default())));
            assert_eq!(app.commit_fields(&mut cx, Some(&actions)), crate::commands::FieldCommit::Taken);
            assert!(app.dimension_edit.is_some());
            assert_eq!(app.s.doc.to_json(), before);
            settle(&mut app, &mut cx);
            assert_eq!(app.s.doc.sketch_geometry(1).unwrap().points[0].1, [6., 0.]);
            assert!(app.s.doc.undo());
            assert_eq!(app.s.doc.to_json(), before);
        }
    }

    #[test]
    fn an_uncommitted_second_dimension_survives_the_first_workers_answer() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        let (release, gate) = std::sync::mpsc::channel();
        app.dimension_gate = Some(gate);
        commit(&mut app, &mut cx, 1, "2.5");
        let key = app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(1)).unwrap().0;
        let field = app.ui.text_input(&cx, &[key]);
        field.set_key_focus(&mut cx);
        app.type_into_field(&field, &mut cx, "3.5");
        release.send(()).unwrap();
        settle(&mut app, &mut cx);
        value(&app, 1, "2.5");
        assert_eq!(field.text(), "3.5");
        let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
            TextInputAction::Returned(field.text(), Default::default())));
        app.handle_actions(&mut cx, &actions);
        settle(&mut app, &mut cx);
        value(&app, 1, "3.5");
    }

    #[test]
    fn two_values_in_the_same_field_are_two_edits_even_with_a_held_worker() {
        for gone in [false, true] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = large_sketch();
            edit_sketch(&mut app, &mut cx);
            app.pick_label(&mut cx, 1, false, None);
            let (release, gate) = std::sync::mpsc::channel();
            app.dimension_gate = Some(gate);
            commit(&mut app, &mut cx, 1, "2.5");
            commit(&mut app, &mut cx, 1, "3.5");
            value(&app, 1, "2");
            if !gone {
                release.send(()).unwrap();
            }
            drop(release);
            settle(&mut app, &mut cx);
            value(&app, 1, "3.5");
            let key = app
                .s
                .shown_fields
                .iter()
                .find(|(_, field, _)| *field == Field::Dimension(1))
                .unwrap()
                .0;
            assert_eq!(app.ui.text_input(&cx, &[key]).text(), "3.5");
            assert!(app.ui.label(&cx, ids!(status)).text().contains("3.5"));
            assert!(app.s.doc.undo());
            value(&app, 1, if gone { "2" } else { "2.5" });
            assert_eq!(app.s.doc.undo(), !gone);
            value(&app, 1, "2");
        }
    }

    #[test]
    fn another_dimension_and_undo_keep_their_positions_in_the_queue() {
        for (undo, gone) in [(false, false), (true, false), (false, true), (true, true)] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = large_sketch();
            edit_sketch(&mut app, &mut cx);
            app.pick_label(&mut cx, 1, false, None);
            let (release, gate) = std::sync::mpsc::channel();
            app.dimension_gate = Some(gate);
            commit(&mut app, &mut cx, 1, "2.5");
            if undo {
                app.command(&mut cx, Command::Undo);
            }
            app.pick_label(&mut cx, 2, false, None);
            let (field, _, _) = app
                .s
                .shown_fields
                .iter()
                .find(|(_, field, _)| *field == Field::Dimension(1))
                .unwrap();
            assert!(app.hold_input(After::Field(
                1,
                *field,
                Field::Dimension(2),
                FieldExit::Return("4".into())
            )));
            value(&app, 1, "2");
            value(&app, 2, "2");
            if !gone {
                release.send(()).unwrap();
            }
            drop(release);
            settle(&mut app, &mut cx);
            value(&app, 1, if undo || gone { "2" } else { "2.5" });
            value(&app, 2, "4");
            assert!(app.s.doc.undo());
            value(&app, 2, "2");
            assert_eq!(app.s.doc.can_undo(), !undo && !gone);
            assert!(app.s.doc.redo());
            value(&app, 2, "4");
        }
    }

    #[test]
    fn a_queued_whole_field_replacement_follows_the_pick_and_uses_the_new_field_width() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        commit(&mut app, &mut cx, 1, "2.5");
        let key = app
            .s
            .shown_fields
            .iter()
            .find(|(_, field, _)| *field == Field::Dimension(1))
            .unwrap()
            .0;
        let input = app.ui.text_input(&cx, &[key]);
        assert_eq!(input.text(), "2.5");
        app.pick_label(&mut cx, 2, false, None);
        app.handle_event(
            &mut cx,
            &Event::A11yAction(a11y_tree::ActionRequest {
                req: 0,
                node: a11y_tree::NodeId::widget(input.widget_uid().0),
                action: a11y_tree::Actions::REPLACE_TEXT,
                arg: a11y_tree::ActionArg::Replace(0, 3, "4".into()),
            }),
        );
        settle(&mut app, &mut cx);
        assert!(app
            .s
            .shown_fields
            .iter()
            .any(|&(visible, field, _)| visible == key && field == Field::Dimension(2)));
        assert_eq!(input.text(), "4");
        assert_eq!(app.commit_fields(&mut cx, None), crate::commands::FieldCommit::Taken);
        settle(&mut app, &mut cx);
        value(&app, 1, "2.5");
        value(&app, 2, "4");
    }

    #[test]
    fn queued_backspace_and_return_finish_only_the_remaining_path() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        let (release, gate) = std::sync::mpsc::channel();
        app.dimension_gate = Some(gate);
        commit(&mut app, &mut cx, 1, "2.5");
        // Queue the same beginning of a path a succession of canvas clicks would create.
        let editor = app.s.editor.as_mut().unwrap();
        editor.drawing.choose(SketchTool::Path);
        for point in [[-10., 0.], [-20., 0.], [-20., 10.]] {
            editor.drawing.click(point, 0.1);
        }
        key(&mut app, &mut cx, KeyCode::Backspace);
        key(&mut app, &mut cx, KeyCode::ReturnKey);
        assert!(app.s.editor.as_ref().unwrap().drawing.in_progress());
        assert!(app.s.doc.sketch_paths(1).is_empty());
        release.send(()).unwrap();
        settle(&mut app, &mut cx);
        value(&app, 1, "2.5");
        assert!(!app.s.editor.as_ref().unwrap().drawing.in_progress());
        assert_eq!(app.s.doc.sketch_paths(1), [vec![LARGE_SKETCH as u32 + 1]]);
    }

    #[test]
    fn queued_extrude_finishes_the_sketch_after_the_pending_size_is_committed() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        let (release, gate) = std::sync::mpsc::channel();
        app.dimension_gate = Some(gate);
        commit(&mut app, &mut cx, 1, "2.5");
        app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Extrude)));
        assert!(app.s.editor.is_some());
        assert!(app.s.doc.parent_of(1).is_none());
        release.send(()).unwrap();
        settle(&mut app, &mut cx);
        assert!(app.s.editor.is_none());
        assert!(app.s.doc.parent_of(1).is_some());
        assert_eq!(app.s.doc.sketch_constraint_name(1, 1).unwrap(), "Diameter 1 = 2.5 mm");
    }

    #[test]
    fn worker_dimension_arms_the_window_frame_trace() {
        const CHILD: &str = "SOLID_TEST_DIMENSION_TRACE";
        if std::env::var_os(CHILD).is_none() {
            crate::tests::run_test_in_child(
                "dimension_edit::tests::worker_dimension_arms_the_window_frame_trace",
                std::process::Command::new(std::env::current_exe().unwrap())
                    .env(CHILD, "1")
                    .env("SOLID_SKETCH_TRACE", "1"),
            );
            return;
        }
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        commit(&mut app, &mut cx, 1, "2.5");
        assert!(!sketch_timing::take_frame_request());
        settle(&mut app, &mut cx);
        assert!(sketch_timing::take_frame_request());
        assert!(!sketch_timing::take_frame_request());
    }

    #[test]
    fn escape_clears_the_solved_sketch_highlights_and_a_refusal_keeps_the_next_value() {
        for first in ["2.5", "0", "-3", "abc", "1e9"] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = large_sketch();
            edit_sketch(&mut app, &mut cx);
            app.pick_label(&mut cx, 1, false, None);
            commit(&mut app, &mut cx, 1, first);
            key(&mut app, &mut cx, KeyCode::Escape);
            assert!(!app.s.editor.as_ref().unwrap().picked.is_empty());
            settle(&mut app, &mut cx);
            assert!(app.s.editor.as_ref().unwrap().picked.is_empty());
            assert!(app
                .s
                .shown_fields
                .iter()
                .all(|(_, field, _)| *field != Field::Dimension(1)));
            let expected = match first {
                "2.5" => "2.5",
                "1e9" => "1000000000",
                _ => "2",
            };
            value(&app, 1, expected);
            assert_eq!(app.s.doc.can_undo(), expected != "2");

            app.pick_label(&mut cx, 1, false, None);
            commit(&mut app, &mut cx, 1, "abc");
            commit(&mut app, &mut cx, 1, "3");
            settle(&mut app, &mut cx);
            value(&app, 1, "3");
        }
    }

    #[test]
    fn selection_of_large_sketches_does_not_inspect_or_tessellate_on_the_window_thread() {
        for count in [500, 1_000, 2_000] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = circle_sketch(count);
            assert!(app.s.doc.cached_sketch_state(1).is_none());
            let before = sketch_presentation::ui_work();
            app.pick_tree_row(&mut cx, 1, false, false, false);
            let (inspection, drawing) = sketch_presentation::ui_work();
            assert_eq!((inspection - before.0, drawing - before.1), (0, 0));
            let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
            while app.committed_sketches.is_empty() || app.s.doc.cached_sketch_state(1).is_none() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "waiting for {count} circles to be drawn and inspected"
                );
                app.take_sketch_presentation(&mut cx);
                std::thread::yield_now();
            }
            assert_eq!(
                app.s.doc.cached_sketch_state(1).unwrap().unwrap().freedom,
                2 * count
            );
            assert_eq!(
                app.ui.label(&cx, ids!(sketch_state)).text(),
                format!("Under-constrained: {} degrees of freedom", 2 * count)
            );
            let pivot_coordinates: usize = (0..count).map(|k| (count - k) * (3 * count - k)).sum();
            eprintln!("{count}: baseline QR pivot visits {pivot_coordinates}; UI inspection rows and drawing curves {inspection} {drawing}");
            app.pick_tree_row(&mut cx, 1, false, false, false);
            assert_eq!(sketch_presentation::ui_work(), before);
        }
    }

    #[test]
    fn delete_or_finish_then_save_and_quit_replay_even_if_the_worker_is_gone() {
        for (finish, gone) in [(false, false), (true, false), (true, true), (false, true)] {
            let root = crate::working_files::tests::Temp::new();
            let path = root.join("large.solid");
            std::fs::write(&path, large_sketch().to_json()).unwrap();
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.open_from(&mut cx, path.clone());
            crate::tests::wait_for_file(&mut cx, &mut app);
            edit_sketch(&mut app, &mut cx);
            app.s.doc.rename(1, "Renamed before");
            app.document_changed(&mut cx);
            app.pick_label(&mut cx, 1, false, None);
            let (release, gate) = std::sync::mpsc::channel();
            app.dimension_gate = Some(gate);
            commit(&mut app, &mut cx, 1, "2.5");
            if finish {
                assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Finish)));
            } else {
                app.pick_label(&mut cx, 5, false, None);
                key(&mut app, &mut cx, KeyCode::Delete);
            }
            assert!(app.command(&mut cx, Command::Save));
            assert!(!app.allow_close(&mut cx, Discard::Quit));
            assert!(app.s.file.is_none());
            assert!(app.s.doc.sketch_constraint_name(1, 5).is_some());
            assert!(app.s.editor.is_some());
            if !gone {
                release.send(()).unwrap();
            }
            drop(release);
            settle(&mut app, &mut cx);
            let saved = Document::open(&path).unwrap();
            assert_eq!(saved.item(1).unwrap().name, "Renamed before");
            let mm = if gone { "2" } else { "2.5" };
            assert_eq!(
                saved.sketch_constraint_name(1, 1).unwrap(),
                format!("Diameter 1 = {mm} mm")
            );
            assert_eq!(saved.sketch_constraint_name(1, 5).is_some(), finish);
            assert_eq!(app.s.editor.is_none(), finish);
            assert!(!app.s.is_modified());
            assert!(app.clean_close);
        }
    }

    #[test]
    fn saves_on_either_side_of_a_queued_edit_write_their_own_revisions() {
        let root = crate::working_files::tests::Temp::new();
        let path = root.join("large.solid");
        std::fs::write(&path, large_sketch().to_json()).unwrap();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.open_from(&mut cx, path.clone());
        crate::tests::wait_for_file(&mut cx, &mut app);
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        commit(&mut app, &mut cx, 1, "2.5");
        app.command(&mut cx, Command::Save);
        commit(&mut app, &mut cx, 1, "3.5");
        app.command(&mut cx, Command::Save);
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the first dimension"
            );
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.replay_deferred_input(&mut cx), 1);
        assert!(app.s.file.is_some());
        assert_eq!(app.replay_deferred_input(&mut cx), 0);
        value(&app, 1, "2.5");
        crate::tests::wait_for_file(&mut cx, &mut app);
        assert_eq!(
            Document::open(&path)
                .unwrap()
                .sketch_constraint_name(1, 1)
                .unwrap(),
            "Diameter 1 = 2.5 mm"
        );
        settle(&mut app, &mut cx);
        assert_eq!(
            Document::open(&path)
                .unwrap()
                .sketch_constraint_name(1, 1)
                .unwrap(),
            "Diameter 1 = 3.5 mm"
        );
    }

    #[test]
    fn one_turn_replays_150_keys_and_starts_the_save() {
        let root = crate::working_files::tests::Temp::new();
        let path = root.join("large.solid");
        std::fs::write(&path, large_sketch().to_json()).unwrap();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.open_from(&mut cx, path.clone());
        crate::tests::wait_for_file(&mut cx, &mut app);
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        let (release, gate) = std::sync::mpsc::channel();
        app.dimension_gate = Some(gate);
        commit(&mut app, &mut cx, 1, "2.5");
        for _ in 0..150 {
            key(&mut app, &mut cx, KeyCode::ArrowLeft);
        }
        app.handle_event(
            &mut cx,
            &Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyS,
                modifiers: KeyModifiers {
                    logo: true,
                    ..Default::default()
                },
                ..Default::default()
            }),
        );
        assert_eq!(app.replay_deferred_input(&mut cx), 0);
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the dimension answer"
            );
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.replay_deferred_input(&mut cx), 151);
        assert!(app.s.file.is_some());
        crate::tests::wait_for_file(&mut cx, &mut app);
        assert_eq!(
            Document::open(&path)
                .unwrap()
                .sketch_constraint_name(1, 1)
                .unwrap(),
            "Diameter 1 = 2.5 mm"
        );
    }

    #[test]
    fn an_unrelated_body_arrives_while_the_queue_waits_for_a_second_solve() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        let stock = app.s.doc.add(ShapeKind::Box);
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        commit(&mut app, &mut cx, 1, "2.5");
        commit(&mut app, &mut cx, 1, "3.5");
        assert!(app.command(&mut cx, Command::Undo));
        let (release, gate) = std::sync::mpsc::channel();
        app.dimension_gate = Some(gate);
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the first solve"
            );
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(
            app.replay_deferred_input(&mut cx),
            1,
            "the second value must start its own solve"
        );
        assert!(app.dimension_edit.is_some());
        assert_eq!(app.replay_deferred_input(&mut cx), 0);

        app.s.worker = Some(display_worker());
        let recipe = app.s.doc.tagged_solid_of(stock).unwrap();
        app.s.worker.as_ref().unwrap().submit(solid_engine::Job {
            revision: app.s.root_builds.revision,
            bodies: vec![(stock, recipe)],
        });
        while !app.s.bodies.contains_key(&stock) {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the unrelated stock preview"
            );
            app.handle_signal(&mut cx);
            std::thread::yield_now();
        }
        value(&app, 1, "2.5");
        assert!(app.dimension_edit.is_some());
        release.send(()).unwrap();
        settle(&mut app, &mut cx);
        value(&app, 1, "2.5");
        assert!(app.s.doc.redo());
        value(&app, 1, "3.5");
    }

    #[test]
    fn a_replayed_face_sketch_finishes_before_the_next_save() {
        use solid_engine::Engine;
        let root = crate::working_files::tests::Temp::new();
        let path = root.join("large.solid");
        let mut doc = large_sketch();
        let stock = doc.add(ShapeKind::Box);
        std::fs::write(&path, doc.to_json()).unwrap();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.open_from(&mut cx, path.clone());
        crate::tests::wait_for_file(&mut cx, &mut app);
        let mesh = MeshEngine::new()
            .build(&doc.tagged_solid_of(stock).unwrap())
            .unwrap();
        let (index, face) = mesh
            .face_info
            .iter()
            .enumerate()
            .find(|(_, face)| face.normal == Some([0., 1., 0.]))
            .unwrap();
        let hit = PickedPart {
            body: stock,
            part: solid_viewport::Part::Face(index as u32),
            point: face.middle,
            normal: [0., 1., 0.],
        };
        app.s.accept_body(stock, Ok(mesh));
        edit_sketch(&mut app, &mut cx);
        app.pick_label(&mut cx, 1, false, None);
        commit(&mut app, &mut cx, 1, "2.5");
        app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
        app.command(&mut cx, Command::Part(Some(hit), false));
        app.command(&mut cx, Command::Finish(Finish::SketchOnFace));
        app.command(&mut cx, Command::Save);
        let (release, gate) = std::sync::mpsc::channel();
        app.ui
            .solid_viewport(&cx, ids!(viewport))
            .prepare_replacement(move || {
                gate.recv_timeout(worker_failures::GATE_WAIT)
                    .expect("waiting for the face sketch test gate");
            });
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the first solve"
            );
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.replay_deferred_input(&mut cx), 3);
        assert!(app.pending_face_sketch.is_some());
        assert!(app.s.file.is_none());
        release.send(()).unwrap();
        settle(&mut app, &mut cx);
        let sketch = app.s.editor.as_ref().unwrap().id;
        assert_eq!(
            Document::open(&path)
                .unwrap()
                .sketch_attachment(sketch)
                .unwrap()
                .target,
            stock
        );
    }

    #[test]
    fn committing_a_large_dimension_holds_the_old_sketch_and_publishes_one_edit() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        app.s.set_input_rows(vec![1]);
        app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
        app.pick_label(&mut cx, 1, false, None);
        let field = app
            .s
            .shown_fields
            .iter()
            .find(|(_, f, _)| matches!(f, Field::Dimension(1)))
            .unwrap()
            .0;
        app.type_into_field(&app.ui.text_input(&cx, &[field]), &mut cx, "2.5");
        let counts = (EDITS.get(), DRAWS.get());
        let before = app.s.doc.revision();
        assert_eq!(app.commit_fields(&mut cx, None), crate::commands::FieldCommit::Taken);
        assert!(app.dimension_edit.is_some());
        assert_eq!(app.s.doc.revision(), before);
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2 mm"
        );
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Solving sketch");
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the solved dimension and drawing"
            );
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(
            (EDITS.get(), DRAWS.get()),
            counts,
            "the window solved or repacked the sketch"
        );
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2.5 mm"
        );
        assert!(app.s.doc.undo());
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2 mm"
        );
        assert!(!app.s.doc.undo());
        assert!(app.s.doc.redo());
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2.5 mm"
        );
    }
}
