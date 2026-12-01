//! Translate an entire recipe before publishing any geometry to a caller.
mod recipe;

use crate::mesh_engine::check_cancelled;
use crate::{BuildError, EdgeInfo, FaceInfo, Mesh, Solid};
use graph::BrepEngine;
use makepad_csg_graph as graph;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) fn enabled() -> bool {
    std::env::var_os("SOLID_ENGINE").as_deref() != Some(std::ffi::OsStr::new("mesh"))
}

#[derive(Default)]
pub(crate) struct Exact {
    worker: makepad_csg_brep_model::engine::Engine,
    meshes: HashMap<graph::Key, (Arc<Mesh>, u64)>,
}

impl From<graph::BrepFailure> for BuildError {
    fn from(e: graph::BrepFailure) -> Self {
        Self::new(e.message)
    }
}

impl Exact {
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
        let root = recipe::lower(&mut graph, worker, solid, stop, 0)?;
        let key = graph.node(root).key;
        if let Some((mesh, last)) = self.meshes.get_mut(&key) {
            *last = batch;
            return Ok(mesh.clone());
        }
        let steps = graph::eval::brep_steps(&graph, root);
        let source = worker.mesh(steps.clone(), recipe::CHORD, Some(stop))?;
        check_cancelled(stop)?;
        if steps.iter().any(|s| worker.note(s.key).is_some()) {
            return Err(BuildError::new("Exact body failed validation."));
        }
        let properties = worker.display_properties(steps, stop)?;
        check_cancelled(stop)?;
        let area: f64 = properties.faces.iter().map(|face| face.size).sum();
        let (lo, hi) = properties.bounds;
        let volume = properties.volume;
        let centre = properties.centre;
        if !(volume.is_finite() && volume > 0. && area.is_finite() && area > 0.)
            || !centre.into_iter().all(f64::is_finite)
        {
            return Err(BuildError::new("Invalid exact mass properties."));
        }
        let mut mesh = crate::display::exact_vertices(&source)?;
        if mesh.lost_display_facets {
            return Err(BuildError::new("Exact tessellation lost a display facet."));
        }
        if (0..3).any(|i| {
            (f64::from(mesh.min[i]) - lo[i]).abs() > recipe::CHORD * 2.
                || (f64::from(mesh.max[i]) - hi[i]).abs() > recipe::CHORD * 2.
        }) {
            return Err(BuildError::new(
                "Exact tessellation misses the body's bounds.",
            ));
        }
        mesh.min = lo.map(|v| v as f32);
        mesh.max = hi.map(|v| v as f32);
        let mut ids = HashMap::new();
        for face in properties.faces {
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
                .ok_or_else(|| BuildError::new("Missing exact triangle face."))?;
            let idx = *id as usize;
            if !found[idx] {
                mesh.face_info[idx].middle = std::array::from_fn(|axis| {
                    tri.iter()
                        .map(|&i| f64::from(mesh.positions[i as usize][axis]))
                        .sum::<f64>()
                        / 3.
                });
                found[idx] = true;
            }
        }
        if found.contains(&false) {
            return Err(BuildError::new("An exact face has no triangles."));
        }
        for edge in properties.edges
            .iter()
            .filter(|e| !e.smooth && e.faces.len() == 2 && e.faces[0] != e.faces[1])
        {
            let id = mesh.edge_info.len() as u32;
            for ends in edge.points.windows(2) {
                mesh.edges
                    .push([ends[0], ends[1]].map(|p| p.map(|v| v as f32)));
                mesh.edge_of.push(id);
            }
            mesh.edge_info.push(EdgeInfo {
                length: edge.size,
                middle: edge.at,
                closed: edge
                    .points
                    .first()
                    .zip(edge.points.last())
                    .is_some_and(|(p, q)| p.iter().zip(q).all(|(x, y)| (x - y).abs() <= 1e-8)),
            });
        }
        mesh.volume = volume;
        mesh.area = area;
        mesh.centre = centre;
        let mesh = Arc::new(mesh);
        self.meshes.insert(key, (mesh.clone(), batch));
        Ok(mesh)
    }
}
