//! A cylinder pick supplies the Hole's position and the two guides drawn by the view.
use super::*;
use solid_engine::{CylinderHoleGuide, CylinderHolePick};
use solid_viewport::view::{LabelLook, SceneLabel, SceneSketch, SketchLook};

impl State {
    fn round_hole_pick(&self) -> Option<Result<(ItemId, CylinderHolePick), String>> {
        let [pick] = self.inputs().parts() else {
            return None;
        };
        let shown = self.bodies.get(&pick.body)?;
        let item = self.doc.item(pick.body)?;
        let surface = self.doc.picked_surface(item, &shown.mesh, pick.mesh_hit()).ok()?;
        match surface.cylinder_hole() {
            Ok(None) => None,
            Err(error) => Some(Err(error.message)),
            Ok(Some(anchor)) => Some(
                self.require_built_input(pick.body)
                    .map(|()| (pick.body, anchor)),
            ),
        }
    }

    pub(crate) fn start_cylinder_hole(&mut self) -> Option<String> {
        let (stock, pick) = match self.round_hole_pick()? {
            Ok(result) => result,
            Err(reason) => return Some(reason),
        };
        if let Err(reason) = self.check_insertion(stock) {
            return Some(reason);
        }
        let input = self.bodies.get(&stock)?.mesh.clone();
        let Some(id) = self
            .doc
            .wrap_body(stock, |doc| doc.hole_on_cylinder(stock, pick, DIAMETER))
        else {
            return Some("The Hole could not be inserted here".into());
        };
        self.hole_inputs.insert(stock, input);
        self.own_receipt(id);
        self.select_result(vec![id]);
        Some(format!("Created {}", self.doc.item(id)?.name))
    }

    pub(crate) fn replace_cylinder_hole(&mut self, id: ItemId) -> Result<String, String> {
        let Some((stock, anchor)) = (match self.round_hole_pick() {
            Some(Ok(anchor)) => Some(anchor),
            Some(Err(reason)) => return Err(reason),
            None => None,
        }) else {
            return Err("Click the new cylindrical face on this input".into());
        };
        if self.repair_input() != Some(stock) {
            return Err("Pick the replacement on this feature’s input".into());
        }
        let name = anchor.face.description.clone();
        let already_set = self.doc.cylinder_hole_name(id) == Some(&anchor.face)
            && self.doc.cylinder_hole(id) == Some(anchor.location.rounded());
        if !self.doc.replace_cylinder_hole(id, anchor) && !already_set { return Err("The Hole could not use that reference".into()); }
        self.set_tool_parts(Vec::new());
        self.repair_view = None;
        Ok(format!("The Hole now uses {name}"))
    }

    pub(crate) fn cylinder_hole_guide(&self, id: ItemId) -> Option<CylinderHoleGuide> {
        self.doc.cylinder_hole(id)?;
        let source = self.doc.inputs_of(id).first()?.id;
        self.doc
            .cylinder_hole_guide(id, self.hole_inputs.get(&source)?)
    }

    /// The Angle a cylindrical Hole's field shows and its sentence says: one number, from one
    /// place (smalls1 item 3a: the field read 180 where the sentence read "Angle 0°").
    pub(crate) fn cylinder_hole_angle(&self, id: ItemId) -> Option<f64> {
        let place = self.doc.cylinder_hole(id)?;
        Some(self.cylinder_hole_guide(id).map_or(place.angle, |g| g.measured.angle))
    }

    pub(crate) fn cylinder_hole_overlay(&self) -> Option<(SceneSketch, SceneLabel)> {
        let [id] = self.inputs().rows()[..] else {
            return None;
        };
        if self.inputs().heading_ids().contains(&id)
            || self.repair_view.is_some()
            || self.doc.item(id)?.suppressed
            || self.failures.contains_key(&id)
        {
            return None;
        }
        let guide = self.cylinder_hole_guide(id)?;
        let matrix = self.doc.world_matrix(self.doc.inputs_of(id).first()?.id);
        let zero = guide.rays[0][1];
        let entry = guide.rays[1][1];
        let draw = SceneSketch {
            id,
            matrix,
            points: Arc::new(vec![entry.map(|v| v as f32)]),
            lines: Arc::new(
                guide
                    .rays
                    .map(|ray| ray.map(|p| p.map(|v| v as f32)))
                    .to_vec(),
            ),
            fill_positions: Arc::default(),
            fill_indices: Arc::default(),
            look: SketchLook::OverlayGuide,
        };
        let label = SceneLabel {
            id,
            at: solid_viewport::math::apply(&matrix, zero),
            text: "0°".into(),
            look: LabelLook::Dimension,
            clear_of: Some(guide.rays[0].map(|p| solid_viewport::math::apply(&matrix, p))),
        };
        Some((draw, label))
    }
}

impl App {
    pub(crate) fn take_other_cylinder_end(&mut self, cx: &mut Cx) {
        let Some((id, revision)) = self.pending_other_end else { return };
        let source = self.s.doc.inputs_of(id).first().map(|input| input.id);
        if revision != self.s.doc.revision() || self.s.props_item != Some(id) {
            self.pending_other_end = None;
            self.status(cx, "Other end cancelled because the Hole changed");
            return;
        }
        if source.is_some_and(|s| self.s.nested_builds.pending.contains(&s)) {
            if self.s.nested_worker.as_ref().is_some_and(DisplayWorker::stopped) {
                self.pending_other_end = None;
                self.status(cx, "Other end could not measure the cylinder because its build worker stopped");
            }
            return;
        }
        self.pending_other_end = None;
        if let Some(guide) = self.s.cylinder_hole_guide(id) {
            if self.s.doc.use_other_cylinder_end(id, &guide) {
                self.status(cx, "Measuring From end from the other end of the cylinder");
                self.document_changed(cx);
                return;
            }
        }
        self.status(cx, "Other end needs the exact cylindrical input of the Hole");
    }
}

pub(crate) fn edit_position(
    doc: &mut Document,
    id: ItemId,
    index: usize,
    text: &str,
    mut anchor: solid_engine::CylinderLocation,
) -> Option<String> {
    let length = index == 2;
    let quantity = if length {
        Quantity::Length
    } else {
        Quantity::Angle
    };
    let value = match read_value(text, quantity) {
        Err(error) => return Some(error.message(text)),
        Ok(value) => value,
    };
    if length {
        if value < 0. {
            return Some(
                "From end must be zero or greater. Use Other end to measure from the opposite end."
                    .into(),
            );
        }
        anchor.from_end = value;
    } else {
        anchor.angle = value;
    }
    doc.set_cylinder_hole(id, anchor);
    let actual = doc.cylinder_hole(id)?;
    Some(if length {
        format!("From end {} mm", coordinate(actual.from_end))
    } else {
        format!("Angle {}°", coordinate(actual.angle))
    })
}

/// Show exactly the units stored by the engine, including a clicked millionth.
pub(crate) fn coordinate(v: f64) -> String {
    format!("{v:.6}").trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displayed_cylinder_coordinates_keep_the_saved_millionth() {
        assert_eq!(coordinate(12.123456), "12.123456");
        assert_eq!(coordinate(90.5), "90.5");
        assert_eq!(coordinate(0.), "0");
    }
}
