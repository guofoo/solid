//! N-372. The press and the click get the same diagnosis. A missing
//! selection on entry just asks for the first pick.
use super::*;

#[derive(Debug)]
pub(crate) enum Obstacle {
    Empty,
    Several,
    Curved { name: Option<String>, origin: String },
    Edge(String),
    Row(String),
    Heading(String),
    Sketch(String),
    Hidden(String),
    Rolled(String),
    Failed(String),
    FailedSupport(String),
    Rebuilding,
    RebuildingSupport,
    BuildingPlane(String),
    LostPlane(String),
    UnavailablePlane(String),
    Changed,
    Lost,
    Replaced,
    DuringSolve,
    Unavailable(String),
}

impl Obstacle {
    pub(crate) fn words(self) -> String {
        use Obstacle::*;
        use crate::refresh::direction_name;
        let prompt = crate::commands::picking::FeaturePicker::Finish(Finish::SketchOnFace).prompt();
        match self {
            Empty => format!("No face here. {prompt}"),
            Several => "More than one item is selected. Click one flat face or one plane.".into(),
            Curved { name, origin } => {
                let mut name = name.unwrap_or_else(|| format!("That face {origin}"));
                if let Some(initial) = name.get_mut(..1) {
                    initial.make_ascii_uppercase();
                }
                format!("{} is curved. {prompt}", direction_name(&name, false))
            }
            Edge(name) => format!("You picked {name}. Click inside a flat face.", name = direction_name(&name, false)),
            Row(name) => format!("You clicked the {name} row. {prompt}", name = direction_name(&name, false)),
            Heading(name) => format!("{name} is a heading. {prompt}", name = direction_name(&name, false)),
            Sketch(name) => format!("{name} is a sketch. {prompt}", name = direction_name(&name, false)),
            Hidden(name) => format!("{name} is hidden. Show {name}, then press Sketch on Face and click a flat face.", name = direction_name(&name, true)),
            Rolled(name) => format!("{name} is rolled back. Roll forward, then press Sketch on Face and click a flat face.", name = direction_name(&name, false)),
            FailedSupport(reason) => format!("The selected body could not be built: {}. {prompt}", reason.trim_end_matches('.')),
            Failed(reason) => format!("The selected body could not be built: {reason}"),
            Rebuilding => "Wait for the selected body to rebuild, then try the command again".into(),
            RebuildingSupport => "The selected body was rebuilding. Click a flat face when it is ready.".into(),
            BuildingPlane(name) => format!("{name} was still being built. Click its row again when it is ready.", name = direction_name(&name, false)),
            LostPlane(name) => format!("{name} lost its reference. Press Escape, select {name} and press Use Pick.", name = direction_name(&name, true)),
            UnavailablePlane(name) => format!("{name} is unavailable. Click another plane or a flat face.", name = direction_name(&name, false)),
            Changed => "The body changed. Pick a flat face again.".into(),
            Lost => "The face is no longer selected. Click a flat face.".into(),
            Unavailable(name) => format!("{name} is not displayed separately. Click a face on the displayed part.", name = direction_name(&name, false)),
            DuringSolve => "The displayed part changed while solving the sketch. Pick it again".into(),
            Replaced => "The displayed part changed while it was being rebuilt. Pick it again".into(),
        }
    }
}

impl State {
    pub(crate) fn unavailable_support(&self, id: ItemId) -> Obstacle {
        if let Some((_, name)) = self.hidden_part(id) {
            return Obstacle::Hidden(name);
        }
        let Some(item) = self.doc.item(id) else {
            return Obstacle::Changed;
        };
        if self.rolled_rows().contains(&id) {
            return Obstacle::Rolled(item.name.clone());
        }
        if self.doc.parent_of(id).is_some() {
            return Obstacle::Unavailable(item.name.clone());
        }
        self.built_input(id, Obstacle::RebuildingSupport).err().unwrap_or(Obstacle::Changed)
    }

    pub(crate) fn unavailable_plane(&self, id: ItemId) -> Obstacle {
        let Some(item) = self.doc.item(id) else { return Obstacle::Changed };
        let name = item.name.clone();
        if self.nested_builds.pending.contains(&id) {
            Obstacle::BuildingPlane(name)
        } else if self.lost_reference(id) {
            Obstacle::LostPlane(name)
        } else {
            Obstacle::UnavailablePlane(name)
        }
    }

    pub(crate) fn sketch_support(&self) -> Result<(), Obstacle> {
        if let Some(id) = self.selected_plane() {
            return self.plane_frame(id).map(|_| ()).ok_or_else(|| self.unavailable_plane(id));
        }
        self.sketch_face().map(|_| ())
    }

    pub(super) fn sketch_face(&self) -> Result<(ItemId, FacePick), Obstacle> {
        let input = self.inputs();
        let hit = match input.parts() {
            [hit] => Some(hit),
            [] => None,
            _ => return Err(Obstacle::Several),
        };
        let id = match (hit, input.rows()) {
            (Some(hit), _) => hit.body,
            (None, [id]) => *id,
            (None, []) => return Err(Obstacle::Empty),
            (None, _) => return Err(Obstacle::Several),
        };
        if let Some((_, name)) = self.hidden_part(id) {
            return Err(Obstacle::Hidden(name));
        }
        let item = self.doc.item(id).ok_or(Obstacle::Lost)?;
        if self.rolled_rows().contains(&id) {
            return Err(Obstacle::Rolled(item.name.clone()));
        }
        if item.is_body() {
            self.built_input(id, Obstacle::RebuildingSupport)?;
        }
        let Some(hit) = hit else {
            if input.heading_ids().contains(&id) {
                return Err(Obstacle::Heading(
                    self.doc.part_name(id).unwrap_or_else(|| item.name.clone()),
                ));
            }
            return Err(if features::sketch(&self.doc, id).is_some() {
                Obstacle::Sketch(item.name.clone())
            } else {
                Obstacle::Row(item.name.clone())
            });
        };
        if matches!(hit.part, Part::Edge(_)) {
            let name = self.part_words(hit).map_err(|_| Obstacle::Changed)?;
            return Err(Obstacle::Edge(name));
        }
        if let Some(face) = self.flat_pick(hit) {
            return Ok((id, face));
        }
        let (item, mesh) = self.pickable_body(id).map_err(|_| Obstacle::Changed)?;
        let pick = self
            .doc
            .picked_surface(item, mesh, hit.mesh_hit())
            .map_err(|_| Obstacle::Changed)?;
        Err(Obstacle::Curved {
            name: pick.details.description.map(str::to_owned),
            origin: pick.origin,
        })
    }
}
