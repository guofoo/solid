//! Resolve external geometry in the support's frame before placing the consuming feature.
use super::{Bindings, BuildError, Hint, Mesh, ResolveInput, Solid};
use crate::face_plane::SketchSection;
use crate::{OnFace, OnPlane, ProjectedEdge, ProjectionFrame, ReferenceSketch, SketchFrame, SketchPlaneUse};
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
        let Some(mesh) = mesh.filter(|mesh| mesh.has_reference_geometry()) else {
            return if on.references.is_none() {
                Ok(())
            } else {
                Err(BuildError::new(format!(
                    "{}: part references need an exact support body.",
                    on.sketch
                )))
            };
        };
        let mut edges = mesh.project_edges(&on.name, local)?;
        // Its lines found with an end they were picked at no longer at them (N-162), once a
        // build. Their edges are indices into this projection's list; a sketch is projected
        // again in one build only where its support's recipe appears twice in it (a body that
        // is both a later row's stock and a later sketch's support), the same subtree on the
        // same plane, so the same list (N-238, N-259: over the model's `refgone` tests and the
        // app's `edge_edit::` tests, three records added again by a repeated projection, all
        // equal to the records kept).
        if let Some(refs) = &on.references {
            for end in refs.unheld_ends(&edges, on.id) {
                if !self.unheld_ends.iter().any(|u| u.owner == end.owner && u.name == end.name) { self.unheld_ends.push(end); }
            }
        }
        if matches!(usage, SketchPlaneUse::Draw) {
            self.sketch_face_fill = Arc::new(mesh.project_face_fill(local));
            let mut bounds = on.outline_bounds;
            if let Some(refs) = &on.references {
                match refs.evaluate(&edges).and_then(|g| {
                    let profile = refs.profile(&g)?;
                    if !on.name.ends.is_empty() { bounds = profile.outline_bounds(); }
                    Ok(g)
                }) {
                    Ok(g) => self.sketch_geometry = Some(Arc::new(g)),
                    Err(e) => {
                        self.sketch_error = Some(e.in_sketch(&on.sketch))
                    }
                }
            }
            if let Some(bounds) = bounds {
                mesh.mark_sketch_piece(&on.name, &self.sketch_face_fill, bounds, &mut edges);
            }
            self.sketch_edges = Arc::new(edges);
            return Ok(());
        }
        self.use_projected_edges(&on.sketch, on.references.as_deref(), edges, usage)
    }

    fn use_projected_edges(
        &mut self, sketch: &str, refs: Option<&ReferenceSketch>, edges: Vec<ProjectedEdge>, usage: &mut SketchPlaneUse,
    ) -> Result<(), BuildError> {
        if matches!(usage, SketchPlaneUse::Draw) {
            self.sketch_edges = Arc::new(edges);
            if let Some(refs) = refs {
                match refs.evaluate(&self.sketch_edges).and_then(|g| {
                    refs.profile(&g)?;
                    Ok(g)
                }) {
                    Ok(g) => self.sketch_geometry = Some(Arc::new(g)),
                    Err(e) => self.sketch_error = Some(e.in_sketch(sketch)),
                }
            }
            return Ok(());
        }

        let Some(refs) = refs else { return Ok(()) };
        let g = refs
            .evaluate_for_build(&edges, &mut self.projected_miss)
            .map_err(|e| e.in_sketch(sketch))?;
        let profile = refs
            .profile(&g)
            .map_err(|e| e.in_sketch(sketch))?;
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
                Solid::SketchHoles(holes) => {
                    for point in &mut holes.points {
                        point.at = g.points.iter().find(|r| r.0 == point.id).map(|r| r.1).ok_or_else(|| {
                            BuildError::new(format!("{sketch}: {} is missing from the solved sketch.", point.label))
                        })?;
                    }
                }
                _ => return Err(BuildError::new("This feature cannot use the referenced sketch.")),
            },
            SketchPlaneUse::Section { index, feature } => match feature.sketch_section(*index)? {
                SketchSection::Profile(section) => section.profile = profile,
                SketchSection::Path(path) => {
                    let rail = refs.path_segments(&g)?;
                    path.start = rail
                        .first()
                        .ok_or_else(|| BuildError::new("The sketch path is empty."))?
                        .0;
                    path.segments = rail.into_iter().map(|(_, segment)| segment).collect();
                }
            },
            _ => return Err(BuildError::new("This feature cannot use the referenced sketch.")),
        }
        Ok(())
    }

    pub(super) fn prepare_plane_projection(
        &mut self, on: &mut OnPlane, hints: &[Hint], stop: &dyn Fn() -> bool,
        build: &mut impl FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError>,
    ) -> Result<Solid, BuildError> {
        let frame = match &on.frame {
            ProjectionFrame::Fixed(frame) => *frame,
            ProjectionFrame::Reference(on) => {
                let first = self.resolve_face(on, hints, stop, build)?.placed;
                let SketchPlaneUse::Reference { offset, other, local, .. } = &on.usage else {
                    return Err(BuildError::new("The sketch needs an evaluated reference plane."));
                };
                let other = other.as_ref().map(|face| self.resolve_face(face, hints, stop, build)
                    .map(|face| face.placed)).transpose()?;
                first.reference(*offset, other)?.in_frame(*local)
            }
        };
        let mut edges = Vec::new();
        for stock in &on.stocks {
            crate::mesh_engine::check_cancelled(stop)?;
            let mut recipe = stock.source.recipe.as_ref().clone();
            // An optional drawing candidate can be unavailable. A saved reference to
            // it still has to resolve, and the ordinary missing-edge check names it.
            let mut input = Self::default();
            let Some(mesh) = input.prepare(&mut recipe, hints, stop, build)
                .and_then(|()| build(&recipe, ResolveInput::SketchPlane)).ok().flatten()
                .filter(|mesh| mesh.has_reference_geometry()) else { continue };
            let matrix = crate::placement_matrix(stock.placement.0, stock.placement.1);
            let local = crate::placement_from_matrix(crate::inverse_placement_matrix(matrix));
            edges.extend(mesh.project_part_edges(stock.owner, frame.in_frame(local))?);
        }
        crate::mesh_engine::check_cancelled(stop)?;
        // Its lines found with an end they were picked at no longer at them, or as the nearer
        // piece of an edge that has split (N-162, N-294), as a sketch on a face says them: the
        // edges of every chosen body side by side in one list, so each has its own index.
        if let Some(refs) = &on.references {
            for end in refs.unheld_ends(&edges, on.id) {
                if !self.unheld_ends.iter().any(|u| u.owner == end.owner && u.name == end.name) { self.unheld_ends.push(end); }
            }
        }
        let mut usage = std::mem::take(&mut on.usage);
        if let SketchPlaneUse::Section { feature, .. } = &mut usage {
            self.prepare(feature, hints, stop, build)?;
        }
        self.placed_sketch = true;
        self.use_projected_edges(&on.sketch, on.references.as_deref(), edges, &mut usage)?;
        if matches!(usage, SketchPlaneUse::Draw) {
            self.sketch_frame = Some(frame);
            // Only the frame and projection catalogue are read from a drawing query.
            return Ok(Solid::Box { size: [1.; 3] });
        }
        let mirror = matches!(usage, SketchPlaneUse::Mirror { .. });
        let mut feature = frame.place_feature(usage)?;
        if mirror || matches!(feature, Solid::SketchHoles(_)) {
            self.prepare_node(&mut feature, hints, stop, build)?;
        }
        Ok(feature)
    }
}
