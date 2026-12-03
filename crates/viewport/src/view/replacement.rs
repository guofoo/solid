//! Prepared geometry for an atomic display-mesh replacement.
use super::*;
use section::{PreparedCut, SectionWorker};
use std::sync::{mpsc, Weak};

pub(super) struct PreparedMesh {
    faces: Buffers,
    edges: Buffers,
    picking: picking::Picking,
}

impl PreparedMesh {
    pub(super) fn new(mesh: &MeshData) -> Self {
        #[cfg(test)]
        picking::counts::PREPARATIONS.set(picking::counts::PREPARATIONS.get() + 1);
        Self {
            faces: face_buffers(mesh),
            edges: line_buffers(&mesh.edges),
            picking: picking::Picking::new(mesh),
        }
    }

    pub(super) fn upload(self, cx: &mut Cx) -> RenderMesh {
        RenderMesh {
            faces: upload_buffers(cx, self.faces),
            edges: upload_buffers(cx, self.edges),
            picking: Arc::new(self.picking),
        }
    }
}

pub(super) struct RenderMesh {
    pub faces: Geometry,
    pub edges: Geometry,
    pub picking: Arc<picking::Picking>,
}

pub(super) type RenderCache = std::collections::HashMap<usize, (Weak<MeshData>, Arc<RenderMesh>)>;
pub(super) type SceneReply = mpsc::Receiver<Vec<(Arc<MeshData>, PreparedMesh)>>;

// Small scenes can appear immediately. Never pack or index large meshes in a
// window callback, including when an uncached body first becomes visible.
pub(super) const INLINE_PRIMITIVES: usize = 8192;

impl State {
    pub(super) fn cached_render(&self, mesh: &Arc<MeshData>) -> Option<Arc<RenderMesh>> {
        self.render_cache.get(&(Arc::as_ptr(mesh) as usize)).map(|(_, render)| render.clone())
    }

    fn cache_render(&mut self, cx: &mut Cx, mesh: &Arc<MeshData>, prepared: PreparedMesh) -> Arc<RenderMesh> {
        let render = Arc::new(prepared.upload(cx));
        self.render_cache.insert(Arc::as_ptr(mesh) as usize, (Arc::downgrade(mesh), render.clone()));
        render
    }

    pub(super) fn take_scene_buffers(&mut self, cx: &mut Cx) -> bool {
        let Some(reply) = &self.scene_reply else { return false };
        match reply.try_recv() {
            Ok(meshes) => {
                self.scene_reply = None;
                for (mesh, prepared) in meshes {
                    if self.scene_wanted.iter().any(|body| Arc::ptr_eq(&body.mesh, &mesh))
                        && self.cached_render(&mesh).is_none()
                    {
                        self.cache_render(cx, &mesh, prepared);
                    }
                }
                true
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.scene_reply = None;
                false
            }
        }
    }

    pub(super) fn prepare_scene_buffers(&mut self, cx: &mut Cx) {
        let mut missing = Vec::new();
        for mesh in self.scene_wanted.iter().map(|body| &body.mesh) {
            if self.cached_render(mesh).is_none() && !missing.iter().any(|m| Arc::ptr_eq(m, mesh)) {
                missing.push(mesh.clone());
            }
        }
        let primitives: usize = missing.iter().map(|mesh| mesh.indices.len() / 3 + mesh.edges.len()).sum();
        if primitives <= INLINE_PRIMITIVES {
            for mesh in missing {
                self.cache_render(cx, &mesh, PreparedMesh::new(&mesh));
            }
        } else if self.scene_reply.is_none() {
            let (send, reply) = mpsc::channel();
            self.scene_reply = Some(reply);
            self.section_worker.get_or_insert_with(SectionWorker::new).prepare(move || {
                let meshes = missing.into_iter().map(|mesh| {
                    let prepared = PreparedMesh::new(&mesh);
                    (mesh, prepared)
                }).collect();
                if send.send(meshes).is_ok() { SignalToUI::set_ui_signal(); }
            });
        }
    }
}

pub struct PreparedBody {
    mesh: PreparedMesh,
    overlays: Vec<(Part, Buffers, Option<Buffers>)>,
    cut: Option<PreparedCut>,
    hover: Option<PartHit>,
}

impl PreparedBody {
    pub fn needs_worker(triangles: usize, edges: usize) -> bool {
        triangles.saturating_add(edges) > INLINE_PRIMITIVES
    }

    /// Pack the body, its picked highlights and the current cut on the geometry worker.
    pub fn new(body: &SceneBody, picked: impl Iterator<Item = Part>, hover: Option<PartHit>, section: Option<Section>) -> Self {
        let mut ready = Self {
            mesh: PreparedMesh::new(&body.mesh),
            overlays: Vec::new(),
            hover: None,
            cut: None,
        };
        ready.update_picks(body, picked, hover);
        ready.update_cut(body, section);
        ready
    }

    /// Update dynamic highlights without repacking the mesh.
    pub fn update_picks(&mut self, body: &SceneBody, picked: impl Iterator<Item = Part>, hover: Option<PartHit>) {
        let mut seen = std::collections::HashSet::new();
        self.overlays = picked.chain(hover.map(|h| h.part)).filter(|p| seen.insert(*p)).filter_map(|part| {
            let (fill, outline) = parts::part_geometry(&body.mesh, &self.mesh.picking, part)?.buffers(&body.mesh);
            Some((part, fill, outline))
        }).collect();
        self.hover = hover;
    }

    pub fn update_cut(&mut self, body: &SceneBody, section: Option<Section>) {
        self.cut = section.map(|s| PreparedCut::new(body, s));
    }

    pub fn forget_hover(&mut self) {
        self.hover = None;
    }
}

impl SolidViewportRef {
    /// The local point used to keep the highlight under a stationary pointer.
    pub fn hovered_part(&self, id: u64) -> Option<PartHit> {
        let inner = self.borrow()?;
        let s = &inner.state;
        s.hover_hit.filter(|h| s.parts_active() && h.body == id && s.hover_part == Some((id, h.part)))
    }

    /// Schedule CPU preparation on this viewport's section worker.
    pub fn prepare_replacement(&self, prepare: impl FnOnce() + Send + 'static) {
        self.borrow_mut().expect("viewport").state.section_worker
            .get_or_insert_with(SectionWorker::new).prepare(prepare);
    }

    /// Only the newest awaiting replacement for each body needs preparation.
    pub fn prepare_body_replacement(&self, id: u64, generation: u64, prepare: impl FnOnce() + Send + 'static) {
        self.borrow_mut().expect("viewport").state.section_worker
            .get_or_insert_with(SectionWorker::new).prepare_body(id, generation, prepare);
    }

    pub fn cancel_body_replacements(&self) {
        if let Some(inner) = self.borrow() {
            if let Some(worker) = &inner.state.section_worker { worker.cancel_bodies(); }
        }
    }

    /// Report the worker failure once. The next request can start a new worker.
    pub fn take_geometry_worker_failure(&self) -> Option<solid_worker::Exit> {
        let mut inner = self.borrow_mut()?;
        let worker = &mut inner.state.section_worker;
        let reason = worker.as_ref()?.failure()?;
        *worker = None;
        Some(reason)
    }

    /// Install prepared buffers together. The app checks the placement, picks and section before publication.
    pub fn install_replacement(&self, cx: &mut Cx, body: SceneBody, ready: PreparedBody) {
        let Some(mut inner) = self.borrow_mut() else { return };
        let s = &mut inner.state;
        let render = s.cache_render(cx, &body.mesh, ready.mesh);
        let Some(index) = s.shown.iter().position(|old| old.body.id == body.id) else { return };
        let id = body.id;
        s.overlays.retain(|old| old.body_id != id);
        for (part, fill, outline) in ready.overlays {
            s.overlays.push(PartOverlay {
                body_index: index, body_id: id, mesh: body.mesh.clone(), part, picked: true,
                geometry: Some(upload_buffers(cx, fill)), outline: outline.map(|b| upload_buffers(cx, b)), pending: false,
            });
        }
        if s.hover_part.is_some_and(|(old, _)| old == id) {
            s.refresh_hover |= ready.hover.is_none();
            s.hover_hit = ready.hover;
            s.hover_part = ready.hover.map(|h| (id, h.part));
        }
        s.overlays_dirty = true;
        let cut = ready.cut.map(|cut| cut.install(cx, &body));
        s.shown[index] = Shown { body, render };
        if let (Some(cut), Some(section)) = (cut, s.section) {
            if s.shown.iter().filter(|b| b.body.id != id).all(|b|
                s.sections.get(&b.body.id).is_some_and(|c| c.section == section)
            ) {
                s.sections.insert(id, cut);
            } else {
                s.sections.clear();
            }
            // Invalidate replies that still refer to the preview. If another body's cut
            // was still catching up to a drag, finish it against the new scene.
            s.section_scene = s.shown.iter().map(|shown| shown.body.clone()).collect();
            s.center_section(section);
            if s.shown.iter().any(|b| s.sections.get(&b.body.id).is_none_or(|c| c.plane != section.local(&b.body.matrix))) {
                s.queue_section_offset(section);
            }
        }
        inner.area.redraw(cx);
    }
}
