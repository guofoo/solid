//! Publish a replacement body, its part identities and its cut in the same UI update.
use super::*;
use parts::ReboundPicks;
use solid_viewport::{math::M34, view::{PartHit, PreparedBody}, Part, Section};
use std::sync::mpsc;

pub(super) struct Mailbox {
    send: mpsc::Sender<Replacement>,
    pub ready: mpsc::Receiver<Replacement>,
}

pub(super) struct PendingHoleFields {
    hole: ItemId,
    source: ItemId,
    pick: Option<PickedPart>,
    revision: u64,
    mesh: Arc<Mesh>,
    // Keep the input identity after publication, including an unavailable face.
    ready: Option<mpsc::Receiver<Option<finish::HoleFace>>>,
}

impl PendingHoleFields {
    fn current(&self, state: &State) -> bool {
        state.props_item == Some(self.hole) && state.doc.revision() == self.revision
            && self.pick == state.hole_repair_face(self.hole)
            && match self.pick {
                Some(p) => state.bodies.get(&p.body).is_some_and(|b| b.current && Arc::ptr_eq(&b.mesh,&self.mesh)),
                None => state.hole_inputs.get(&self.source).is_some_and(|m| Arc::ptr_eq(m,&self.mesh)),
            }
    }
}

struct Request {
    revision: u64,
    final_answer: bool,
    id: ItemId,
    previous: Arc<Mesh>,
    mesh: Arc<Mesh>,
    matrix: M34,
    color: [u8; 3],
    section: Option<Section>,
    picks: Vec<PickedPart>,
    anchors: measurement::Anchors,
    hover: Option<PartHit>,
}

pub(super) struct Replacement {
    revision: u64,
    final_answer: bool,
    previous: Arc<Mesh>,
    mesh: Arc<Mesh>,
    body: SceneBody,
    section: Option<Section>,
    rebound: ReboundPicks,
    measure: measurement::ReboundMeasure,
    buffers: PreparedBody,
    hover: Option<PartHit>,
}

impl Replacement {
    pub(super) fn item_id(&self) -> ItemId { self.body.id }
}

impl Request {
    fn prepare(self) -> Replacement {
        let rebound = ReboundPicks::new(self.picks, &self.previous, &self.mesh);
        let body = SceneBody {
            id: self.id, matrix: self.matrix, color: self.color, mesh: Arc::new(view_mesh(&self.mesh)),
        };
        let measure = measurement::ReboundMeasure::new(self.anchors, &self.previous, &self.mesh, &body.mesh, &self.matrix);
        let hover = self.hover.and_then(|h| parts::rebind(
            PickedPart { body: self.id, part: h.part, point: h.point, normal: h.normal }, &self.previous, &self.mesh)
            .map(|hit| PartHit { part: hit.part, point: hit.point, normal: hit.normal, ..h }));
        let buffers = PreparedBody::new(&body, rebound.after.iter().flatten().map(|p| p.part), hover, self.section);
        Replacement { revision: self.revision, final_answer: self.final_answer, previous: self.previous, mesh: self.mesh, body, section: self.section, rebound, measure, buffers, hover: self.hover }
    }
}

impl State {
    fn hole_repair_face(&self, hole: ItemId) -> Option<PickedPart> {
        let [pick] = self.picks.as_slice() else { return None };
        (self.repair_view == Some(hole) && self.repair_input() == Some(pick.body)
            && matches!(pick.part,Part::Face(_))).then_some(*pick)
    }

    pub(super) fn install_body(&mut self, id: ItemId, mesh: Arc<Mesh>, view: Arc<MeshData>, rebound: Option<ReboundPicks>, measure: Option<measurement::ReboundMeasure>) -> Option<String> {
        let picks = if let Some(rebound) = rebound { rebound.apply(self, id) } else {
            self.picks.retain(|p| p.body != id);
            None
        };
        self.remember_hole_entries(&mesh);
        self.bodies.insert(id, BuiltBody { current: true, mesh, view });
        self.record_body_status(id);
        match (picks, measure.and_then(|m| m.apply(self, id))) {
            (Some(a), Some(b)) => Some(format!("{a}. {b}")),
            (a, b) => a.or(b),
        }
    }
}

impl App {
    pub(super) fn queue_missing_hole_fields(&mut self, cx: &Cx) {
        if !self.s.headings.is_empty() { self.pending_hole_fields = None; self.s.shown_hole_face = None; return; }
        if self.pending_hole_fields.as_ref().is_some_and(|p| p.current(&self.s)) { return; }
        self.pending_hole_fields = None;
        self.s.shown_hole_face = None;
        let Some(item) = self.s.props_item.and_then(|id| self.s.doc.item(id)) else { return };
        let solid_model::Kind::Hole { source, at, .. } = item.kind else { return };
        let pick = self.s.hole_repair_face(item.id);
        let (mesh, matrix) = if let Some(p) = pick {
            let Some(body) = self.s.bodies.get(&p.body).filter(|b| b.current) else { return };
            if !body.mesh.exact && self.s.root_builds.pending.contains(&p.body) { return; }
            let input = self.s.doc.item(source).unwrap();
            let matrix = if p.body == item.id { solid_engine::placement_matrix([0.;3],[0.;3]) }
                else { solid_engine::placement_matrix(input.position,input.rotation) };
            (&body.mesh,matrix)
        } else {
            let Some(mesh) = self.s.hole_inputs.get(&source) else { return };
            if !mesh.exact && !item.pick_names.is_empty() && self.s.nested_builds.pending.contains(&source) { return; }
            let Some(parent) = self.s.doc.item(source) else { return };
            (mesh,solid_engine::placement_matrix(parent.position, parent.rotation))
        };
        let (send, ready) = mpsc::channel();
        self.pending_hole_fields = Some(PendingHoleFields {
            hole: item.id, pick, revision: self.s.doc.revision(), source, mesh: mesh.clone(), ready: Some(ready),
        });
        let (at, name) = if pick.is_some() {
            self.s.hole_repair_place(item.id, at)
        } else {
            (at, item.pick_names.first().cloned().flatten())
        };
        let mesh = mesh.clone();
        self.ui.solid_viewport(cx, ids!(viewport)).prepare_replacement(move || {
            let face = match pick {
                Some(PickedPart {part:Part::Face(i),point,..}) =>
                    solid_engine::HolePlacement::on_piece(&mesh,matrix,i as usize,point,at,name.as_ref()).map(finish::HoleFace),
                _ => finish::HoleFace::from_input(&mesh,matrix,at,name.as_ref()),
            };
            if send.send(face).is_ok() { SignalToUI::set_ui_signal(); }
        });
    }

    pub(super) fn take_hole_fields(&mut self) -> Option<(ItemId, Option<finish::HoleFace>)> {
        let p = self.pending_hole_fields.as_mut()?;
        let face = p.ready.as_ref()?.try_recv().ok()?;
        p.ready = None;
        p.current(&self.s).then_some((p.hole, face))
    }

    pub(super) fn queue_replacement(&mut self, cx: &Cx, id: ItemId, mesh: Arc<Mesh>, final_answer: bool) {
        let Some(item) = self.s.doc.item(id) else { return };
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let request = Request {
            revision: self.s.root_builds.revision, id, final_answer,
            previous: self.s.bodies[&id].mesh.clone(), mesh,
            matrix: self.s.scene_matrix(item), color: item.color,
            hover: viewport.hovered_part(id), anchors: self.s.measurement.anchors(id),
            section: self.s.view_section(), picks: self.s.picks.iter().copied().filter(|p| p.body == id).collect(),
        };
        let mailbox = self.replacements.get_or_insert_with(|| {
            let (send, ready) = mpsc::channel();
            Mailbox { send, ready }
        });
        let send = mailbox.send.clone();
        viewport.prepare_replacement(move || {
            if send.send(request.prepare()).is_ok() { SignalToUI::set_ui_signal(); }
        });
    }

    pub(super) fn publish_replacement(&mut self, cx: &mut Cx, ready: Replacement, notices: &mut Vec<String>) -> bool {
        let id = ready.body.id;
        if ready.revision != self.s.root_builds.revision { return false; }
        let Some(displayed) = self.s.bodies.get(&id) else { return false };
        if !Arc::ptr_eq(&ready.previous, &displayed.mesh) {
            // The edit preview may have published while the final answer was being prepared.
            if ready.final_answer && !self.s.root_builds.finalized.contains(&id) {
                self.queue_replacement(cx, id, ready.mesh, true);
            }
            return false;
        }
        if !ready.final_answer && self.s.root_builds.finalized.contains(&id) { return false; }
        let Some(item) = self.s.doc.item(id) else { return false };
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        if viewport.hovered_part(id) != ready.hover
            || self.s.scene_matrix(item) != ready.body.matrix
            || self.s.measurement.anchors(id) != ready.measure.before
            || self.s.view_section() != ready.section
            || !self.s.picks.iter().filter(|p| p.body == id).eq(&ready.rebound.before) {
            self.queue_replacement(cx, id, ready.mesh, ready.final_answer);
            return false;
        }
        let mut body = ready.body;
        body.color = item.color;
        notices.extend(self.s.install_body(id, ready.mesh, body.mesh.clone(), Some(ready.rebound), Some(ready.measure)));
        viewport.install_replacement(cx, body, ready.buffers);
        if ready.final_answer { self.s.root_builds.finish(id); }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Engine;
    use solid_viewport::Part;

    #[test]
    fn replacement_follows_the_named_short_edge_and_reports_a_different_owner_at_the_same_point() {
        let mut engine = MeshEngine::new();
        let mut build = |width, owner| engine.build(&solid_engine::Solid::Box {
            size: [width, 10., 40.],
        }.tagged(solid_engine::NodeTag::new(owner, "Plate"))).unwrap();
        let before = build(60., 1);
        let point = [30., 5., 0.];
        let part = Part::Edge(before.edge_at(point).unwrap());
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        app.s.accept_body(id, Ok(before));
        app.s.pick_part(Some(PickedPart { body: id, part, point, normal: [0.; 3] }), false);
        let revision = app.s.doc.revision();
        let saved = app.s.doc.to_json();
        let mut notices = Vec::new();
        for owner in [1, 2] {
            let mesh = build(200., owner);
            app.queue_replacement(&cx, id, mesh, true);
            let ready = app.replacements.as_ref().unwrap().ready
                .recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            assert!(app.publish_replacement(&mut cx, ready, &mut notices));
            if owner == 1 {
                assert!(notices.is_empty(), "{notices:?}");
                let mesh = &app.s.bodies[&id].mesh;
                assert_eq!(app.s.picks[0].part, Part::Edge(mesh.edge_at([100., 5., 0.]).unwrap()));
            }
        }
        assert!(app.s.picks.is_empty());
        assert_eq!(notices, ["The updated body no longer contains a picked part. Pick it again"]);
        assert_eq!(app.s.doc.revision(), revision);
        assert_eq!(app.s.doc.to_json(), saved);
        assert!(app.s.doc.undo());
        assert!(app.s.doc.items().is_empty());
    }

    #[test]
    fn a_replacement_uses_the_picks_and_section_that_are_current_at_publication() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        let solid = app.s.doc.solid_of(id).unwrap();
        let preview = MeshEngine::mesh_only().build(&solid).unwrap();
        let exact = MeshEngine::new().build(&solid).unwrap();
        app.s.accept_body(id, Ok(preview.clone()));
        app.show_scene(&mut cx);
        app.toggle_section(&mut cx);
        app.queue_replacement(&cx, id, exact.clone(), true);
        let receive = |app: &App| app.replacements.as_ref().unwrap().ready
            .recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let original = receive(&app);
        let point = preview.edge_info[0].middle;
        app.s.pick_part(Some(PickedPart { body: id, part: Part::Edge(0), point, normal: [0.; 3] }), false);
        app.move_section(&mut cx, 1.);
        let mut notices = Vec::new();
        assert!(!app.publish_replacement(&mut cx, original, &mut notices));
        assert!(Arc::ptr_eq(&preview, &app.s.bodies[&id].mesh));
        let retry = receive(&app);
        assert_eq!(retry.section, app.s.view_section());
        assert!(app.publish_replacement(&mut cx, retry, &mut notices));
        assert!(Arc::ptr_eq(&exact, &app.s.bodies[&id].mesh));
        assert_eq!(app.s.picks[0].part, Part::Edge(exact.edge_at(point).unwrap()));
        assert!(notices.is_empty());
    }
}

#[cfg(test)]
#[test]
fn an_already_validated_body_keeps_its_mesh_when_a_duplicate_preview_arrives() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    let solid = app.s.doc.solid_of(id).unwrap();
    let validated = MeshEngine::mesh_only().build(&solid).unwrap();
    app.s.accept_body(id, Ok(validated.clone()));
    let (send, preview) = mpsc::channel();
    app.s.worker = Some(DisplayWorker::new(move || { let _ = send.send(()); }));
    app.document_changed(&mut cx);
    preview.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    app.take_built(&mut cx);
    assert!(Arc::ptr_eq(&validated, &app.s.bodies[&id].mesh), "identical recipe's preview replaced the validated body");
}
