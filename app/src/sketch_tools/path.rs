use super::*;

impl Drawing {
    pub(crate) fn takes_line_size(&self) -> bool {
        self.tool == SketchTool::Line && self.in_progress() && !self.arc_armed()
    }

    /// The second click of a double click (the event's own count: a second press within the
    /// platform's double-click time and distance of the first): it makes no segment and ends
    /// the chain where the first click left it, whatever that click made (N-148). Not where the
    /// last corner is: a click with a size typed puts its corner away from the pointer.
    pub(crate) fn double_click_line(&mut self) -> Option<Effect> {
        (self.takes_line_size() && !self.segments.is_empty()).then(|| self.finish_path(None))
    }

    /// Return with a length (and an angle) in the Size field: commits the segment the cue showed
    /// for it, `next_line` (N-144). `free` is Alt with the Return.
    pub(super) fn typed_line(&mut self, text: &str, free: bool) -> Effect {
        if self.arc_armed() { return Effect::Say("Finish the arc before entering a line length".into()); }
        let line = match self.next_line(text, free || self.pointer_free) {
            Some(next::Next::Line(line)) if line.length.is_some() => line,
            Some(next::Next::Say(why)) => return Effect::Say(why),
            // A blank text is read as Return reads it: no length.
            _ => return Effect::Say(next::read_line_size(text).err().unwrap_or_default()),
        };
        let to = line.to;
        if to == self.corners[0] {
            let effect = self.finish_path(Some(Segment::Line { to }));
            let draft = self.completed.as_mut().unwrap();
            draft.made.push((draft.segments.len(), line));
            return effect;
        }
        self.made.push((self.segments.len(), line));
        self.segments.push(Segment::Line { to });
        self.corners.push(to);
        self.placements.push((to, Placement { point: None, free: true }));
        self.hover(to);
        Effect::Preview
    }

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
