//! Entry to Edit Sketch, including a Hole's existing positions.
use super::*;

macro_rules! choices {
    ($name:ident, $($choice:ident),*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum $name { $($choice),* }
        #[cfg(test)]
        impl $name { const ALL: &'static [Self] = &[$(Self::$choice),*]; }
    }
}
choices!(Entry, Toolbar, Row, Name, SketchMenu, FeatureMenu, Points);
choices!(Answer, Free, Waiting, Solved, Lost, Rolled);

choices!(End, Document, Edited, Tool, Selection, Escape);

/// Shorten the middle only. A path can need more than the usual
/// ten characters at the end to retain the entire file name.
pub(super) fn short_name(name: &str, tail: usize) -> String {
    let len = name.chars().count();
    if len <= 26 + tail { return name.to_owned(); }
    format!("{}…{}", name.chars().take(25).collect::<String>(), name.chars().skip(len - tail).collect::<String>())
}

impl End {
    pub(super) fn words(self) -> &'static str {
        match self {
            Self::Document => "Edit Sketch cancelled. The document changed",
            Self::Edited => "Edit Sketch cancelled. The part was edited",
            Self::Tool => "Edit Sketch cancelled. Another tool is active",
            Self::Selection => "Edit Sketch cancelled. The selection changed",
            Self::Escape => "Edit Sketch cancelled",
        }
    }
}

#[cfg(test)]
mod tests;

impl Entry {
    /// The sketch meant by a press on this row. A consuming feature's
    /// context menu follows its tool, a Hole's button its positions.
    pub(super) fn target(self, doc: &Document, row: ItemId) -> Option<ItemId> {
        match self {
            Self::Toolbar | Self::Row | Self::Name | Self::SketchMenu => features::sketch(doc, row).map(|_| row),
            Self::FeatureMenu => {
                let carrier = doc.extrusion_settings(row).map_or(row, |s| s.tool);
                doc.inputs_of(carrier).into_iter().find(|i| features::sketch(doc, i.id).is_some()).map(|i| i.id)
            }
            Self::Points => {
                let solid_model::Kind::Hole { sketch, .. } = doc.item(row)?.kind else { return None };
                sketch
            }
        }
    }
}

/// Creation commands have just made a new sketch, with no followed edges.
/// The other two results come only from the current row's final answer.
enum Checked {
    Fresh,
    Existing,
    Lost,
}
impl State {
    pub(super) fn fresh_editor(&mut self, id: ItemId, tool: SketchTool, snaps: Vec<solid_engine::P2>) -> String {
        debug_assert!(features::sketch(&self.doc, id).unwrap().part_curves.is_empty());
        self.make_editor(Checked::Fresh, id, tool, snaps)
    }

    #[cfg(test)]
    pub(super) fn enter_editor(&mut self, id: ItemId, tool: SketchTool, snaps: Vec<solid_engine::P2>) -> String {
        self.entry = None;
        let checked =
            if self.build_failure(id).is_some_and(|e| e.is_lost_curve()) { Checked::Lost } else { Checked::Existing };
        self.make_editor(checked, id, tool, snaps)
    }

    fn make_editor(
        &mut self,
        checked: Checked,
        id: ItemId,
        tool: SketchTool,
        face_snaps: Vec<solid_engine::P2>,
    ) -> String {
        self.sketch_pick_target = None;
        let mut drawing = Drawing::default();
        drawing.choose(tool);
        let status = drawing.status();
        self.editor = Some(Editor {
            id,
            drawing,
            face_snaps,
            source_picks: vec![],
            source_point: None,
            choosing_reference: false,
            on_picked_face: self.doc.item(id).is_some_and(|item| item.is_fixed_face_sketch()),
            picked: vec![],
            drag: None,
            last_fillet: None,
            pick_session: None,
            pending_copy: None,
            shown_pattern: None,
            angle_corners: None,
            on_curve: None,
            reported: None,
            history_mark: self.doc.history_mark(),
        });
        if matches!(checked, Checked::Lost) && tool != SketchTool::Point {
            let reason = self.build_failure(id).unwrap().message;
            let order = self.doc.lost_curve_order(id);
            let mut order = order.chars();
            return format!(
                "{}. {}{}",
                reason.trim_end_matches(['.', ' ']),
                order.next().map(|c| c.to_ascii_uppercase()).unwrap_or_default(),
                order.as_str()
            );
        }
        status
    }
}

pub(crate) struct Request {
    document: u64,
    revision: u64,
    id: ItemId,
    drawing: SketchTool,
    tool: Tool,
    // The request can be the second half of a double click that finished
    // an open path. Its earlier answers belong to this input (N-348).
    from_drawing: bool,
    pub(super) wait: String,
}

impl State {
    pub(super) fn projection_target(&self) -> Option<ItemId> {
        self.editor
            .as_ref()
            .map(|e| e.id)
            .or_else(|| self.entry.as_ref().filter(|p| self.entry_ended(p).is_none()).map(|p| p.id))
    }

    fn entry_ended(&self, request: &Request) -> Option<End> {
        if self.doc.identity() != request.document {
            Some(End::Document)
        } else if self.doc.revision() != request.revision {
            Some(End::Edited)
        } else if self.editor.is_some()
            || self.tool != request.tool
            || self.visit.is_some()
            || self.section_face_pending()
            || self.pending_feature_name().is_some()
        {
            Some(End::Tool)
        } else if self.inputs().rows() != [request.id] || self.properties_row() != Some((request.id, false)) {
            Some(End::Selection)
        } else {
            None
        }
    }

    fn entry_answer(&self, id: ItemId) -> Answer {
        if self.rolled_rows().contains(&id) {
            return Answer::Rolled;
        }
        if !self.doc.sketch_has_support(id) {
            return Answer::Free;
        }
        // A sketch-only change can have a new solve in flight on the same
        // checked edges. prepare_nested retained them specifically for that case.
        if self.nested_builds.pending.contains(&id)
            && !self.support_unchecked(id)
            && features::sketch(&self.doc, id).is_some_and(|s| !s.part_curves.is_empty())
        {
            return Answer::Solved;
        }
        // A failure can be superseded by the recovered stock, even if the
        // nested worker already gave its final answer for the failed recipe.
        if self.nested_builds.pending.contains(&id)
            || self.failures.contains_key(&id) && self.doc.roots().iter().any(|r| self.part_round_running(r.id))
        {
            return Answer::Waiting;
        }
        if self.support_unchecked(id) || !self.nested_builds.finalized.contains(&id) && self.history.row(id).is_none() {
            return Answer::Rolled;
        }
        if self.build_failure(id).is_some_and(|e| e.is_lost_curve()) {
            Answer::Lost
        } else {
            Answer::Solved
        }
    }
}

/// Observe even presses that a widget captures, a menu consumes or the part holds.
/// Platform actions emitted by the release are dispatched after the raw event.
#[derive(Default)]
pub(crate) struct Press {
    mouse: Vec<MouseButton>,
    keys: Vec<KeyCode>,
    touches: Vec<u64>,
    releasing: bool,
    tree: Option<(Entry, ItemId, bool)>,
    unclaimed: bool,
}

impl Press {
    /// A native count measures place and time, not what was there.
    /// A pair consumes the first click. Count three may be the second
    /// press on a row whose first press was the platform's second.
    pub(super) fn second_on(&mut self, way: Entry, id: ItemId, heading: bool, count: u32) -> bool {
        self.unclaimed = false;
        let target = (way, id, heading);
        let second = count > 1 && self.tree == Some(target);
        self.tree = (!second).then_some(target);
        second
    }

    fn down(&mut self) {
        // The previous press did not end in a tree action.
        if self.unclaimed {
            self.tree = None;
        }
        self.unclaimed = true;
    }

    pub(super) fn observe(&mut self, event: &Event) {
        self.releasing = false;
        match event {
            Event::KeyDown(k) if !k.is_repeat => self.keys.push(k.key_code),
            Event::KeyUp(k) => self.keys.retain(|key| *key != k.key_code),
            Event::MouseDown(m) => {
                self.down();
                self.mouse.push(m.button);
            }
            Event::MouseUp(m) => {
                self.mouse.retain(|b| *b != m.button);
                self.releasing = true;
            }
            Event::TouchUpdate(t) => {
                for p in &t.touches {
                    match p.state {
                        TouchState::Start => {
                            self.down();
                            self.touches.push(p.uid);
                        }
                        TouchState::Stop | TouchState::Cancel => {
                            self.touches.retain(|u| *u != p.uid);
                            self.releasing = true;
                        }
                        TouchState::Move | TouchState::Stable => {}
                    }
                }
            }
            Event::WindowLostFocus(_) => *self = Self::default(),
            Event::FingerCancel(e) => match e.device {
                DigitDevice::Mouse { button } => self.mouse.retain(|b| *b != button),
                DigitDevice::Touch { uid } => self.touches.retain(|u| *u != uid),
                _ => {}
            },
            _ => {}
        }
    }
}

impl App {
    pub(super) fn click_mode(&self) -> impl PartialEq + use<> {
        (
            self.s.doc.identity(),
            self.s.tool,
            self.s.editor.as_ref().map(|e| (e.id, e.drawing.tool)),
            self.s.feature_pick.map(|p| p.tool),
            self.s.visit.is_some(),
        )
    }

    pub(super) fn change_click_mode(&mut self, cx: &Cx) {
        self.entry_press.tree = None;
        self.ui.solid_viewport(cx, ids!(viewport)).forget_click_target();
    }

    pub(super) fn request_editor(&mut self, cx: &mut Cx, drawing: SketchTool) {
        let [id] = self.s.inputs().rows()[..] else {
            return self.status(cx, "Select a sketch in the tree to edit it");
        };
        if Entry::Toolbar.target(&self.s.doc, id).is_none() {
            return self.status(cx, "Select a sketch in the tree to edit it");
        }
        if let Some(entry) = &self.s.entry {
            let Some(reason) = self.s.entry_ended(entry) else { return };
            self.entry_end = Some(reason);
        }
        let name = &self.s.doc.item(id).unwrap().name;
        let name = short_name(name, 10);
        self.s.entry = Some(Request {
            document: self.s.doc.identity(),
            revision: self.s.doc.revision(),
            id,
            drawing,
            tool: self.s.tool,
            from_drawing: self.replaying_drawing(),
            wait: refresh::join_status(&[format!("Checking support edges for {name}"), "Esc cancels".into()]),
        });
        self.document_changed(cx);
        self.status(cx, "");
    }

    fn cancel_entry(&mut self, cx: &mut Cx, why: End) {
        self.s.entry = None;
        self.entry_end = Some(why);
        if why == End::Escape || self.edit_status.is_none() {
            self.status(cx, "");
        } else {
            self.show_edit_status(cx);
        }
    }

    pub(super) fn clear_entry_end(&mut self, cx: &mut Cx) {
        self.entry_end = None;
        self.status_fitted = None;
        self.refit_bar(cx);
    }

    /// Give the key to exactly one owner. A text widget publishes its
    /// Escape action later, after this dispatch.
    pub(super) fn escape_entry(&mut self, cx: &mut Cx, event: &Event) -> bool {
        if matches!(event, Event::KeyDown(k) if k.is_repeat) {
            return true;
        }
        if self.tree_menu_open(cx) {
            self.close_tree_menu(cx);
            self.status(cx, "Menu closed");
        } else if self.entry_dialog(cx) || cx.key_focus_takes_text() {
            return false;
        } else {
            self.cancel_entry(cx, End::Escape);
        }
        true
    }

    pub(super) fn entry_dialog(&self, cx: &Cx) -> bool {
        self.tree_menu_open(cx)
            || self.close_prompt.is_some()
            || self.s.open_elsewhere.is_some()
            || self.s.asked.is_some()
            || self.s.delete_question.is_some()
            || self.inspector.is_some()
            || self.s.confirm_discard.is_some()
    }

    /// The end of the outer dispatch, including the last action of a batch.
    pub(super) fn settle_entry(&mut self, cx: &mut Cx) {
        let Some(request) = &self.s.entry else { return };
        if let Some(why) = self.s.entry_ended(request) {
            return self.cancel_entry(cx, why);
        }
        if self.entry_press.releasing {
            SignalToUI::set_ui_signal();
            return;
        }
        if !self.entry_press.mouse.is_empty()
            || !self.entry_press.touches.is_empty()
            || !self.entry_press.keys.is_empty()
            || cx.fingers.any_areas_captured()
            || !cx.new_actions.is_empty()
            || self.input_is_held()
            || self.replaying_input()
            || self.chain_waiting()
            || !self.s.accepts_commands()
            || self.s.file.is_some()
            || self.entry_dialog(cx)
            || cx.key_focus_takes_text()
            || self.has_focused_property_draft(cx)
            || cx.next_key_focus() != cx.key_focus() && !cx.next_key_focus().is_empty()
        {
            return;
        }
        let id = request.id;
        // The build may have recovered before this request, or while
        // a press still belonged to the part. Check at the handoff.
        if self.s.entry_projection_changed(id) {
            self.refresh_document(cx, true);
        }
        let checked = match self.s.entry_answer(id) {
            Answer::Waiting => return,
            Answer::Rolled => {
                self.s.entry = None;
                let reason = self.s.rolled_refusal(id).unwrap_or_else(|| "Roll forward to edit this sketch".into());
                return self.status(cx, &reason);
            }
            Answer::Free => Checked::Existing,
            Answer::Lost => Checked::Lost,
            Answer::Solved => Checked::Existing,
        };
        let entry = self.s.entry.take().unwrap();
        let drawing = entry.drawing;
        if self.s.doc.sketch_has_support(id)
            && features::sketch(&self.s.doc, id).is_some_and(|s| s.part_curves.is_empty())
        {
            if let Some(reason) = self.s.failure_text(id) {
                return self.status(cx, &reason);
            }
        }
        let mut message = self.s.make_editor(checked, id, drawing, Vec::new());
        if drawing == SketchTool::Point {
            message.push_str(". Finish Sketch drills them");
        }
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        if entry.from_drawing {
            if let Some(edit) = &self.edit_status {
                message = refresh::join_status(&[edit.receipt(), message]);
            }
        }
        self.sketch_status(cx, &message, None);
        self.document_changed(cx);
    }
}
