//! Publish a replacement body, its part identities and its cut in the same UI update.
use super::*;
use parts::ReboundPicks;
use solid_viewport::{math::M34, view::{PartHit, PreparedBody}, Part, Section};
use std::sync::mpsc;

pub(super) struct Mailbox {
    send: mpsc::Sender<Replacement>,
    pub ready: mpsc::Receiver<Replacement>,
    generation: u64,
    targets: HashMap<ItemId, Target>,
}

struct Target {
    revision: u64,
    generation: u64,
    final_answer: bool,
    frame_on_open: bool,
    mesh: Arc<Mesh>,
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
    generation: u64,
    revision: u64,
    final_answer: bool,
    id: ItemId,
    previous: Option<Arc<Mesh>>,
    mesh: Arc<Mesh>,
    matrix: M34,
    color: [u8; 3],
    section: Option<Section>,
    previous_hits: Vec<PickedPart>,
    anchors: measurement::Anchors,
    hover: Option<PartHit>,
}

pub(super) struct Replacement {
    generation: u64,
    revision: u64,
    final_answer: bool,
    previous: Option<Arc<Mesh>>,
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

fn same_mesh(a: Option<&Arc<Mesh>>, b: Option<&Arc<Mesh>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

impl Request {
    fn prepare(self, prior: Option<Replacement>) -> Replacement {
        let previous = self.previous.as_ref().unwrap_or(&self.mesh);
        let hover = || self.hover.and_then(|h| parts::rebind(
            PickedPart { body: self.id, part: h.part, point: h.point, normal: h.normal }, previous, &self.mesh)
            .map(|hit| PartHit { part: hit.part, point: hit.point, normal: hit.normal, ..h }));
        let (body, rebound, measure, buffers) = if let Some(mut old) = prior {
            let same_input = same_mesh(old.previous.as_ref(), self.previous.as_ref());
            let moved = self.matrix != old.body.matrix;
            old.body.matrix = self.matrix;
            if !same_input || self.previous_hits != old.rebound.before || self.hover != old.hover {
                if !same_input || self.previous_hits != old.rebound.before {
                    old.rebound = ReboundPicks::new(self.previous_hits, previous, &self.mesh);
                }
                old.buffers.update_picks(&old.body, old.rebound.after.iter().flatten().map(|p| p.part), hover());
            }
            if !same_input || moved || self.anchors != old.measure.before {
                old.measure = measurement::ReboundMeasure::new(self.anchors, previous, &self.mesh, &old.body.mesh, &self.matrix);
            }
            if moved || self.section != old.section {
                old.buffers.update_cut(&old.body, self.section);
            }
            (old.body, old.rebound, old.measure, old.buffers)
        } else {
            let rebound = ReboundPicks::new(self.previous_hits, previous, &self.mesh);
            let body = SceneBody {
                id: self.id, matrix: self.matrix, color: self.color, mesh: Arc::new(view_mesh(&self.mesh)),
            };
            let measure = measurement::ReboundMeasure::new(self.anchors, previous, &self.mesh, &body.mesh, &self.matrix);
            let buffers = PreparedBody::new(&body, rebound.after.iter().flatten().map(|p| p.part), hover(), self.section);
            (body, rebound, measure, buffers)
        };
        Replacement { generation: self.generation, revision: self.revision, final_answer: self.final_answer, previous: self.previous, mesh: self.mesh, body, section: self.section, rebound, measure, buffers, hover: self.hover }
    }
}

impl State {
    fn hole_repair_face(&self, hole: ItemId) -> Option<PickedPart> {
        let [pick] = self.inputs().parts() else { return None };
        (self.repair_view == Some(hole) && self.repair_input() == Some(pick.body)
            && matches!(pick.part,Part::Face(_))).then_some(*pick)
    }

    pub(super) fn install_body(&mut self, id: ItemId, mesh: Arc<Mesh>, view: Arc<MeshData>, rebound: Option<ReboundPicks>, measure: Option<measurement::ReboundMeasure>) -> Option<String> {
        let picks = if let Some(rebound) = rebound { rebound.apply(self, id) } else {
            self.inputs_mut().parts_mut().retain(|p| p.body != id);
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
        if !self.s.inputs().heading_ids().is_empty() { self.pending_hole_fields = None; self.s.shown_hole_face = None; return; }
        if self.pending_hole_fields.as_ref().is_some_and(|p| p.current(&self.s)) { return; }
        self.pending_hole_fields = None;
        self.s.shown_hole_face = None;
        let Some(item) = self.s.props_item.and_then(|id| self.s.doc.item(id)) else { return };
        let solid_model::Kind::Hole { source, at, sketch: None, radial: None, .. } = item.kind else { return };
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

    pub(super) fn hole_coordinate_pending(&self, owner: ItemId, field: Field) -> bool {
        if !matches!(field, Field::Size(2 | 3)) { return false; }
        if self.s.doc.cylinder_hole(owner).is_some() {
            return self.s.cylinder_hole_guide(owner).is_none() && self.s.doc.inputs_of(owner).first()
                .is_some_and(|input| self.s.nested_builds.pending.contains(&input.id))
                && !self.s.nested_worker.as_ref().is_some_and(DisplayWorker::stopped);
        }
        self.s.shown_hole_face.is_none() && self.pending_hole_fields.as_ref().is_some_and(|p|
            p.hole == owner && p.ready.is_some() && p.current(&self.s))
    }

    pub(super) fn take_hole_fields(&mut self) -> Option<(ItemId, Result<Option<finish::HoleFace>, mpsc::RecvError>)> {
        let p = self.pending_hole_fields.as_mut()?;
        let result = match p.ready.as_ref()?.try_recv() {
            Ok(face) => Ok(face),
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Err(mpsc::RecvError),
        };
        p.ready = None;
        p.current(&self.s).then_some((p.hole, result))
    }

    pub(super) fn fail_unprepared_replacements(&mut self, reason: &str) -> bool {
        let Some(mailbox) = &mut self.replacements else { return false };
        let mut changed = false;
        for (id, target) in mailbox.targets.drain() {
            if target.revision != self.s.root_builds.revision || !target.final_answer { continue; }
            self.s.root_builds.finish(id);
            self.s.record_failure(id, solid_engine::BuildError::new(reason));
            changed = true;
        }
        changed
    }

    pub(super) fn cancel_replacements(&mut self, cx: &Cx) {
        if let Some(mailbox) = &mut self.replacements {
            mailbox.targets.clear();
            self.ui.solid_viewport(cx, ids!(viewport)).cancel_body_replacements();
        }
    }

    pub(super) fn queue_replacement(&mut self, cx: &Cx, id: ItemId, mesh: Arc<Mesh>, final_answer: bool) {
        let mailbox = self.replacements.get_or_insert_with(|| {
            let (send, ready) = mpsc::channel();
            Mailbox { send, ready, generation: 0, targets: HashMap::new() }
        });
        let revision = self.s.root_builds.revision;
        if mailbox.targets.get(&id).is_some_and(|target| target.revision == revision
            && (target.final_answer && !final_answer
                || target.final_answer == final_answer && Arc::ptr_eq(&target.mesh, &mesh))) { return; }
        mailbox.generation += 1;
        let generation = mailbox.generation;
        // A smaller root may consume the first Fit while this mesh is being packed.
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let frame_on_open = mailbox.targets.get(&id).is_some_and(|target| target.revision == revision && target.frame_on_open)
            || !self.s.bodies.contains_key(&id) && viewport.awaiting_open_fit();
        mailbox.targets.insert(id, Target { revision, generation, final_answer, frame_on_open, mesh: mesh.clone() });
        self.prepare_replacement(cx, id, mesh, final_answer, generation, None);
    }

    fn prepare_replacement(&self, cx: &Cx, id: ItemId, mesh: Arc<Mesh>, final_answer: bool, generation: u64, prior: Option<Replacement>) {
        let Some(item) = self.s.doc.item(id) else { return };
        let previous = self.s.bodies.get(&id).map(|displayed| displayed.mesh.clone());
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let request = Request {
            generation, revision: self.s.root_builds.revision, id, final_answer,
            previous, mesh,
            matrix: self.s.scene_matrix(item), color: item.color,
            hover: viewport.hovered_part(id), anchors: self.s.measurement.anchors(id),
            section: self.s.view_section(), previous_hits: self.s.inputs().parts().iter().copied().filter(|p| p.body == id).collect(),
        };
        let send = self.replacements.as_ref().unwrap().send.clone();
        viewport.prepare_body_replacement(id, generation, move || {
            if send.send(request.prepare(prior)).is_ok() { SignalToUI::set_ui_signal(); }
        });
    }

    pub(super) fn publish_replacement(&mut self, cx: &mut Cx, mut ready: Replacement, notices: &mut Vec<String>) -> bool {
        let id = ready.body.id;
        if ready.revision != self.s.root_builds.revision { return false; }
        let Some(mailbox) = &mut self.replacements else { return false };
        let Some(target) = mailbox.targets.get(&id).filter(|target| target.generation == ready.generation) else { return false };
        let frame_on_open = target.frame_on_open;
        let displayed = self.s.bodies.get(&id).map(|body| &body.mesh);
        let same_input = same_mesh(ready.previous.as_ref(), displayed);
        if !ready.final_answer && (self.s.root_builds.finalized.contains(&id) || !same_input) {
            mailbox.targets.remove(&id);
            return false;
        }
        let Some(item) = self.s.doc.item(id) else { return false };
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        if !same_input
            || self.s.scene_matrix(item) != ready.body.matrix
            || self.s.measurement.anchors(id) != ready.measure.before
            || self.s.view_section() != ready.section
            || !self.s.inputs().parts().iter().filter(|p| p.body == id).eq(&ready.rebound.before) {
            self.prepare_replacement(cx, id, ready.mesh.clone(), ready.final_answer, ready.generation, Some(ready));
            return false;
        }
        mailbox.targets.remove(&id);
        // A moving pointer is never a reason to redo a body's preparation.
        if viewport.hovered_part(id) != ready.hover { ready.buffers.forget_hover(); }
        let mut body = ready.body;
        body.color = item.color;
        notices.extend(self.s.install_body(id, ready.mesh, body.mesh.clone(), Some(ready.rebound), Some(ready.measure)));
        viewport.install_replacement(cx, body, ready.buffers);
        if frame_on_open { viewport.frame_additions(vec![id]); }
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
                .recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
            assert!(app.publish_replacement(&mut cx, ready, &mut notices));
            if owner == 1 {
                assert!(notices.is_empty(), "{notices:?}");
                let mesh = &app.s.bodies[&id].mesh;
                assert_eq!(app.s.inputs().parts()[0].part, Part::Edge(mesh.edge_at([100., 5., 0.]).unwrap()));
            }
        }
        assert!(app.s.inputs().parts().is_empty());
        assert_eq!(notices, ["The updated body no longer contains a picked part. Pick it again"]);
        assert_eq!(app.s.doc.revision(), revision);
        assert_eq!(app.s.doc.to_json(), saved);
        assert!(app.s.doc.undo());
        assert!(app.s.doc.items().is_empty());
    }

    #[test]
    fn an_exact_result_supersedes_queued_previews_and_duplicate_exact_replies() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        let solid = app.s.doc.solid_of(id).unwrap();
        let preview = MeshEngine::mesh_only().build(&solid).unwrap();
        let exact = MeshEngine::new().build(&solid).unwrap();
        app.s.accept_body(id, Ok(preview.clone()));
        let (release, blocked) = mpsc::channel::<()>();
        app.ui.solid_viewport(&cx, ids!(viewport)).prepare_replacement(move || { let _ = blocked.recv(); });
        for _ in 0..3 {
            app.queue_replacement(&cx, id, preview.clone(), false);
        }
        app.queue_replacement(&cx, id, exact.clone(), true);
        app.queue_replacement(&cx, id, exact.clone(), true);
        drop(release);
        let ready = app.replacements.as_ref().unwrap().ready.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
        assert!(ready.final_answer, "an obsolete preview was prepared first");
        assert!(app.publish_replacement(&mut cx, ready, &mut Vec::new()));
        assert!(Arc::ptr_eq(&exact, &app.s.bodies[&id].mesh));
        assert!(app.replacements.as_ref().unwrap().ready.recv_timeout(std::time::Duration::from_millis(100)).is_err());
    }

    #[test]
    fn editing_another_body_does_not_lose_a_pending_named_exact_result() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        let other = app.s.doc.add(ShapeKind::Box);
        app.document_changed(&mut cx);
        let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(id).unwrap()).unwrap();
        assert!(named.has_topology_for(id));
        app.s.accept_body(id, Ok(named.clone()));
        app.s.root_builds.pending.insert(id);
        app.s.worker = Some(display_worker());
        let obsolete = app.s.root_builds.revision;

        app.s.doc.set_shape(other, solid_model::Shape::Box { width: 42., height: 20., depth: 30. });
        app.document_changed(&mut cx);
        assert!(app.s.root_builds.revision > obsolete);
        assert!(app.s.root_builds.pending.contains(&id), "only final answer cancelled without a new request");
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
            .recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
        let original = receive(&app);
        let packed = original.body.mesh.clone();
        let point = preview.edge_info[0].middle;
        app.s.pick_part(Some(PickedPart { body: id, part: Part::Edge(0), point, normal: [0.; 3] }), false);
        app.move_section(&mut cx, 1.);
        let mut notices = Vec::new();
        assert!(!app.publish_replacement(&mut cx, original, &mut notices));
        assert!(Arc::ptr_eq(&preview, &app.s.bodies[&id].mesh));
        let retry = receive(&app);
        assert_eq!(retry.section, app.s.view_section());
        assert!(Arc::ptr_eq(&packed, &retry.body.mesh), "retry repacked the same mesh");
        assert!(app.publish_replacement(&mut cx, retry, &mut notices));
        assert!(Arc::ptr_eq(&exact, &app.s.bodies[&id].mesh));
        assert_eq!(app.s.inputs().parts()[0].part, Part::Edge(exact.edge_at(point).unwrap()));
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
    preview.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    app.take_built(&mut cx);
    assert!(Arc::ptr_eq(&validated, &app.s.bodies[&id].mesh), "identical recipe's preview replaced the validated body");
}

#[cfg(test)]
#[test]
fn disconnected_hole_fields_finish_with_visible_failure() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let source = app.s.doc.add(ShapeKind::Box);
    let hole = app.s.doc.hole(source, 3., None, solid_model::FacePick {
        point: [0., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let mesh = MeshEngine::mesh_only().build(&app.s.doc.solid_of(source).unwrap()).unwrap();
    app.s.props_item = Some(hole);
    app.s.hole_inputs.insert(source, mesh.clone());
    let (tx, rx) = mpsc::channel();
    app.pending_hole_fields = Some(PendingHoleFields {
        hole, source, pick: None, revision: app.s.doc.revision(), mesh, ready: Some(rx),
    });
    app.status(&mut cx, "Preparing Hole coordinates");
    app.hole_creation_notice = Some((hole, app.s.doc.revision()));
    app.take_built(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Preparing Hole coordinates");
    drop(tx);
    app.take_built(&mut cx);
    let message = app.ui.label(&cx, ids!(status)).text();
    let pending = app.pending_hole_fields.as_ref().is_some_and(|p| p.ready.is_some());
    assert!(!pending && message.contains("worker"), "pending={pending}, visible={message:?}");
}

#[cfg(test)]
#[test]
fn losing_the_geometry_worker_reports_failure_in_the_window_and_releases_pending_jobs() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let viewport = app.ui.solid_viewport(&cx, ids!(viewport));
    let (release, blocked) = mpsc::channel::<()>();
    viewport.prepare_replacement(move || {
        let _ = blocked.recv();
        panic!("test geometry worker stopped");
    });
    let (callback, called) = mpsc::channel::<()>();
    viewport.prepare_replacement(move || { let _ = callback.send(()); });
    drop(release);
    assert_eq!(called.recv_timeout(crate::worker_failures::GATE_WAIT), Err(mpsc::RecvTimeoutError::Disconnected));
    app.take_built(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "The section and geometry worker panicked");
    let (callback, called) = mpsc::channel();
    viewport.prepare_replacement(move || { let _ = callback.send(42); });
    assert_eq!(called.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap(), 42);
}
