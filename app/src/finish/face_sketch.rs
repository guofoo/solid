//! Capture the displayed face once. Only the matching command may write its attachment.
use super::*;

struct Prepared {
    plane: Plane,
    position: P3,
    rotation: P3,
    support: Option<(solid_engine::PickName, solid_engine::FaceGrid, Plane)>,
    corners: Vec<P2>,
    projected: Option<crate::part_sketch::Support>,
}

impl Prepared {
    fn new(mesh: &Mesh, face: usize, pick: FacePick) -> Self {
        let (plane, position, rotation) = sketch_placement_on_face(pick);
        let frame = features::sketch_plane(placement_matrix(position, rotation), plane);
        let support = mesh.sketch_support(face);
        let projected = support.as_ref().and_then(|(name, grid, base)| {
            let frame = mesh.resolve_sketch_plane(name, grid, *base).ok()?;
            crate::part_sketch::Support::on_face(mesh, name, frame)
        });
        Self {
            projected,
            plane,
            position,
            rotation,
            support,
            corners: face_corners(mesh, frame),
        }
    }
}

pub(crate) struct PendingFaceSketch {
    revision: u64,
    intent: u64,
    body: ItemId,
    sketch: Option<ItemId>,
    ready: Option<(Arc<Mesh>, std::sync::mpsc::Receiver<Prepared>)>,
}

impl State {
    fn apply_face_sketch(&mut self, body: ItemId, sketch: Option<ItemId>, at: Prepared) -> Result<String, String> {
        let local = (at.position, at.rotation);
        let (name, grid, plane) = at.support
            .ok_or("This face has no lasting name. Pick a flat face on an exact body.")?;
        if let Some(id) = sketch {
            let message = self.doc.attach_sketch(id, body, name, grid, plane, local)?;
            self.picks.clear();
            self.sketch_frames.remove(&id);
            return Ok(message);
        }
        let pose = solid_engine::placement_from_matrix(self.doc.world_matrix(body));
        let (p, r) = compose_placements(pose, local);
        self.doc.begin_group();
        let added = self
            .doc
            .add_sketch_placed(at.plane, p, r)
            .ok_or_else(|| "The sketch placement is invalid".to_string())
            .and_then(|id| {
                self.doc.attach_sketch(id, body, name, grid, plane, local)?;
                Ok(id)
            });
        self.doc.end_group();
        let id = added?;
        if let Some(projected) = at.projected {
            self.part_sketches.insert(id, projected);
        }
        if self.rollback.is_some() { self.rollback_sketches.push(id); }
        self.selection = vec![id];
        self.picks.clear();
        let message = self.enter_editor(id, SketchTool::Line, at.corners);
        self.editor.as_mut().unwrap().on_picked_face = true;
        Ok(message)
    }

    #[cfg(test)]
    pub(crate) fn sketch_on_face(&mut self) -> Result<String, String> {
        let (body, pick) = self.picked_face(Finish::SketchOnFace)?;
        let Part::Face(face) = self.picks[0].part else {
            unreachable!()
        };
        let at = Prepared::new(&self.bodies[&body].mesh, face as usize, pick);
        self.apply_face_sketch(body, None, at)
    }
}

impl App {
    pub(crate) fn start_face_sketch(&mut self, cx: &mut Cx, sketch: Option<ItemId>) {
        let result = self.s.picked_face(Finish::SketchOnFace).and_then(|(body, _)| {
            if let Some(id) = sketch {
                self.s.doc.check_sketch_support(id, body)?;
            }
            self.pending_face_sketch = Some(PendingFaceSketch {
                revision: self.s.doc.revision(),
                intent: self.s.pick_intent,
                body,
                sketch,
                ready: None,
            });
            Ok(())
        });
        match result {
            Ok(()) => {
                self.status(cx, "Finding the sketch face");
                self.take_face_sketch(cx);
            }
            Err(reason) => self.status(cx, &reason),
        }
    }

    pub(crate) fn take_face_sketch(&mut self, cx: &mut Cx) {
        let Some(p) = &mut self.pending_face_sketch else { return };
        if p.revision != self.s.doc.revision()
            || p.intent != self.s.pick_intent
            || self.s.editor.is_some()
            || p.sketch.is_some_and(|id| self.s.selection != [id])
        {
            self.pending_face_sketch = None;
            return;
        }
        let Some(current) = self.s.bodies.get(&p.body).filter(|b| b.current) else {
            self.pending_face_sketch = None;
            self.status(cx, "The body changed. Pick a flat face again.");
            return;
        };
        let [PickedPart {
            body,
            part: Part::Face(i),
            point,
            normal,
        }] = self.s.picks[..]
        else {
            self.pending_face_sketch = None;
            self.status(cx, "Pick a flat face, then try again.");
            return;
        };
        if body != p.body {
            self.pending_face_sketch = None;
            return;
        }
        // A command can publish exact measurements before the display worker supplies names.
        if self.s.root_builds.pending.contains(&body) && !current.mesh.has_face_description(i) {
            return;
        }
        if p.ready.as_ref().is_some_and(|(mesh, _)| !Arc::ptr_eq(mesh, &current.mesh)) {
            p.ready = None;
        }
        if let Some((_, ready)) = &p.ready {
            let at = match ready.try_recv() {
                Ok(at) => at,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.pending_face_sketch = None;
                    self.status(cx, "The geometry worker stopped before finding the sketch face");
                    return;
                }
            };
            let sketch = p.sketch;
            self.pending_face_sketch = None;
            let answer = self.s.apply_face_sketch(body, sketch, at);
            if answer.is_ok() && sketch.is_none() {
                self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            if answer.is_ok() { self.document_changed(cx); }
            self.status(cx, &answer.unwrap_or_else(|e| e));
        } else {
            let mesh = current.mesh.clone();
            let (send, ready) = std::sync::mpsc::channel();
            p.ready = Some((mesh.clone(), ready));
            self.ui.solid_viewport(cx, ids!(viewport)).prepare_replacement(move || {
                let normal = mesh.face(i).and_then(|face| face.normal).unwrap_or(normal);
                if send
                    .send(Prepared::new(&mesh, i as usize, FacePick { point, normal }))
                    .is_ok()
                {
                    SignalToUI::set_ui_signal();
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Engine;

    #[test]
    fn an_exact_command_preview_waits_for_its_face_names_and_a_new_selection_cancels_the_request() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Box);
        let mesh = MeshEngine::new().build(&app.s.doc.solid_of(stock).unwrap()).unwrap();
        let index = mesh
            .face_info
            .iter()
            .position(|f| f.normal == Some([0., 1., 0.]))
            .unwrap();
        assert!(mesh.exact && mesh.face_name(index).is_none());
        let point = mesh.face_info[index].middle;
        app.s.accept_body(stock, Ok(mesh));
        app.s.pick_part(
            Some(PickedPart {
                body: stock,
                part: Part::Face(index as u32),
                point,
                normal: [0., 1., 0.],
            }),
            false,
        );
        app.s.root_builds.pending.insert(stock);
        app.start_face_sketch(&mut cx, None);
        assert!(app.pending_face_sketch.as_ref().unwrap().ready.is_none());
        app.s.pick_part(None, false);
        app.take_face_sketch(&mut cx);
        assert!(app.pending_face_sketch.is_none() && app.s.doc.items().len() == 1);
    }
    #[test]
    fn a_flat_face_without_a_lasting_name_never_creates_a_sketch_or_an_undo_step() {
        let mut state = State::default();
        let body = state.doc.add(ShapeKind::Box);
        let mesh = MeshEngine::new().build(&state.doc.solid_of(body).unwrap()).unwrap();
        let i = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
        let point = mesh.face_info[i].middle;
        state.accept_body(body, Ok(mesh));
        state.pick_part(Some(PickedPart { body, part: Part::Face(i as u32), point, normal: [0., 1., 0.] }), false);
        let before = (state.doc.to_json(), state.doc.undo_description(), state.doc.revision());
        assert!(state.sketch_on_face().unwrap_err().contains("lasting name"));
        assert_eq!(before, (state.doc.to_json(), state.doc.undo_description(), state.doc.revision()));
        assert!(state.editor.is_none());
    }

    #[test]
    fn a_new_face_sketch_can_snap_to_its_first_corner_before_the_scene_worker_returns() {
        let mut s=State::default();
        let body=s.doc.add(ShapeKind::Box);
        let mesh=MeshEngine::new().build(&s.doc.tagged_solid_of(body).unwrap()).unwrap();
        let index=mesh.face_info.iter().position(|f| f.normal==Some([0.,1.,0.])).unwrap();
        let point=mesh.face_info[index].middle;
        s.accept_body(body,Ok(mesh));
        s.pick_part(Some(PickedPart {body,part:Part::Face(index as u32),point,normal:[0.,1.,0.]}),false);
        s.sketch_on_face().unwrap();
        let Some(sketch)=s.editor.as_ref().map(|e|e.id) else {panic!("sketch editor")};
        let _job=s.nested_job();
        let support=s.part_sketches.get(&sketch).expect("The face command already has its accepted exact body");
        let corner=support.edges.iter().find(|e|e.boundary).unwrap().curve.unwrap().ends().unwrap()[0];
        assert!(support.snap(corner,0.01).is_some());
        assert!(!support.fill.is_empty());
    }

}

#[cfg(test)]
#[test]
fn the_fins_top_has_the_same_name_on_both_sides_of_the_history_marker() {
    use solid_engine::Engine;
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../docs/notes/2026-12-03/by-hand-6/fins-v1.solid")).unwrap();
    let mut engine = MeshEngine::new();
    let before = s.doc.to_json();
    s.selection = vec![8];
    s.roll_back();
    let mut top = |id| {
        let mesh = engine.build(&s.doc.tagged_solid_of(id).unwrap()).unwrap();
        let face = mesh.face_at([28.,5.,18.],[0.,1.,0.]).unwrap() as usize;
        mesh.face_name(face).unwrap().clone()
    };
    let name = top(s.rollback_body().unwrap());
    assert_eq!(name.description, "the top of Extrude 1");
    let above = top(12);
    s.roll_forward();
    assert_eq!(s.selection, [12]);
    assert_eq!(name.faces, above.faces);
    assert_eq!(before,s.doc.to_json());
}
