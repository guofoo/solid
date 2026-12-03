//! Pick two edges on the revealed input. The worker validates the connected face and both names.
use super::*;
use solid_engine::PickName;

pub(crate) struct EdgeHole {
    pub id: ItemId,
    pub revision: u64,
    /// The first edge, and its name when it was picked on another build than the input.
    pub first: Option<(PickedPart, Option<PickName>)>,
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
        let Some(id) = self.s.props_item else { return };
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
            self.s.edge_hole = Some(EdgeHole {
                id,
                revision: self.s.doc.revision(),
                first: None,
                ready: false,
            });
            self.s.picks.clear();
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
        let Part::Edge(index) = hit.part else {
            self.status(cx, "Pick a straight edge of the part");
            return;
        };
        let Some(mesh) = self.s.edge_hole_input(source.id).filter(|m| m.has_reference_geometry()) else {
            self.status(cx, "Two edge distances need an exact support body");
            return;
        };
        // The part is drawn with the hole in it (F11). An edge picked there is known by its
        // name; one picked on the input itself by its place.
        let picked = if hit.body == source.id && self.s.bodies.get(&hit.body).is_some_and(|b| Arc::ptr_eq(&b.mesh, &mesh)) {
            None
        } else {
            match self.s.bodies.get(&hit.body).filter(|b| b.current).and_then(|b| b.mesh.edge_name_at(index as usize, hit.point)) {
                Some(name) => Some(name),
                None => {
                    self.status(cx, "Pick a named straight edge of the part. Wait for the part to finish building");
                    return;
                }
            }
        };
        if self.edge_reply.is_some() {
            return;
        }
        let Some((first, first_name)) = self.s.edge_hole.as_ref().and_then(|m| m.first.clone()) else {
            self.s.edge_hole.as_mut().unwrap().first = Some((hit, picked));
            self.s.picks = vec![hit];
            self.status(cx, "Pick the second straight edge for the hole");
            self.show_scene(cx);
            return;
        };
        let item = self.s.doc.item(id).unwrap();
        let solid_model::Kind::Hole { at, .. } = item.kind else {
            return;
        };
        let matrix = placement_matrix(source.position, source.rotation);
        let face = item.pick_names.first().cloned().flatten();
        let (send, ready) = std::sync::mpsc::channel();
        self.edge_reply = Some(EdgeReply {
            id,
            revision: rev,
            ready,
        });
        self.s.picks = vec![first, hit];
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .prepare_replacement(move || {
                let solve = || {
                    let grid = solid_engine::HolePlacement::new(&mesh, matrix, at, face.as_ref())
                        .ok_or("The hole face is gone. Use Pick to repair it first.")?;
                    let edge = |p: PickedPart, name: Option<PickName>| match (p.part, name) {
                        (_, Some(name)) => grid.edge_named(&name).map_err(|e| e.message),
                        (Part::Edge(i), None) => grid.edge_at(i as usize, p.point).map_err(|e| e.message),
                        _ => Err("Pick a straight edge of the part.".to_owned()),
                    };
                    let names = [edge(first, first_name)?, edge(hit, picked)?];
                    grid.from_edges(&names).map_err(|e| e.message)
                };
                if send.send(solve()).is_ok() {
                    SignalToUI::set_ui_signal();
                }
            });
        self.status(cx, "Checking the two hole edges");
    }

    pub(crate) fn take_edge_hole(&mut self, cx: &mut Cx) -> bool {
        use std::sync::mpsc::TryRecvError;
        let Some(job) = &self.edge_reply else { return false };
        let id = job.id;
        if !self.s.edge_hole.as_ref().is_some_and(|p| {
            p.id == id
                && p.revision == job.revision
                && self.s.selection == [id]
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
                self.s.picks.clear();
                self.s.store_edge_hole(id, at, names);
                "Hole placed by its distances from two edges".to_owned()
            }
            Err(msg) => {
                self.s.edge_hole.as_mut().unwrap().first = None;
                self.s.picks.clear();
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
mod rollback_tests {
    use solid_engine::Engine;
    use super::*;

    #[test]
    fn edge_placement_while_rolled_back_draws_the_hole_and_resolves_edges_on_its_input() {
        // F11: while its edges are picked the hole is drawn where it is now, not its input alone.
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Box);
        let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
        let hole = app.s.doc.hole(stock,4.,Some(3.),at).unwrap();
        let above = app.s.doc.shell(hole,1.,None).unwrap();
        let other = app.s.doc.add(ShapeKind::Sphere);
        app.s.selection=vec![above];
        app.s.roll_back();
        assert_eq!(app.s.rollback_body(),Some(hole));
        app.s.selection=vec![hole];
        app.s.props_item=Some(hole);
        app.s.edge_hole=Some(EdgeHole { id:hole,revision:app.s.doc.revision(), first:None, ready:false });
        let visible: Vec<_> = app.s.displayed_items().iter().map(|i|i.id).collect();
        assert!(visible.contains(&hole) && visible.contains(&other) && !visible.contains(&stock),"{visible:?}");
        let input = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        app.s.hole_inputs.insert(stock, input);
        app.announce_edge_input(&mut cx);
        assert_eq!(app.ui.label(&cx,ids!(status)).text(),"Pick the first straight edge for the hole: any edge of the part parallel to its face");
        app.s.edge_hole=None;
        assert!(app.s.displayed_items().iter().any(|i|i.id==hole));
    }

    #[test]
    fn a_failed_input_ends_two_edge_placement_with_its_build_reason() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Box);
        let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
        let hole = app.s.doc.hole(stock,4.,None,at).unwrap();
        app.s.selection=vec![hole];
        app.s.edge_hole=Some(EdgeHole {id:hole,revision:app.s.doc.revision(),first:None,ready:false});
        app.s.failures.insert(stock,solid_engine::BuildError::new("The supporting face is gone."));
        app.s.root_builds.finish(stock);
        app.announce_edge_input(&mut cx);
        assert!(app.s.edge_hole.is_none());
        assert!(app.ui.label(&cx,ids!(status)).text().contains("supporting face is gone"));
    }

}
