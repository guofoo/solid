use super::*;
use crate::refresh::join_status;

impl State {
    /// Hole pressed in an open sketch: finish it and select it, so the Hole drills at its
    /// free-standing points (N-093). Refused, with the sketch left open, when it has none.
    pub(crate) fn finish_sketch_for_hole(&mut self) -> Result<String, String> {
        let Some(e) = self.editor.as_mut() else { return Ok(String::new()); };
        let id = e.id;
        let name = self.doc.item(id).ok_or("The sketch no longer exists.")?.name.clone();
        if self.doc.parent_of(id).is_some() {
            return Err(format!("{name} is already used by a feature. Finish its edit or start a new sketch."));
        }
        if self.doc.sketch_hole_points(id).is_empty() {
            return Err(format!("{name} has no point for a Hole. Place points with Point, then press Hole."));
        }
        let omissions = e.drawing.finish_for_command(&mut self.doc, id, "the Hole")?;
        self.finish_sketch();
        self.sketch_face_query = None;
        if let Some(visit) = &mut self.visit { visit.start_on_row(id); }
        Ok(omissions)
    }
    /// A solid feature cannot close an unfinished contour on the person's behalf.
    /// A path is a valid input for a rib, or the path side of a sweep.
    pub(crate) fn finish_sketch_for_feature(&mut self, allow_path: bool, need_path: bool) -> Result<String, String> {
        let Some((id, omissions)) = self.prepare_feature_sketch(allow_path, need_path)? else { return Ok(String::new()); };
        self.finish_sketch();
        if let Some(visit) = &mut self.visit { visit.start_on_row(id); }
        Ok(omissions)
    }

    pub(crate) fn prepare_feature_sketch(&mut self, allow_path: bool, need_path: bool) -> Result<Option<(ItemId, String)>, String> {
        let Some(e) = self.editor.as_mut() else { return Ok(None); };
        let id = e.id;
        let item = self.doc.item(id).ok_or("The sketch no longer exists.")?;
        let name = item.name.clone();
        if self.doc.parent_of(id).is_some() {
            return Err(format!("{name} is already used by a feature. Finish its edit or start a new sketch."));
        }
        if e.drawing.in_progress() && !allow_path {
            return Err(format!("{name} has an unfinished outline. Close it before making the feature."));
        }
        let omissions = e.drawing.finish_for_command(&mut self.doc, id, "the feature")?;
        // A command can refuse its input after successfully keeping the chain.
        let refusal = |why: String| join_status(&[why, omissions.clone()]);
        let closed = sketch(&self.doc, id).is_some_and(Sketch::has_closed_profile);
        let path = allow_path && self.doc.sketch_paths(id).len() == 1;
        if need_path && !path {
            return Err(refusal(format!("{name} needs one connected open path for Rib. Draw or repair the path.")));
        }
        if !closed && !path {
            return Err(refusal(format!("{name} has no closed outline. Close the outline before making the feature.")));
        }
        if closed && !need_path {
            self.doc.sketch_buildable(id).map_err(refusal)?;
        }
        Ok(Some((id, omissions)))
    }
}
