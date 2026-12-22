//! Commands: committing the fields, reading input, and running a command from a button, a menu or a key.

use super::*;
pub(crate) mod picking;
mod repair;
pub(crate) use repair::plane_repair_order;

pub(crate) fn shortcut(key_code: KeyCode, modifiers: KeyModifiers, field_focused: bool) -> Option<Command> {
    let modifier = modifiers.logo || modifiers.control;
    if key_code == KeyCode::KeyS && modifier && !modifiers.shift { return Some(Command::Save); }
    if field_focused { return None; }
    let command = match key_code {
        KeyCode::KeyZ if modifier && modifiers.shift => Command::Redo,
        KeyCode::KeyZ if modifier => Command::Undo,
        KeyCode::KeyY if modifier => Command::Redo,
        KeyCode::KeyS if modifier && modifiers.shift => Command::SaveAs,
        KeyCode::KeyO if modifier => Command::Discard(Discard::Open),
        KeyCode::KeyN if modifier => Command::Discard(Discard::New),
        KeyCode::KeyD if modifier => Command::Duplicate,
        KeyCode::KeyA if modifier => Command::SelectAll,
        KeyCode::KeyB if modifier => Command::RebuildSelected,
        KeyCode::Delete if modifiers.shift => Command::DeletePart,
        KeyCode::Delete | KeyCode::Backspace => Command::Delete,
        KeyCode::Escape => Command::Pick(None, false),
        KeyCode::KeyF => Command::Fit,
        KeyCode::KeyQ if !modifiers.logo => Command::Tool(Tool::Select),
        KeyCode::KeyW => Command::Tool(Tool::Move),
        KeyCode::KeyE => Command::Tool(Tool::Rotate),
        _ => return None,
    };
    Some(command)
}

/// What became of the fields' typed text at their door (`App::commit_fields`, N-360). Refused:
/// the editor's gate is closed and a field's typed text is kept, with its focus and the bar's
/// sentence; the input that would have taken it stops there, whole.
#[must_use = "an input that takes a field stops when the field is refused (N-360)"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldCommit {
    /// A field's exit was applied, started or held for the queue.
    Taken,
    /// No field had an exit to take.
    Nothing,
    /// A field's typed text was refused: it stays as typed, and the input stops.
    Refused,
}

impl App {
    // The properties panel.

    /// A field of the panel lost the focus or took Return: applies what it holds.
    pub(crate) fn commit_fields(&mut self, cx: &mut Cx, actions: Option<&Actions>) -> FieldCommit {
        if self.input_is_held() {
            // Held for the queue, each typed exit asked at the gate first (N-366).
            return self.hold_field_exits(cx, actions);
        }
        let Some(id) = self.s.props_item else {
            return FieldCommit::Nothing;
        };
        let mut message = None;
        let mut ended = false;
        let mut refused = false;
        let mut cancel_dimension = false;
        let mut asked = None;
        // Law D (N-656, round 3): a Return whose text the document did not take.
        let mut kept = None;
        for (key, field, ref shown) in self.s.shown_fields.clone() {
            let input = self.ui.text_input(cx, &[key]);
            // N-357, N-393: the open ask's Value field, whose one text the Size field shows too.
            let asking = self.ask_owns(field);
            let exit = if let Some(actions) = actions {
                if asking {
                    let Some(exit) = self.ask_exit(cx, key, shown, actions) else { continue };
                    exit
                } else if input.escaped(actions) {
                    FieldExit::Escape
                } else if let Some((text, _)) = input.returned(actions) {
                    FieldExit::Return(text)
                } else if input.key_focus_lost(actions) {
                    FieldExit::Blur(input.text())
                } else {
                    continue;
                }
            } else {
                // A worker reply or native close can precede focus loss. The panel
                // still names the original item and only rendered fields are here.
                FieldExit::Blur(input.text())
            };
            // N-348: a refused exit leaves the field as it was, its text and the focus (the
            // batch's own entry, `refuse_field_entry`, asks first; this is for the other callers,
            // which stop on the answer, N-360).
            let typed = !matches!(exit, FieldExit::Escape);
            if typed && !self.s.panel_text.edited(key) {
                if asking && exit.focuses_view() {
                    // Return or Tab accepts the stored number. The rendered
                    // text may have fewer digits and is never submitted.
                    asked = Some((self.ask_source(cx, key), exit, None));
                    ended = true;
                } else if exit.focuses_view() {
                    self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
                }
                continue;
            }
            if typed && self.refuse_field(cx, key, field) { refused = true; continue; }
            ended = true;
            cancel_dimension |= matches!(exit, FieldExit::Escape)
                && matches!(field, Field::Dimension(_)) && !asking;
            // Return can give up focus before its action is delivered. Tab
            // synthesizes a Value return with the original field still focused.
            let source = asking.then(|| {
                if actions.is_some_and(|a| self.ui.text_input(cx, ids!(sketch_size)).returned(a).is_some()) {
                    dimensions::ask::Source::Size
                } else {
                    self.ask_source(cx, key)
                }
            });
            if exit.focuses_view() {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            use dimensions::ask::{AskEnd, WorkerExit};
            let response = match (&exit, source) {
                (FieldExit::Return(_), Some(source)) => WorkerExit::Return(source),
                (FieldExit::Blur(_), _) => WorkerExit::Blur(if actions.is_some() {
                    AskEnd::TakenByClick
                } else { AskEnd::TakenByCommand }),
                (FieldExit::Return(_), None) => WorkerExit::Keys(key),
                _ => WorkerExit::Independent,
            };
            if self.start_field_edit(cx, key, id, field, &exit, response) {
                return FieldCommit::Taken;
            }
            let taken = source.map(|s| (s, exit.clone()));
            let returned = match (&exit, source) { (FieldExit::Return(text), None) => Some(text.clone()), _ => None };
            let revision = self.s.doc.revision();
            let status = exit.finish_displayed(&mut self.s, id, field);
            if let Some(text) = returned.filter(|text| self.s.doc.revision() == revision && !panel_text::reads_as(text, shown)) {
                kept = Some((key, text));
            }
            if let Some((source, exit)) = taken { asked = Some((source, exit, status.clone())); }
            if let Some(status) = status {
                // The receipt's own row (N-165, point 4); a rename has none (N-175 (2), review AS 4).
                self.s.receipt_holds.set(crate::health::Holds { own: crate::health::Holds::field_own(field, id), ..self.s.receipt_holds.get() });
                message = Some(status);
            }
        }
        if let Some(message) = message {
            self.field_answer(cx, &message);
            self.document_changed(cx);
        }
        if let Some((source, exit, said)) = asked {
            self.ask_answered(cx, source, &exit, said.as_deref(), actions.is_some());
        }
        if let Some((key, typed)) = kept { self.keep_refused_field(cx, key, &typed); }
        if cancel_dimension { self.cancel_dimension_tool(cx); }
        if refused { FieldCommit::Refused } else if ended { FieldCommit::Taken } else { FieldCommit::Nothing }
    }

    pub(crate) fn input_interaction(&self, cx: &Cx, event: &Event) -> Option<Interaction> {
        use Interaction::*;
        let target = |activates, hit: &dyn Fn(WidgetRef) -> bool| {
            if activates {
                if let Some(kind) = self.recent_hit(cx, hit) { return Request(kind); }
            }
            [(ids!(recover_open), Request(Discard::Recover)), (ids!(recover_discard), Request(Discard::Backup)),
             (ids!(viewport), Canvas), (ids!(section_on_face), FaceButton),
             (ids!(new_doc), Request(Discard::New)), (ids!(open_doc), Request(Discard::Open)), (ids!(import_step), Request(Discard::Import)), (ids!(reload_file), Request(Discard::Reload))]
                .into_iter().find_map(|(id, input)| hit(self.ui.widget(cx, id)).then_some(input))
                .filter(|input| activates || !matches!(input, Request(_))).unwrap_or(Command)
        };
        let at = |p, primary| target(primary, &|w| w.area().rect(cx).contains(p));
        match event {
            Event::MouseDown(m) => Some(at(m.abs, m.button.is_primary())),
            Event::MouseUp(m) => Some(at(m.abs, m.button.is_primary())),
            Event::TouchUpdate(t) => t.touches.iter().find(|p| matches!(p.state, TouchState::Start | TouchState::Stop))
                .map(|p| at(p.abs, true)),
            Event::A11yAction(a) => Some(target(a.action == a11y_tree::Actions::PRESS,
                &|w| w.widget_uid().0 == cx.a11y.action_owner(a.node).uid())),
            Event::KeyDown(k) if k.key_code == KeyCode::Escape => Some(Escape),
            Event::KeyDown(k) if k.key_code == KeyCode::KeyQ && k.modifiers.logo => Some(Request(Discard::Quit)),
            Event::KeyDown(k) => Some(shortcut(k.key_code, k.modifiers, cx.key_focus_takes_text()).map_or(Key, Into::into)),
            Event::TextInput(_) => Some(Key),
            Event::Scroll(_) => Some(Command),
            Event::MacosMenuCommand(id) if *id == live_id!(quit) => Some(Request(Discard::Quit)),
            Event::MacosMenuCommand(_) => Some(Command),
            _ => None,
        }
    }

    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {
        if self.missing_drawing_target(command) { return true; }
        self.input_scope(cx, |app, cx| app.dispatch_command(cx, command))
    }

    fn dispatch_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        // N-348: a command that would change the editor's sketch is asked as it enters, before
        // anything is ended or cancelled on its way to the sketch's own door.
        if self.s.editor.is_some() {
            let input = match command {
                Command::Sketch(command) => Some(edit_gate::Input::Command(command)),
                Command::Delete => Some(edit_gate::Input::Delete),
                _ => None,
            };
            if input.is_some_and(|input| self.refuse_unchecked_edit(cx, input)) { return true; }
        }
        if self.input_is_held() && matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective) {
            return self.view_command(cx, command);
        }
        if !matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective)
            && self.hold_input(deferred_input::After::Command(command))
        {
            return true;
        }
        // Save observes the visit. In particular it must not run the feature
        // picker’s "another command" cancellation, or drop in-flight picks.
        if matches!(command, Command::Save) && self.s.path.is_some() {
            if let Some(reason) = self.s.file_refusal(command) {
                self.status(cx, reason);
                return false;
            }
            if !self.s.accepts_commands() {
                self.status(cx, "Release the mouse button to save");
                return false;
            }
            // Save takes a field's typed text first: with the editor's gate closed, refused whole.
            if self.refuse_field_in_hand(cx) { return false; }
            self.s.begin_interaction(Interaction::Key);
            self.cancel_delete_question(cx);
            self.save_in_hand(cx);
            return true;
        }
        if let Some(id) = self.pending_command_body(command) {
            let name = &self.s.doc.item(id).unwrap().name;
            self.field_answer(cx, &format!("Waiting for the body of {name} before running the command"));
            self.hold_input_until_edit_answers();
            self.hold_input(deferred_input::After::Command(command));
            return true;
        }
        if !matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective) {
            if !self.belongs_to_visit(command) { self.end_visit(cx); }
            // Outside a visit (select first), a command or a pick ends Mirror's wait for its
            // plane; what was selected is the person's and stays.
            self.cancel_pattern_pick(cx);
            // Another command while Delete asks is a no (N-091); a way of looking is not.
            if !matches!(command, Command::AnswerDelete(_)) { self.cancel_delete_question(cx); }
        }
        if !matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective | Command::Plane) {
            self.cancel_plane_pick(cx);
        }
        // A command may race the signal from a worker that just died.
        let failures = if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            self.s.take_command_worker_failures()
        } else {
            Vec::new()
        };
        if self.inspector.is_some() {
            self.inspector = None;
            self.refresh_measure_overlay(cx);
            self.ui.solid_viewport(cx, ids!(viewport)).set_label_picking(false);
            self.ui.widget(cx, ids!(driving_row)).set_visible(cx, false);
        }
        self.pending_face_sketch=None;
        self.pending_plane=None;
        // What a receipt holds of a row is set where the receipt is made, in this command.
        self.s.receipt_holds.take();
        if self.s.begin_interaction(command.into()) { self.sync_section(cx); }
        let handled = self.execute_command(cx, command);
        // A feature tool's words stand for this revision as an edit's receipt does.
        if picking::FeaturePicker::from_command(command).is_some()
            && (!matches!(command, Command::Finish(Finish::SketchOnFace)) || self.s.picking_sketch_support()) {
            let shown = self.status_said.0.clone();
            match self.edit_status.as_mut() {
                Some(edit) if edit.edit => {}
                // The tool's words are the receipt that stands (a whole status compared).
                Some(edit) if edit.message() == shown => { edit.edit = true; edit.revision = self.s.doc.revision(); }
                _ => self.edit_status = Some(EditStatus::new(self.s.doc.revision(), shown, true, Default::default())),
            }
        }
        if !failures.is_empty() {
            self.build_status(cx, failures.join(" "));
        }
        self.settle_visit(cx);
        handled
    }

    // A reply may resume the command that initiated it without starting a new interaction.
    pub(crate) fn execute_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        let command = match command {
            Command::Tool(Tool::Select) if self.s.editor.is_some() => Command::Sketch(SketchCommand::Tool(SketchTool::Pick)),
            other => other,
        };
        if !matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective)
            && self.hold_input(deferred_input::After::Execute(command))
        {
            return true;
        }
        if let Some(message) = self.s.file_refusal(command) {
            self.status(cx, message);
            return false;
        }
        self.waiting_for_field = None;
        // Hole pressed in an open sketch finishes it and drills at its points (N-093), as
        // Extrude and Revolve pressed in a sketch do; a sketch without a point stays open.
        if self.s.editor.is_some() && self.s.feature_pick.is_some_and(|p| Some(p.tool) == picking::FeaturePicker::from_command(command)) {
            return self.feature_pick_command(cx, command, "");
        }
        let mut omissions = String::new();
        if matches!(command, Command::Finish(Finish::Hole)) && self.s.editor.is_some() {
            let editor = self.s.editor.as_ref().unwrap();
            if !editor.drawing.path_ready() {
                if self.s.doc.parent_of(editor.id).is_none() && !self.s.doc.sketch_hole_points(editor.id).is_empty()
                    && self.defer_chain(cx, move |app, cx| { app.execute_command(cx, command); }) {
                    return true;
                }
                if self.ask_for_hole_body(cx) { return true; }
            }
            match self.s.finish_sketch_for_hole() {
                Ok(note) => omissions = note,
                Err(reason) => {
                    self.status(cx, &reason);
                    return false;
                }
            }
            self.document_changed(cx);
        }
        if self.s.blocks_in_sketch(command) {
            // Trim or Tangent stays armed, and the status says what it asks for (ruling 5).
            let message = self.trim_or_tangent_prompt().map_or("Finish the sketch first".into(), |p| format!("Finish the sketch first. {p}"));
            self.status(cx, &message);
            return false;
        }
        if !self.s.command_allowed(command) {
            if self.s.drag.is_some() && matches!(command, Command::Combine(_) | Command::ExportStl | Command::ExportStep) {
                self.status(cx, "Release the handle to use this command");
                return false;
            }
            if let (None, Command::Discard(kind)) = (&self.s.drag, command) {
                let what = match kind {
                    Discard::Backup => { self.status(cx, "Click Discard again to delete the recovery copy"); return false; }
                    Discard::Recover => "Click Open Recovered",
                    Discard::Recent(_) => "Click the recent document",
                    Discard::New => "Click New",
                    Discard::Open => "Click Open",
                    Discard::Import => "Click Import STEP",
                    Discard::Reload => "Click Reload",
                    Discard::Close | Discard::Quit => "Close",
                };
                self.status(cx, &format!("This document has unsaved changes. {what} again to discard them"));
            } else if self.replaying_input() {
                self.status(cx, "That command no longer applies to the current selection");
            }
            return false;
        }
        if self.feature_pick_command(cx, command, &omissions) { return true; }
        let allocations = match command {
            Command::Sketch(SketchCommand::Feature(Feature::Cut | Feature::RevolveCut)) => 2,
            Command::Sketch(SketchCommand::Feature(Feature::Extrude)) if self.s.inputs().rows().len() == 2 => 2,
            Command::Add(_) | Command::Combine(_) | Command::Finish(_) | Command::Pattern(_) | Command::Plane
            | Command::Sketch(SketchCommand::New(_) | SketchCommand::Feature(_) | SketchCommand::Sections(_)) => 1,
            _ => 0,
        };
        if allocations > self.s.doc.remaining_item_ids() {
            self.status(cx, &crate::refresh::join_status(&["There are not enough item ids for this edit", &omissions]));
            return false;
        }
        if matches!(command, Command::Finish(_) | Command::UsePick | Command::Pattern(_) | Command::Plane |
            Command::Sketch(SketchCommand::Sections(_) | SketchCommand::Feature(_))) {
            if self.commit_fields(cx, None) == FieldCommit::Refused { return true; }
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            if self.hold_input(deferred_input::After::Execute(command)) { return true; }
        }
        match command {
            Command::Plane | Command::Finish(_) | Command::Pattern(_) | Command::Sketch(_) => self.feature_command(cx, command, &omissions),
            Command::Discard(_) | Command::Save | Command::SaveAs | Command::ExportStl | Command::ExportStep => self.file_command(cx, command),
            Command::Rebuild(id) => { self.rebuild_part(cx, id); true }
            Command::EditEdges | Command::FinishEdges | Command::CancelEdges | Command::TakeAwayLostEdge => { self.edge_edit_command(cx, command); true }
            Command::RebuildSelected => {
                let parts: Vec<_> = match self.s.inputs().rows().first() {
                    Some(&id) => vec![id],
                    None => self.s.doc.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect(),
                };
                if parts.is_empty() {
                    self.status(cx, "There is no part to rebuild");
                } else {
                    let message = parts.into_iter().map(|id| self.s.rebuild_part(id)).collect::<Vec<_>>().join(". ");
                    self.refresh_document(cx, true);
                    self.status(cx, &message);
                }
                true
            }
            Command::Undo | Command::Redo | Command::Add(_) | Command::Tool(_) | Command::Combine(_) | Command::Suppress(_)
            | Command::UsePick | Command::RollBack | Command::RollForward | Command::RemoveFeature | Command::Duplicate
            | Command::Delete | Command::DeletePart | Command::AnswerDelete(_) => self.edit_command(cx, command),
            Command::SelectAll | Command::Visibility(..) | Command::Colour(..) | Command::PickHeading(..) | Command::Pick(..)
            | Command::Part(..) => self.selection_command(cx, command),
            Command::Section | Command::Display(_) | Command::Perspective | Command::Fit | Command::View(_) => self.view_command(cx, command),
        }
    }

    /// Plane, finishes, patterns and the sketch commands.
    fn feature_command(&mut self, cx: &mut Cx, command: Command, omissions: &str) -> bool {
        // A second press must not restart the worker or replace the size just entered.
        let building = match command {
            Command::Pattern(_) => self.s.feature_in_flight(),
            Command::Finish(tool) if tool != Finish::SketchOnFace => self.s.feature_in_flight(),
            Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)) =>
                self.s.pending_sections.as_ref().filter(|p| p.command == sections::Sections::Rib && p.current(&self.s))
                    .map(|_| "Rib".into()),
            Command::Sketch(SketchCommand::Feature(feature @ (Feature::Cut | Feature::RevolveCut))) =>
                self.s.pending_extrusion.as_ref().filter(|p| p.feature() == feature && p.current(&self.s))
                    .map(|p| p.name().into()),
            _ => None,
        };
        if let Some(feature) = building {
            let wait = format!("{feature} is still being built. Wait for it to finish, then press the next feature");
            self.status(cx, &crate::refresh::join_status(&[&wait, omissions]));
            return true;
        }
        if self.s.editor.is_none() && matches!(command, Command::Plane | Command::Finish(_) | Command::Pattern(_)
            | Command::Sketch(SketchCommand::Sections(_) | SketchCommand::Feature(_))) {
            self.begin_visit(false);
        }
        match command {
            Command::Plane => self.start_plane(cx, None),
            Command::Finish(tool) => {
                let message = if tool == Finish::SketchOnFace {
                    if let Some(plane) = self.s.selected_plane() { self.start_plane_sketch(cx, plane); }
                    else { self.start_face_sketch(cx,None); self.refresh_selection_panels(cx); }
                    return true;
                } else if let Some(message) = (tool == Finish::Hole).then(|| self.s.hole_at_selected_sketch()).flatten() {
                    // A selected sketch gives the Hole its positions (v0.31).
                    message
                } else {
                    self.submit_modifier(tool, None)
                };
                self.status(cx, &crate::refresh::join_status(&[&message, omissions]));
                self.document_changed(cx);
            }
            Command::Pattern(tool) => {
                let message = self.s.start_pattern(tool);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Sketch(action) => self.sketch_command(cx, action),
            _ => unreachable!("not a feature_command"),
        }
        true
    }

    fn submit_modifier(&mut self, tool: Finish, size: Option<f64>) -> String {
        self.s.pending_pattern = None;
        if tool == Finish::Hole {
            if let Some(message) = self.s.start_cylinder_hole() { return message; }
        }
        let result = if let Some(size) = size { self.s.modifier_job_sized(tool, size) }
            else { self.s.modifier_job(tool) };
        match result {
            Ok(job) => match ensure_build_worker(&mut self.s.modifier_worker) {
                Ok(()) => {
                    finish::submit_finish(self.s.modifier_worker.as_ref().unwrap(), job);
                    format!("Building {tool:?}")
                }
                Err(reason) => { self.s.pending_modifier = None; reason }
            },
            Err(reason) => reason,
        }
    }

    /// The commands that may discard the document, and Save, Save As and the exports.
    fn file_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        match command {
            Command::Discard(Discard::Backup) => self.discard_offer(cx),
            Command::Discard(Discard::Recover) => self.open_recovered(cx, None),
            Command::Discard(Discard::Recent(index)) => self.open_recent(cx, index),
            Command::Discard(Discard::New) => self.new_document(cx),
            Command::Discard(Discard::Open) => match self.s.asked.take() {
                Some(Asked::OpenSelected(path)) => self.open_from(cx, path),
                _ => self.ask_open(cx),
            },
            Command::Discard(Discard::Import) => match self.s.asked.take() {
                Some(Asked::OpenSelected(path)) => self.import_from(cx, path),
                _=>self.ask_import(cx),
            },
            Command::Discard(Discard::Reload) => {
                if let Some((path, observed)) = &self.s.save_conflict {
                    let approved = observed.as_ref().ok().map(|file| file.target.clone());
                    self.read_document(cx, path.clone(), false, approved);
                }
            }
            Command::Discard(Discard::Close | Discard::Quit) => {}
            Command::Save => self.save(cx),
            Command::SaveAs => self.ask_save(cx),
            Command::ExportStl => self.ask_export(cx, export::Format::Stl),
            Command::ExportStep => self.ask_export(cx, export::Format::Step),
            _ => unreachable!("not a file_command"),
        }
        true
    }

    /// Edits: undo and redo, adding, the tool, combining, suppressing, Use Pick, rollback, removing, duplicating, deleting.
    fn edit_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        match command {
            Command::Undo => self.undo(cx),
            Command::Redo => self.redo(cx),
            Command::Add(kind) => self.add(cx, kind),
            Command::Tool(tool) => self.set_tool(cx, tool),
            Command::Combine(mode) => {
                let message = self.s.combine_selected(mode);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Suppress(value) => {
                let message = self.s.suppress_selected(value);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::UsePick => self.use_pick(cx),
            Command::RollBack | Command::RollForward => {
                let text = if matches!(command, Command::RollBack) { self.s.roll_back() } else { self.s.roll_forward() };
                self.status(cx, &text);
                self.document_changed(cx);
            }
            Command::RemoveFeature => {
                let message = self.s.remove_feature();
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Duplicate => {
                let message = self.s.duplicate_selection();
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Delete | Command::DeletePart if self.s.editor.is_some() => self.drawing_effect(cx, Effect::Delete),
            Command::AnswerDelete(yes) => self.answer_delete(cx, yes),
            Command::Delete | Command::DeletePart => {
                let message = if matches!(command, Command::DeletePart) { self.s.delete_whole_parts() } else { self.s.delete_selection() };
                self.sync_delete_question(cx);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            _ => unreachable!("not a edit_command"),
        }
        true
    }

    /// Selection: select all, visibility and colour, picking rows, bodies and parts.
    fn selection_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        if self.accept_sketch_support(cx, command) || self.accept_hole_pick(cx, command) || self.accept_revolve_pick(cx, command) { return true; }
        let Some(command) = self.feature_pick_selection(cx, command) else { return true; };
        match command {
            Command::SelectAll => {
                self.s.select_all();
                self.status(cx, &self.s.selection_status());
                self.document_changed(cx);
            }
            Command::Visibility(id, visible) => {
                let message = self.s.set_visible(id, visible);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Colour(id, colour) => {
                let message = self.s.set_colour(id, colour);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::PickHeading(id, additive) => self.pick_item(cx,Some(id),additive,true),
            Command::Pick(id, additive) => {
                self.pick(cx, id, additive);
            }
            Command::Part(Some(hit), _) if self.s.end_face_target().is_some() => {
                self.pick_extrusion_end(cx, hit);
            }
            Command::Part(hit, _) if self.s.edge_edit.is_some() => {
                let message = self.s.edge_edit_click(hit);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Part(Some(hit), additive) if self.s.repairing() && self.s.sketch_pick_target.is_some() => {
                self.repair_click(cx, self.s.sketch_pick_target.unwrap(), hit, additive);
            }
            Command::Part(hit, additive) => {
                let message = if self.s.visit.is_some() { self.s.take_tool_part(hit, additive) } else { self.s.select_part(hit, additive) };
                self.status(cx, &self.s.feature_pick_message(message));
                self.document_changed(cx);
            }
            _ => unreachable!("not a selection_command"),
        }
        true
    }

    /// The view: section, display mode, perspective, fit and the standard views.
    fn view_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        match command {
            Command::Section => self.toggle_section(cx),
            Command::Display(mode) => self.set_display(cx, mode),
            Command::Perspective => {
                let on = self.ui.solid_viewport(cx, ids!(viewport)).toggle_perspective(cx);
                self.sync_perspective(cx);
                let message = match (self.s.editor.is_some(), on) {
                    (false, true) => "Perspective view",
                    (false, false) => "Parallel view",
                    (true, true) => "Model view will be perspective",
                    (true, false) => "Model view will be parallel",
                };
                self.view_status(cx, message);
            }
            Command::Fit => {
                // While the first part of a document is being built, Fit waits for it (N-088).
                if self.s.first_body_pending() {
                    self.s.fit_when_shown = true;
                    self.view_status(cx, crate::state::FIT_WHEN_SHOWN);
                    return true;
                }
                self.ui.solid_viewport(cx, ids!(viewport)).fit(cx);
                self.view_status(cx, "Fit to view");
                self.replayed_view(cx);
            }
            Command::View(view) => {
                self.ui.solid_viewport(cx, ids!(viewport)).standard_view(cx, view);
                self.view_status(cx, &format!("{view:?} view"));
                self.replayed_view(cx);
            }
            _ => unreachable!("not a view_command"),
        }
        true
    }
}

#[cfg(test)]
mod tests;
