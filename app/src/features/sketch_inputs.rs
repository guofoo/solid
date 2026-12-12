use super::*;

impl State {
    /// Hole pressed in an open sketch: finish it and select it, so the Hole drills at its
    /// free-standing points (N-093). Refused, with the sketch left open, when it has none.
    pub(crate) fn finish_sketch_for_hole(&mut self) -> Result<(), String> {
        let Some(e) = self.editor.as_mut() else { return Ok(()); };
        let id = e.id;
        let name = self.doc.item(id).ok_or("The sketch no longer exists.")?.name.clone();
        if self.doc.parent_of(id).is_some() {
            return Err(format!("{name} is already used by a feature. Finish its edit or start a new sketch."));
        }
        if self.doc.sketch_hole_points(id).is_empty() {
            return Err(format!("{name} has no point for a Hole. Place points with Point, then press Hole."));
        }
        if e.drawing.in_progress() {
            let message = e.drawing.finish_chain(&mut self.doc, id);
            self.join_note = std::mem::take(&mut e.drawing.join_note);
            if e.drawing.in_progress() {
                return Err(message.unwrap_or_else(|| "Finish drawing the sketch before making the Hole.".into()));
            }
        }
        self.finish_sketch();
        self.sketch_face_query = None;
        if let Some(visit) = &mut self.visit { visit.start_on_row(id); }
        Ok(())
    }
    /// A solid feature cannot close an unfinished contour on the person's behalf.
    /// A path is a valid input for a rib, or the path side of a sweep.
    pub(crate) fn finish_sketch_for_feature(&mut self, allow_path: bool, need_path: bool) -> Result<(), String> {
        if let Some(id) = self.prepare_feature_sketch(allow_path, need_path)? {
            self.finish_sketch();
            if let Some(visit) = &mut self.visit { visit.start_on_row(id); }
        }
        Ok(())
    }

    pub(crate) fn prepare_feature_sketch(&mut self, allow_path: bool, need_path: bool) -> Result<Option<ItemId>, String> {
        let Some(e) = self.editor.as_mut() else { return Ok(None); };
        let id = e.id;
        let item = self.doc.item(id).ok_or("The sketch no longer exists.")?;
        let name = item.name.clone();
        if self.doc.parent_of(id).is_some() {
            return Err(format!("{name} is already used by a feature. Finish its edit or start a new sketch."));
        }
        if e.drawing.in_progress() {
            if !allow_path {
                return Err(format!("{name} has an unfinished outline. Close it before making the feature."));
            }
            let message = e.drawing.finish_chain(&mut self.doc, id);
            self.join_note = std::mem::take(&mut e.drawing.join_note);
            if e.drawing.in_progress() {
                return Err(message.unwrap_or_else(|| "Finish drawing the sketch before making the feature.".into()));
            }
        }
        let closed = sketch(&self.doc, id).is_some_and(Sketch::has_closed_profile);
        let path = allow_path && self.doc.sketch_paths(id).len() == 1;
        if need_path && !path {
            return Err(format!("{name} needs one connected open path for Rib. Draw or repair the path."));
        }
        if !closed && !path {
            return Err(format!("{name} has no closed outline. Close the outline before making the feature."));
        }
        if closed && !need_path {
            self.doc.sketch_buildable(id)?;
        }
        Ok(Some(id))
    }
}
