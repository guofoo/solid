//! Resolve external geometry in the support's frame before placing the consuming feature.
use super::{Bindings, BuildError, Mesh, Solid};
use crate::{OnFace, SketchFrame, SketchPlaneUse};
use std::sync::Arc;

pub(super) struct ResolvedFace {
    pub local: SketchFrame,
    pub placed: SketchFrame,
    pub source: Arc<Solid>,
    pub input_mesh: Option<Arc<Mesh>>,
}

impl Bindings {
    pub(super) fn project_sketch(
        &mut self,
        on: &OnFace,
        local: SketchFrame,
        mesh: Option<&Mesh>,
        usage: &mut SketchPlaneUse,
    ) -> Result<(), BuildError> {
        let Some(mesh) = mesh.filter(|mesh| mesh.exact) else {
            return if on.references.is_none() {
                Ok(())
            } else {
                Err(BuildError::new(format!(
                    "{}: part references need an exact support body.",
                    on.sketch
                )))
            };
        };
        let edges = mesh.project_edges(&on.name, local)?;
        if matches!(usage, SketchPlaneUse::Draw) {
            self.sketch_face_fill = Arc::new(mesh.project_face_fill(local));
            self.sketch_edges = Arc::new(edges);
            if let Some(refs) = &on.references {
                match refs.evaluate(&self.sketch_edges).and_then(|g| {
                    refs.profile(&g)?;
                    Ok(g)
                }) {
                    Ok(g) => self.sketch_geometry = Some(Arc::new(g)),
                    Err(e) => {
                        self.sketch_error = Some(BuildError::new(format!("{}: {}", on.sketch, e.message)))
                    }
                }
            }
            return Ok(());
        }

        let Some(refs) = &on.references else { return Ok(()) };
        let g = refs
            .evaluate(&edges)
            .map_err(|e| BuildError::new(format!("{}: {}", on.sketch, e.message)))?;
        let profile = refs
            .profile(&g)
            .map_err(|e| BuildError::new(format!("{}: {}", on.sketch, e.message)))?;
        match usage {
            SketchPlaneUse::Place(feature) => match feature.as_mut() {
                Solid::RevolveAbout {
                    profile: current,
                    axis,
                    ..
                } => {
                    *current = profile;
                    if let Some(id) = refs.axis {
                        let ends = g
                            .curves
                            .iter()
                            .find(|r| r.0 == id)
                            .and_then(|r| r.1.ends())
                            .ok_or_else(|| BuildError::new("The revolve axis is missing from the sketch."))?;
                        let [Some(a), Some(b)] =
                            [ends.0, ends.1].map(|p| g.points.iter().find(|r| r.0 == p).map(|r| r.1))
                        else {
                            return Err(BuildError::new("The revolve axis has lost an endpoint."));
                        };
                        *axis = [a, b];
                    }
                }
                Solid::Extrude { profile: current, .. }
                | Solid::DraftedExtrude { profile: current, .. }
                | Solid::Revolve { profile: current, .. } => *current = profile,
                _ => return Err(BuildError::new("This feature cannot use the referenced sketch.")),
            },
            SketchPlaneUse::Section { index, feature } => match feature.as_mut() {
                Solid::Loft { sections } => {
                    sections
                        .get_mut(*index)
                        .ok_or_else(|| BuildError::new("This feature has no such sketch section."))?
                        .profile = profile
                }
                Solid::Sweep { profile: current, .. } if *index == 0 => current.profile = profile,
                Solid::Sweep { path, .. } if *index == 1 => {
                    let rail = refs.path_segments(&g)?;
                    path.start = rail
                        .first()
                        .ok_or_else(|| BuildError::new("The sweep path is empty."))?
                        .0;
                    path.segments = rail.into_iter().map(|(_, segment)| segment).collect();
                }
                _ => return Err(BuildError::new("This feature has no such sketch section.")),
            },
            _ => return Err(BuildError::new("This feature cannot use the referenced sketch.")),
        }
        Ok(())
    }
}
