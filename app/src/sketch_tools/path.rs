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
        if self.join_needs_worker() { return Effect::CheckJoin; }
        self.place_typed_line(line)
    }

    fn place_typed_line(&mut self, line: next::NextLine) -> Effect {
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
        if let Some(join) = self.typed_join.take().filter(|j| j.side == line) {
            let i = self.placements.len();
            self.ties.retain(|(k, _)| *k < i);
            self.part_snaps.retain(|(k, _)| *k < i);
            self.part_snaps.extend(join.part.into_iter().map(|snap| (i, snap)));
            let point = join.on.point();
            self.placements.push((to, Placement { point, free: false }));
            // A click on an existing sketch point finishes the line. At the origin
            // or a support corner the chain can continue with the tie in the draft.
            if point.is_some() { return self.finish_path(None); }
        } else {
            self.placements.push((to, Placement { point: None, free: true }));
        }
        self.hover(to);
        Effect::Preview
    }

    pub(crate) fn path_ready(&self) -> bool {
        self.path_answer.is_some()
    }

    // The replay already owns the complete receipt. A command that
    // normally replaces it need not copy its omissions into its prompt.
    pub(crate) fn path_receipt_kept(&mut self) {
        if let Some(Ok(receipt)) = self.path_answer.as_deref_mut() {
            receipt.omissions.clear();
        }
    }

    pub(crate) fn take_path_answer(&mut self) -> Option<Result<DrawingReceipt, String>> {
        self.path_answer.take().map(|answer| *answer)
    }

    pub(crate) fn costly_path(&self, sketch: &solid_model::Sketch) -> bool {
        if self.path_ready() || crate::dimension_edit::drawn_here() { return false; }
        let Some((start, segments)) = self.recoverable_path() else { return false };
        self.needs_worker(sketch, &Effect::Path { start, segments: segments.to_vec() })
    }

    pub(crate) fn prepare_path(&mut self, doc: &mut solid_model::Document, id: u64) -> String {
        let answer = self.commit_path(doc, id);
        let words = match &answer {
            Ok(receipt) => receipt.words.clone(),
            Err(reason) => reason.clone(),
        };
        self.path_answer = Some(Box::new(answer));
        words
    }

    pub fn finish_chain(&mut self, doc: &mut solid_model::Document, id: u64) -> Option<DrawingReceipt> {
        if !self.path_ready() && !self.in_progress() { return None; }
        match self.tool {
            SketchTool::Line if self.path_ready() || !self.segments.is_empty() => Some(self.commit_path(doc, id)
                .unwrap_or_else(|reason| DrawingReceipt::plain(format!("Dropped the unfinished line. {reason}")))),
            SketchTool::Line => Some(DrawingReceipt::plain("Dropped the line because it had no complete segment".into())),
            SketchTool::Path if !self.path_ready() && self.segments.is_empty() => Some(DrawingReceipt::plain("Dropped the path because it had no complete segment".into())),
            SketchTool::Path => Some(self.commit_path(doc, id)
                .unwrap_or_else(|reason| DrawingReceipt::plain(format!("Dropped the unfinished path. {reason}")))),
            _ => None,
        }
    }

    /// The next command replaces the drawing receipt. Only a chain it just
    /// committed can contribute omissions to that command's words.
    pub(crate) fn finish_for_command(&mut self, doc: &mut solid_model::Document, id: u64, feature: &str) -> Result<String, String> {
        let receipt = self.finish_chain(doc, id);
        if self.in_progress() {
            return Err(receipt.map(|r| r.words).unwrap_or_else(|| format!("Finish drawing the sketch before making {feature}.")));
        }
        Ok(receipt.map(|r| r.omissions).unwrap_or_default())
    }

    pub fn save_chain(&mut self, doc: &mut solid_model::Document, id: u64) -> Option<String> {
        if !self.path_ready() && !self.in_progress() { return None; }
        Some(match self.tool {
            SketchTool::Path if self.path_ready() || !self.segments.is_empty() => self.commit_path(doc, id)
                .map(|receipt| receipt.words).unwrap_or_else(|reason| format!("The path was not saved. {reason}")),
            SketchTool::Path => "The unfinished path was not saved. Add a segment or press Escape to drop it.".into(),
            SketchTool::Line if !self.segments.is_empty() => "The unfinished outline was not saved. Close it or press Escape to keep an open path.".into(),
            SketchTool::Line => "The unfinished outline was not saved. Add a segment or press Escape to drop it.".into(),
            _ => "The unfinished sketch gesture was not saved. Finish drawing or press Escape to drop it.".into(),
        })
    }

    fn commit_path(&mut self, doc: &mut solid_model::Document, id: u64) -> Result<DrawingReceipt, String> {
        if let Some(answer) = self.take_path_answer() { return answer; }
        let incomplete_arc = matches!(self.arc_stage, ArcStage::Through(_));
        let effect = self.finish_path(None);
        let mut receipt = self.commit_receipt(doc, id, effect);
        if self.in_progress() { return Err(receipt.words); }
        if incomplete_arc { receipt.words.push_str(". Dropped the unfinished arc"); }
        Ok(receipt)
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

/// The typed segment before and after joining, and the placement a click would make there.
#[derive(Clone)]
pub(super) struct Join {
    pub(super) request: next::NextLine,
    pub(super) side: next::NextLine,
    on: on_curve::OnCurve,
    part: Vec<crate::part_sketch::Snap>,
    revision: u64,
    worker: bool,
}

impl crate::State {
    /// Ask the same document as a click, in millimetres at the computed end. A line
    /// passing close to a curve gets no Point On. Alt still places the end freely.
    pub(crate) fn prepare_typed_join(&mut self, text: Option<&str>, free: bool) {
        let Some(e) = self.editor.as_mut() else { return };
        let previous = e.drawing.typed_join.take();
        let id = e.id;
        let text = text.unwrap_or(&e.drawing.field);
        if free || text.trim().is_empty() || !e.drawing.takes_line_size() { return; }
        let Some(next::Next::Line(request)) = e.drawing.next_line(text, free) else { return };
        let to = request.to;
        if e.drawing.is_corner(to) { return; }
        // Inclusive even when the exact half-step formats upward at three decimals.
        const JOIN_LIMIT: f64 = 0.0005;
        let Some(on) = self.on_curve_at(to, to, JOIN_LIMIT, solid_viewport::Snap::Grid) else { return };
        let drawing = &self.editor.as_ref().unwrap().drawing;
        if !crate::sketch_ui::joinable(&on) || drawing.is_corner(on.at) || distance(to, on.at) > JOIN_LIMIT { return; }
        let part = self.part_snaps(&on);
        let mut side = request;
        side.to = on.at;
        let [dx, dy] = [on.at[0] - side.from[0], on.at[1] - side.from[1]];
        // Hold the joined side at its actual size. A rounded request must not pull the
        // target or the start off its place, or leave a previously driven side free.
        side.length = Some(dx.hypot(dy));
        if side.angle.is_some() || side.axis.is_some() {
            side.axis = if dy == 0. { Some(relations::Axis::Horizontal) }
                else if dx == 0. { Some(relations::Axis::Vertical) } else { None };
            if side.angle.is_some() || side.axis.is_none() {
                side.angle = Some(dy.atan2(dx).to_degrees().rem_euclid(360.));
            }
        }
        // Reuse the decision while the same typed end is under the pointer. Costly
        // joins are solved only on the edit worker at the act (N-095, N-262).
        let revision = self.doc.revision();
        let checked = previous.is_some_and(|j| !j.worker && j.revision == revision && j.request == request && j.on == on);
        let drawing = &mut self.editor.as_mut().unwrap().drawing;
        drawing.typed_join = Some(Join { request, side, on, part, revision, worker: false });
        let worker = crate::features::sketch(&self.doc, id).is_some_and(|sk| drawing.needs_worker(sk, &Effect::CheckJoin))
            && !crate::dimension_edit::drawn_here();
        drawing.typed_join.as_mut().unwrap().worker = worker;
        if !worker && !checked {
            let mut trial = drawing.clone();
            let mut copy = self.doc.build_snapshot();
            let holds = match self.display_pose(id) {
                Some(pose) => copy.edit_on_part(id, Some(&pose), |doc| Ok(trial.try_join(doc, id).is_some())).unwrap_or(false),
                None => trial.try_join(&mut copy, id).is_some(),
            };
            if !holds { self.editor.as_mut().unwrap().drawing.typed_join = None; }
        }
    }
}

impl Drawing {
    pub(crate) fn join_needs_worker(&self) -> bool {
        self.typed_join.as_ref().is_some_and(|j| j.worker)
    }

    /// Solve the actual edit. Where the chain continues, test it as an open
    /// path on a copy and keep just the draft. Only the joint must hold.
    fn try_join(&mut self, doc: &mut solid_model::Document, id: u64) -> Option<String> {
        let side = self.typed_join.as_ref()?.side;
        let effect = self.place_typed_line(side);
        if effect == Effect::Preview {
            let mut copy = doc.build_snapshot();
            let before = copy.revision();
            let mut probe = self.clone();
            let path = probe.finish_path(None);
            probe.commit(&mut copy, id, path);
            if copy.revision() == before { return None; }
            return self.join_words();
        }
        let before = doc.revision();
        let receipt = self.commit(doc, id, effect);
        (doc.revision() != before).then_some(receipt)
    }

    pub(super) fn check_join(&mut self, doc: &mut solid_model::Document, id: u64) -> String {
        let mut trial = self.clone();
        if let Some(receipt) = trial.try_join(doc, id) {
            *self = trial;
            return receipt;
        }
        let request = self.typed_join.take().unwrap().request;
        self.place_typed_line(request);
        "The end could not join and was placed where typed".into()
    }

    pub(crate) fn join_target(&self) -> Option<&on_curve::OnCurve> {
        self.typed_join.as_ref().map(|join| &join.on)
    }

    pub(super) fn joined_side(&self) -> Option<next::NextLine> {
        let &(i, side) = self.made.last()?;
        let &(at, placement) = self.placements.last()?;
        if i + 1 != self.segments.len() || placement.free || side.to != at || side.length.is_none() { return None; }
        Some(side)
    }

    pub(crate) fn join_words(&self) -> Option<String> {
        let side = self.joined_side()?;
        let at = side.to;
        let delta = [at[0] - side.from[0], at[1] - side.from[1]];
        Some(format!("Joined at ({}, {}). Segment {} mm at {}", crate::show_number(at[0]), crate::show_number(at[1]),
            crate::show_number(delta[0].hypot(delta[1])), relations::degrees_words(delta[1].atan2(delta[0]).to_degrees())))
    }
}
