//! Capture the displayed face once. Only the matching command may write its attachment.
use super::*;

struct Prepared {
    plane: Plane,
    position: P3,
    rotation: P3,
    support: Option<(solid_engine::PickName, solid_engine::FaceGrid, Plane)>,
    unnamed: solid_model::FixedFace,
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
        let corners = if support.is_some() { face_corners(mesh, frame) } else { vec![] };
        Self {
            projected,
            plane,
            position,
            rotation,
            support,
            unnamed: if mesh.exact { solid_model::FixedFace::Ambiguous } else { solid_model::FixedFace::Triangles },
            corners,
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
        if let Some(id) = sketch {
            let (name, grid, plane) = at.support
                .ok_or("This face has no lasting name. Pick a flat face on an exact body.")?;
            let message = self.doc.attach_sketch(id, body, name, grid, plane, local)?;
            self.set_tool_parts(Vec::new());
            self.repair_view = None;
            self.sketch_pick_target = None;
            self.sketch_frames.remove(&id);
            return Ok(message);
        }
        let pose = solid_engine::placement_from_matrix(self.doc.world_matrix(body));
        let (p, r) = compose_placements(pose, local);
        let fixed = at.support.is_none().then_some(at.unnamed);
        self.doc.begin_group();
        let added = self
            .doc
            .add_face_sketch_placed(at.plane, p, r, fixed.map(|why| (why, body)))
            .ok_or_else(|| "The sketch placement is invalid".to_string())
            .and_then(|id| {
                if let Some((name, grid, plane)) = at.support {
                    self.doc.attach_sketch(id, body, name, grid, plane, local)?;
                }
                Ok(id)
            });
        self.doc.end_group();
        let id = added?;
        if let Some(projected) = at.projected {
            self.part_sketches.insert(id, projected);
        }
        if self.rollback.is_some() { self.rollback_sketches.push(id); }
        self.select_result(vec![id]);
        let message = self.fresh_editor(id, SketchTool::Line, at.corners);
        self.editor.as_mut().unwrap().on_picked_face = true;
        if let Some(reason) = fixed {
            let why = match reason {
                solid_model::FixedFace::Triangles => "its body is built from triangles",
                solid_model::FixedFace::Ambiguous => "this piece cannot be told from another",
            };
            return Ok(format!("Sketch fixed where the face is now. The face has no lasting name because {why}. It will not follow the part. Use Replace Reference when the face can be named."));
        }
        Ok(message)
    }

    #[cfg(test)]
    pub(crate) fn sketch_on_face(&mut self) -> Result<String, String> {
        let (body, pick) = self.picked_face(Finish::SketchOnFace)?;
        let Part::Face(face) = self.inputs().parts()[0].part else {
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
                self.s.doc.check_sketch_move(id, body)?;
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
                let words = if sketch.is_some() { format!("{}. Finding the sketch face", self.s.picked_status()) } else { "Finding the sketch face".into() };
                self.status(cx, &words);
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
            || p.sketch.is_some_and(|id| self.s.inputs().rows() != [id])
        {
            self.pending_face_sketch = None;
            return;
        }
        let Some(current) = self.s.bodies.get(&p.body).filter(|b| b.current) else {
            self.pending_face_sketch = None;
            self.field_answer(cx, "The body changed. Pick a flat face again.");
            return;
        };
        let [PickedPart {
            body,
            part: Part::Face(i),
            point,
            normal,
        }] = self.s.inputs().parts()[..]
        else {
            self.pending_face_sketch = None;
            self.field_answer(cx, "Pick a flat face, then try again.");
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
                    self.field_answer(cx, "The geometry worker stopped before finding the sketch face");
                    return;
                }
            };
            let sketch = p.sketch;
            self.pending_face_sketch = None;
            let answer = self.s.apply_face_sketch(body, sketch, at);
            if answer.is_ok() && sketch.is_none() {
                self.publish_panel_text(cx, ids!(sketch_size), None, "");
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            // A face picked by the tool can end rollback on another part.
            // Publish the sketch receipt before the tree adds newly idle repeats.
            let tool = self.s.visit.as_ref().and_then(|visit| visit.tool());
            if let (Ok(message), Some(crate::commands::picking::FeaturePicker::Finish(Finish::SketchOnFace))) = (&answer, tool) {
                self.field_answer(cx, message);
                self.document_changed(cx);
                return;
            }
            if answer.is_ok() { self.document_changed(cx); }
            self.field_answer(cx, &answer.unwrap_or_else(|e| e));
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
    fn an_unnamed_flat_face_creates_one_fixed_sketch_at_the_hit_height() {
        let mut state = State::default();
        let body = state.doc.add(ShapeKind::Box);
        state.doc.set_position(body, [0.; 3]);
        let mesh = MeshEngine::new().build(&state.doc.solid_of(body).unwrap()).unwrap();
        let i = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
        let point = mesh.face_info[i].middle;
        state.accept_body(body, Ok(mesh));
        state.pick_part(Some(PickedPart { body, part: Part::Face(i as u32), point, normal: [0., 1., 0.] }), false);
        let before = state.doc.items().to_vec();
        let status = state.sketch_on_face().unwrap();
        assert!(status.contains("fixed") && status.contains("Replace Reference"), "{status}");
        let id = state.editor.as_ref().unwrap().id;
        let item = state.doc.item(id).unwrap();
        assert!((item.position[1] - point[1]).abs() < 1e-8);
        assert!(state.size_heading(item).contains("Parallel to Top"));
        assert!(state.tree_rows().iter().any(|r| r.id == id && r.name.ends_with("(fixed)")));
        assert_eq!(state.doc.sketch_stock(id), Some((body, false)));
        let saved = state.doc.to_json();
        assert!(state.doc.undo());
        assert_eq!(before, state.doc.items());
        state.doc = Document::from_json(&saved).unwrap();
        assert!(state.size_heading(state.doc.item(id).unwrap()).contains("does not follow"));
        assert_eq!(saved, state.doc.to_json());

    }

    #[test]
    fn either_flat_end_of_the_sample_sweep_and_loft_takes_a_fixed_sketch() {
        let sample = include_str!("../../../samples/handle-and-funnel.solid");
        let source = Document::from_json(sample).unwrap();
        for body in [3, 6] {
            let mesh = MeshEngine::new().build(&source.tagged_solid_of(body).unwrap()).unwrap();
            assert!(!mesh.exact);

            let mut ends = 0;
            for (i, f) in mesh.face_info.iter().enumerate() {
                let Some(n) = f.normal else { continue };
                let cap = if body == 3 {
                    (n[0] < -0.999 || n[1] > 0.999) && (f.area - 9.*std::f64::consts::PI).abs() < 0.5
                } else { n[1].abs() > 0.999 };
                if !cap { continue; }
                let mut state = State::default();
                state.doc = Document::from_json(sample).unwrap();
                let at = Prepared::new(&mesh, i, FacePick { point: f.middle, normal: n });
                assert!(at.support.is_none());
                let status = state.apply_face_sketch(body, None, at).unwrap();
                assert!(status.contains("triangles"));
                let id = state.inputs().rows()[0];
                let m = state.doc.world_matrix(body);
                let click = m.map(|row| row[3] + (0..3).map(|k| row[k]*f.middle[k]).sum::<f64>());
                let frame = features::sketch_plane(state.doc.world_matrix(id), features::sketch(&state.doc, id).unwrap().plane);
                let normal = solid_engine::placed_plane_axes(state.doc.world_matrix(id), features::sketch(&state.doc,id).unwrap().plane).2;
                let distance: f64 = (0..3).map(|k| (click[k]-frame.origin[k])*normal[k]).sum();
                assert!(distance.abs()<1e-5, "{body} {distance}");
                assert_eq!(state.doc.sketch_stock(id), Some((body, false)));
                if body == 6 && n[1] > 0.999 {
                    state.doc.sketch_add(id, solid_engine::Outline::Circle { center: [f.middle[0], -f.middle[2]], radius: 2. }).unwrap();
                    let (root, _) = state.doc.extrude_on_body(solid_model::CombineMode::Union, body, id, 3.).unwrap();
                    let original = state.doc.item(id).unwrap().position;
                    let mut engine = MeshEngine::new();
                    let built = engine.build(&state.doc.tagged_solid_of(root).unwrap()).unwrap();
                    assert!(built.volume > mesh.volume);
                    state.doc.set_position(5, [-50., 42., 0.]);
                    engine.build(&state.doc.tagged_solid_of(root).unwrap()).unwrap();
                    assert_eq!(state.doc.sketch_stock(id), Some((body, false)));
                    assert_eq!(state.doc.item(id).unwrap().position, original);
                }
                ends += 1;
            }
            assert_eq!(ends, 2, "body {body}");
        }
    }

    #[test]
    fn a_new_cap_of_a_bent_rib_takes_a_fixed_sketch_while_its_stock_keeps_its_name() {
        use solid_engine::{NodeTag, Segment, SketchFrame, Solid, SweepPath};
        let mut state = State::default();
        state.doc = Document::from_json(include_str!("../../../tools/gate/parts/bracket.solid")).unwrap();
        let rib = Solid::Rib {
            solid: Box::new(state.doc.tagged_solid_of(3).unwrap()),
            path: Box::new(SweepPath {
                frame: SketchFrame { plane: Plane::Xy, position: [0.,0.,30.], rotation: [0.;3] },
                start: [6.,36.], segments: vec![Segment::Line {to:[20.,25.]}, Segment::Line {to:[36.,6.]}],
                closed: false,
            }), thickness: 6., flipped: false, include_stock: true,
        }.tagged(NodeTag::new(6, "Rib 1"));
        let mesh = MeshEngine::new().build(&rib).unwrap();
        assert!(!mesh.exact);
        let stock = mesh.face_at([40.,0.,-10.], [0.,-1.,0.]).unwrap();
        assert!(mesh.sketch_support(stock as usize).is_some());
        let pick = FacePick {point:[20.,17.,33.], normal:[0.,0.,1.]};
        let cap = mesh.face_at(pick.point,pick.normal).unwrap();
        let at = Prepared::new(&mesh,cap as usize,pick);
        assert!(state.apply_face_sketch(6,None,at).unwrap().contains("triangles"));
        let id = state.inputs().rows()[0];
        assert_eq!(state.size_heading(state.doc.item(id).unwrap()), "Parallel to Front, 33 mm from it; fixed, does not follow the part");
        assert!(state.editor.as_ref().unwrap().face_snaps.is_empty());
        assert!(state.dimension_click(None, Some(([20.,17.],1.)), None, false).contains("This sketch is fixed"));
        assert!(state.part_command(crate::part_sketch::Action::Convert).contains("This sketch is fixed"));
    }

    #[test]
    fn indistinguishable_middle_pieces_each_start_on_the_clicked_plane_without_a_reference() {
        use solid_engine::{BoolMode, NodeTag, Solid};
        let base = Solid::Box { size: [80., 10., 40.] }.tagged(NodeTag::new(1, "Plate"));
        // Three anonymous tools leave two middle pieces with identical named borders.
        let slots = [-20., 0., 20.].map(|x| Solid::Placed {
            solid: Box::new(Solid::Box { size: [4.,20.,60.] }), position: [x,0.,0.], rotation: [0.;3],
        });
        let mesh = MeshEngine::new().build(&Solid::Boolean {
            mode: BoolMode::Difference, a: Box::new(base), tools: slots.into(),
        }).unwrap();
        assert!(mesh.exact);
        for x in [-10.,10.] {
            let pick = FacePick {point:[x,5.,0.],normal:[0.,1.,0.]};
            let face = mesh.face_at(pick.point,pick.normal).unwrap();
            let at = Prepared::new(&mesh,face as usize,pick);
            assert!(at.support.is_none());
            let mut state = State::default();
            let id = state.doc.add(ShapeKind::Box);
            state.doc.set_position(id,[0.;3]);
            let message = state.apply_face_sketch(id,None,at).unwrap();
            assert!(message.contains("this piece cannot be told from another"));
            assert!(state.size_heading(state.doc.item(state.inputs().rows()[0]).unwrap()).contains("5 mm"));
        }
    }

    #[test]
    fn replace_reference_switches_to_face_picking_and_keeps_the_joined_boss_on_its_input() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Box);
        let sk = app.s.doc.add_face_sketch_placed(Plane::Xz,[0.,10.,0.],[0.;3],Some((solid_model::FixedFace::Triangles,stock))).unwrap();
        app.s.doc.sketch_add(sk,solid_engine::Outline::Circle {center:[3.,3.],radius:2.}).unwrap();
        let (joined, _) = app.s.doc.extrude_on_body(solid_model::CombineMode::Union,stock,sk,3.).unwrap();
        let before = app.s.doc.items().to_vec();
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let i = mesh.face_info.iter().position(|f| f.normal == Some([0.,1.,0.])).unwrap();
        let pick = FacePick { point:mesh.face_info[i].middle, normal:[0.,1.,0.] };
        app.s.set_input_rows(vec![sk]);
        app.s.choose_tool(Tool::Move);
        app.command(&mut cx,Command::UsePick);
        assert!(app.s.part_picking());
        assert_eq!(app.s.repair_input(),Some(stock));
        app.s.accept_body(stock,Ok(mesh.clone()));
        app.s.pick_part(None,false);
        assert_eq!(app.s.inputs().rows(),[sk]);
        app.s.pick_part(Some(PickedPart {body:stock, part:Part::Face(i as u32),point:pick.point,normal:pick.normal}),false);
        assert_eq!(app.s.inputs().rows(),[sk]);
        app.s.apply_face_sketch(stock,Some(sk),Prepared::new(&mesh,i,pick)).unwrap();
        assert_eq!(app.s.doc.parent_of(stock),Some(joined));
        assert_eq!(app.s.doc.roots().len(),1);
        assert!(app.s.doc.undo());
        assert_eq!(app.s.doc.items(),before);
    }

    /// Two parts: Box 1 with a sketch on its top (Part 1), and Box 2 (Part 2). The sketch is
    /// attached, or "(fixed)", and carries a joined boss when `boss` is set.
    fn two_parts(app: &mut App, fixed: bool, boss: bool) -> (ItemId, ItemId, ItemId) {
        let stock = app.s.doc.add(ShapeKind::Box);
        let other = app.s.doc.add(ShapeKind::Box);
        let sk = if fixed {
            app.s.doc.add_face_sketch_placed(Plane::Xz,[0.,10.,0.],[0.;3],Some((solid_model::FixedFace::Triangles,stock))).unwrap()
        } else {
            let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
            let i = mesh.face_at([0.,10.,0.],[0.,1.,0.]).unwrap() as usize;
            let (name, grid, plane) = mesh.sketch_support(i).unwrap();
            let frame = mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
            let sk = app.s.doc.add_sketch(plane);
            app.s.doc.attach_sketch(sk,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
            sk
        };
        app.s.doc.sketch_add(sk,solid_engine::Outline::Circle {center:[3.,3.],radius:2.}).unwrap();
        if boss { app.s.doc.extrude_on_body(solid_model::CombineMode::Union,stock,sk,3.).unwrap(); }
        (stock, other, sk)
    }

    /// Select the sketch, press Use Pick (Replace Reference), click the top of `body`.
    fn use_pick_on_top(cx: &mut Cx, app: &mut App, sk: ItemId, body: ItemId) -> (Arc<Mesh>, usize, FacePick) {
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
        let i = mesh.face_at([0.,10.,0.],[0.,1.,0.]).unwrap() as usize;
        let pick = FacePick { point:[0.,10.,0.], normal:[0.,1.,0.] };
        app.s.set_input_rows(vec![sk]);
        app.s.choose_tool(Tool::Move);
        app.command(cx,Command::UsePick);
        app.s.accept_body(body,Ok(mesh.clone()));
        app.command(cx, Command::Part(Some(PickedPart {body, part:Part::Face(i as u32), point:pick.point, normal:pick.normal}), false));
        (mesh, i, pick)
    }

    #[test]
    fn replace_reference_onto_another_part_is_refused_at_every_door_and_changes_nothing() {
        // Attached, "(fixed)", and attached with its face gone (Use Pick's repair).
        for (fixed, gone) in [(false, false), (true, false), (false, true)] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let (stock, other, sk) = two_parts(&mut app, fixed, true);
            if gone { app.s.doc.set_shape(stock, solid_model::Shape::Sphere { radius: 10. }); }
            let (items, undo) = (app.s.doc.items().to_vec(), app.s.doc.undo_description());
            let words = "Extrude 1 is a boss of Box 1, in Part 1. Pick a flat face of Box 1.";
            let (mesh, i, pick) = use_pick_on_top(&mut cx, &mut app, sk, other);
            // Attached or "(fixed)", Replace Reference shows only the stock below the boss:
            // A hit on Part 2 is refused before any attachment is submitted.
            assert!(!app.s.scene_bodies().iter().any(|b| b.id == other), "fixed {fixed}");
            assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Click the new"), "fixed {fixed}");
            assert!(app.pending_face_sketch.is_none());
            // The face found by the worker is refused again where the sketch is attached.
            assert_eq!(app.s.apply_face_sketch(other, Some(sk), Prepared::new(&mesh,i,pick)).unwrap_err(), words);
            assert_eq!((app.s.doc.items().to_vec(), app.s.doc.undo_description()), (items, undo));
        }
    }

    /// Review I2, finding 18: under a healthy joined boss an attached sketch is shown, and
    /// given, the stock below its feature, as a "(fixed)" one is; a face of it is taken.
    #[test]
    fn an_attached_sketch_under_a_joined_boss_is_shown_its_stock_and_takes_a_face_of_it() {
        for fixed in [false, true] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let (stock, _, sk) = two_parts(&mut app, fixed, true);
            let joined = app.s.doc.parent_of(stock).unwrap();
            let (mesh, i, pick) = use_pick_on_top(&mut cx, &mut app, sk, stock);
            assert_eq!(app.s.repair_input(), Some(stock), "fixed {fixed}");
            assert_eq!(app.s.scene_bodies().iter().map(|b| b.id).collect::<Vec<_>>(), [stock], "fixed {fixed}");
            assert!(app.pending_face_sketch.is_some(), "fixed {fixed}: {}", app.ui.label(&cx, ids!(status)).text());
            let status = app.s.apply_face_sketch(stock, Some(sk), Prepared::new(&mesh,i,pick)).unwrap();
            assert!(status.starts_with("Updated Sketch 1"), "{status}");
            assert_eq!(app.s.doc.parent_of(stock), Some(joined));
            assert_eq!(app.s.doc.sketch_attachment(sk).map(|a| a.target), Some(stock));
        }
    }

    /// Review I2, finding 6: a cut in Box 1, a Fillet on Box 2 and a Union of the two. Rolled
    /// back before the Union, the cut's sketch is not given the top of Box 2, and the part keeps
    /// its cut.
    #[test]
    fn a_cut_inside_a_later_union_keeps_its_sketch_on_the_body_it_cuts() {
        for order in [false, true] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let (stock, other, sk) = two_parts(&mut app, false, false);
            let (cut, _) = app.s.doc.extrude_on_body(solid_model::CombineMode::Cut, stock, sk, -4.).unwrap();
            let rounded = app.s.doc.fillet(other, 1., vec![[0.,10.,15.]]).unwrap();
            let inputs = if order { [rounded, cut] } else { [cut, rounded] };
            let combined = app.s.doc.combine(solid_model::CombineMode::Union, &inputs).unwrap();
            let mut engine = MeshEngine::new();
            let volume = |app: &App, e: &mut MeshEngine| e.build(&app.s.doc.tagged_solid_of(combined).unwrap()).unwrap().volume;
            let before = (app.s.doc.to_json(), volume(&app, &mut engine));
            assert!((before.1 - 47941.150444).abs() < 1e-5, "{}", before.1);
            app.command(&mut cx, Command::Pick(Some(combined), false));
            app.command(&mut cx, Command::RollBack);
            let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(rounded).unwrap()).unwrap();
            let i = mesh.face_at([0.,10.,0.],[0.,1.,0.]).unwrap() as usize;
            let pick = FacePick { point:[0.,10.,0.], normal:[0.,1.,0.] };
            assert_eq!(app.s.doc.check_sketch_move(sk, rounded).unwrap_err(),
                "Extrude 1 is a cut in Box 1, in Part 1. Pick a flat face of Box 1.".replace("Part 1", &app.s.doc.part_name(combined).unwrap()));
            assert!(app.s.apply_face_sketch(rounded, Some(sk), Prepared::new(&mesh,i,pick)).is_err());
            app.command(&mut cx, Command::RollForward);
            assert_eq!(app.s.doc.to_json(), before.0);
            assert!((volume(&app, &mut engine) - before.1).abs() < 1e-9);
        }
    }

    #[test]
    fn a_sketch_with_nothing_built_moves_to_another_part_and_undo_and_redo_carry_it() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let (stock, other, sk) = two_parts(&mut app, false, false);
        let before = app.s.doc.items().to_vec();
        let (mesh, i, pick) = use_pick_on_top(&mut cx, &mut app, sk, other);
        assert!(app.pending_face_sketch.is_some());
        let status = app.s.apply_face_sketch(other, Some(sk), Prepared::new(&mesh,i,pick)).unwrap();
        assert_eq!(status, "Updated Sketch 1. It moved from the top of Box 1 to the top of Box 2. It now belongs to Part 2: a boss, a cut or a Hole made from it goes into Part 2.");
        let moved = app.s.doc.items().to_vec();
        assert_eq!(app.s.doc.sketch_stock(sk), Some((other, false)));
        app.command(&mut cx, Command::Undo);
        assert_eq!((app.s.doc.items(), app.s.doc.sketch_stock(sk)), (&before[..], Some((stock, false))));
        app.command(&mut cx, Command::Redo);
        assert_eq!((app.s.doc.items(), app.s.doc.sketch_stock(sk)), (&moved[..], Some((other, false))));
        // A boss made from it now joins Part 2.
        assert_eq!(app.s.doc.extrusion_inputs(solid_model::CombineMode::Union, &[sk], None).unwrap(), Some((sk, other)));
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
        // The corner is a candidate of the one ranking (N-101).
        assert!(support.part_edges().1.iter().any(|e| e.ends[0] && e.curve.ends().is_some_and(|[a, _]| a == corner)));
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
    s.set_input_rows(vec![8]);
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
    assert_eq!(s.inputs().rows(), [12]);
    assert_eq!(name.faces, above.faces);
    assert_eq!(before,s.doc.to_json());
}

#[cfg(test)]
#[test]
fn a_fin_piece_finds_the_whole_plane_behind_the_rollback_marker_and_its_border_ahead_of_it() {
    use solid_engine::Engine;
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../docs/notes/2026-12-03/by-hand-7/fins-v1.solid")).unwrap();
    s.doc.set_extrude(2,8.,false);
    let mut engine = MeshEngine::new();
    let split = engine.build(&s.doc.tagged_solid_of(8).unwrap()).unwrap();
    let top = split.face_at([28.,8.,18.],[0.,1.,0.]).unwrap() as usize;
    let (name,grid,plane) = split.sketch_support(top).unwrap();
    s.set_input_rows(vec![8]);
    s.roll_back();
    let whole = engine.build(&s.doc.tagged_solid_of(s.rollback_body().unwrap()).unwrap()).unwrap();
    assert!(whole.named_face_index(&name).is_err());
    assert!((whole.resolve_sketch_plane(&name,&grid,plane).unwrap().position[1]-8.).abs()<1e-8);
    s.roll_forward();
    assert!(s.rollback_body().is_none());
    let split = engine.build(&s.doc.tagged_solid_of(8).unwrap()).unwrap();
    assert_eq!(split.named_face_index(&name).unwrap(),top);
}
