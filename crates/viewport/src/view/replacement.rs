//! Prepared geometry for an atomic display-mesh replacement.
use super::*;
use section::{PreparedCut, SectionWorker};

pub struct PreparedBody {
    faces: Buffers,
    edges: Buffers,
    overlays: Vec<(Part, Buffers, Option<Buffers>)>,
    cut: Option<PreparedCut>,
    hover: Option<PartHit>,
}

impl PreparedBody {
    /// Pack the body, its picked highlights and the current cut on the geometry worker.
    pub fn new(body: &SceneBody, picked: impl Iterator<Item = Part>, hover: Option<PartHit>, section: Option<Section>) -> Self {
        let mut ready = Self {
            faces: face_buffers(&body.mesh),
            edges: line_buffers(&body.mesh.edges),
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
            let (fill, outline) = parts::part_geometry(&body.mesh, part)?.buffers(&body.mesh);
            Some((part, fill, outline))
        }).collect();
        self.hover = hover;
    }

    pub fn update_cut(&mut self, body: &SceneBody, section: Option<Section>) {
        self.cut = section.map(|s| PreparedCut::new(body, s.local(&body.matrix)));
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
    pub fn take_geometry_worker_failure(&self) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        let worker = &mut inner.state.section_worker;
        if !worker.as_ref().is_some_and(SectionWorker::stopped) { return false; }
        *worker = None;
        true
    }

    /// Install prepared buffers together. The app checks the placement, picks and section before publication.
    pub fn install_replacement(&self, cx: &mut Cx, body: SceneBody, ready: PreparedBody) {
        let Some(mut inner) = self.borrow_mut() else { return };
        let s = &mut inner.state;
        let Some(index) = s.shown.iter().position(|old| old.body.id == body.id) else { return };
        let id = body.id;
        s.overlays.retain(|old| old.body_id != id);
        for (part, fill, outline) in ready.overlays {
            s.overlays.push(PartOverlay {
                body_index: index, body_id: id, mesh: body.mesh.clone(), part, picked: true,
                geometry: Some(upload_buffers(cx, fill)), outline: outline.map(|b| upload_buffers(cx, b)),
            });
        }
        if s.hover_part.is_some_and(|(old, _)| old == id) {
            s.refresh_hover |= ready.hover.is_none();
            s.hover_hit = ready.hover;
            s.hover_part = ready.hover.map(|h| (id, h.part));
        }
        s.overlays_dirty = true;
        let cut = ready.cut.map(|cut| cut.install(cx, &body));
        s.shown[index] = Shown { body, faces: upload_buffers(cx, ready.faces), edges: upload_buffers(cx, ready.edges) };
        if let (Some(cut), Some(section)) = (cut, s.section) {
            s.sections.insert(id, cut);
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
