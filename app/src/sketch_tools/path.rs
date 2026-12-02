use super::*;

impl Drawing {
    pub fn finish_chain(&mut self, doc: &mut solid_model::Document, id: u64) -> Option<String> {
        if !self.in_progress() { return None; }
        match self.tool {
            SketchTool::Line if !self.segments.is_empty() => Some(self.commit_path(doc, id)
                .unwrap_or_else(|reason| format!("Dropped the unfinished line. {reason}"))),
            SketchTool::Line => Some("Dropped the line because it had no complete segment".into()),
            SketchTool::Path if self.segments.is_empty() => Some("Dropped the path because it had no complete segment".into()),
            SketchTool::Path => Some(self.commit_path(doc, id)
                .unwrap_or_else(|reason| format!("Dropped the unfinished path. {reason}"))),
            _ => None,
        }
    }

    pub fn save_chain(&mut self, doc: &mut solid_model::Document, id: u64) -> Option<String> {
        if !self.in_progress() { return None; }
        Some(match self.tool {
            SketchTool::Path if !self.segments.is_empty() => self.commit_path(doc, id)
                .unwrap_or_else(|reason| format!("The path was not saved. {reason}")),
            SketchTool::Path => "The unfinished path was not saved. Add a segment or press Escape to drop it.".into(),
            SketchTool::Line if !self.segments.is_empty() => "The unfinished outline was not saved. Close it or press Escape to keep an open path.".into(),
            SketchTool::Line => "The unfinished outline was not saved. Add a segment or press Escape to drop it.".into(),
            _ => "The unfinished sketch gesture was not saved. Finish drawing or press Escape to drop it.".into(),
        })
    }

    fn commit_path(&mut self, doc: &mut solid_model::Document, id: u64) -> Result<String, String> {
        let incomplete_arc = matches!(self.arc_stage, ArcStage::Through(_));
        let effect = self.finish_path(None);
        let message = self.commit(doc, id, effect);
        if self.in_progress() { return Err(message); }
        if incomplete_arc { Ok(format!("{message}. Dropped the unfinished arc")) } else { Ok(message) }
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
