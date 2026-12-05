use super::*;

impl State {
    pub(crate) fn visit_cancellation(&self) -> Option<String> {
        let visit = self.visit.as_ref()?;
        if self.pending_feature_name().is_some() && !self.waiting_for_picks() { return None; }
        if let Some(tool) = self.feature_pick.map(|pick| pick.tool).or(visit.tool()) {
            return Some(tool.cancellation());
        }
        let name = if self.plane_waiting() { "Plane" }
            else if self.end_face_target().is_some() { "Up to Face" }
            else if self.circular_waiting() { "Circular Pattern" }
            else if self.mirror_waiting() { "Mirror" }
            else if let Some(ask) = &self.revolve_ask {
                if ask.feature == Feature::RevolveCut { "Revolve Cut" } else { "Revolve" }
            } else if let Some(edit) = &self.edge_edit {
                return Some(self.doc.finish_edges(edit.id).map_or_else(|| "Edges cancelled".into(), |e| format!("{}. Edges cancelled", e.kept())));
            }
            else if self.edge_hole.is_some() { "Edge picks" }
            else if self.repairing() { self.sketch_pick_target.and_then(|id| self.repair_button(id)).unwrap_or("Use Pick") }
            else { return self.pending_feature_name().map(|name| format!("{name} cancelled")); };
        Some(format!("{name} cancelled"))
    }
}

impl App {
    /// A menu choice may dispatch both a target click and a command. Keep the cancellation
    /// receipt through both, then let the next input start its own status.
    pub(crate) fn input_scope<R>(&mut self, cx: &mut Cx, action: impl FnOnce(&mut Self, &mut Cx) -> R) -> R {
        if self.in_input { return action(self, cx); }
        self.in_input = true;
        let result = action(self, cx);
        self.in_input = false;
        self.visit_notice = None;
        result
    }

    pub(crate) fn with_visit_notice(&self, answer: &str) -> String {
        match &self.visit_notice {
            Some(notice) if !answer.contains(notice.as_str()) => format!("{}. {notice}", answer.trim_end_matches('.')),
            _ => answer.to_owned(),
        }
    }
}

impl App {
    pub(crate) fn end_visit(&mut self, cx: &mut Cx) -> bool {
        if self.s.visit.is_none() { return false; }
        let words = self.s.visit_cancellation().or_else(|| self.pending_plane.as_ref().map(|_| "Plane cancelled".into()))
            .or_else(|| self.pending_face_sketch.as_ref().map(|_| "Sketch on Face cancelled".into()));
        self.complete_visit(cx);
        if let Some(words) = words {
            if self.in_input { self.visit_notice = Some(words.clone()); }
            self.status(cx, &words);
        }
        true
    }
}
