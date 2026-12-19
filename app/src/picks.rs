//! Edits and picks: adding, undo and redo, the active tool, picking rows and bodies, and dragging.

use super::*;

impl App {
    pub(crate) fn add(&mut self, cx: &mut Cx, kind: ShapeKind) {
        let bodies = &self.s.bodies;
        let failures = &self.s.failures;
        let result = self.s.doc.add_with_meshes(kind, |doc, id| {
            match bodies.get(&id) {
                Some(body) if body.current || failures.contains_key(&id) => Ok(Some(body.mesh.clone())),
                None if failures.contains_key(&id) => Ok(None),
                _ => Err(format!("Waiting for {} to rebuild before placing a new shape", doc.item(id).unwrap().name)),
            }
        });
        let id = match result {
            Ok(id) => id,
            Err(reason) => { self.status(cx, &reason); return; }
        };
        self.s.added.push(id);
        self.s.select_result(vec![id]);
        let name = self.s.doc.item(id).map(|i| i.name.clone()).unwrap_or_default();
        self.status(cx, &format!("Added {name}"));
        self.document_changed(cx);
    }

    /// In an open sketch, Undo and Redo take back and do again that visit's own edits and
    /// stop there (N-093): what came before waits for Finish Sketch.
    fn sketch_history_stop(&mut self, cx: &mut Cx, redo: bool) -> bool {
        let Some(e) = &self.s.editor else { return false };
        let inside = if redo { self.s.doc.can_redo_after(e.history_mark) } else { self.s.doc.can_undo_after(e.history_mark) };
        if inside { return false; }
        let name = self.s.doc.item(e.id).map_or("The sketch".into(), |item| item.name.clone());
        let more = if redo { self.s.doc.can_redo() } else { self.s.doc.can_undo() };
        let forgot = self.s.doc.history_forgot_after(e.history_mark);
        let message = match (redo, more) {
            // The history keeps a limited number of steps: at its limit the sketch is not as it
            // was opened, and saying so would be false (N-095).
            (false, _) if forgot => format!("Undo has reached the history's limit of {} steps: \
                earlier steps of this visit to {name} can no longer be undone", solid_model::HISTORY),
            (false, true) => format!("{name} is as it was opened. Finish Sketch before undoing earlier steps"),
            (false, false) => format!("{name} is as it was opened. Nothing to undo"),
            (true, true) => format!("Nothing to redo in {name}. Finish Sketch before redoing other steps"),
            (true, false) => "Nothing to redo".into(),
        };
        self.history_status(cx, message, false);
        true
    }

    pub(crate) fn undo(&mut self, cx: &mut Cx) {
        if self.sketch_history_stop(cx, false) { self.ask_check(cx, dimensions::ask::AskEnd::Undone); return; }
        let note = self.s.doc.undo_description();
        let done = self.s.doc.undo();
        if done { self.s.select_history_rows(); }
        let message = if done { note.map_or_else(|| "Undo".into(), |what| format!("Undo {what}")) } else { "Nothing to undo".into() };
        self.history_status(cx, message, done);
        self.document_changed(cx);
        self.ask_check(cx, dimensions::ask::AskEnd::Undone);
    }

    pub(crate) fn redo(&mut self, cx: &mut Cx) {
        if self.sketch_history_stop(cx, true) { self.ask_check(cx, dimensions::ask::AskEnd::Undone); return; }
        let note = self.s.doc.redo_description();
        let done = self.s.doc.redo();
        if done { self.s.select_history_rows(); }
        let message = if done { note.map_or_else(|| "Redo".into(), |what| format!("Redo {what}")) } else { "Nothing to redo".into() };
        self.history_status(cx, message, done);
        self.document_changed(cx);
        self.ask_check(cx, dimensions::ask::AskEnd::Undone);
    }

    fn history_status(&mut self, cx: &mut Cx, message: String, changed: bool) {
        if changed {
            if let Some(editor) = &mut self.s.editor {
                editor.reset_picks_after_history(self.s.doc.revision());
            }
        }
        let prompt = self.sketch_pick_prompt().or_else(|| self.s.editor.as_ref()
            .filter(|e| e.drawing.tool == SketchTool::Trim)
            .map(|_| "Click a piece to trim."));
        let message = if changed { format!("{message}. {}", self.s.selection_status()) } else { message };
        let message = prompt.map_or(message.clone(), |prompt| format!("{message}. {prompt}"));
        if changed { self.receipt(cx, &message) } else { self.status(cx, &message) }
    }

    pub(crate) fn set_tool(&mut self, cx: &mut Cx, tool: Tool) {
        self.s.choose_tool(tool);
        let message = match tool {
            Tool::Select => "Select: click a body to select it".into(),
            Tool::Move => "Move: drag an arrow, or drag the body over the ground. Alt turns snapping off".into(),
            Tool::Rotate => "Rotate: drag a ring. Alt turns snapping off".into(),
            Tool::Measure => self.s.measurement.status(),
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    pub(crate) fn pick_tree_row(&mut self, cx: &mut Cx, id: ItemId, heading: bool, additive: bool, double: bool) {
        self.pick_tree_input(cx, id, heading, additive, double, editor_entry::Entry::Row);
    }

    pub(super) fn pick_tree_input(&mut self, cx: &mut Cx, id: ItemId, heading: bool, additive: bool, double: bool, entry: editor_entry::Entry) {
        if heading {
            self.s.sketch_pick_target = None;
            self.command(cx, Command::PickHeading(id,additive));
            return;
        }
        let edit = double && entry.target(&self.s.doc, id).is_some();
        self.pick_row(cx, id, additive && !edit, false);
        // The selection itself can be waiting for an open path. Keep
        // the second click and the highlight behind it, in that order.
        if !self.hold_input(deferred_input::After::PickedRow(id, double)) {
            self.after_tree_row(cx, id, double);
        }
    }

    pub(super) fn after_tree_row(&mut self, cx: &mut Cx, id: ItemId, double: bool) {
        if double && self.s.editor.is_none() && self.s.inputs().rows() == [id]
            && features::sketch(&self.s.doc, id).is_some() {
            self.command(cx, Command::Sketch(SketchCommand::Edit));
            return;
        }
        if self.s.inputs().rows() == [id] && self.s.editor.is_none() {
            self.s.lit_feature = Some(id);
            self.refresh_scene_selection(cx);
            if double { self.inspect_feature(cx, id); }
        }
    }

    pub(crate) fn pick_row(&mut self, cx: &mut Cx, id: ItemId, additive: bool, double: bool) {
        self.s.sketch_pick_target = None;
        let edit = double && features::sketch(&self.s.doc, id).is_some();
        self.command(cx, Command::Pick(Some(id), additive && !edit));
        if edit && self.s.editor.is_none() && self.s.inputs().rows() == [id] {
            self.command(cx, Command::Sketch(SketchCommand::Edit));
        }
    }

    pub(crate) fn pick(&mut self, cx: &mut Cx, id: Option<ItemId>, additive: bool) {
        self.pick_item(cx,id,additive,false);
    }

    pub(crate) fn pick_item(&mut self, cx: &mut Cx, id: Option<ItemId>, additive: bool, heading: bool) {
        if let Some(row) = id {
            if self.s.doc.item(row).is_none() { return; }
            if let Some((_, part)) = self.s.hidden_part(row) {
                self.hidden_row_answer(cx, row, &part);
                return;
            }
        }
        let finished = if let Some(editor) = self.s.editor.as_ref().filter(|_| self.s.feature_pick.is_none()) {
            let sketch = editor.id;
            if id == Some(sketch) {
                return;
            }
            if self.defer_chain(cx, move |app, cx| app.pick_item(cx, id, additive, heading)) { return; }
            Some((sketch, self.s.finish_sketch()))
        } else {
            None
        };
        self.s.pick_intent += 1;
        self.s.lit_feature = None;
        if self.s.visit.is_some() { self.s.take_tool_row(id, additive, heading); } else { self.s.select_row(id, additive, heading); }
        let selected = self.s.gesture_status();
        let message = finished.as_ref().map_or_else(|| selected.clone(), |(_, message)| format!("{message}. {selected}"));
        self.status(cx, &self.s.feature_pick_message(message));
        if let Some((id, summary)) = finished { self.finish_answer(cx, id, &summary); }
        self.document_changed(cx);
    }

    // Handle drags.

    pub(crate) fn drag_move(&mut self, cx: &mut Cx, delta: [f64; 3]) {
        for start in self.s.drag.iter().flatten() {
            let p = start.position;
            self.s.doc.set_position(start.id, [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]]);
        }
        self.status(cx, &format!("Move {}, {}, {} mm", show_number(delta[0]), show_number(delta[1]), show_number(delta[2])));
        self.document_changed(cx);
    }

    pub(crate) fn drag_rotate(&mut self, cx: &mut Cx, axis: usize, degrees: f64) {
        self.s.rotate_drag(axis, degrees);
        self.status(cx, &format!("Rotate {} degrees about {}", show_number(degrees), ["X", "Y", "Z"][axis]));
        self.document_changed(cx);
    }

    pub(crate) fn drag_end(&mut self, cx: &mut Cx) {
        self.s.doc.end_group();
        self.s.drag = None;
        self.document_changed(cx);
    }
}

#[cfg(test)]
mod tests;

impl State {
    /// The same visibility rule for a click and a direction to click.
    pub(crate) fn hidden_part(&self, id: ItemId) -> Option<(ItemId, String)> {
        let root = combine::root_of(&self.doc, id)?;
        (root.is_body() && !root.visible)
            .then(|| (root.id, self.doc.part_name(root.id).unwrap_or_else(|| root.name.clone())))
    }
}
