//! Pick two edges on the revealed input. The worker validates the connected face and both names.
use super::*;
use solid_engine::PickName;

pub(crate) struct EdgeHole {
    pub id: ItemId,
    pub revision: u64,
    /// The first edge as picked, and its place in the frame of the hole's input.
    pub first: Option<(PickedPart, P3)>,
    ready: bool,
}
type Placement = (FacePick, Vec<Option<PickName>>);
pub(crate) struct EdgeReply {
    id: ItemId,
    revision: u64,
    ready: std::sync::mpsc::Receiver<Result<Placement, String>>,
}

impl App {
    pub(crate) fn toggle_edge_hole(&mut self, cx: &mut Cx) {
        if self.s.edge_hole.is_none() { self.end_visit(cx); }
        let Some((id, false)) = self.s.properties_row() else { return };
        if self.s.doc.hole_sketch(id).is_some() {
            self.status(cx, "This Hole drills at the points of its sketch. Press Edit points to dimension them");
            return;
        }
        let message = if self.s.edge_hole.take().is_some() {
            self.edge_reply = None;
            "Edge picks cancelled".into()
        } else if self.s.doc.hole_edge_distances(id).is_some() {
            let item = self.s.doc.item(id).unwrap();
            let solid_model::Kind::Hole { at, .. } = item.kind else {
                return;
            };
            let last = self.s.last_hole_entry(id, at);
            let picks = &item.pick_names;
            match self
                .s
                .shown_hole_face
                .as_ref()
                .ok_or("Wait for the hole face to finish building.".into())
                .and_then(|f| f.0.without_edge_distances(picks, last).map_err(|e| e.message))
            {
                Ok((at, names)) => {
                    self.s.store_edge_hole(id, at, names);
                    "Hole placed by X and Y at its current centre".into()
                }
                Err(e) => e,
            }
        } else {
            self.s.visit_for_row(id, false);
            self.s.edge_hole = Some(EdgeHole {
                id,
                revision: self.s.doc.revision(),
                first: None,
                ready: false,
            });
            self.s.set_tool_parts(Vec::new());
            self.s.tool = Tool::Select;
            "Checking the hole’s input edges".into()
        };
        self.status(cx, &message);
        self.document_changed(cx);
        // The input is built for the hole's own fields and stays out of the view (F11): it
        // may be ready already, with no build left to announce it.
        self.announce_edge_input(cx);
    }

    pub(crate) fn announce_edge_input(&mut self, cx: &mut Cx) {
        let Some(mode) = self.s.edge_hole.as_ref().filter(|p| !p.ready) else {
            return;
        };
        let Some(source) = self.s.doc.inputs_of(mode.id).first().map(|i| i.id) else {
            self.s.edge_hole = None;
            self.status(cx, "The hole’s input no longer exists.");
            self.document_changed(cx);
            return;
        };
        let Some(mesh) = self.s.edge_hole_input(source) else {
            if let Some(reason) = self.s.missing_input_notice(source).filter(|_| !self.s.hole_inputs.contains_key(&source)) {
                self.s.edge_hole = None;
                self.status(cx, &reason);
                self.document_changed(cx);
            }
            return;
        };
        if mesh.has_reference_geometry() {
            self.s.edge_hole.as_mut().unwrap().ready = true;
            self.status(cx, "Pick the first straight edge for the hole: any edge of the part parallel to its face");
        } else if !self.s.root_builds.pending.contains(&source) && !self.s.nested_builds.pending.contains(&source) {
            self.s.edge_hole = None;
            self.status(cx, "Two edge distances need an exact support body");
            self.document_changed(cx);
        }
    }

    pub(crate) fn pick_edge_hole(&mut self, cx: &mut Cx, hit: PickedPart) {
        let Some(mode) = &self.s.edge_hole else {
            return;
        };
        let id = mode.id;
        let rev = mode.revision;
        let source = self.s.doc.inputs_of(id)[0].clone();
        if !matches!(hit.part, Part::Edge(_)) || self.s.doc.part_of(hit.body) != self.s.doc.part_of(id) {
            self.status(cx, "Pick a straight edge of the part");
            return;
        };
        let Some(mesh) = self.s.edge_hole_input(source.id).filter(|m| m.has_reference_geometry()) else {
            self.status(cx, "Two edge distances need an exact support body");
            return;
        };
        // The part is drawn with the hole in it (F11). An edge picked there is found on the
        // hole's input at the same place in the world: the input is exact and named even
        // while the part drawn is still a preview.
        let world = |id| self.s.doc.world_matrix(id);
        let picked = solid_viewport::math::to_local_point(&world(source.id), solid_viewport::math::apply(&world(hit.body), hit.point));
        if self.edge_reply.is_some() {
            return;
        }
        let Some((first, first_at)) = self.s.edge_hole.as_ref().and_then(|m| m.first) else {
            self.s.edge_hole.as_mut().unwrap().first = Some((hit, picked));
            self.s.set_tool_parts(vec![hit]);
            let words = self.s.part_words(&hit).unwrap_or_else(|_| "the edge".into());
            self.s.record_surface(hit, words.clone());
            self.status(cx, &format!("Picked: {words}. Pick the second straight edge for the hole"));
            self.document_changed(cx);
            return;
        };
        let item = self.s.doc.item(id).unwrap();
        let solid_model::Kind::Hole { at, .. } = item.kind else {
            return;
        };
        let matrix = placement_matrix(source.position, source.rotation);
        let face = item.pick_names.first().cloned().flatten();
        let (send, ready) = std::sync::mpsc::channel();
        self.edge_reply = Some(EdgeReply { id, revision: rev, ready });
        self.s.set_tool_parts(vec![first, hit]);
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .prepare_replacement(move || {
                let solve = || {
                    let grid = solid_engine::HolePlacement::new(&mesh, matrix, at, face.as_ref())
                        .ok_or("The hole face is gone. Use Pick to repair it first.")?;
                    let edge = |at: P3| match mesh.edge_at(at) {
                        Some(i) => grid.edge_at(i as usize, at).map_err(|e| e.message),
                        None => Err("Pick a straight edge of the part.".to_owned()),
                    };
                    let names = [edge(first_at)?, edge(picked)?];
                    grid.from_edges(&names).map_err(|e| e.message)
                };
                if send.send(solve()).is_ok() {
                    SignalToUI::set_ui_signal();
                }
            });
        let words = self.s.part_words(&hit).unwrap_or_else(|_| "the edge".into());
        self.s.record_surface(hit, words.clone());
        self.refresh_selection_panels(cx);
        self.status(cx, &format!("Picked: {words}. Checking the two hole edges"));
    }

    pub(crate) fn take_edge_hole(&mut self, cx: &mut Cx) -> bool {
        use std::sync::mpsc::TryRecvError;
        let Some(job) = &self.edge_reply else { return false };
        let id = job.id;
        if !self.s.edge_hole.as_ref().is_some_and(|p| {
            p.id == id
                && p.revision == job.revision
                && self.s.inputs().rows() == [id]
                && self.s.doc.revision() == job.revision
        }) {
            self.edge_reply = None;
            return false;
        }
        let (result, worker_stopped) = match job.ready.try_recv() {
            Ok(result) => (result, false),
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => (
                Err("The geometry worker stopped before checking the two hole edges.".into()), true,
            ),
        };
        self.edge_reply = None;
        let msg = match result {
            Ok((at, names)) => {
                self.s.edge_hole = None;
                self.s.set_tool_parts(Vec::new());
                self.s.store_edge_hole(id, at, names);
                "Hole placed by its distances from two edges".to_owned()
            }
            Err(msg) => {
                self.s.edge_hole.as_mut().unwrap().first = None;
                self.s.set_tool_parts(Vec::new());
                format!("{msg} Pick the first edge again.")
            }
        };
        self.status(cx, &msg);
        self.document_changed(cx);
        worker_stopped
    }
}
impl State {
    /// The hole's input as the edges are resolved on it: the named input the hole's
    /// fields use, or the input itself when it is built.
    pub(crate) fn edge_hole_input(&self, source: ItemId) -> Option<Arc<Mesh>> {
        self.hole_inputs.get(&source).cloned()
            .or_else(|| self.bodies.get(&source).filter(|b| b.current).map(|b| b.mesh.clone()))
    }

    fn store_edge_hole(&mut self, id: ItemId, at: FacePick, names: Vec<Option<PickName>>) {
        self.doc.begin_group();
        self.doc.set_hole_pick(id, at);
        self.doc.set_pick_names(id, names);
        self.doc.end_group();
        self.hole_draft = None;
    }
}

#[cfg(test)]
mod tests;
