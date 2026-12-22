use super::*;
use crate::panel_text::{Answer, COPY_FIELDS};

fn layout_tool(layout: SketchPatternLayout) -> CopyTool {
    match layout {
        SketchPatternLayout::Row { .. } => CopyTool::Row,
        SketchPatternLayout::Ring { .. } => CopyTool::Ring,
    }
}

fn count(text: &str) -> Result<usize, String> {
    read_value(text, Quantity::Count).map(|n| n as usize)
        .map_err(|e| e.explain(text, || "Enter a whole number for Count.".into()))
}

impl App {
    fn pending_pattern(&self) -> Option<CopyTool> {
        self.s.editor.as_ref()?.pending_copy.filter(|tool| matches!(tool, CopyTool::Row | CopyTool::Ring))
    }

    fn selected_pattern(&self) -> Option<(SketchPatternMember, SketchPatternLayout)> {
        let e = self.s.editor.as_ref().filter(|e| e.drawing.tool == SketchTool::Pick)?;
        let member = match e.picked.as_slice() {
            [Pick::Curve(curve)] => SketchPatternMember::Curve(*curve),
            [Pick::Point(point)] => SketchPatternMember::Point(*point),
            _ => return None,
        };
        let pattern = features::sketch(&self.s.doc, e.id)?.pattern_for_member(member)?;
        Some((pattern.id(), pattern.layout))
    }

    pub(crate) fn sync_pattern_fields(&mut self, cx: &mut Cx) {
        let pending = self.pending_pattern();
        let editing = pending.is_none().then(|| self.selected_pattern()).flatten();
        let pattern = pending.or_else(|| editing.map(|(_, layout)| layout_tool(layout)));
        self.ui.view(cx, ids!(sketch_pattern_fields)).set_visible(cx, pattern.is_some());
        let legacy_row = pattern.is_none() && self.s.editor.as_ref().is_some_and(|e| {
            matches!(e.picked.as_slice(), [Pick::Curve(curve)] if
                features::sketch(&self.s.doc, e.id).is_some_and(|s| s.is_legacy_row_curve(*curve)))
        });
        self.ui.widget(cx, ids!(legacy_row_note)).set_visible(cx, legacy_row);
        // Keep a refused compact entry available for correction. Otherwise the size field gives
        // way to the pattern's own fields, and its room holds its place on the bar, saying where
        // the numbers go (N-370: within a mode the toolbar's rows do not change).
        let size = self.ui.text_input(cx, ids!(sketch_size));
        let show_size = pattern.is_none() || !size.text().trim().is_empty();
        self.ui.widget(cx, ids!(sketch_size)).set_visible(cx, show_size);
        self.ui.widget(cx, ids!(sketch_size_room)).set_visible(cx, !show_size);
        if let Some(e) = &mut self.s.editor {
            if e.shown_pattern != editing {
                if e.shown_pattern.map(|(id, _)| id) != editing.map(|(id, _)| id) {
                    self.s.panel_text.forget_pattern();
                }
                e.shown_pattern = editing;
                if let Some((member, layout)) = editing {
                    self.fill_pattern_fields(cx, Some(member), layout);
                }
            }
        }
        let Some(tool) = pattern else { return };
        let row = tool == CopyTool::Row;
        self.ui.view(cx, ids!(copy_row_fields)).set_visible(cx, row);
        self.ui.view(cx, ids!(copy_grid_fields)).set_visible(cx, row && self.ui.check_box(cx, ids!(copy_grid)).active(cx));
        self.ui.widget(cx, ids!(copy_direction)).set_disabled(cx, editing.is_some());
        self.ui.widget(cx, ids!(choose_copy_direction)).set_visible(cx, editing.is_none());
        let command_first = self.s.editor.as_ref().is_some_and(|e| e.gathering_picks());
        let (heading, hint, apply) = match (row, editing.is_some()) {
            (true, false) if command_first => ("Sketch Row", "Pick curves to copy or free-standing points. For Line, pick the direction line last.", "Apply Row"),
            (false, false) if command_first => ("Sketch Ring", "Pick curves or free-standing points, then the centre point. Count includes the original.", "Apply Ring"),
            (true, false) => ("Sketch Row", "Shift-click curves to copy or free-standing points. For Line, pick the direction line last.", "Apply Row"),
            (false, false) => ("Sketch Ring", "Shift-click curves or free-standing points, then the centre point. Count includes the original.", "Apply Ring"),
            (true, true) => ("Edit Sketch Row", "Counts include the original. Second direction runs perpendicular to the first.", "Apply Row"),
            (false, true) => ("Edit Sketch Ring", "Count includes the original.", "Apply Ring"),
        };
        self.ui.label(cx, ids!(copy_heading)).set_text(cx, heading);
        self.ui.label(cx, ids!(copy_help)).set_text(cx, hint);
        self.ui.button(cx, ids!(copy_apply)).set_text(cx, apply);
    }

    fn fill_pattern_fields(&mut self, cx: &mut Cx, member: Option<SketchPatternMember>, layout: SketchPatternLayout) {
        let binding = member.and_then(|m| self.s.editor.as_ref().map(|e|
            panel_text::Binding::SketchPattern(e.id, m)));
        match layout {
            SketchPatternLayout::Row { count, spacing, direction } => {
                let direction = match direction {
                    SketchRowDirection::X => "X",
                    SketchRowDirection::Y => "Y",
                    SketchRowDirection::Line(_) => "Line",
                };
                self.publish_panel_text(cx, ids!(copy_count), binding, &count[0].to_string());
                self.publish_panel_text(cx, ids!(copy_spacing), binding, &spacing[0].to_string());
                self.publish_panel_text(cx, ids!(copy_direction), binding, direction);
                self.publish_panel_text(cx, ids!(copy_second_count), binding, &count[1].max(2).to_string());
                self.publish_panel_text(cx, ids!(copy_second_spacing), binding, &spacing[1].to_string());
                self.ui.check_box(cx, ids!(copy_grid)).set_active(cx, count[1] > 1, Animate::No);
            }
            SketchPatternLayout::Ring { count, .. } => {
                self.publish_panel_text(cx, ids!(copy_count), binding, &count.to_string());
            }
        }
        self.remember_form(cx, &[live_id!(copy_count), live_id!(copy_spacing), live_id!(copy_direction),
            live_id!(copy_second_count), live_id!(copy_second_spacing)]);
    }

    pub(crate) fn open_sketch_copy(&mut self, cx: &mut Cx, tool: CopyTool, previous: Option<CopyTool>) -> String {
        let size = self.ui.text_input(cx, ids!(sketch_size)).text();
        if matches!(tool, CopyTool::Row | CopyTool::Ring) {
            if previous != Some(tool) {
                let layout = match tool {
                    CopyTool::Row => SketchPatternLayout::Row { direction: SketchRowDirection::X, count: [2, 1], spacing: [10., 10.] },
                    _ => SketchPatternLayout::Ring { count: 4, pivot: 0 },
                };
                self.fill_pattern_fields(cx, None, layout);
            }
            if size.trim().is_empty() {
                if let Some(e) = &mut self.s.editor {
                    e.drawing.choose(SketchTool::Pick);
                    e.pending_copy = Some(tool);
                }
                return tool.hint().into();
            }
        }
        self.s.copy_sketch_picks(tool, &size)
    }

    fn second_direction(&self, cx: &Cx) -> Result<(usize, f64), String> {
        let step = self.ui.text_input(cx, ids!(copy_second_spacing)).text();
        if !self.ui.check_box(cx, ids!(copy_grid)).active(cx) {
            return Ok((1, read_value(&step, Quantity::Length).unwrap_or(10.)));
        }
        let count_text = self.ui.text_input(cx, ids!(copy_second_count)).text();
        let second = count(&count_text)?;
        if second < 2 {
            return Err("Enter a Second Count of at least 2, or turn off Second direction.".into());
        }
        let spacing = read_value(&step, Quantity::Length)
            .map_err(|e| e.explain(&step, || "Enter a length for Second Spacing.".into()))?;
        Ok((second, spacing))
    }

    /// Apply Row or Apply Ring, from the button, Return in the form's last field or the pick
    /// session: the form's answer for its fields' text (law U (b), (e)), and the sentence.
    pub(crate) fn apply_pattern_fields(&mut self, cx: &mut Cx, tool: CopyTool, creating: bool) -> String {
        let (answer, message) = self.pattern_fields_answer(cx, tool, creating);
        self.answer_fields(cx, COPY_FIELDS, answer);
        message
    }

    fn pattern_fields_answer(&mut self, cx: &mut Cx, tool: CopyTool, creating: bool) -> (Answer, String) {
        let refused = |message: String| (Answer::Refused, message);
        let count_text = self.ui.text_input(cx, ids!(copy_count)).text();
        let edit = (!creating).then(|| self.selected_pattern()).flatten();
        if creating {
            // A parse refusal keeps the creation form and its picks available.
            self.s.editor.as_mut().unwrap().pending_copy = Some(tool);
        }
        let input = if tool == CopyTool::Row {
            let (second, second_spacing) = match self.second_direction(cx) {
                Ok(settings) => settings,
                Err(message) => return refused(message),
            };
            Some((self.ui.text_input(cx, ids!(copy_spacing)).text(),
                self.ui.text_input(cx, ids!(copy_direction)).text(), second, second_spacing))
        } else { None };
        if let Some((id, layout)) = edit {
            let prior = layout;
            let layout = match (layout, input) {
                (SketchPatternLayout::Row { direction, .. }, Some((spacing, _, second, second_spacing))) => {
                    let input = CopyInput::RowFields { count: &count_text, spacing: &spacing,
                        direction: "", second, second_spacing };
                    match input.row() {
                        Ok((count, spacing, _)) => SketchPatternLayout::Row {
                            direction, count: [count, second], spacing: [spacing, second_spacing],
                        },
                        Err(message) => return refused(message),
                    }
                }
                (SketchPatternLayout::Ring { pivot, .. }, _) => match count(&count_text) {
                    Ok(count) => SketchPatternLayout::Ring { count, pivot },
                    Err(message) => return refused(message),
                },
                _ => return refused("Select a sketch pattern to edit.".into()),
            };
            if prior == layout {
                return (Answer::Unchanged, "The sketch pattern already has these settings.".into());
            }
            let e = self.s.editor.as_ref().unwrap();
            let sketch = e.id;
            let pose = self.s.display_pose(sketch);
            let edit = |doc: &mut Document| doc.edit_sketch_pattern_members(sketch, id, layout);
            let result = if let Some(pose) = pose {
                self.s.doc.edit_on_part(sketch, Some(&pose), edit)
            } else { edit(&mut self.s.doc) };
            return match result {
                Ok(_) => {
                    self.s.panel_text.forget_pattern();
                    let e = self.s.editor.as_mut().unwrap();
                    let sk = features::sketch(&self.s.doc, sketch).unwrap();
                    if !e.picked.iter().all(|pick| pick.exists(sk)) {
                        e.picked = vec![member_pick(id)];
                    }
                    (Answer::Took, format!("Updated the sketch {}.", if tool == CopyTool::Row { "row" } else { "ring" }))
                }
                Err(message) => refused(message),
            };
        }
        if !creating {
            return refused("Select a sketch pattern to edit.".into());
        }
        let message = if let Some((spacing, direction, second, second_spacing)) = input {
            self.s.apply_copy(tool, CopyInput::RowFields {
                count: &count_text, spacing: &spacing, direction: &direction, second, second_spacing,
            })
        } else {
            self.s.copy_sketch_picks(tool, &count_text)
        };
        // A creation that succeeds ends the pending row or ring; a refusal keeps it.
        let made = self.s.editor.as_ref().is_some_and(|e| e.pending_copy != Some(tool));
        (if made { Answer::Took } else { Answer::Refused }, message)
    }

    pub(crate) fn cancel_sketch_pattern(&mut self, cx: &mut Cx) -> bool {
        if self.cancel_sketch_picks(cx) { return true; }
        let pending = self.pending_pattern();
        let Some(tool) = pending.or_else(|| self.selected_pattern().map(|(_, layout)| layout_tool(layout))) else {
            return false;
        };
        let e = self.s.editor.as_mut().unwrap();
        e.pending_copy = None;
        if pending.is_none() {
            e.picked.clear();
        }
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.answer_fields(cx, COPY_FIELDS, Answer::Closed);
        self.sync_pattern_fields(cx);
        if pending.is_none() {
            self.refresh_selection_panels(cx);
            self.refresh_edited_sketch(cx);
        }
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, if tool == CopyTool::Row { "Sketch Row cancelled" } else { "Sketch Ring cancelled" });
        true
    }

    pub(crate) fn sketch_pattern_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        let pending = self.pending_pattern();
        let Some(tool) = pending.or_else(|| self.selected_pattern().map(|(_, layout)| layout_tool(layout))) else {
            return false;
        };
        let grid = self.ui.check_box(cx, ids!(copy_grid));
        if let Some(active) = grid.changed(actions) {
            self.ui.view(cx, ids!(copy_grid_fields)).set_visible(cx, active);
        }
        let mut fields: Vec<&[LiveId]> = vec![ids!(copy_count)];
        if tool == CopyTool::Row {
            fields.push(ids!(copy_spacing));
            if pending.is_some() { fields.push(ids!(copy_direction)); }
            if grid.active(cx) {
                fields.push(ids!(copy_second_count));
                fields.push(ids!(copy_second_spacing));
            }
        }
        if self.ui.button(cx, ids!(copy_cancel)).clicked(actions)
            || fields.iter().any(|id| self.ui.text_input(cx, id).escaped(actions)) {
            return self.cancel_sketch_pattern(cx);
        }
        // N-348: Apply, or Return in the form's last field, is asked as it enters.
        let applies = self.ui.button(cx, ids!(copy_apply)).clicked(actions)
            || fields.last().is_some_and(|last| self.ui.text_input(cx, last).returned(actions).is_some());
        let gathering = self.s.editor.as_ref().is_some_and(|e| e.gathering_picks());
        let input = if gathering { edit_gate::Input::Picks } else { edit_gate::Input::Command(SketchCommand::ApplyPattern(tool)) };
        if applies && self.refuse_unchecked_edit(cx, input) { return true; }
        if self.ui.button(cx, ids!(copy_apply)).clicked(actions) {
            if !self.apply_sketch_picks(cx) { self.sketch_command(cx, SketchCommand::ApplyPattern(tool)); }
            return true;
        }
        for (i, field) in fields.iter().enumerate() {
            if self.ui.text_input(cx, field).returned(actions).is_none() { continue; }
            if let Some(next) = fields.get(i + 1) {
                let input = self.ui.text_input(cx, next);
                input.take_key_focus_from_user(cx);
                if let Some(mut widget) = input.borrow_mut() { widget.select_all(cx); };
            } else {
                if !self.apply_sketch_picks(cx) { self.sketch_command(cx, SketchCommand::ApplyPattern(tool)); }
            }
            return true;
        }
        false
    }
}
