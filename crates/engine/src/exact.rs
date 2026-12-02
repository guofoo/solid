//! Translate an entire recipe before publishing any geometry to a caller.
mod acceptance;
mod chains;
mod names;
mod recipe;
mod round;
pub mod step;

const MAX_DEPTH: usize = 64;

use crate::mesh_engine::check_cancelled;
use crate::{approximation::Approximation, BuildError, FaceInfo, Mesh, Solid};
use graph::BrepEngine;
use makepad_csg_graph as graph;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) fn enabled() -> bool {
    std::env::var_os("SOLID_ENGINE").as_deref() != Some(std::ffi::OsStr::new("mesh"))
}

#[derive(Default)]
pub(crate) struct Exact {
    pub(crate) exchange_steps: Option<Vec<graph::BrepStep>>,
    worker: makepad_csg_brep_model::engine::Engine,
    meshes: HashMap<(graph::Key, Vec<crate::NodeTag>, Option<crate::BuiltHoleRow>, Option<(crate::BoolMode,usize)>), (Arc<Mesh>, u64)>,
}

impl From<makepad_csg_brep_model::engine::Diagnostic> for BuildError {
    fn from(error: makepad_csg_brep_model::engine::Diagnostic) -> Self {
        use makepad_csg_brep_model::guard::DiagnosticKind::*;
        let reason = match error.kind {
            Cancelled => return Self::cancelled(),
            General if error.lost.is_some() => return Self::missing_pick(error.message),
            General => return Self::new(error.message),
            TimedOut => Approximation::TimedOut,
            TriangleBudget => Approximation::TriangleBudget,
            Triangles => Approximation::Triangles,
            Volume => Approximation::Volume,
            Finish => Approximation::Finish,
            Shell => Approximation::Shell,
            ShellOffset(wall) => Approximation::Explained(format!("the exact kernel could not offset the shell walls inward by {wall}").into()),
            ShellDetail(reason) => Approximation::Explained(reason.into()),
        };
        Self::refused(error.message, reason)
    }
}

impl Exact {
    pub(crate) fn retire(&self) -> Arc<std::sync::atomic::AtomicBool> {
        self.worker.retire();
        self.worker.waiting_for_cpu()
    }

    pub(crate) fn retain(&mut self, oldest: u64) {
        self.meshes.retain(|_, (_, batch)| *batch >= oldest);
    }

    pub(crate) fn build(
        &mut self,
        solid: &Solid,
        batch: u64,
        stop: &dyn Fn() -> bool,
    ) -> Result<Arc<Mesh>, BuildError> {
        let worker = &self.worker;
        let mut graph = graph::Graph::new();
        let mut origins = names::Origins::default();
        let round = round::Round::identify(solid);
        let root = match &round {
            Some(primitive) => {
                let id = primitive.node(&mut graph)?;
                if let Some(tag) = &primitive.tag { origins.claim(&graph, 0, tag); }
                id
            }
            None => recipe::lower(&mut graph, worker, solid, stop, 0, &mut origins)?,
        };
        let row = origins.hole_row.filter(|_| solid.is_hole_row());
        let key = (graph.node(root).key, origins.tags.clone(), row, solid.combination());
        if let Some((mesh, last)) = self.meshes.get_mut(&key) {
            if self.exchange_steps.is_some() { self.exchange_steps = Some(graph::eval::brep_steps(&graph, root)); }
            *last = batch;
            return Ok(mesh.clone());
        }
        let steps = graph::eval::brep_steps(&graph, root);
        if self.exchange_steps.is_some() { self.exchange_steps = Some(steps.clone()); }
        // A named entity read caches the geometry as well. Display can reuse it for
        // the measurements, picking and drawing of this same accepted body.
        let named_faces = if round.is_none() && !origins.tags.is_empty() {
            let (_, faces) = worker.entities_cancellable(steps.clone(), Some(stop))?;
            origins.faces(&faces)
        } else { HashMap::new() };
        let properties = worker.display_properties(steps.clone(), stop)?;
        check_cancelled(stop)?;
        let source = match &round {
            Some(primitive) => Arc::new(primitive.mesh(&properties.faces)?),
            None => worker.mesh_diagnostic(steps.clone(), recipe::CHORD, Some(stop))?,
        };
        check_cancelled(stop)?;
        if steps.iter().any(|s| worker.note(s.key).is_some()) {
            return Err(BuildError::new("Exact body failed validation."));
        }
        let area: f64 = properties.faces.iter().map(|face| face.size).sum();
        let (lo, hi) = properties.bounds;
        let volume = properties.volume;
        let centre = properties.centre;
        if !(volume.is_finite() && volume > 0. && area.is_finite() && area > 0.)
            || !centre.into_iter().all(f64::is_finite)
        {
            return Err(BuildError::refused("Invalid exact mass properties.", Approximation::Volume));
        }
        let mut mesh = crate::display::exact_vertices(&source)?;
        acceptance::surface(&mesh, volume, area, recipe::CHORD)?;
        if mesh.lost_display_facets {
            return Err(BuildError::refused("Exact tessellation lost a display facet.", Approximation::Triangles));
        }
        if (0..3).any(|i| {
            let extent = hi[i] - lo[i];
            !extent.is_finite() || extent <= 0.
                || extent < 0.5 * (f64::from(mesh.max[i]) - f64::from(mesh.min[i]))
                || (f64::from(mesh.min[i]) - lo[i]).abs() > recipe::CHORD * 2.
                || (f64::from(mesh.max[i]) - hi[i]).abs() > recipe::CHORD * 2.
        }) {
            return Err(BuildError::refused(
                "Exact tessellation misses the body's bounds.", Approximation::Triangles,
            ));
        }
        mesh.exact_bounds = Some([lo, hi]);
        mesh.hole_row = row;
        if let Some((mode, _)) = solid.combination() {
            let mut volumes = Vec::new();
            for &id in &origins.combination_steps[..origins.combination_steps.len()-1] {
                volumes.push(worker.volume_cancellable(graph::eval::brep_steps(&graph,id),stop)?);
                if mode == crate::BoolMode::Difference { break; }
            }
            volumes.push(volume);
            mesh.combination = Some(crate::CombinationReport::measured(mode,&volumes,&mesh));
        }
        mesh.min = lo.map(|v| v as f32);
        mesh.max = hi.map(|v| v as f32);
        let named_faces = if let Some(round) = &round { round.names(&properties.faces) } else { named_faces };
        if !named_faces.is_empty() { mesh.item_frames = solid.item_frames(); }
        mesh.named_root = match solid { Solid::Tagged {tag,..}=>Some(tag.item), _=>None };
        let mut ids = HashMap::new();
        for face in properties.faces {
            mesh.round_faces.push(properties.cylinders.get(&face.id).map(|&(center, axis, radius)| crate::RoundGeometry {
                center, axis, diameter: 2. * radius,
            }));
            mesh.face_names.push(named_faces.get(&face.id).cloned());
            ids.insert(face.id, mesh.face_info.len() as u32);
            mesh.face_info.push(FaceInfo {
                area: face.size,
                middle: face.at,
                normal: face
                    .normal
                    .map(|n| n.map(|v| if v.abs() < 1e-14 { 0. } else { v })),
            });
        }
        // A centroid can lie outside a concave face or in the air inside a tube.
        // Keep the first interior triangle point as the representative pick.
        let mut found = vec![false; mesh.face_info.len()];
        for (id, tri) in mesh.face_of.iter_mut().zip(mesh.indices.chunks_exact(3)) {
            *id = *ids
                .get(id)
                .ok_or_else(|| BuildError::refused("Missing exact triangle face.", Approximation::Triangles))?;
            let idx = *id as usize;
            if !found[idx] {
                mesh.face_info[idx].middle = std::array::from_fn(|axis| {
                    tri.iter()
                        .map(|&i| mesh.source_positions[i as usize][axis])
                        .sum::<f64>()
                        / 3.
                });
                found[idx] = true;
            }
        }
        if found.contains(&false) {
            return Err(BuildError::refused("An exact face has no triangles.", Approximation::Triangles));
        }
        let ends=names::EndFaces::new(&properties.edges,&named_faces);
        for chain in chains::chains(&properties.edges, stop)? {
            let id = mesh.edge_info.len() as u32;
            for ends in chain.points.windows(2) {
                mesh.edges
                    .push([ends[0], ends[1]].map(|p| p.map(|v| v as f32)));
                mesh.edge_of.push(id);
            }
            let name = ends.name(&chain.incident,&chain.points,chain.info.closed,&named_faces);
            if name.is_none() && !named_faces.is_empty() && chain.members.len() > 1 {
                for (&member, pair) in chain.edge_ids.iter().zip(&chain.incident) {
                    let points = &properties.edges[member].points;
                    if let Some(name) = ends.name(std::slice::from_ref(pair),points,false,&named_faces) {
                        mesh.edge_members.push((id as usize,name,points.clone()));
                    }
                }
            }
            let straight = !chain.info.closed && chain.edge_ids.iter().all(|&id|
                properties.edges[id].kind == "line");
            mesh.straight_edges.push(if straight {
                crate::repeat::straight_direction(&chain.points)
            } else { None });
            let segment = mesh.straight_edges.last().copied().flatten()
                .map(|_| [chain.points[0], *chain.points.last().unwrap()]);
            mesh.straight_segments.push(segment);
            mesh.round_edges.push(crate::repeat::circular_edge(&chain.points,
                chain.edge_ids.iter().map(|&i| &properties.edges[i])));
            mesh.edge_names.push(name);
            mesh.edge_info.push(chain.info);
        }
        // An original, unqualified face still reports a split. A new pick on a
        // piece can distinguish it by the generating surfaces along its boundary.
        let mut counts = HashMap::new();
        for n in mesh.face_names.iter().flatten() {
            *counts.entry(n.faces.clone()).or_insert(0usize) += 1;
        }
        let mut neighbours = HashMap::<u32, std::collections::BTreeSet<_>>::new();
        for e in &properties.edges {
            if let [a,b] = e.faces.as_slice() {
                for (here,other) in [(a,b),(b,a)] {
                    if let (Some(n),Some(adjacent)) = (named_faces.get(here),named_faces.get(other)) {
                        if counts.get(&n.faces).copied().unwrap_or(0) > 1 {
                            neighbours.entry(*here).or_default().extend(adjacent.faces.iter().cloned());
                        }
                    }
                }
            }
        }
        for (id,border) in neighbours {
            if let Some(n) = &mut mesh.face_names[ids[&id] as usize] {
                n.ends = vec![border.into_iter().collect()];
            }
        }
        mesh.volume = volume;
        mesh.area = area;
        mesh.centre = centre;
        let mesh = Arc::new(mesh);
        self.meshes.insert(key, (mesh.clone(), batch));
        Ok(mesh)
    }
}
