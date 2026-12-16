//! Preserve document-dependent input while an asynchronous dimension edit owns the revision.
use super::*;
use makepad_widgets::makepad_draw::event::CxFingers;
use std::collections::VecDeque;

pub(super) enum After {
    Command(Command),
    Execute(Command),
    Chain(Box<dyn FnOnce(&mut App, &mut Cx)>),
    PickedRow(ItemId, bool),
    Close(Discard),
    RemoteQuit,
    Save(PathBuf, WriteMode, SaveRequest),
    FileDialog(FileDialogAction),
    Event(Event),
    PressFrame,
    Pointer(Event, Option<Box<CxFingers>>),
    TextAction(LiveId, a11y_tree::ActionRequest),
    Focus(DeferredFocus),
    Actions(DeferredActions),
    Field(ItemId, LiveId, Field, FieldExit),
    SketchKey(KeyCode, bool),
    Label(u64, bool, Option<([f64; 2], f64)>),
    DismissInspector,
    DismissMenu,
    Interaction(Interaction),
    FieldChoice(LiveId),
    SectionPlanes,
    CopyDirections,
    HolePoints,
    Replies,
}

#[cfg(test)]
#[test]
fn obsolete_row_focus_leaves_the_replayed_clicks_status_intact() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.status(&mut cx, "Diameter 1 = 2.5 mm");
    app.deferred_input
        .queue
        .push_back(After::Actions(DeferredActions {
            actions: Vec::new(),
            tree: vec![actions::TreeInput::Pick(id, false, false, false)],
            meshes: Vec::new(),
        }));
    app.deferred_input
        .queue
        .push_back(After::Focus(DeferredFocus::Area(Area::Empty)));
    assert_eq!(app.replay_deferred_input(&mut cx), 2);
    assert_eq!(app.s.inputs().rows(), [id]);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Selected Box 1");
    app.deferred_input
        .queue
        .push_back(After::Focus(DeferredFocus::Field(live_id!(param0))));
    app.replay_deferred_input(&mut cx);
    assert_eq!(
        app.ui.label(&cx, ids!(status)).text(),
        "The focused control changed while solving the sketch"
    );
}

#[cfg(test)]
#[test]
fn a_held_rebuild_keeps_its_part_when_an_earlier_pick_changes_properties() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let failed = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    let other = app.s.doc.add(ShapeKind::Box);
    app.s
        .failures
        .insert(failed, solid_engine::BuildError::out_of_time());
    app.s.set_input_rows(vec![failed]);
    app.document_changed(&mut cx);
    let build = app.s.root_builds.revision;
    app.deferred_input
        .queue
        .push_back(After::Command(Command::Pick(Some(other), false)));
    let rebuild = app.ui.widget(&cx, ids!(rebuild));
    assert!(rebuild.visible());
    let mut target = makepad_widgets::widget::WidgetActionData::default();
    target.set(Some(failed));
    let actions = cx.capture_actions(|cx| {
        cx.widget_action_with_data(
            &target,
            rebuild.widget_uid(),
            ButtonAction::Clicked(Default::default()),
        )
    });
    app.apply_actions(&mut cx, &actions);
    assert_eq!(app.s.root_builds.revision, build);
    assert_eq!(app.replay_deferred_input(&mut cx), 2);
    assert_eq!(app.s.inputs().rows(), [other]);
    assert!(app.s.root_builds.revision > build);
    assert!(app
        .ui
        .label(&cx, ids!(status))
        .text()
        .starts_with("Rebuilding Part"));
}

pub(super) enum DeferredFocus {
    Field(LiveId),
    Viewport,
    Area(Area),
}

pub(super) struct DeferredActions {
    actions: ActionsBuf,
    tree: Vec<actions::TreeInput>,
    meshes: Vec<(ItemId, Arc<MeshData>)>,
}

#[derive(Default)]
pub(super) struct DeferredInput {
    queue: VecDeque<After>,
    replaying: bool,
    before_backlog: usize,
    settling_focus: bool,
    waiting_for_frame: bool,
    mouse: Option<Box<CxFingers>>,
    waiting_for_edit: bool,
    answers: Vec<String>,
    receipts: Vec<usize>,
    answer_written: bool,
    before_build: Option<String>,
    // The last camera press before the view draws, in answers.
    view_answer: Option<(usize, [f64; 2])>,
}

#[cfg(test)]
impl DeferredInput {
    pub(super) fn with_item(item: After) -> Self {
        Self { queue: VecDeque::from([item]), ..Default::default() }
    }
}

#[derive(Debug)]
struct ResumeInput;

impl App {
    pub(super) fn replaying_input(&self) -> bool {
        self.deferred_input.replaying
    }

    pub(super) fn input_is_held(&self) -> bool {
        self.dimension_edit.is_some()
            || self.deferred_input.waiting_for_edit
            || (self.s.file.is_some() && !self.deferred_input.answers.is_empty())
            || (!self.deferred_input.replaying
                && (self.pending_other_end.is_some() || !self.deferred_input.queue.is_empty()))
    }

    pub(super) fn hold_input(&mut self, after: After) -> bool {
        if !self.input_is_held() {
            return false;
        }
        if self.deferred_input.replaying {
            self.deferred_input
                .queue
                .insert(self.deferred_input.before_backlog, after);
            self.deferred_input.before_backlog += 1;
        } else {
            self.deferred_input.queue.push_back(after);
        }
        true
    }

    pub(super) fn actions_or_resume_input(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(index) = actions.iter().position(|a| a.is::<ResumeInput>()) else {
            self.apply_actions(cx, actions);
            return;
        };
        self.deferred_input.settling_focus = false;
        // Makepad delivers the focus change after our handler returns. Its blur
        // actions belong to the preceding input and must precede the backlog.
        self.deferred_input.replaying = true;
        self.deferred_input.before_backlog = 0;
        if index > 0 {
            self.apply_actions(cx, &actions[..index]);
        }
        if index + 1 < actions.len() {
            self.apply_actions(cx, &actions[index + 1..]);
        }
        self.deferred_input.replaying = false;
        self.replay_deferred_input(cx);
    }

    /// N-268. Keep the exact point of resumption. The original act owns
    /// the receipt, including the different policies for a refused path
    /// (drop on Finish, retain on Save, refuse a feature). Queue it ahead
    /// of any later presses, just as for a dimension edit during replay.
    pub(crate) fn defer_chain(&mut self, cx: &mut Cx, resume: impl FnOnce(&mut App, &mut Cx) + 'static) -> bool {
        let Some(e) = &self.s.editor else { return false };
        let id = e.id;
        if !features::sketch(&self.s.doc, id).is_some_and(|sk| e.drawing.costly_path(sk)) {
            return false;
        }
        let mut drawing = Box::new(e.drawing.clone());
        self.spawn_sketch_edit(cx, id, None, move |doc| {
            #[cfg(test)]
            sketch_tools::closework::on_worker();
            let words = drawing.prepare_path(doc, id);
            (words, Some(drawing))
        });
        if self.dimension_edit.is_some() {
            self.hold_input(After::Chain(Box::new(resume)));
        }
        true
    }

    pub(super) fn chain_waiting(&self) -> bool {
        self.deferred_input.queue.iter().any(|a| matches!(a, After::Chain(_)))
    }

    // Check at dispatch too: the same button can come from a command,
    // a widget batch or an accessibility event captured before redraw.
    pub(super) fn missing_drawing_target(&self, command: Command) -> bool {
        if !self.replaying_drawing() { return false; }
        match command {
            Command::Sketch(SketchCommand::Finish | SketchCommand::Tool(_) | SketchCommand::Arc
                | SketchCommand::Fillet | SketchCommand::Copy(_) | SketchCommand::ApplyPattern(_)
                | SketchCommand::Constrain(_) | SketchCommand::Part(_)) => self.s.editor.is_none(),
            Command::Pick(Some(id), _) | Command::PickHeading(id, _) | Command::Rebuild(id)
                | Command::Visibility(id, _) | Command::Colour(id, _) => self.s.doc.item(id).is_none(),
            _ => false,
        }
    }

    pub(super) fn replaying_drawing(&self) -> bool {
        self.replaying_input() && !self.deferred_input.answers.is_empty()
    }

    // Without a later press the command owns its usual single receipt.
    // Its own continuation, highlight and worker notifications are not presses.
    pub(super) fn before_replay(&mut self, message: String) {
        let replay = &mut self.deferred_input;
        if !replay.answers.is_empty() || replay.queue.iter().any(|a|
            !matches!(a, After::Chain(_) | After::PickedRow(..) | After::Replies | After::Interaction(_)))
        {
            // A join can itself be followed by another solve.
            replay.receipts.push(replay.answers.len());
            replay.answers.push(message);
            replay.answer_written = false;
        }
    }

    // Save holds its path note separately from the file name. Remove
    // that whole note here, never a matching suffix of a name.
    pub(super) fn carries_path_note(&self, note: &str) -> bool {
        let replay = &self.deferred_input;
        replay.receipts.iter().any(|&i| replay.answers[i] == note)
    }

    // A press that publishes the same words again is still a new
    // answer. A focus change or an obsolete button publishes nothing.
    pub(super) fn answer_written(&mut self) {
        self.deferred_input.before_build = None;
        if !self.deferred_input.answers.is_empty() {
            self.deferred_input.answer_written = true;
        }
    }

    // A value can arrive as several keystrokes. A single warning answers
    // them all and stays in order even if a batch also has a valid action.
    pub(super) fn unapplied(&mut self, cx: &mut Cx, reason: &'static str) {
        if !self.replaying_drawing() {
            self.status(cx, reason);
        } else if !self.deferred_input.answers.iter().any(|a| a == reason) {
            self.deferred_input.answers.push(reason.into());
        }
    }

    // A view's final answer can come at draw, after the queue drains.
    // Remember the unsnapped position in the new view so even a move
    // within the same snap target is a fresh cue.
    pub(super) fn replayed_view(&mut self, cx: &Cx) {
        if self.replaying_drawing() {
            let view = self.ui.solid_viewport(cx, ids!(viewport));
            self.deferred_input.view_answer = view.unsnapped_sketch_pointer()
                .map(|raw| (self.deferred_input.answers.len(), raw));
        }
    }

    // Save and feature replies can arrive in another signal, even after
    // the last queued press. Keep just the answers, leaving notices and
    // the current health attached to the final command.
    pub(super) fn collect_answer(&mut self, cx: &mut Cx) {
        if self.deferred_input.answers.is_empty() || self.s.file.is_some()
            || self.dimension_edit.is_some() || self.command_edit_pending() { return; }
        // Selecting and opening a row are two steps of one double click.
        if matches!(self.deferred_input.queue.front(), Some(After::PickedRow(_, true))) { return; }
        let replay = &mut self.deferred_input;
        if std::mem::take(&mut replay.answer_written) {
            if let Some(edit) = &mut self.edit_status {
                replay.answers.push(edit.answer.clone());
                // Keep a newly idle repeat with the edit that caused it
                // when another press is about to replace that edit.
                if !replay.queue.is_empty() {
                    if let Some(idle) = edit.idle_words.take() { replay.answers.push(idle); }
                }
                if let Some(visit) = edit.visit.take() { replay.answers.push(visit); }
            }
        }
        if replay.queue.is_empty() {
            let mut parts = ordered_answers(std::mem::take(&mut replay.answers),
                &std::mem::take(&mut replay.receipts));
            // Count only the answers left after removing repeated receipts.
            let view = replay.view_answer.take().map(|(index, raw)| {
                (parts[..index].iter().filter(|a| !a.is_empty()).count(), raw)
            });
            parts.retain(|a| !a.is_empty());
            let last = parts.pop().unwrap_or_default();
            if let Some(edit) = &mut self.edit_status {
                edit.view_answer = view;
                edit.earlier = parts;
            }
            self.replace_receipt(cx, last);
        }
    }

    pub(super) fn replay_deferred_input(&mut self, cx: &mut Cx) -> usize {
        if self.deferred_input.settling_focus || self.deferred_input.waiting_for_frame
            || self.deferred_input.waiting_for_edit
        {
            return 0;
        }
        let mut applied = 0;
        while self.dimension_edit.is_none() && self.pending_other_end.is_none()
            && !self.deferred_input_waits_for_file()
            && !self.dimension_value_focus
            && !self.deferred_input.queue.is_empty()
        {
            if cx.key_focus() != cx.next_key_focus() {
                self.deferred_input.settling_focus = true;
                cx.action(ResumeInput);
                break;
            }
            let next = self.deferred_input.queue.pop_front().unwrap();
            self.apply_deferred_input(cx, next);
            if self.deferred_input.settling_focus || self.deferred_input.waiting_for_frame {
                break;
            }
            self.collect_answer(cx);
            applied += 1;
            if !self.deferred_input.queue.is_empty() && self.command_edit_pending() {
                self.deferred_input.waiting_for_edit = true;
                break;
            }
        }
        if applied == 0 { self.collect_answer(cx); }
        applied
    }

    // Planar and radial Hole coordinates can be typed while their input is
    // rebuilding. Commit them in order on the current coordinate frame.
    pub(super) fn defer_hole_coordinate(&mut self, owner: ItemId, key: LiveId, field: Field,
        shown: &str, exit: &FieldExit) -> bool
    {
        let (FieldExit::Return(text) | FieldExit::Blur(text)) = exit else { return false };
        if text == shown || !self.hole_coordinate_pending(owner, field) { return false; }
        self.deferred_input.waiting_for_edit = true;
        self.hold_input(After::Field(owner, key, field, exit.clone()));
        SignalToUI::set_ui_signal();
        true
    }

    /// Finish in Edges ends the edit when it is pressed (N-097): input until its answer waits
    /// in the queue and is then acted on as ordinary input.
    pub(super) fn hold_input_until_edit_answers(&mut self) {
        self.deferred_input.waiting_for_edit = true;
    }

    /// A command using a selected body must see its current faces. Preserve its
    /// press in the input queue while the display worker replaces stale geometry.
    pub(super) fn pending_command_body(&self, command: Command) -> Option<ItemId> {
        if crate::commands::picking::FeaturePicker::from_command(command).is_none()
            && !matches!(command, Command::Plane | Command::EditEdges | Command::UsePick | Command::Finish(_)) {
            return None;
        }
        let worker = self.s.worker.as_ref()?;
        if worker.stopped() { return None; }
        self.s.inputs().rows().iter().copied().find(|id|
            self.s.root_builds.pending.contains(id)
            && !self.s.bodies.get(id).is_some_and(|body| body.current && body.mesh.has_named_topology()))
    }

    fn command_edit_pending(&self) -> bool {
        let s = &self.s;
        let feature = self.waiting_for_field.is_none()
            && (s.pending_modifier.as_ref().is_some_and(|p| p.current(s))
                || s.pending_pattern.as_ref().is_some_and(|p| p.current(s))
                || s.pending_sections.as_ref().is_some_and(|p| p.current(s))
                || s.pending_extrusion.as_ref().is_some_and(|p| p.current(s))
                || s.pending_revolve.is_some_and(|(revision, intent)| {
                    revision == s.doc.revision() && s.editor.is_none() && s.pick_intent == intent
                }));
        feature
            || matches!(self.deferred_input.queue.front(), Some(After::Command(command))
                if self.pending_command_body(*command).is_some())
            || matches!(self.deferred_input.queue.front(), Some(After::Field(id, _, field, _))
                if self.hole_coordinate_pending(*id, *field))
            || self.pending_plane.is_some()
            || self.pending_face_sketch.is_some()
            || self.pending_hole_points.is_some()
            || self.pending_other_end.is_some()
    }

    pub(super) fn service_waited_edit(&mut self, cx: &mut Cx) -> bool {
        if (!self.deferred_input.waiting_for_edit && self.pending_other_end.is_none()) || self.dimension_edit.is_some() {
            return false;
        }
        // This answer belongs to an input already applied by the drain. Let
        // it finish ahead of the unplayed input, like a Save confirmation.
        self.deferred_input.replaying = true;
        self.deferred_input.before_backlog = 0;
        self.deferred_input.waiting_for_edit = false;
        self.service_model_replies(cx);
        self.deferred_input.replaying = false;
        self.deferred_input.waiting_for_edit |= self.command_edit_pending();
        self.collect_answer(cx);
        true
    }

    fn apply_deferred_input(&mut self, cx: &mut Cx, next: After) {
        self.deferred_input.replaying = true;
        self.deferred_input.before_backlog = 0;
        let drawing = self.replaying_drawing();
        match next {
            After::Command(command) => {
                self.command(cx, command);
            }
            After::PickedRow(id, double) => self.after_tree_row(cx, id, double),
            After::Chain(resume) => {
                // A stale reply or a failed worker must not start the same
                // solve again, or run the act without its prerequisite.
                if let Some(editor) = self.s.editor.as_mut().filter(|e| e.drawing.path_ready()) {
                    if drawing { editor.drawing.path_receipt_kept(); }
                    resume(self, cx);
                    if self.displayed_revision != self.s.doc.revision() {
                        self.document_changed(cx);
                    }
                }
            }
            After::Execute(command) => {
                if !self.missing_drawing_target(command) { self.execute_command(cx, command); }
            }
            After::Save(path, mode, request) => self.write_document(cx, path, mode, request),
            After::FileDialog(answer) => self.file_dialog_actions(cx, &[Box::new(answer)]),
            After::Close(kind) => {
                let close = if kind == Discard::Close {
                    self.request_window_close(cx)
                } else {
                    self.allow_close(cx, kind)
                };
                if close {
                    cx.quit();
                }
            }
            After::RemoteQuit => {
                if self
                    .s
                    .file
                    .as_ref()
                    .is_some_and(|file| file.operation == FileOperation::Save)
                {
                    if self.allow_close(cx, Discard::Quit) {
                        cx.quit();
                    }
                } else {
                    self.clean_close = true;
                    cx.quit();
                }
            }
            // Text may arrive alone or after KeyDown has already run a
            // shortcut. Only a size starter was input to the drawing.
            After::Event(Event::TextInput(text)) if drawing && text.input.starts_with(sketch_ui::starts_line_size)
                && self.s.editor.is_none() && !cx.key_focus_takes_text() =>
            {
                self.unapplied(cx, "The sketch key no longer applies");
            }
            After::PressFrame => {
                self.deferred_input.waiting_for_frame = true;
                cx.redraw_all();
            }
            After::Pointer(event, mouse) => self.replay_pointer(cx, event, mouse),
            After::Event(event) => {
                if let Event::A11yAction(action) = &event {
                    let area = cx
                        .a11y
                        .node_window(action.node)
                        .and_then(|window| cx.a11y.node_area(window, action.node));
                    if area.is_none_or(|(_, _, states)| {
                        states.intersects(a11y_tree::States::DISABLED | a11y_tree::States::HIDDEN)
                    }) {
                        if !drawing || matches!(action.action, a11y_tree::Actions::SET_VALUE | a11y_tree::Actions::REPLACE_TEXT) {
                            self.unapplied(cx, "The control changed while solving the sketch. Try the action again");
                        }
                        self.deferred_input.replaying = false;
                        return;
                    }
                }
                let actions = cx.capture_actions(|cx| self.dispatch_window_event(cx, &event));
                if !actions.is_empty() {
                    self.apply_actions(cx, &actions);
                } else if !drawing && matches!(&event, Event::A11yAction(action) if matches!(action.action,
                    a11y_tree::Actions::PRESS | a11y_tree::Actions::TOGGLE | a11y_tree::Actions::SELECT))
                {
                    self.status(cx, "The control could not be used after solving the sketch. Try the action again");
                }
            }
            After::TextAction(key, request) => {
                let input = self.ui.text_input(cx, &[key]);
                let result = self
                    .s
                    .shown_fields
                    .iter()
                    .any(|(visible, _, _)| *visible == key)
                    && input.borrow_mut().is_some_and(|mut field| {
                        field.handle_action(cx, &request, &mut Scope::empty())
                            == a11y_tree::ActionResult::Handled
                    });
                if !result {
                    if !drawing || matches!(request.action, a11y_tree::Actions::SET_VALUE | a11y_tree::Actions::REPLACE_TEXT) {
                        self.unapplied(cx, "The edited field changed while solving the sketch. Enter the value again");
                    }
                } else if matches!(
                    request.action,
                    a11y_tree::Actions::SET_VALUE | a11y_tree::Actions::REPLACE_TEXT
                ) {
                    // A queued pick can move focus to the canvas. Typing into this
                    // field after that pick gives it the following Return or Escape.
                    input.set_key_focus(cx);
                }
            }
            After::Focus(target) => {
                let text_field = matches!(target, DeferredFocus::Field(_));
                let area = match target {
                    DeferredFocus::Viewport => self.ui.widget(cx, ids!(viewport)).area(),
                    DeferredFocus::Field(key)
                        if self
                            .s
                            .shown_fields
                            .iter()
                            .any(|(visible, _, _)| *visible == key) =>
                    {
                        self.ui.widget(cx, &[key]).area()
                    }
                    DeferredFocus::Field(_) => Area::Empty,
                    DeferredFocus::Area(area) => area,
                };
                if area.is_valid(cx) {
                    cx.set_key_focus(area);
                } else if text_field && !drawing {
                    self.status(cx, "The focused control changed while solving the sketch");
                }
            }
            After::Actions(mut batch) => {
                let viewport = self.ui.solid_viewport(cx, ids!(viewport));
                if batch.meshes.iter().any(|(id, original)| {
                    viewport
                        .drawn_mesh(*id)
                        .is_none_or(|current| !Arc::ptr_eq(original, &current))
                }) {
                    batch.actions.retain(|a| {
                        a.downcast_ref::<WidgetAction>()
                            .is_none_or(|widget| widget.widget_uid != viewport.widget_uid())
                    });
                    self.unapplied(cx, "The displayed part changed while solving the sketch. Pick it again");
                }
                if drawing {
                    use actions::TreeInput::*;
                    batch.tree.retain(|input| match *input {
                        Context(id, ..) | Pick(id, ..) | Name(id, ..) | Visibility(id, _) => self.s.doc.item(id).is_some(),
                    });
                }
                self.apply_action_batch(cx, &batch.actions, true, Some(batch.tree));
            }
            After::Field(owner, key, field, exit) => {
                self.apply_deferred_field(cx, owner, key, field, exit)
            }
            After::SketchKey(key, alt) => {
                let typed = key.to_char(false).is_some_and(sketch_ui::starts_line_size);
                if !self.sketch_key(cx, key, alt) && (!drawing || typed) {
                    self.unapplied(cx, "The sketch key no longer applies");
                }
            }
            After::Label(id, additive, hit) => self.pick_label(cx, id, additive, hit),
            After::DismissInspector => self.dismiss_dimension_inspector(cx),
            After::DismissMenu => self.close_tree_menu(cx),
            After::Interaction(input) => {
                if self.s.begin_interaction(input) {
                    self.sync_section(cx);
                }
            }
            After::FieldChoice(key) => self.open_field_choice(cx, key),
            After::SectionPlanes => {
                if !drawing || self.s.view_section().is_some() { self.open_section_planes(cx); }
            }
            After::CopyDirections => {
                if !drawing || self.s.menu_target_selected(tree_menu::Target::CopyDirection) { self.open_copy_directions(cx); }
            }
            After::HolePoints => {
                if !drawing || self.s.properties_row().is_some_and(|(id, heading)| !heading &&
                    self.s.doc.item(id).is_some_and(|item| matches!(item.kind, solid_model::Kind::Hole { .. }))) {
                    self.start_hole_points(cx);
                }
            }
            After::Replies => self.service_model_replies(cx),
        }
        self.deferred_input.replaying = false;
    }

    fn deferred_input_waits_for_file(&self) -> bool {
        self.s.file.is_some()
            && !matches!(
                self.deferred_input.queue.front(),
                Some(After::Close(_) | After::RemoteQuit | After::Replies)
            )
    }

    pub(super) fn hold_window_event(&mut self, cx: &mut Cx, event: &Event) -> bool {
        if self.hold_for_value_focus(cx, event) {
            return true;
        }
        if !self.input_is_held() {
            return false;
        }
        let input = match event {
            Event::KeyDown(key) => After::Event(Event::KeyDown(key.clone())),
            Event::KeyUp(key) => After::Event(Event::KeyUp(key.clone())),
            Event::TextInput(text) => After::Event(Event::TextInput(text.clone())),
            Event::TextRangeReplace(text) => After::Event(Event::TextRangeReplace(text.clone())),
            Event::A11yAction(action)
                if matches!(
                    action.action,
                    a11y_tree::Actions::SCROLL | a11y_tree::Actions::SCROLL_INTO_VIEW
                ) =>
            {
                return false
            }
            Event::A11yAction(action) => {
                cx.a11y
                    .record_action(action.req, a11y_tree::ActionResult::Handled);
                if action.action == a11y_tree::Actions::FOCUS {
                    if let Some((area, _, _)) = cx
                        .a11y
                        .node_window(action.node)
                        .and_then(|window| cx.a11y.node_area(window, action.node))
                    {
                        self.hold_input(After::Focus(self.deferred_focus(cx, area)));
                    }
                    return true;
                }
                let mut action = action.clone();
                action.req = 0;
                let field = self.s.shown_fields.iter().find_map(|(key, _, _)| {
                    let input = self.ui.text_input(cx, &[*key]);
                    (input.widget_uid().0 == cx.a11y.action_owner(action.node).uid())
                        .then_some((*key, input))
                });
                if let Some((key, input)) = field.filter(|_| {
                    matches!(
                        action.action,
                        a11y_tree::Actions::SET_VALUE
                            | a11y_tree::Actions::REPLACE_TEXT
                            | a11y_tree::Actions::SET_TEXT_SELECTION
                    )
                }) {
                    // A full-field replacement is also valid after the solver or an earlier
                    // queued selection changes the number of digits in this control.
                    if let a11y_tree::ActionArg::Replace(0, end, text) = &action.arg {
                        if *end as usize == input.text().len() {
                            action.action = a11y_tree::Actions::SET_VALUE;
                            action.arg = a11y_tree::ActionArg::Text(text.clone());
                        }
                    }
                    After::TextAction(key, action)
                } else {
                    After::Event(Event::A11yAction(action))
                }
            }
            // An ask's press already owns its focus move. The frame that
            // focuses a newly opened Value during replay also belongs to
            // that click. Neither is a new input at the back of the queue.
            Event::KeyFocus(focus) if cx.has_key_focus_from_user(focus.focus)
                && !self.waiting_for_ask()
                && !self.deferred_input.settling_focus => {
                // The platform applied the focus move already. Reapply it at this
                // position in the input sequence after earlier picks and Returns.
                self.hold_input(After::Focus(self.deferred_focus(cx, focus.focus)));
                return false;
            }
            Event::QuitRequested(request) => {
                request.handle();
                cx.cancel_quit();
                if request.reason == QuitReason::App && cx.injected_by().is_some() {
                    After::RemoteQuit
                } else {
                    After::Close(Discard::Quit)
                }
            }
            Event::WindowCloseRequested(request)
                if self.ui.window(cx, ids!(main_window)).window_id() == Some(request.window_id) =>
            {
                request.accept_close.set(false);
                After::Close(Discard::Close)
            }
            Event::MacosMenuCommand(id) if *id == live_id!(quit) => After::Close(Discard::Quit),
            Event::MacosMenuCommand(id) => After::Event(Event::MacosMenuCommand(*id)),
            Event::TextCut(_)
            | Event::TextCopy(_)
            | Event::Clipboard(_)
            | Event::ImeAction(_)
            | Event::SelectionHandleDrag(_)
            | Event::Drop(_) => {
                let reason = "The sketch is still being solved. Retry the clipboard, composition or drop action when it finishes";
                self.show_status(cx, reason);
                cx.refuse_injected_input(reason);
                return true;
            }
            _ => return false,
        };
        self.hold_input(input)
    }

    /// N-357, law 2: a wait of its own. Between a dimension's placing click and the frame that
    /// gives its Value field the focus, keys are held for the field (`replay_deferred_input` gives
    /// them once the focus is there); a clipboard, composition or drop is refused in its words.
    fn hold_for_value_focus(&mut self, cx: &mut Cx, event: &Event) -> bool {
        if !self.dimension_value_focus || self.deferred_input.replaying {
            return false;
        }
        let input = match event {
            Event::KeyDown(key) => After::Event(Event::KeyDown(key.clone())),
            Event::KeyUp(key) => After::Event(Event::KeyUp(key.clone())),
            Event::TextInput(text) => After::Event(Event::TextInput(text.clone())),
            Event::TextRangeReplace(text) => After::Event(Event::TextRangeReplace(text.clone())),
            Event::TextCut(_)
            | Event::TextCopy(_)
            | Event::Clipboard(_)
            | Event::ImeAction(_)
            | Event::SelectionHandleDrag(_)
            | Event::Drop(_) => {
                let reason = "The new dimension's Value field is taking the key focus. Retry the clipboard, composition or drop action";
                self.show_status(cx, reason);
                cx.refuse_injected_input(reason);
                return true;
            }
            _ => return false,
        };
        self.deferred_input.queue.push_back(input);
        true
    }

    fn waiting_for_ask(&self) -> bool {
        self.dimension_edit.as_ref().is_some_and(|edit| edit.ask.is_some())
    }

    // N-417. Do not split a press into actions and guesses about what it
    // focused. Give the original event to the window on the layout drawn
    // after the answer. A release whose down already reached the widgets
    // stays with that press (its actions still wait in the usual queue).
    pub(super) fn hold_ask_pointer(&mut self, cx: &Cx, event: &Event) -> bool {
        if !self.input_is_held() { return false; }
        let queue = &self.deferred_input.queue;
        // A down can have run and started another solve on blur. A
        // move past its queued up must not turn that click into a drag.
        let mouse_queued = || queue.iter().any(|item| matches!(item,
            After::Pointer(Event::MouseDown(_) | Event::MouseMove(_) | Event::MouseUp(_), _)));
        let (event, start, mouse) = match event {
            Event::MouseDown(e) if self.waiting_for_ask() || mouse_queued() => {
                // Return separates the first press from the one that
                // entered the sender, even when Makepad counted both
                // as a double click. Further taps keep their count.
                let mut fingers = if mouse_queued() { cx.fingers.clone() } else { CxFingers::default() };
                fingers.first_mouse_button = Some((e.button, e.window_id));
                (Event::MouseDown(e.clone()), true, Some(Box::new(fingers)))
            }
            Event::MouseMove(e) if mouse_queued() => (Event::MouseMove(e.clone()), false, None),
            Event::MouseUp(e) if mouse_queued() => (Event::MouseUp(e.clone()), false, None),
            Event::TouchUpdate(e) => {
                let start = e.touches.iter().any(|p| p.state == TouchState::Start);
                let queued = queue.iter().any(|item| matches!(item, After::Pointer(Event::TouchUpdate(_), _)));
                if !queued && !(start && self.waiting_for_ask()) { return false; }
                (Event::TouchUpdate(e.clone()), start, None)
            }
            _ => return false,
        };
        if start { self.hold_input(After::PressFrame); }
        self.hold_input(After::Pointer(event, mouse))
    }

    pub(super) fn press_frame_drawn(&mut self, cx: &mut Cx) {
        if std::mem::take(&mut self.deferred_input.waiting_for_frame) {
            self.replay_deferred_input(cx);
        }
    }

    fn replay_pointer(&mut self, cx: &mut Cx, event: Event, mouse: Option<Box<CxFingers>>) {
        if mouse.is_some() { self.deferred_input.mouse = mouse; }
        self.hold_toolbar_rows(cx, &event);
        self.dispatch_window_event(cx, &event);
        if let Event::TouchUpdate(t) = event { cx.fingers.process_touch_update_end(&t.touches); }
        // Let the platform send the blur and the widget's actions together,
        // ahead of the next queued press or key.
        self.deferred_input.settling_focus = true;
        cx.action(ResumeInput);
    }

    // Makepad has already retired a mouse digit that came up during
    // the solve. Keep the replay's captures separate from live input.
    // Draw must see them too: a blur can start another solve between
    // down and up, and the draw then moves captures to the new areas.
    pub(super) fn dispatch_window_event(&mut self, cx: &mut Cx, event: &Event) {
        if matches!(event, Event::MouseDown(_) | Event::MouseMove(_) | Event::MouseUp(_) |
            Event::Draw(_) | Event::WindowLostFocus(_))
        {
            if let Some(mut fingers) = self.deferred_input.mouse.take() {
                std::mem::swap(&mut cx.fingers, &mut fingers);
                self.dispatch_on_window(cx, event);
                std::mem::swap(&mut cx.fingers, &mut fingers);
                if !matches!(event, Event::MouseUp(_) | Event::WindowLostFocus(_)) {
                    self.deferred_input.mouse = Some(fingers);
                }
                return;
            }
        }
        self.dispatch_on_window(cx, event);
    }

    fn deferred_focus(&self, cx: &Cx, area: Area) -> DeferredFocus {
        if self.ui.widget(cx, ids!(viewport)).area() == area {
            return DeferredFocus::Viewport;
        }
        self.s
            .shown_fields
            .iter()
            .find(|(key, _, _)| self.ui.widget(cx, &[*key]).area() == area)
            .map_or(DeferredFocus::Area(area), |(key, _, _)| {
                DeferredFocus::Field(*key)
            })
    }

    // The file and modeling workers can answer in one signal, with no
    // intervening frame. Keep the earlier receipt until the promised
    // answer arrives. An intervening command clears it in answer_written.
    pub(super) fn keep_until_built(&mut self) {
        self.deferred_input.before_build = self.edit_status.as_ref().map(EditStatus::receipt);
    }

    pub(super) fn service_model_replies(&mut self, cx: &mut Cx) {
        self.finish_file(cx);
        self.take_sketch_presentation(cx);
        if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            let earlier = self.deferred_input.before_build.clone();
            self.take_built(cx);
            if let (Some(answer), None, Some(edit)) = (earlier, &self.deferred_input.before_build, &mut self.edit_status) {
                edit.earlier.insert(0, answer);
                self.show_edit_status(cx);
            }
            self.show_export_dialog_when_ready(cx);
        }
        self.file_notifications(cx);
    }

    pub(super) fn hold_reply_signal(&mut self, cx: &mut Cx) {
        if self.dimension_edit.is_none() {
            // A write already issued by the queue must confirm before its next
            // edit. Close and Quit can still ask to wait for that write.
            self.finish_file(cx);
        }
        self.file_notifications(cx);
        if self.s.editor.is_none() {
            // Idle drawings and inspection text do not rewrite an editable field.
            self.take_sketch_presentation(cx);
        }
        self.take_independent_display(cx);
        if !matches!(self.deferred_input.queue.back(), Some(After::Replies)) {
            self.hold_input(After::Replies);
        }
    }

    pub(super) fn held_part_picks(&self) -> bool {
        self.deferred_input.queue.iter().any(|item| {
            matches!(item,
            After::Actions(batch) if !batch.meshes.is_empty())
        })
    }

    /// The fields' exits held for the queue while input is held. A typed exit is asked at the
    /// gate first (N-366): refused, it stays in its field and is not held.
    pub(super) fn hold_field_exits(&mut self, cx: &mut Cx, actions: Option<&Actions>) -> commands::FieldCommit {
        let Some(owner) = self.s.props_item else {
            return commands::FieldCommit::Nothing;
        };
        let mut held = false;
        let mut refused = false;
        for (key, field, shown) in self.s.shown_fields.clone() {
            let input = self.ui.text_input(cx, &[key]);
            let exit = if let Some(actions) = actions {
                if input.escaped(actions) {
                    FieldExit::Escape
                } else if let Some((text, _)) = input.returned(actions) {
                    FieldExit::Return(text)
                } else if input.key_focus_lost(actions) {
                    FieldExit::Blur(input.text())
                } else {
                    continue;
                }
            } else {
                FieldExit::Blur(input.text())
            };
            if matches!(&exit, FieldExit::Blur(text) if *text == shown ||
                self.dimension_edit.as_ref().and_then(|p| p.submitted.as_ref()).is_some_and(|p| p.0 == owner &&
                    p.1 == field && p.2 == *text))
            {
                continue;
            }
            if self.refuse_typed_exit(cx, key, field, &exit, &shown) {
                refused = true;
                continue;
            }
            // Once captured, the queue owns this value. An earlier queued Save
            // must see its own revision, even if this widget still shows a later Return.
            self.end_panel_input(cx, key, &exit);
            held |= self.hold_input(After::Field(owner, key, field, exit));
        }
        if refused { commands::FieldCommit::Refused } else if held { commands::FieldCommit::Taken } else { commands::FieldCommit::Nothing }
    }

    fn apply_deferred_field(
        &mut self,
        cx: &mut Cx,
        owner: ItemId,
        key: LiveId,
        field: Field,
        exit: FieldExit,
    ) {
        let shown = self
            .s
            .shown_fields
            .iter()
            .find(|(k, current, _)| *k == key && *current == field)
            .filter(|_| self.s.props_item == Some(owner))
            .map(|(_, _, shown)| shown.clone());
        let Some(shown) = shown else {
            if self.replaying_drawing() && matches!(exit, FieldExit::Escape) { return; }
            self.unapplied(
                cx,
                "The edited field is no longer displayed. Select it and enter the value again",
            );
            return;
        };
        // N-366: replayed while the gate is closed, a typed exit is refused and goes back into
        // its field.
        if self.refuse_typed_exit(cx, key, field, &exit, &shown) {
            return;
        }
        let cancel_dimension = matches!((&exit, field), (FieldExit::Escape, Field::Dimension(_)));
        if exit.focuses_view() {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        }
        if self.start_field_edit(cx, key, owner, field, &shown, &exit) {
            return;
        }
        if let Some(message) = exit.finish_displayed(&mut self.s, owner, field, &shown) {
            // The receipt's own row (N-165, point 4); a rename has none (N-175 (2)).
            self.s.receipt_holds.set(crate::health::Holds { own: crate::health::Holds::field_own(field, owner), ..self.s.receipt_holds.get() });
            self.field_answer(cx, &message);
            self.document_changed(cx);
        }
        if cancel_dimension {
            self.cancel_dimension_tool(cx);
        }
    }

    pub(super) fn hold_action_batch(
        &mut self,
        cx: &mut Cx,
        actions: &Actions,
        fields_done: bool,
    ) -> bool {
        if !self.input_is_held() {
            return false;
        }
        self.defer_action_batch(cx, actions, fields_done, None, false);
        true
    }

    pub(super) fn defer_action_batch(
        &mut self,
        cx: &mut Cx,
        actions: &Actions,
        fields_done: bool,
        tree: Option<Vec<actions::TreeInput>>,
        size_taken: bool,
    ) {
        // N-366: a batch held while a field's typed text is in hand and the gate is closed is
        // refused whole, as its entry refuses it when input is not held (`apply_action_batch`).
        if !fields_done && self.refuse_field_entry(cx, actions) {
            return;
        }
        // Size's Return already submitted the ask. Do not replay that
        // action as a drawing command after the solve, even if a focus
        // change has delivered another batch in the meantime.
        let taken = size_taken.then(|| self.ui.text_input(cx, ids!(sketch_size)).widget_uid());
        let mut owned = Vec::new();
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let mut meshes = Vec::new();
        for action in actions {
            if let Some(widget) = action.downcast_ref::<WidgetAction>() {
                if Some(widget.widget_uid) == taken { continue; }
                if let Some(action) = widget.action.downcast_ref::<ViewportAction>() {
                    match action {
                        // What the pointer rests on is said again at its next move.
                        ViewportAction::Navigated(_) | ViewportAction::PartHover(_) => continue,
                        ViewportAction::SketchHover { point, snap, reach } => {
                            self.sketch_hover_action(cx, *point, *snap, *reach);
                            continue;
                        }
                        _ => {}
                    }
                    if let Some(id) = actions::part_pick_body(action) {
                        if let Some(mesh) = viewport.drawn_mesh(id) {
                            meshes.push((id, mesh));
                        }
                    }
                }
                owned.push(Box::new(widget.clone()) as Action);
            } else if let Some(dialog) = action.downcast_ref::<FileDialogAction>() {
                owned.push(Box::new(dialog.clone()) as Action);
            } else {
                let reason = "The sketch is still being solved. Retry the action when it finishes";
                self.show_status(cx, reason);
                cx.refuse_injected_input(reason);
            }
        }
        // Focus-loss actions carry no text. Save the text while its widget still has it.
        if !fields_done && self.hold_field_exits(cx, Some(actions)) == commands::FieldCommit::Refused {
            return;
        }
        let tree = tree.unwrap_or_else(|| self.read_tree_actions(cx, actions));
        if !owned.is_empty() || !tree.is_empty() {
            self.hold_input(After::Actions(DeferredActions {
                actions: owned,
                tree,
                meshes,
            }));
        }
    }
}

// Finish can prefix its answer with a path receipt and a join can
// precede a second receipt. Save handles its note before formatting.
// Match the entire receipt, including numbers, punctuation and names.
fn ordered_answers(mut answers: Vec<String>, receipts: &[usize]) -> Vec<String> {
    for &index in receipts {
        let (through, later) = answers.split_at_mut(index + 1);
        let receipt = &through[index];
        if receipt.is_empty() { continue; }
        let separator = if receipt.ends_with(['.', '!', '?']) { " " } else { ". " };
        let prefix = format!("{receipt}{separator}");
        for answer in later {
            if answer == receipt {
                answer.clear();
            } else if let Some(rest) = answer.strip_prefix(&prefix) {
                *answer = rest.to_owned();
            }
        }
    }
    answers
}
