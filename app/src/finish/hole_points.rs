//! A Hole at the points of a sketch (v0.31, N-080): from a selected sketch, or turned from a
//! Hole of one position into one whose positions are the points of a new sketch on its face.
use super::*;
use solid_model::Kind;

/// The default size of a new Hole at sketch points, as of a Hole on a face.
const SKETCH_HOLE_DIAMETER: f64 = DIAMETER;

impl State {
    /// A selected sketch that a Hole can take its positions from.
    pub(crate) fn selected_hole_sketch(&self) -> Option<ItemId> {
        let sketch = self.selection.iter().copied().find(|&id| self.doc.item(id).is_some_and(|i| matches!(i.kind, Kind::Sketch(_))))?;
        (self.picks.is_empty() && self.doc.parent_of(sketch).is_none()).then_some(sketch)
    }

    /// The body a Hole at the points of `sketch` drills: the part shown while rolled back,
    /// a body selected with the sketch, or the part the sketch lies on.
    fn sketch_hole_body(&self, sketch: ItemId) -> Result<ItemId, String> {
        if let Some(body) = self.rollback_body() { return Ok(body); }
        let chosen = self.selection.iter().copied().filter(|&id| id != sketch && self.doc.item(id).is_some_and(|i| i.is_body())).collect::<Vec<_>>();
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
        self.selection = vec![id];
        self.picks.clear();
        let text = self.doc.hole_positions_text(id).unwrap_or_default();
        Some(format!("Created {}: {}", self.doc.item(id)?.name, text.to_lowercase()))
    }

    /// The panel's Sketch points on a Hole of one position: its positions become the points of
    /// a new sketch on its face, starting with the hole that is there, and that sketch opens
    /// with the Point tool. On a Hole at sketch points it opens its sketch.
    pub(crate) fn hole_points(&mut self) -> String {
        let [hole] = self.selection[..] else { return "Select a Hole".into() };
        let Some(Kind::Hole { at, source, sketch, .. }) = self.doc.item(hole).map(|i| i.kind.clone()) else {
            return "Select a Hole".into();
        };
        if let Some(sketch) = sketch {
            self.selection = vec![sketch];
            let status = self.enter_editor(sketch, SketchTool::Point, Vec::new());
            return format!("{status}. Finish Sketch drills them");
        }
        match self.sketch_for_hole(hole, source, at) {
            Ok(sketch) => {
                self.selection = vec![sketch];
                let name = self.doc.item(sketch).map_or_else(String::new, |i| i.name.clone());
                let hole_name = self.doc.item(hole).map_or_else(String::new, |i| i.name.clone());
                let status = self.enter_editor(sketch, SketchTool::Point, Vec::new());
                format!("{hole_name} now drills at the points of {name}. {status}. Finish Sketch drills them")
            }
            Err(reason) => reason,
        }
    }

    fn sketch_for_hole(&mut self, hole: ItemId, source: ItemId, at: FacePick) -> Result<ItemId, String> {
        use solid_viewport::math::to_local_point;
        let mesh = self.hole_inputs.get(&source).cloned()
            .ok_or("Wait until the hole's face is measured, then press Sketch points again")?;
        let entry = self.last_hole_entry(hole, at);
        let input = self.doc.item(source).ok_or("The hole has lost its body")?;
        let m = placement_matrix(input.position, input.rotation);
        let p = to_local_point(&m, entry.point);
        // The face is what the hole's placement already resolved on the worker, or the one
        // its saved name gives; no display triangle is searched here (review F, UI thread).
        let named = self.doc.item(hole).and_then(|i| i.pick_names.first().cloned().flatten());
        let face = self.shown_hole_face.as_ref().filter(|_| self.props_item == Some(hole)).map(|f| f.0.face())
            .or_else(|| named.and_then(|n| mesh.named_face_index(&n).ok()))
            .ok_or("Wait until the hole's face is measured, then press Sketch points again")?;
        let (name, grid, plane) = mesh.sketch_support(face)
            .ok_or("This face has no lasting name. Sketch on it with Sketch on Face and press Hole with the sketch selected")?;
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
        let (u, v, _) = frame.axes();
        let d = sub(p, frame.position);
        let point = [dot(d, u), dot(d, v)];
        self.doc.begin_group();
        let sketch = self.doc.add_sketch(plane);
        let made = self.doc.attach_sketch(sketch, source, name, grid, plane, (frame.position, frame.rotation))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hole_with_a_sketch_selected_drills_at_its_points_and_one_undo_takes_it_back() {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.selection = vec![sketch];
        assert_eq!(s.hole_at_selected_sketch().unwrap(),
            "Sketch 1 has no points. Edit it and add points with the Point tool, or pick a flat face for a single hole");
        for x in [-5., 5.] { s.doc.sketch_add_point(sketch, [x, 0.], &[]).unwrap(); }
        let before = s.doc.items().to_vec();
        s.selection = vec![sketch];
        assert_eq!(s.hole_at_selected_sketch().unwrap(), "Created Hole 1: at the 2 points of sketch 1");
        let [hole] = s.selection[..] else { panic!("the new Hole is selected") };
        assert_eq!(s.doc.inputs_of(hole).iter().map(|i| i.id).collect::<Vec<_>>(), [plate, sketch]);
        assert_eq!(s.doc.hole_positions_text(hole).unwrap(), "At the 2 points of Sketch 1");
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        // A face pick wins: Hole then places one hole there, as before.
        s.selection = vec![sketch];
        s.picks = vec![PickedPart { body: plate, part: Part::Face(0), point: [0.; 3], normal: [0., 1., 0.] }];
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
            s.selection = vec![sketch];
            assert!(s.hole_at_selected_sketch().unwrap().starts_with("Created Hole 1"));
            let hole = s.selection[0];
            assert!(matches!(s.doc.item(hole).unwrap().kind, Kind::Hole { side, .. } if side == DrillSide::PlaneSide(known)), "x = {x}");
        }
    }
}
