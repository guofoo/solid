use super::*;

impl App {
    pub(crate) fn ask_for_section_sketches(&mut self, cx: &mut Cx, tool: Sections) -> bool {
        if self.s.editor.is_none() || tool == Sections::Rib { return false; }
        match self.s.prepare_feature_sketch(tool == Sections::Sweep, false) {
            Ok(Some(id)) => {
                self.s.visit_for_row(id, false);
                self.begin_feature_pick(cx, crate::commands::picking::FeaturePicker::Sections(tool));
            }
            Err(reason) => self.status(cx, &reason),
            Ok(None) => return false,
        }
        true
    }
}

impl State {
    pub(crate) fn build_picked_sections(&mut self, tool: Sections) -> String {
        if let Err(reason) = self.prepare_feature_sketch(tool == Sections::Sweep, false) { return reason; }
        let job = self.section_job(tool);
        let message = self.start_section_job(tool, job);
        if self.pending_sections.is_some() && self.editor.is_some() { self.finish_sketch(); }
        message
    }
}
