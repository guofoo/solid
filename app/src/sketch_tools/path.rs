use super::*;

impl Drawing {
    pub(crate) fn takes_line_size(&self) -> bool {
        self.tool == SketchTool::Line && self.in_progress() && !self.arc_armed()
    }

    pub(crate) fn double_click_line(&mut self, at: P2, reach: f64) -> Option<Effect> {
        (self.takes_line_size() && !self.segments.is_empty()
            && distance(at, *self.corners.last().unwrap()) <= reach)
            .then(|| self.finish_path(None))
    }

    pub(super) fn typed_line(&mut self, text: &str, free: bool) -> Effect {
        if self.arc_armed() { return Effect::Say("Finish the arc before entering a line length".into()); }
        let text = text.trim();
        let hint = "Enter a positive length, or a length and angle from the horizontal axis, such as 20 45";
        // A tight signed second value is a heading (20 -45). Spaced operators
        // keep their usual meaning in a single length expression (20 - 5).
        let signed_second = text.split_whitespace().skip(1)
            .any(|word| word.starts_with(['-', '+']) && word.len() > 1);
        let scalar = read_value(text, Quantity::Length);
        let pair = || crate::field_number::read_pair(text, Quantity::Length, Quantity::Angle, hint);
        let size = if scalar.is_err() || text.contains(',') || signed_second {
            pair().map(|[l, a]| (l, Some(a.rem_euclid(360.))))
                .or_else(|why| scalar.map(|l| (l, None)).map_err(|e| e.explain(text, || why)))
        } else {
            scalar.map(|l| (l, None)).map_err(|e| e.explain(text, || hint.into()))
        };
        let (length, angle) = match size {
            Ok((l, a)) if l > 0. => (l, a),
            Ok(_) => return Effect::Say(hint.into()),
            Err(why) => return Effect::Say(why),
        };
        let from = *self.corners.last().unwrap();
        let pointer = self.pointer.unwrap_or(from);
        let heading = angle.map(f64::to_radians).unwrap_or_else(|| (pointer[1] - from[1]).atan2(pointer[0] - from[0]));
        // The pointer shows the direction. Where it shows the sketch's horizontal or vertical,
        // within the snap's reach or two degrees, the segment is drawn exactly so (sketch9).
        let square = if angle.is_none() { self.square_by(from, pointer, free || self.pointer_free, true) } else { None };
        let (sin, cos) = match (angle, square) {
            (Some(0.), _) => (0., 1.),
            (Some(90.), _) => (1., 0.),
            (Some(180.), _) => (0., -1.),
            (Some(270.), _) => (-1., 0.),
            (None, Some(relations::Axis::Horizontal)) => (0., (pointer[0] - from[0]).signum()),
            (None, Some(relations::Axis::Vertical)) => ((pointer[1] - from[1]).signum(), 0.),
            _ => heading.sin_cos(),
        };
        let square = square.is_some();
        let mut to = [from[0] + length * cos, from[1] + length * sin];
        // An exact return to the first corner shares it even after trigonometric rounding.
        if distance(to, self.corners[0]) <= length * 8. * f64::EPSILON { to = self.corners[0]; }
        if let Err(why) = solid_engine::check_coordinate(to) { return Effect::Say(why); }
        if to == from { return Effect::Say("Choose a length that gives two different ends".into()); }
        if to == self.corners[0] {
            if matches!(self.segments.as_slice(), [Segment::Line { .. }]) {
                return Effect::Say("An outline needs at least three corners. Choose another endpoint or press Escape to keep the path.".into());
            }
            let effect = self.finish_path(Some(Segment::Line { to }));
            let draft = self.completed.as_mut().unwrap();
            draft.line_sizes.push((draft.segments.len(), length, angle, square));
            return effect;
        }
        if self.corners.contains(&to) {
            return Effect::Say("That corner is already in this chain. Choose a different length or angle.".into());
        }
        self.line_sizes.push((self.segments.len(), length, angle, square));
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
