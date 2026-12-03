//! The result panel edits the extrusion that owns a stocked Cut or Union.
use super::*;
use solid_engine::PickName;
use solid_model::{ExtrusionEnd, ExtrusionSettings, Kind};

pub(super) const MID_PLANE: &str = "Mid Plane";

pub(super) fn label(end: ExtrusionEnd, both: bool) -> &'static str {
    if end == ExtrusionEnd::Blind && both { MID_PLANE } else { end.label() }
}

pub(super) fn standalone_end(doc: &Document, id: ItemId) -> Option<&'static str> {
    let Kind::Extrude { both, .. } = doc.item(id)?.kind else { return None; };
    if doc.parent_of(id).and_then(|parent| doc.extrusion_settings(parent)).is_some_and(|s| s.tool == id) {
        return None;
    }
    Some(label(ExtrusionEnd::Blind, both))
}

pub(super) fn fields(settings: ExtrusionSettings) -> Vec<(&'static str, String)> {
    let depth = match settings.end {
        ExtrusionEnd::Blind => show_number(settings.height.abs()),
        _ => "Automatic".into(),
    };
    vec![("End", label(settings.end, settings.both).into()), ("Depth", depth)]
}

pub(super) fn edit_end(doc: &mut Document, id: ItemId, text: &str, face: Option<PickName>) -> String {
    let text = text.trim();
    let mid_plane = MID_PLANE.eq_ignore_ascii_case(text);
    let settings = doc.extrusion_settings(id);
    let options = [ExtrusionEnd::Blind, ExtrusionEnd::ThroughAll, ExtrusionEnd::UpToFace, ExtrusionEnd::UpToNext];
    let end = if mid_plane {
        ExtrusionEnd::Blind
    } else if let Some(end) = options.into_iter().find(|end| end.label().eq_ignore_ascii_case(text)) {
        end
    } else {
        return match settings {
            Some(s) if s.mode == CombineMode::Cut => "End must be Blind, Mid Plane, Through All, Up to Face or Up to Next.",
            Some(_) => "End must be Blind, Mid Plane, Up to Face or Up to Next.",
            None => "End must be Blind or Mid Plane.",
        }.into();
    };
    let both = mid_plane || end == ExtrusionEnd::ThroughAll && settings.is_some_and(|s| s.both);
    match doc.set_extrusion_end_and_sides(id, end, both, face) {
        Ok(()) => {
            let face = doc.item(id).and_then(|i| i.pick_names.first()).and_then(Option::as_ref);
            face.map_or_else(|| format!("End set to {}", label(end, both)), |face| format!("Up to Face follows {}", face.description))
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

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Outline;

    #[test]
    fn a_standalone_mid_plane_uses_the_existing_both_sides_persistence() {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xz);
        doc.try_sketch_add(sketch, Outline::Rect { center: [0.;2], size: [10., 8.] }).unwrap();
        let extrusion = doc.extrude(sketch, 20.).unwrap();
        assert_eq!(standalone_end(&doc, extrusion), Some("Blind"));
        assert_eq!(edit_end(&mut doc, extrusion, MID_PLANE, None), "End set to Mid Plane");
        let saved = doc.to_json();
        assert!(saved.contains("\"both\": true"));
        let mut reopened = Document::from_json(&saved).unwrap();
        assert_eq!(standalone_end(&reopened, extrusion), Some(MID_PLANE));
        assert_eq!(edit_end(&mut reopened, extrusion, "Through All", None), "Choose Blind or Mid Plane for this extrusion.");
        assert_eq!(reopened.to_json(), saved);
        assert_eq!(edit_end(&mut reopened, extrusion, "Blind", None), "End set to Blind");
        assert_eq!(standalone_end(&reopened, extrusion), Some("Blind"));
        assert!(reopened.undo());
        assert_eq!(reopened.to_json(), saved);
    }

    #[test]
    fn a_stocked_extrusion_can_leave_mid_plane_in_one_undo_step() {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let sketch = doc.add_sketch(Plane::Xz);
        doc.try_sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, -5.).unwrap();
        assert_eq!(edit_end(&mut doc, cut, MID_PLANE, None), "End set to Mid Plane");
        let both = doc.extrusion_settings(cut).unwrap();
        assert!(both.both);
        assert_eq!(fields(both), [("End", MID_PLANE.into()), ("Depth", "5".into())]);
        let saved = doc.to_json();
        assert!(edit_end(&mut doc, cut, "Up to Face", None).contains("Pick a named flat face"));
        assert_eq!(doc.to_json(), saved);
        assert_eq!(edit_end(&mut doc, cut, "Up to Next", None), "End set to Up to Next");
        assert!(!doc.extrusion_settings(cut).unwrap().both);
        assert!(doc.undo());
        assert_eq!(doc.to_json(), saved);
    }
}
