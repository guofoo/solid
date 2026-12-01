use super::*;

impl Drawing {
    pub fn finish_chain(&mut self, doc: &mut solid_model::Document, id: u64) -> Option<String> {
        if !self.in_progress() { return None; }
        match self.tool {
            SketchTool::Line => Some("Dropped the unfinished outline because it was not closed".into()),
            SketchTool::Path if self.segments.is_empty() => Some("Dropped the path because it had no complete segment".into()),
            SketchTool::Path => {
                let incomplete_arc = matches!(self.arc_stage, ArcStage::Through(_));
                let effect = self.finish_path(None);
                let message = self.commit(doc, id, effect);
                if self.in_progress() {
                    Some(format!("Dropped the unfinished path. {message}"))
                } else if incomplete_arc {
                    Some(format!("{message}. Dropped the unfinished arc"))
                } else {
                    Some(message)
                }
            }
            _ => None,
        }
    }

    /// The closing edge belongs to the gesture only after the document accepts it.
    pub(super) fn finish_path(&mut self, last: Option<Segment>) -> Effect {
        if self.segments.is_empty() && last.is_none() {
            self.choose(self.tool);
            return Effect::Say("Draw at least one line or arc for the path.".into());
        }
        let start = self.corners[0];
        let mut segments = self.segments.clone();
        segments.extend(last);
        self.finish_gesture();
        Effect::Path { start, segments }
    }
}
