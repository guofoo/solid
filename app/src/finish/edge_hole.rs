//! Pick two edges on the revealed input. The worker validates the connected face and both names.
use super::*;
use solid_engine::PickName;

pub(crate) struct EdgeHole {
    pub id: ItemId,
    pub revision: u64,
    pub first: Option<PickedPart>,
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
        } else if let Some(values) = self.s.doc.hole_edge_distances(id) {
            let picks = &self.s.doc.item(id).unwrap().pick_names;
            match self
                .s
                .shown_hole_face
                .as_ref()
                .ok_or("Wait for the hole face to finish building.".into())
                .and_then(|f| f.0.at_edge_distances(picks, values).map_err(|e| e.message))
            {
                Ok((at, mut names)) => {
                    names.truncate(1);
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
            });
            self.s.picks.clear();
            self.s.tool = Tool::Select;
            "Pick the first straight edge of the hole face".into()
        };
        self.status(cx, &message);
        self.document_changed(cx);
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
                    let edge = |p: PickedPart| match p.part {
                        Part::Edge(i) => mesh
                            .edge_name_at(i as usize, p.point)
                            .ok_or("Pick a named straight edge of the input face."),
                        _ => Err("Pick a straight edge of the input face."),
                    };
                    let names = [edge(first)?, edge(hit)?];
                    let grid = solid_engine::HolePlacement::new(&mesh, matrix, at, face.as_ref())
                        .ok_or("The hole face is gone. Use Pick to repair it first.")?;
                    grid.from_edges(&names).map_err(|e| e.message)
                };
                if send.send(solve()).is_ok() {
                    SignalToUI::set_ui_signal();
                }
            });
        self.status(cx, "Checking the two hole edges");
    }

    pub(crate) fn take_edge_hole(&mut self, cx: &mut Cx) {
        let Some(job) = &self.edge_reply else { return };
        let id = job.id;
        if !self.s.edge_hole.as_ref().is_some_and(|p| {
            p.id == id
                && p.revision == job.revision
                && self.s.selection == [id]
                && self.s.doc.revision() == job.revision
        }) {
            self.edge_reply = None;
            return;
        }
        let Ok(result) = job.ready.try_recv() else {
            return;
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
        self.command_notice = Some((self.s.doc.revision(), msg));
        self.document_changed(cx);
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
