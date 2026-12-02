//! The result panel edits the extrusion that owns a stocked Cut or Union.
use super::*;
use solid_engine::PickName;
use solid_model::{ExtrusionEnd, ExtrusionSettings};

pub(super) fn fields(settings: ExtrusionSettings) -> Vec<(&'static str, String)> {
    let depth = match settings.end {
        ExtrusionEnd::Blind => show_number(settings.height.abs()),
        _ => "Automatic".into(),
    };
    vec![("End", settings.end.label().into()), ("Depth", depth)]
}

pub(super) fn edit_end(doc: &mut Document, id: ItemId, text: &str, face: Option<PickName>) -> String {
    let options = [ExtrusionEnd::Blind, ExtrusionEnd::ThroughAll, ExtrusionEnd::UpToFace, ExtrusionEnd::UpToNext];
    let Some(end) = options.into_iter().find(|end| end.label().eq_ignore_ascii_case(text.trim())) else {
        let through = if doc.extrusion_settings(id).is_some_and(|s| s.mode == CombineMode::Cut) { ", Through All" } else { "" };
        return format!("End must be Blind{through}, Up to Face or Up to Next");
    };
    match doc.set_extrusion_end(id, end, face) {
        Ok(()) => {
            let face = doc.item(id).and_then(|i| i.pick_names.first()).and_then(Option::as_ref);
            face.map_or_else(|| format!("End set to {}", end.label()), |face| format!("Up to Face follows {}", face.description))
        }
        Err(reason) => reason,
    }
}

impl State {
    pub(super) fn extrusion_end_face(&self, id: ItemId) -> Option<PickName> {
        let settings = self.doc.extrusion_settings(id)?;
        let [hit] = self.picks.as_slice() else { return None };
        if hit.body != id && hit.body != settings.stock { return None; }
        let solid_viewport::Part::Face(index) = hit.part else { return None };
        let body = self.bodies.get(&hit.body)?;
        if !body.current || body.mesh.face_info.get(index as usize)?.normal.is_none() { return None; }
        // Names kept on an approximate Rib serve sketches and holes, not an end face.
        body.mesh.face_name(index as usize).filter(|_| body.mesh.exact).cloned()
    }
}
