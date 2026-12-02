//! Pick two edges on the revealed input. The worker validates the connected face and both names.
use super::*;
use solid_engine::PickName;

pub(crate) struct EdgeHole {
    pub id: ItemId,
    pub revision: u64,
    pub first: Option<PickedPart>,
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
    }

    pub(crate) fn announce_edge_input(&mut self, cx: &mut Cx) {
        let Some(mode) = self.s.edge_hole.as_mut().filter(|p| !p.ready) else {
            return;
        };
        let Some(source) = self.s.doc.inputs_of(mode.id).first().map(|i| i.id) else {
            self.s.edge_hole = None;
            self.status(cx, "The hole’s input no longer exists.");
            self.document_changed(cx);
            return;
        };
        let Some(body) = self.s.bodies.get(&source).filter(|b| b.current) else {
            if !self.s.root_builds.pending.contains(&source) {
                let reason = self.s.failure_text(source).or_else(|| self.s.root_builds.finalized.contains(&source)
                    .then(|| "The hole’s input could not be built.".to_owned()));
                if let Some(reason) = reason {
                    self.s.edge_hole = None;
                    self.status(cx, &reason);
                    self.document_changed(cx);
                }
            }
            return;
        };
        if body.mesh.exact {
            mode.ready = true;
            self.status(cx, "Pick the first straight edge of the hole face");
        } else if !self.s.root_builds.pending.contains(&source) {
            self.s.edge_hole = None;
            self.status(cx, "Two edge distances need an exact support body");
            self.document_changed(cx);
        }
    }

    pub(crate) fn pick_edge_hole(&mut self, cx: &mut Cx, hit: PickedPart) {
        let Some(mode) = &mut self.s.edge_hole else {
            return;
        };
        let id = mode.id;
        let rev = mode.revision;
        let source = self.s.doc.inputs_of(id)[0];
        if hit.body != source.id || !matches!(hit.part, Part::Edge(_)) {
            self.status(cx, "Pick a straight edge on the input face");
            return;
        }
        let Some(mesh) = self
            .s
            .bodies
            .get(&source.id)
            .filter(|b| b.current && b.mesh.exact)
            .map(|b| b.mesh.clone())
        else {
            self.status(cx, "Two edge distances need an exact support body");
            return;
        };
        if self.edge_reply.is_some() {
            return;
        }
        let Some(first) = mode.first else {
            mode.first = Some(hit);
            self.s.picks = vec![hit];
            self.status(cx, "Pick the second straight edge of the hole face");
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
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .prepare_replacement(move || {
                let solve = || {
                    let grid = solid_engine::HolePlacement::new(&mesh, matrix, at, face.as_ref())
                        .ok_or("The hole face is gone. Use Pick to repair it first.")?;
                    let edge = |p: PickedPart| match p.part {
                        Part::Edge(i) => grid
                            .edge_at(i as usize, p.point)
                            .ok_or("Pick a named straight edge of the input face."),
                        _ => Err("Pick a straight edge of the input face."),
                    };
                    let names = [edge(first)?, edge(hit)?];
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
    fn edge_placement_while_rolled_back_displays_and_requests_the_input_of_the_hole() {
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
        assert!(visible.contains(&stock) && visible.contains(&other) && !visible.contains(&hole),"{visible:?}");
        let job = app.s.next_job().unwrap();
        assert!(job.bodies.iter().any(|(i,_)|*i==stock));
        assert!(app.s.scene_to_publish().is_none());
        let input = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        app.s.accept_body(stock,Ok(input));
        app.announce_edge_input(&mut cx);
        assert_eq!(app.ui.label(&cx,ids!(status)).text(),"Pick the first straight edge of the hole face");
        assert!(app.s.scene_to_publish().unwrap().iter().any(|i|i.id==stock));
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
