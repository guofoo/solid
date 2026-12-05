use super::*;
use crate::commands::picking::FeaturePicker;

impl App {
    pub(crate) fn ask_for_hole_body(&mut self, cx: &mut Cx) -> bool {
        let Some(editor) = &self.s.editor else { return false };
        if editor.drawing.in_progress() || !self.s.hole_sketch_waits_for_its_part(editor.id) { return false; }
        self.s.visit_for_row(editor.id, false);
        self.begin_feature_pick(cx, FeaturePicker::Hole);
        self.status(cx, "Several parts could be drilled. Shift-click the part's row to drill at these points");
        true
    }
}

impl State {
    /// Hole with a sketch selected: one Hole at every point of it. No worker is needed:
    /// the document stores the sketch, and the display builds it like any other edit.
    /// The Hole tool holds `sketch` and waits for the person to Shift-click which part to drill:
    /// it has points, and several parts could take them.
    pub(crate) fn hole_sketch_waits_for_its_part(&self, sketch: ItemId) -> bool {
        self.doc.parent_of(sketch).is_none() && !self.doc.sketch_hole_points(sketch).is_empty()
            && self.doc.roots().into_iter().filter(|i| i.is_body() && i.visible).nth(1).is_some()
            && self.sketch_hole_body(sketch).is_err()
    }
}
