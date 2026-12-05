use super::*;

impl State {
    pub(crate) fn picked_revolve_axis(&self, sketch: ItemId, pick: dimensions::Pick) -> Option<RevolveAxis> {
        match pick {
            dimensions::Pick::Datum(SketchDatum::VerticalAxis) => Some(RevolveAxis::Vertical),
            dimensions::Pick::Datum(SketchDatum::HorizontalAxis) => Some(RevolveAxis::Horizontal),
            dimensions::Pick::Curve(id) => {
                let s = features::sketch(&self.doc, sketch)?;
                match s.datum_axis(id) {
                    Some(SketchDatum::VerticalAxis) => Some(RevolveAxis::Vertical),
                    Some(_) => Some(RevolveAxis::Horizontal),
                    None => self.doc.revolve_centrelines(sketch).contains(&id).then_some(RevolveAxis::Line(id)),
                }
            }
            _ => None,
        }
    }

    pub(crate) fn ask_axis_in_editor(&mut self, feature: Feature) -> Option<String> {
        let editor = self.editor.as_ref()?;
        let id = editor.id;
        (feature.turns() && !editor.drawing.in_progress() && self.doc.parent_of(id).is_none()
            && features::sketch(&self.doc, id).is_some_and(|s| s.has_closed_profile())
            && self.revolve_axis_given(id).is_none() && self.doc.sketch_buildable(id).is_ok())
            .then(|| self.ask_revolve_axis(id, feature))
    }
}
