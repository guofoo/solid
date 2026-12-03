//! Preserve document-dependent input while an asynchronous dimension edit owns the revision.
use super::*;
use std::collections::VecDeque;

pub(super) enum After {
    Command(Command),
    Execute(Command),
    Close(Discard),
    RemoteQuit,
    Save(PathBuf, WriteMode, SaveRequest),
    FileDialog(FileDialogAction),
    Event(Event),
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
    frame: Option<NextFrame>,
}

impl App {
    pub(super) fn replaying_input(&self) -> bool {
        self.deferred_input.replaying
    }

    pub(super) fn input_is_held(&self) -> bool {
        self.dimension_edit.is_some()
            || (!self.deferred_input.replaying && !self.deferred_input.queue.is_empty())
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

    pub(super) fn wake_deferred_input(&mut self, cx: &mut Cx) {
        if self.dimension_edit.is_none()
            && self.deferred_input.frame.is_none()
            && !self.deferred_input.queue.is_empty()
            && !self.deferred_input_waits_for_file()
        {
            self.deferred_input.frame = Some(cx.new_next_frame());
        }
    }

    pub(super) fn replay_deferred_frame(&mut self, cx: &mut Cx, event: &Event) {
        if self
            .deferred_input
            .frame
            .is_some_and(|frame| frame.is_event(event).is_some())
        {
            self.deferred_input.frame = None;
            self.replay_deferred_input(cx);
        }
    }

    pub(super) fn replay_deferred_input(&mut self, cx: &mut Cx) {
        if self.dimension_edit.is_some() || self.deferred_input_waits_for_file() {
            return;
        }
        let Some(next) = self.deferred_input.queue.pop_front() else {
            return;
        };
        self.deferred_input.replaying = true;
        self.deferred_input.before_backlog = 0;
        match next {
            After::Command(command) => {
                self.command(cx, command);
            }
            After::Execute(command) => {
                self.execute_command(cx, command);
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
            After::Event(event) => {
                if let Event::A11yAction(action) = &event {
                    let area = cx
                        .a11y
                        .node_window(action.node)
                        .and_then(|window| cx.a11y.node_area(window, action.node));
                    if area.is_none_or(|(_, _, states)| {
                        states.intersects(a11y_tree::States::DISABLED | a11y_tree::States::HIDDEN)
                    }) {
                        self.status(
                            cx,
                            "The control changed while solving the sketch. Try the action again",
                        );
                        self.deferred_input.replaying = false;
                        self.wake_deferred_input(cx);
                        return;
                    }
                    if action.action == a11y_tree::Actions::FOCUS {
                        cx.set_key_focus(area.unwrap().0);
                    }
                }
                let actions = cx.capture_actions(|cx| self.dispatch_window_event(cx, &event));
                if !actions.is_empty() {
                    self.apply_actions(cx, &actions);
                } else if matches!(&event, Event::A11yAction(action) if matches!(action.action,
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
                    self.status(
                        cx,
                        "The edited field changed while solving the sketch. Enter the value again",
                    );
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
                } else {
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
                    self.status(
                        cx,
                        "The displayed part changed while solving the sketch. Pick it again",
                    );
                }
                self.apply_action_batch(cx, &batch.actions, true, Some(batch.tree));
            }
            After::Field(owner, key, field, exit) => {
                self.apply_deferred_field(cx, owner, key, field, exit)
            }
            After::SketchKey(key, alt) => {
                if !self.sketch_key(cx, key, alt) {
                    self.status(cx, "The sketch key no longer applies");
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
            After::SectionPlanes => self.open_section_planes(cx),
            After::CopyDirections => self.open_copy_directions(cx),
            After::HolePoints => self.start_hole_points(cx),
            After::Replies => self.service_model_replies(cx),
        }
        self.deferred_input.replaying = false;
        self.wake_deferred_input(cx);
    }

    fn deferred_input_waits_for_file(&self) -> bool {
        self.s.file.is_some()
            && !matches!(
                self.deferred_input.queue.front(),
                Some(After::Close(_) | After::RemoteQuit | After::Replies)
            )
    }

    pub(super) fn hold_window_event(&mut self, cx: &mut Cx, event: &Event) -> bool {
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
            Event::KeyFocus(focus) if cx.has_key_focus_from_user(focus.focus) => {
                // The platform applied the focus move already. Reapply it at this
                // position in the input sequence after earlier picks and Returns.
                let area = focus.focus;
                let viewport = self.ui.widget(cx, ids!(viewport));
                let target = if viewport.area() == area {
                    DeferredFocus::Viewport
                } else {
                    self.s
                        .shown_fields
                        .iter()
                        .find(|(key, _, _)| self.ui.widget(cx, &[*key]).area() == area)
                        .map_or(DeferredFocus::Area(area), |(key, _, _)| {
                            DeferredFocus::Field(*key)
                        })
                };
                self.hold_input(After::Focus(target));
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

    pub(super) fn service_model_replies(&mut self, cx: &mut Cx) {
        self.finish_file(cx);
        self.take_sketch_presentation(cx);
        if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            self.take_built(cx);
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
        if !matches!(self.deferred_input.queue.back(), Some(After::Replies)) {
            self.hold_input(After::Replies);
        }
    }

    pub(super) fn hold_field_exits(&mut self, cx: &Cx, actions: Option<&Actions>) -> bool {
        let Some(owner) = self.s.props_item else {
            return false;
        };
        let mut held = false;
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
                self.dimension_edit.as_ref().is_some_and(|p| p.submitted.0 == owner &&
                    p.submitted.1 == field && p.submitted.2 == *text))
            {
                continue;
            }
            held |= self.hold_input(After::Field(owner, key, field, exit));
        }
        held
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
            self.status(
                cx,
                "The edited field is no longer displayed. Select it and enter the value again",
            );
            return;
        };
        let cancel_dimension = matches!((&exit, field), (FieldExit::Escape, Field::Dimension(_)));
        if exit.focuses_view() {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        }
        if self.start_dimension_edit(cx, owner, field, &shown, &exit) {
            return;
        }
        if let Some(message) = exit.finish_displayed(&mut self.s, owner, field, &shown) {
            self.status(cx, &message);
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
        self.defer_action_batch(cx, actions, fields_done, None);
        true
    }

    pub(super) fn defer_action_batch(
        &mut self,
        cx: &mut Cx,
        actions: &Actions,
        fields_done: bool,
        tree: Option<Vec<actions::TreeInput>>,
    ) {
        let mut owned = Vec::new();
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let mut meshes = Vec::new();
        for action in actions {
            if let Some(widget) = action.downcast_ref::<WidgetAction>() {
                if let Some(action) = widget.action.downcast_ref::<ViewportAction>() {
                    match action {
                        ViewportAction::Navigated(_) => continue,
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
        if !fields_done {
            self.hold_field_exits(cx, Some(actions));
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
