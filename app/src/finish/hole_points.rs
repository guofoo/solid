//! A Hole at the points of a sketch (v0.31, N-080): from a selected sketch, or turned from a
//! Hole of one position into one whose positions are the points of a new sketch on its face.
use super::*;
use solid_model::Kind;

/// The default size of a new Hole at sketch points, as of a Hole on a face.
const SKETCH_HOLE_DIAMETER: f64 = DIAMETER;

impl State {
    /// A selected sketch that a Hole can take its positions from.
    pub(crate) fn selected_hole_sketch(&self) -> Option<ItemId> {
        let sketch = self.inputs().rows().iter().copied().find(|&id| self.doc.item(id).is_some_and(|i| matches!(i.kind, Kind::Sketch(_))))?;
        (self.inputs().parts().is_empty() && self.doc.parent_of(sketch).is_none()).then_some(sketch)
    }

    /// The body a Hole at the points of `sketch` drills: the part shown while rolled back,
    /// a body selected with the sketch, or the part the sketch lies on.
    fn sketch_hole_body(&self, sketch: ItemId) -> Result<ItemId, String> {
        if let Some(body) = self.rollback_body() { return Ok(body); }
        let chosen = self.inputs().rows().iter().copied().filter(|&id| id != sketch && self.doc.item(id).is_some_and(|i| i.is_body())).collect::<Vec<_>>();
        if let [body] = chosen[..] {
            return super::combine::root_of(&self.doc, body).map(|i| i.id).ok_or_else(|| "Select the part to drill".into());
        }
        if let Some((target, _)) = self.doc.sketch_stock(sketch) {
            return super::combine::root_of(&self.doc, target).map(|i| i.id).ok_or_else(|| "The sketch has lost its part".into());
        }
        let bodies: Vec<_> = self.doc.roots().into_iter().filter(|i| i.is_body() && i.visible).map(|i| i.id).collect();
        match bodies[..] {
            [body] => Ok(body),
            [_, _, ..] if self.hole_picking() => Err("Several parts could be drilled. Shift-click the part's row to drill at these points".into()),
            _ => Err("Select the sketch and the part to drill (Shift-click the part), then press Hole".into()),
        }
    }

    /// Which side of the part shown now the sketch's plane is on (N-088): true for the side
    /// the sketch faces. Unknown while the part is being built.
    fn sketch_plane_side(&self, body: ItemId, sketch: ItemId) -> Option<bool> {
        let shown = self.bodies.get(&body).filter(|b| b.current)?;
        let item = self.doc.item(body)?;
        let plane = features::sketch(&self.doc, sketch)?.plane;
        // The sketch's pose in the frame of the body's mesh.
        let [b, s] = [solid_engine::placement_matrix(item.position, item.rotation), self.sketch_matrix(sketch)];
        let local: [[f64; 4]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| {
            let turned = (0..3).map(|k| b[k][i] * s[k][j]).sum::<f64>();
            if j == 3 { turned - (0..3).map(|k| b[k][i] * b[k][3]).sum::<f64>() } else { turned }
        }));
        let (position, rotation) = solid_engine::placement_from_matrix(local);
        let points: Vec<_> = self.doc.sketch_hole_points(sketch).into_iter().map(|(_, at)| at).collect();
        solid_engine::sketch_plane_side(&shown.mesh, solid_engine::SketchFrame { plane, position, rotation }, &points)
    }

    /// Hole with a sketch selected: one Hole at every point of it. No worker is needed:
    /// the document stores the sketch, and the display builds it like any other edit.
    /// The Hole tool holds `sketch` and waits for the person to Shift-click which part to drill:
    /// it has points, and several parts could take them.
    pub(crate) fn hole_sketch_waits_for_its_part(&self, sketch: ItemId) -> bool {
        self.hole_picking() && !self.doc.sketch_hole_points(sketch).is_empty()
            && self.doc.roots().into_iter().filter(|i| i.is_body() && i.visible).nth(1).is_some()
            && self.sketch_hole_body(sketch).is_err()
    }

    pub(crate) fn hole_at_selected_sketch(&mut self) -> Option<String> {
        let sketch = self.selected_hole_sketch()?;
        let name = self.doc.item(sketch)?.name.clone();
        if self.doc.sketch_hole_points(sketch).is_empty() {
            return Some(format!("{name} has no points. Edit it and add points with the Point tool, or pick a flat face for a single hole"));
        }
        let body = match self.sketch_hole_body(sketch) {
            Ok(body) => body,
            Err(reason) => return Some(reason),
        };
        let (spec, depth) = (solid_model::HoleSpec::default(), None);
        let known = self.sketch_plane_side(body, sketch);
        let mut refusal = None;
        let id = self.doc.wrap_body(body, |doc| match doc.hole_at_sketch_points_from(body, sketch, spec, SKETCH_HOLE_DIAMETER, depth, known) {
            Ok(id) => Some(id),
            Err(reason) => { refusal = Some(reason); None }
        });
        let Some(id) = id else { return Some(refusal.unwrap_or_else(|| "The Hole could not be inserted here".into())) };
        self.set_input_rows(vec![id]);
        self.inputs_mut().parts_mut().clear();
        let text = self.doc.hole_positions_text(id).unwrap_or_default();
        Some(format!("Created {}: {}", self.doc.item(id)?.name, text.to_lowercase()))
    }

    // Only the command that resolved this support writes the attachment.
    fn hole_sketch_input(&self, hole: ItemId, source: ItemId, at: FacePick) -> Result<(Arc<Mesh>, P3, HoleSketchFace), String> {
        let wait = "Wait until the hole's face is measured, then press Sketch points again";
        let mesh = self.hole_inputs.get(&source).cloned().ok_or(wait)?;
        let input = self.doc.item(source).ok_or("The hole has lost its body")?;
        let matrix = placement_matrix(input.position, input.rotation);
        let point = solid_viewport::math::to_local_point(&matrix, self.last_hole_entry(hole, at).point);
        let face = self.shown_hole_face.as_ref().filter(|_| self.props_item == Some(hole))
            .map(|f| HoleSketchFace::Resolved(f.0.face()))
            .or_else(|| self.doc.item(hole)?.pick_names.first()?.clone().map(HoleSketchFace::Named))
            .ok_or(wait)?;
        Ok((mesh, point, face))
    }

    #[cfg(test)]
    pub(crate) fn hole_points(&mut self) -> String {
        let [hole] = self.inputs().rows()[..] else { return "Select a Hole".into() };
        let Some(Kind::Hole { at, source, sketch, .. }) = self.doc.item(hole).map(|i| i.kind.clone()) else {
            return "Select a Hole".into()
        };
        let result = if let Some(sketch) = sketch { Ok(sketch) } else {
            self.hole_sketch_input(hole, source, at)
                .and_then(|(mesh, point, face)| HoleSketchSupport::resolve(&mesh, point, face))
                .and_then(|support| self.sketch_for_hole(hole, source, support))
        };
        match result {
            Ok(id) => {
                self.set_input_rows(vec![id]);
                let status = self.enter_editor(id, SketchTool::Point, Vec::new());
                if sketch.is_some() { format!("{status}. Finish Sketch drills them") } else {
                    format!("{} now drills at the points of {}. {status}. Finish Sketch drills them",
                        self.doc.item(hole).unwrap().name, self.doc.item(id).unwrap().name)
                }
            }
            Err(reason) => reason,
        }
    }

    fn sketch_for_hole(&mut self, hole: ItemId, source: ItemId, support: HoleSketchSupport) -> Result<ItemId, String> {
        let HoleSketchSupport { name, grid, plane, position, rotation, point } = support;
        self.doc.begin_group();
        let sketch = self.doc.add_sketch(plane);
        let made = self.doc.attach_sketch(sketch, source, name, grid, plane, (position, rotation))
            .and_then(|_| self.doc.sketch_add_point(sketch, point, &[]))
            .and_then(|_| self.doc.hole_to_sketch_points(hole, sketch));
        self.doc.end_group();
        if let Err(reason) = made {
            self.doc.undo();
            return Err(reason);
        }
        Ok(sketch)
    }
}

struct HoleSketchSupport {
    name: solid_engine::PickName,
    grid: solid_engine::FaceGrid,
    plane: Plane,
    position: P3,
    rotation: P3,
    point: P2,
}

enum HoleSketchFace {
    Resolved(usize),
    Named(solid_engine::PickName),
}

impl HoleSketchSupport {
    fn resolve(mesh: &Mesh, point: P3, face: HoleSketchFace) -> Result<Self, String> {
        #[cfg(test)]
        FACE_LOOKUPS.set(FACE_LOOKUPS.get() + 1);
        let face = match face {
            HoleSketchFace::Resolved(face) => face,
            HoleSketchFace::Named(name) => mesh.named_face_index(&name)
                .map_err(|_| "Wait until the hole's face is measured, then press Sketch points again")?,
        };
        let (name, grid, plane) = mesh.sketch_support(face)
            .ok_or("This face has no lasting name. Sketch on it with Sketch on Face and press Hole with the sketch selected")?;
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
        let (u, v, _) = frame.axes();
        let delta = sub(point, frame.position);
        Ok(Self { name, grid, plane, position: frame.position, rotation: frame.rotation,
            point: [dot(delta, u), dot(delta, v)] })
    }
}

#[cfg(test)]
thread_local! { static FACE_LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

pub(crate) struct PendingHolePoints {
    revision: u64,
    hole: ItemId,
    source: ItemId,
    mesh: Arc<Mesh>,
    ready: std::sync::mpsc::Receiver<Result<HoleSketchSupport, String>>,
}

impl App {
    fn open_hole_sketch(&mut self, cx: &mut Cx, sketch: ItemId, converted: Option<ItemId>) {
        self.s.set_input_rows(vec![sketch]);
        let status = self.s.enter_editor(sketch, SketchTool::Point, Vec::new());
        let status = converted.map_or_else(
            || format!("{status}. Finish Sketch drills them"),
            |hole| format!("{} now drills at the points of {}. {status}. Finish Sketch drills them",
                self.s.doc.item(hole).unwrap().name, self.s.doc.item(sketch).unwrap().name),
        );
        self.sketch_status(cx, &status, None);
        self.document_changed(cx);
    }

    pub(crate) fn start_hole_points(&mut self, cx: &mut Cx) {
        if self.hold_input(deferred_input::After::HolePoints) { return; }
        let [hole] = self.s.inputs().rows()[..] else { self.status(cx, "Select a Hole"); return };
        let Some(Kind::Hole { at, source, sketch, .. }) = self.s.doc.item(hole).map(|item| &item.kind) else {
            self.status(cx, "Select a Hole");
            return;
        };
        if let Some(id) = *sketch { self.open_hole_sketch(cx, id, None); return; }
        let source = *source;
        let (mesh, point, face) = match self.s.hole_sketch_input(hole, source, *at) {
            Ok(input) => input,
            Err(reason) => { self.status(cx, &reason); return; }
        };
        let (send, ready) = std::sync::mpsc::channel();
        self.pending_hole_points = Some(PendingHolePoints {
            revision: self.s.doc.revision(), hole, source, mesh: mesh.clone(), ready,
        });
        self.status(cx, "Finding the sketch face");
        self.ui.solid_viewport(cx, ids!(viewport)).prepare_replacement(move || {
            if send.send(HoleSketchSupport::resolve(&mesh, point, face)).is_ok() {
                SignalToUI::set_ui_signal();
            }
        });
    }

    pub(crate) fn cancel_stale_hole_points(&mut self, cx: &mut Cx) {
        if self.pending_hole_points.as_ref().is_some_and(|pending| {
            pending.revision != self.s.doc.revision() || self.s.inputs().rows() != [pending.hole]
        }) {
            self.pending_hole_points = None;
            self.status(cx, "Sketch points cancelled because the selection or document changed");
        }
    }

    pub(crate) fn take_hole_points(&mut self, cx: &mut Cx) {
        self.cancel_stale_hole_points(cx);
        let Some(pending) = &self.pending_hole_points else { return };
        let result = match pending.ready.try_recv() {
            Ok(result) => result,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) =>
                Err("The geometry worker stopped before finding the sketch face".into()),
        };
        let pending = self.pending_hole_points.take().unwrap();
        if !self.s.hole_inputs.get(&pending.source).is_some_and(|mesh| Arc::ptr_eq(mesh, &pending.mesh)) {
            self.start_hole_points(cx);
            return;
        }
        match result.and_then(|support| self.s.sketch_for_hole(pending.hole, pending.source, support)) {
            Ok(sketch) => self.open_hole_sketch(cx, sketch, Some(pending.hole)),
            Err(reason) => self.status(cx, &reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single_hole() -> (Cx, App, ItemId, ItemId) {
        use solid_engine::Engine;
        let (cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(stock, [0.; 3]);
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let at = FacePick { point: [3., 10., 4.], normal: [0., 1., 0.] };
        let hole = app.s.doc.hole(stock, 5., None, at).unwrap();
        let face = mesh.face_at(at.point, at.normal).unwrap() as usize;
        app.s.doc.set_pick_names(hole, vec![mesh.face_name(face).cloned()]);
        app.s.hole_inputs.insert(stock, mesh);
        app.s.set_input_rows(vec![hole]);
        (cx, app, stock, hole)
    }

    #[test]
    fn sketch_points_resolves_the_single_holes_face_on_the_worker() {
        let (mut cx, mut app, _, hole) = single_hole();
        let revision = app.s.doc.revision();
        let count = FACE_LOOKUPS.get();
        app.start_hole_points(&mut cx);
        assert!(app.pending_hole_points.is_some());
        assert_eq!(app.s.doc.revision(), revision);
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.pending_hole_points.is_some() {
            assert!(std::time::Instant::now() < deadline, "waiting for the hole's support face");
            app.take_hole_points(&mut cx);
            std::thread::yield_now();
        }
        let sketch = app.s.editor.as_ref().expect("the hole's sketch is open").id;
        assert_eq!(app.s.doc.sketch_hole_points(sketch).len(), 1);
        assert!(matches!(app.s.doc.item(hole).unwrap().kind, Kind::Hole { sketch: Some(id), .. } if id == sketch));
        assert_eq!(FACE_LOOKUPS.get(), count);
        assert!(app.s.doc.undo());
        assert!(app.s.doc.item(sketch).is_none());
        assert!(matches!(app.s.doc.item(hole).unwrap().kind, Kind::Hole { sketch: None, .. }));
    }

    #[test]
    fn sketch_points_says_why_a_new_selection_or_edit_cancelled_it() {
        for selects_other in [false, true] {
            let (mut cx, mut app, stock, hole) = single_hole();
            let (release, blocked) = std::sync::mpsc::channel();
            app.ui.solid_viewport(&cx, ids!(viewport)).prepare_replacement(move || {
                blocked.recv_timeout(crate::worker_failures::GATE_WAIT).expect("waiting for the Hole points test gate");
            });
            app.start_hole_points(&mut cx);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finding the sketch face");
            if selects_other {
                app.s.set_input_rows(vec![stock]);
            } else {
                app.s.doc.rename(hole, "Renamed Hole");
            }
            app.document_changed(&mut cx);
            assert!(app.pending_hole_points.is_none());
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Sketch points cancelled because the selection or document changed");
            release.send(()).unwrap();
            app.take_hole_points(&mut cx);
            assert!(app.s.doc.hole_sketch(hole).is_none());
            assert!(app.s.editor.is_none());
        }
    }

    #[test]
    fn hole_with_a_sketch_selected_drills_at_its_points_and_one_undo_takes_it_back() {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.set_input_rows(vec![sketch]);
        assert_eq!(s.hole_at_selected_sketch().unwrap(),
            "Sketch 1 has no points. Edit it and add points with the Point tool, or pick a flat face for a single hole");
        for x in [-5., 5.] { s.doc.sketch_add_point(sketch, [x, 0.], &[]).unwrap(); }
        let before = s.doc.items().to_vec();
        s.set_input_rows(vec![sketch]);
        assert_eq!(s.hole_at_selected_sketch().unwrap(), "Created Hole 1: at the 2 points of sketch 1");
        let [hole] = s.inputs().rows()[..] else { panic!("the new Hole is selected") };
        assert_eq!(s.doc.inputs_of(hole).iter().map(|i| i.id).collect::<Vec<_>>(), [plate, sketch]);
        assert_eq!(s.doc.hole_positions_text(hole).unwrap(), "At the 2 points of Sketch 1");
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        // A face pick wins: Hole then places one hole there, as before.
        s.set_input_rows(vec![sketch]);
        s.set_input_parts(vec![PickedPart { body: plate, part: Part::Face(0), point: [0.; 3], normal: [0., 1., 0.] }]);
        assert!(s.hole_at_selected_sketch().is_none());
    }

    #[test]
    fn the_point_tool_places_one_point_per_click() {
        let mut d = Drawing::default();
        d.choose(SketchTool::Point);
        assert_eq!(d.status(), "Point: click to place a point. Each point is a hole position");
        assert_eq!(d.click([3., 4.], 1.), Effect::Point([3., 4.]));
        assert!(!d.in_progress());
        assert_eq!(d.click([5., 4.], 1.), Effect::Point([5., 4.]));
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xy);
        assert_eq!(d.commit(&mut doc, sketch, Effect::Point([5., 4.])), "Point added");
        assert_eq!(doc.sketch_hole_points(sketch), [(1, [5., 4.])]);
    }

    #[test]
    fn a_point_on_the_origin_is_a_pickable_hole_position_with_a_removable_snap() {
        use crate::dimensions::Pick;
        use solid_engine::{Constraint, Segment};
        let mut state = State::default();
        state.new_sketch(Plane::Xz);
        let sketch = state.editor.as_ref().unwrap().id;
        state.doc.sketch_add_path(sketch, [-10., 0.], &[Segment::Line { to: [10., 0.] }], &[]).unwrap();
        let drawing = &mut state.editor.as_mut().unwrap().drawing;
        drawing.choose(SketchTool::Point);
        let effect = drawing.click([0., 0.], 0.1);
        assert_eq!(drawing.commit(&mut state.doc, sketch, effect), "Point added: 1 coincident with the origin");
        let [(point, at)] = state.doc.sketch_hole_points(sketch)[..] else { panic!("exactly one position") };
        assert_eq!(at, [0.; 2]);
        state.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
        state.pick_sketch_at([0., 0.], 0.1, false);
        assert_eq!(state.editor.as_ref().unwrap().picked, [Pick::Point(point)]);
        state.pick_sketch_at([5., 0.], 0.1, false);
        assert_eq!(state.editor.as_ref().unwrap().picked, [Pick::Curve(1)]);
        let geometry = state.doc.sketch_geometry(sketch).unwrap();
        let relation = geometry.constraints.iter().find(|(_, c)| {
            matches!(*c, Constraint::Coincident(p, _) if p == point)
        }).unwrap().0;
        assert!(state.doc.sketch_constraint_name(sketch, relation).unwrap().contains("Origin"));
        assert!(state.doc.sketch_unconstrain(sketch, relation));
        state.doc.sketch_move_point(sketch, point, [2., 4.]).unwrap();
        assert_eq!(state.doc.sketch_hole_points(sketch), [(point, [2., 4.])]);
    }

    #[test]
    fn a_new_hole_from_a_plane_keeps_the_side_of_the_part_the_plane_was_on() {
        // N-088, finding N6: the side the plane is on when the Hole is made is kept, for when
        // the part later grows through the plane.
        use solid_engine::{DrillSide, Engine};
        for (x, known) in [(40., Some(true)), (-40., Some(false)), (0., None)] {
            let mut s = State::default();
            let body = s.doc.add(solid_model::ShapeKind::Box);
            let recipe = s.doc.tagged_solid_of(body).unwrap();
            s.accept_body(body, MeshEngine::new().build(&recipe));
            let y = s.doc.item(body).unwrap().position[1];
            let sketch = s.doc.add_sketch_placed(Plane::Yz, [x, y, 0.], [0.; 3]).unwrap();
            s.doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
            s.set_input_rows(vec![sketch]);
            assert!(s.hole_at_selected_sketch().unwrap().starts_with("Created Hole 1"));
            let hole = s.inputs().rows()[0];
            assert!(matches!(s.doc.item(hole).unwrap().kind, Kind::Hole { side, .. } if side == DrillSide::PlaneSide(known)), "x = {x}");
        }
    }
}
