use super::*;

/// The triangles and sharp edges of one body, in its own frame (millimetres).
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub edges: Vec<[[f32; 3]; 2]>,
    /// Edge index per segment of `edges`. Empty for meshes without edge identities.
    pub edge_of: Vec<u32>,
    /// Face index per triangle of `indices`. Empty for meshes without face identities.
    pub face_of: Vec<u32>,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// One body to show.
#[derive(Clone, Debug)]
pub struct SceneBody {
    pub id: u64,
    pub mesh: Arc<MeshData>,
    /// Where the mesh sits in the world.
    pub matrix: M34,
    pub color: [u8; 3],
}

/// A body as the view holds it: the app's description and its buffers on the GPU.
pub(super) struct Shown {
    pub(super) body: SceneBody,
    pub(super) render: Arc<replacement::RenderMesh>,
}

impl SceneBody {
    pub(super) fn corners(&self) -> impl Iterator<Item = V3> + '_ {
        (0..8).map(move |i| {
            let corner = std::array::from_fn(|k| {
                f64::from(if i & (1 << k) == 0 { self.mesh.min[k] } else { self.mesh.max[k] })
            });
            apply(&self.matrix, corner)
        })
    }

    pub(super) fn wholly_inside(&self, cam: &OrbitCamera, aspect: f64) -> bool {
        self.corners().all(|p| cam.project(p, aspect).is_some_and(|(xy, depth)| {
            cam.draws_depth(depth) && xy[0].abs() <= 1.0 && xy[1].abs() <= 1.0
        }))
    }
}

impl SolidViewport {
    /// Shows these bodies. A body whose mesh is the one already shown keeps its GPU buffers.
    pub fn set_scene(&mut self, cx: &mut Cx, bodies: Vec<SceneBody>) {
        self.state.scene_wanted = bodies;
        self.publish_scene(cx);
    }

    pub(super) fn publish_scene(&mut self, cx: &mut Cx) {
        self.state.prepare_scene_buffers(cx);
        let previous: std::collections::HashMap<_, _> = self.state.shown.iter().map(|shown| (shown.body.id, shown)).collect();
        let shown: Vec<_> = self.state.scene_wanted.iter().filter_map(|body| {
            if let Some(render) = self.state.cached_render(&body.mesh) {
                Some(Shown { body: body.clone(), render })
            } else {
                let old = previous.get(&body.id)?;
                Some(Shown { body: old.body.clone(), render: old.render.clone() })
            }
        }).collect();
        let same_placement = |body: &SceneBody, shown: &Shown| {
            body.id == shown.body.id && body.matrix == shown.body.matrix && Arc::ptr_eq(&body.mesh, &shown.body.mesh)
        };
        let changed = shown.len() != self.state.shown.len()
            || !shown.iter().zip(&self.state.shown).all(|(body, shown)| same_placement(&body.body, shown));
        if changed {
            self.state.overlays_dirty = true;
            self.state.refresh_hover |= self.state.parts_active();
            if let Some(hit) = self.state.pressed_part {
                let old = self.state.shown.iter().find(|s| s.body.id == hit.body);
                let new = shown.iter().find(|b| b.body.id == hit.body);
                if !old.zip(new).is_some_and(|(shown, body)| same_placement(&body.body, shown)) {
                    self.state.pressed_part = None;
                }
            }
        }
        self.state.shown = shown;
        self.state.render_cache.retain(|_, (mesh, _)| mesh.strong_count() != 0);
        if changed && self.state.section.is_some() {
            self.state.sync_sections(cx);
            self.state.refresh_hover = true;
        }
        if self.state.hover.is_some_and(|id| !self.state.shown.iter().any(|s| s.body.id == id)) {
            self.state.hover = None;
        }
        self.area.redraw(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_bodies_must_have_every_placed_corner_inside_the_view() {
        let cam = OrbitCamera::default();
        let aspect = 838.0 / 738.0;
        let mut body = SceneBody {
            id: 1, color: [0; 3], matrix: IDENTITY,
            mesh: Arc::new(MeshData { min: [-15.0, -20.0, -15.0], max: [15.0, 20.0, 15.0], ..Default::default() }),
        };
        body.matrix[0][3] = 55.0;
        body.matrix[1][3] = 20.0;
        assert!(body.wholly_inside(&cam, aspect), "the demo cylinder keeps the default camera");
        body.matrix[0][3] = 120.0;
        assert!(!body.wholly_inside(&cam, aspect), "a corner crosses the edge");
        body.matrix[0][3] = 10000.0;
        assert!(!body.wholly_inside(&cam, aspect));
    }
}
