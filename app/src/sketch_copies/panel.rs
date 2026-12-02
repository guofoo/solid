use super::*;

impl App {
    fn pending_pattern(&self) -> Option<CopyTool> {
        self.s.editor.as_ref()?.pending_copy.filter(|tool| matches!(tool, CopyTool::Row | CopyTool::Ring))
    }

    pub(crate) fn sync_pattern_fields(&self, cx: &mut Cx) {
        let pattern = self.pending_pattern();
        self.ui.view(cx, ids!(sketch_pattern_fields)).set_visible(cx, pattern.is_some());
        // Keep a refused compact entry available for correction.
        let size = self.ui.text_input(cx, ids!(sketch_size));
        let show_size = pattern.is_none() || !size.text().trim().is_empty();
        self.ui.widget(cx, ids!(sketch_size_label)).set_visible(cx, show_size);
        self.ui.widget(cx, ids!(sketch_size)).set_visible(cx, show_size);
        let Some(tool) = pattern else { return };
        let row = tool == CopyTool::Row;
        self.ui.view(cx, ids!(copy_row_fields)).set_visible(cx, row);
        let (heading, hint, apply) = if row {
            ("Sketch Row", "Shift-click curves to copy. Direction takes X, Y or Line. For Line, pick the direction line last.", "Apply Row")
        } else {
            ("Sketch Ring", "Shift-click the curves and a centre point. Count includes the original.", "Apply Ring")
        };
        self.ui.label(cx, ids!(copy_heading)).set_text(cx, heading);
        self.ui.label(cx, ids!(copy_help)).set_text(cx, hint);
        self.ui.button(cx, ids!(copy_apply)).set_text(cx, apply);
    }

    pub(crate) fn open_sketch_copy(&mut self, cx: &mut Cx, tool: CopyTool, previous: Option<CopyTool>) -> String {
        let size = self.ui.text_input(cx, ids!(sketch_size)).text();
        if matches!(tool, CopyTool::Row | CopyTool::Ring) {
            if previous != Some(tool) {
                self.ui.text_input(cx, ids!(copy_count)).set_text(cx, if tool == CopyTool::Row { "2" } else { "4" });
                self.ui.text_input(cx, ids!(copy_spacing)).set_text(cx, "10");
                self.ui.text_input(cx, ids!(copy_direction)).set_text(cx, "X");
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

    pub(crate) fn apply_pattern_fields(&mut self, cx: &mut Cx, tool: CopyTool) -> String {
        let count = self.ui.text_input(cx, ids!(copy_count)).text();
        if tool == CopyTool::Ring {
            return self.s.copy_sketch_picks(tool, &count);
        }
        let spacing = self.ui.text_input(cx, ids!(copy_spacing)).text();
        let direction = self.ui.text_input(cx, ids!(copy_direction)).text();
        self.s.apply_copy(tool, CopyInput::RowFields { count: &count, spacing: &spacing, direction: &direction })
    }

    pub(crate) fn cancel_sketch_pattern(&mut self, cx: &mut Cx) -> bool {
        let Some(tool) = self.pending_pattern() else { return false };
        self.s.editor.as_mut().unwrap().pending_copy = None;
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.sync_pattern_fields(cx);
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, if tool == CopyTool::Row { "Sketch Row cancelled" } else { "Sketch Ring cancelled" });
        true
    }

    pub(crate) fn sketch_pattern_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        let Some(tool) = self.pending_pattern() else { return false };
        let fields = [ids!(copy_count), ids!(copy_spacing), ids!(copy_direction)];
        if self.ui.button(cx, ids!(copy_cancel)).clicked(actions)
            || fields.into_iter().any(|id| self.ui.text_input(cx, id).escaped(actions)) {
            return self.cancel_sketch_pattern(cx);
        }
        if self.ui.button(cx, ids!(copy_apply)).clicked(actions)
            || fields.into_iter().any(|id| self.ui.text_input(cx, id).returned(actions).is_some()) {
            self.sketch_command(cx, SketchCommand::ApplyPattern(tool));
            return true;
        }
        false
    }
}
