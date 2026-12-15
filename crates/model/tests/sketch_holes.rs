//! v0.31: a Hole at the free-standing points of a sketch (N-080). Volumes are checked against
//! formulas worked out from the box and the screw preset; positions against the circles
//! the exact kernel reports at the bottom of each hole.
use solid_engine::{Constraint, Engine, Mesh, MeshEngine, ProjectedCurve, ProjectedEdge};
use solid_model::{Document, HoleKind, HoleSpec, ItemId, Metric, Shape, ShapeKind};
use std::f64::consts::PI;
use std::sync::Arc;

const W: f64 = 100.;
const H: f64 = 10.;
const D: f64 = 60.;

#[test]
fn a_mixed_mirror_drills_the_reflected_point_and_moves_it_with_its_seed() {
    use solid_model::{SketchDatum, SketchPatternMember as Member};
    let mut plate = plate_with_sketch();
    let sketch = plate.sketch;
    let axis = plate.doc.sketch_datum(sketch, SketchDatum::VerticalAxis).unwrap();
    let seed = plate.doc.sketch_add_point(sketch, [25., 10.], &[]).unwrap();
    plate.doc.sketch_add(sketch, solid_engine::Outline::Circle { center: [18., -12.], radius: 3. }).unwrap();
    let geometry = plate.doc.sketch_geometry(sketch).unwrap();
    let (curve, circle) = *geometry.curves.last().unwrap();
    let on_axis = plate.doc.sketch_add_point(sketch, [0., 18.], &[]).unwrap();
    let revision = plate.doc.revision();
    for bad in [on_axis, circle.center().unwrap()] {
        assert!(plate.doc.sketch_mirror_members(sketch, &[Member::Point(bad), Member::Curve(curve)], axis).is_err());
        assert_eq!(plate.doc.revision(), revision);
    }
    assert!(plate.doc.undo());
    let copied = plate.doc.sketch_mirror_members(sketch, &[Member::Curve(curve), Member::Point(seed)], axis).unwrap();
    let [Member::Curve(_), Member::Point(copy)] = copied[..] else { panic!("wrong members: {copied:?}") };
    let assert_points = |doc: &Document, u: f64| {
        let positions = doc.sketch_hole_points(sketch);
        assert_eq!(positions.len(), 2);
        for (id, x) in [(seed, u), (copy, -u)] {
            let at = positions.iter().find(|r| r.0 == id).unwrap().1;
            assert!((at[0] - x).abs() < 1e-6 && (at[1] - 10.).abs() < 1e-6, "{at:?}");
        }
    };
    assert_points(&plate.doc, 25.);
    let hole = plate.doc.hole_at_sketch_points(plate.plate, sketch, HoleSpec::default(), 6., None).unwrap();
    let expected = W * H * D - 2. * PI * 9. * H;
    assert!(close(plate.body(hole).volume, expected));
    plate.doc.sketch_move_point(sketch, seed, [30., 10.]).unwrap();
    assert_points(&plate.doc, 30.);
    assert!(close(plate.body(hole).volume, expected));
    let reopened = Document::from_json(&plate.doc.to_json()).unwrap();
    assert_points(&reopened, 30.);
}

fn counterbore_m5() -> (HoleSpec, f64) {
    HoleSpec::preset(HoleKind::Counterbore, Metric::named("M5").unwrap())
}

/// Removed by one through M5 counterbore in a plate H thick: the seat 10 x 5.4, the rest 5.5.
fn m5_counterbore_volume() -> f64 {
    PI * 25. * 5.4 + PI * 2.75f64.powi(2) * (H - 5.4)
}

struct Plate {
    doc: Document,
    plate: ItemId,
    sketch: ItemId,
    engine: MeshEngine,
    /// The four converted boundary lines: u = +W/2, u = -W/2, v = +D/2, v = -D/2.
    sides: [u32; 4],
}

fn plate_with_sketch() -> Plate {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: W, height: H, depth: D });
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., H / 2., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let side = |axis: usize, at: f64| -> ProjectedEdge {
        edges.iter().find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if a[axis] == at && b[axis] == at))
            .unwrap_or_else(|| panic!("no boundary line at {axis} = {at}")).clone()
    };
    let lines = [side(0, W / 2.), side(0, -W / 2.), side(1, D / 2.), side(1, -D / 2.)];
    let ids = doc.convert_edges(sketch, &lines, true).unwrap();
    Plate { doc, plate, sketch, engine, sides: [ids[0], ids[1], ids[2], ids[3]] }
}

impl Plate {
    /// A point dimensioned `du` from the nearer u side and `dv` from the nearer v side.
    fn point(&mut self, corner: [f64; 2], du: f64, dv: f64) -> (u32, [u32; 2]) {
        let at = [corner[0] * (W / 2. - du), corner[1] * (D / 2. - dv)];
        let p = self.doc.sketch_add_point(self.sketch, at, &[]).unwrap();
        let u_line = if corner[0] > 0. { self.sides[0] } else { self.sides[1] };
        let v_line = if corner[1] > 0. { self.sides[2] } else { self.sides[3] };
        let dims = self.doc.sketch_constrain_many(self.sketch, &[
            Constraint::DistanceToLine(p, u_line, du),
            Constraint::DistanceToLine(p, v_line, dv),
        ]).unwrap();
        (p, [dims[0], dims[1]])
    }

    fn body(&mut self, id: ItemId) -> Arc<Mesh> {
        let solid = self.doc.tagged_solid_of(id).unwrap();
        self.engine.build(&solid).unwrap_or_else(|e| panic!("{e}"))
    }

    fn error(&mut self, id: ItemId) -> String {
        let solid = self.doc.tagged_solid_of(id).unwrap();
        self.engine.build(&solid).err().expect("the build should fail").message
    }
}

/// Centres (x, z) of the round edges of this diameter at height y, in the body's frame, sorted.
fn circles(mesh: &Mesh, diameter: f64, y: f64) -> Vec<[f64; 2]> {
    let mut found: Vec<[f64; 2]> = (0..mesh.edge_info.len())
        .filter_map(|i| mesh.round_edge(i))
        .filter(|r| (r.diameter - diameter).abs() < 1e-6 && (r.center[1] - y).abs() < 1e-6)
        .map(|r| [r.center[0], r.center[2]])
        .collect();
    found.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    found.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    found
}

fn abs_sorted(points: &[[f64; 2]]) -> Vec<[i64; 2]> {
    let mut out: Vec<_> = points.iter().map(|p| [(p[0].abs() * 1e6).round() as i64, (p[1].abs() * 1e6).round() as i64]).collect();
    out.sort();
    out
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4 * b.abs().max(1.)
}

#[test]
fn a_point_ring_drills_six_then_eight_holes_and_keeps_its_existing_point_ids() {
    use solid_model::{SketchDatum, SketchPatternLayout, SketchPatternMember};
    let mut p = plate_with_sketch();
    let seed = p.doc.sketch_add_point(p.sketch, [19., 0.], &[]).unwrap();
    let pivot = p.doc.sketch_datum(p.sketch, SketchDatum::Origin).unwrap();
    let ring = |count| SketchPatternLayout::Ring { count, pivot };
    let first = p.doc.create_sketch_pattern_members(p.sketch, &[SketchPatternMember::Point(seed)], ring(6)).unwrap();
    assert_eq!(first.len(), 5);
    assert_eq!(p.doc.sketch_hole_points(p.sketch).len(), 6);
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 5., None).unwrap();
    assert!(close(p.body(hole).volume, W * H * D - 6. * PI * 2.5f64.powi(2) * H));
    let saved = p.doc.to_json();
    assert!(saved.contains(r#""version": 35"#));
    p.doc = Document::from_json(&saved).unwrap();
    assert_eq!(p.doc.to_json(), saved);
    let grown = p.doc.edit_sketch_pattern_members(p.sketch, first[0], ring(8)).unwrap();
    assert_eq!(grown.len(), 7);
    assert_eq!(grown[..5], first);
    assert!(close(p.body(hole).volume, W * H * D - 8. * PI * 2.5f64.powi(2) * H));
    let points = p.doc.sketch_hole_points(p.sketch);
    assert_eq!(points.len(), 8);
    for (slot, (_, [u, v])) in points.iter().enumerate() {
        let (sin, cos) = (slot as f64 * std::f64::consts::TAU / 8.).sin_cos();
        assert!((u - 19. * cos).hypot(v - 19. * sin) < 1e-6, "{slot}: {u}, {v}");
    }
    p.doc.edit_sketch_pattern_members(p.sketch, first[0], ring(3)).unwrap();
    assert_eq!(p.doc.sketch_hole_points(p.sketch).len(), 3);
    assert!(close(p.body(hole).volume, W * H * D - 3. * PI * 2.5f64.powi(2) * H));
    assert!(p.doc.undo());
    assert_eq!(p.doc.sketch_hole_points(p.sketch), points);
}

#[test]
fn a_sketch_hole_reopens_with_its_point_and_an_editable_pattern_in_version_31() {
    use solid_engine::Outline;
    use solid_model::{DrawRelation, SketchRowDirection};
    let mut p = plate_with_sketch();
    let point = p.doc.sketch_add_point(p.sketch, [0.; 2], &[DrawRelation::Origin(0)]).unwrap();
    let outline = p.doc.try_sketch_add(p.sketch, Outline::Circle { center: [12., 0.], radius: 2. }).unwrap();
    let seed = p.doc.item(p.sketch).and_then(|item| match &item.kind {
        solid_model::Kind::Sketch(s) => s.outlines.iter().find(|o| o.0 == outline).map(|o| o.1[0]),
        _ => None,
    }).unwrap();
    p.doc.sketch_row(p.sketch, &[seed], 3, 12., SketchRowDirection::Y).unwrap();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 5., None).unwrap();
    let saved = p.doc.to_json();
    // Version 33 since v0.32.1: the Hole keeps the side its plane is on (N-088).
    assert!(saved.contains("\"version\": 33"));
    let reopened = Document::from_json(&saved).unwrap();
    assert_eq!(reopened.to_json(), saved);
    assert_eq!(reopened.hole_sketch(hole), Some(p.sketch));
    assert_eq!(reopened.sketch_hole_points(p.sketch), [(point, [0.; 2])]);
}

#[test]
fn four_points_dimensioned_to_the_edges_make_one_counterbored_hole_feature() {
    let mut p = plate_with_sketch();
    let mut dims = Vec::new();
    for corner in [[1., 1.], [1., -1.], [-1., 1.], [-1., -1.]] {
        dims.push(p.point(corner, 10., 10.));
    }
    assert_eq!(p.doc.sketch_hole_points(p.sketch).len(), 4);
    let (spec, diameter) = counterbore_m5();
    let roots_before = p.doc.roots().len();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, spec, diameter, None).unwrap();
    // One row: the plate's root is the Hole and the sketch sits under it.
    assert_eq!(p.doc.roots().len(), roots_before - 1);
    assert_eq!(p.doc.inputs_of(hole).iter().map(|i| i.id).collect::<Vec<_>>(), [p.plate, p.sketch]);
    assert_eq!(p.doc.hole_positions_text(hole).unwrap(), "At the 4 points of Sketch 1");
    let body = p.body(hole);
    assert!(body.exact);
    assert!(close(body.volume, W * H * D - 4. * m5_counterbore_volume()), "{}", body.volume);
    let centres = circles(&body, 5.5, -H / 2.);
    assert_eq!(abs_sorted(&centres), abs_sorted(&[[40., 20.]; 4]), "{centres:?}");
    assert_eq!(centres.len(), 4);

    // A fifth point at the sketch origin, the middle of the face.
    let fifth = p.doc.sketch_add_point(p.sketch, [0., 0.], &[]).unwrap();
    let body = p.body(hole);
    assert!(close(body.volume, W * H * D - 5. * m5_counterbore_volume()), "{}", body.volume);
    assert!(circles(&body, 5.5, -H / 2.).iter().any(|c| c[0].abs() < 1e-6 && c[1].abs() < 1e-6));

    // One 10 becomes 15: that hole moves 5 towards the middle and the others stay.
    let (_, [du, _]) = dims[0];
    p.doc.sketch_set_dimension(p.sketch, du, 15.).unwrap();
    let body = p.body(hole);
    assert!(close(body.volume, W * H * D - 5. * m5_counterbore_volume()));
    let centres = circles(&body, 5.5, -H / 2.);
    assert_eq!(abs_sorted(&centres), abs_sorted(&[[35., 20.], [40., 20.], [40., 20.], [40., 20.], [0., 0.]]), "{centres:?}");

    // The plate grows: every hole keeps its distances to its own edges.
    p.doc.set_shape(p.plate, Shape::Box { width: 140., height: H, depth: D });
    let body = p.body(hole);
    assert!(close(body.volume, 140. * H * D - 5. * m5_counterbore_volume()));
    let centres = circles(&body, 5.5, -H / 2.);
    assert_eq!(abs_sorted(&centres), abs_sorted(&[[55., 20.], [60., 20.], [60., 20.], [60., 20.], [0., 0.]]), "{centres:?}");

    // Save and reopen: the same text and the same part, and no coordinates in the Hole.
    let text = p.doc.to_json();
    assert!(text.contains("\"version\": 33"), "{text}");
    let hole_row = text.lines().find(|l| l.contains("\"hole\"")).unwrap();
    assert!(hole_row.contains("\"sketch\"") && !hole_row.contains("\"at\""), "{hole_row}");
    // Reopening solves the sketch again (its stored pose may move by solver roundoff).
    let opened = Document::from_json(&text).unwrap();
    assert_eq!(opened.to_json().lines().find(|l| l.contains("\"hole\"")).unwrap(), hole_row);
    let older = text.replace("\"version\": 33", "\"version\": 29");
    let refusal = Document::from_json(&older).err().expect("version 29 cannot hold a sketch hole");
    assert!(refusal.contains("file version 30"), "{refusal}");
    let again = p.engine.build(&opened.tagged_solid_of(hole).unwrap()).unwrap();
    assert!(close(again.volume, body.volume));

    // Deleting a point takes its hole away and leaves the others.
    p.doc.sketch_remove_points(p.sketch, &[fifth]).unwrap();
    let body = p.body(hole);
    assert!(close(body.volume, 140. * H * D - 4. * m5_counterbore_volume()));
    assert!(!circles(&body, 5.5, -H / 2.).iter().any(|c| c[0].abs() < 1e-6));
    assert!(p.doc.undo());
    assert!(close(p.body(hole).volume, 140. * H * D - 5. * m5_counterbore_volume()));
    assert!(p.doc.redo());
    assert_eq!(p.doc.hole_positions_text(hole).unwrap(), "At the 4 points of Sketch 1");
}

#[test]
fn a_named_hole_face_stays_on_its_point_and_is_gone_with_it() {
    let mut p = plate_with_sketch();
    let (a, _) = p.point([1., 1.], 10., 10.);
    let (b, _) = p.point([-1., -1.], 10., 10.);
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 6., None).unwrap();
    let body = p.body(hole);
    let centres = circles(&body, 6., -H / 2.);
    assert_eq!(centres.len(), 2);
    // The wall of the hole whose centre has positive x, picked from inside the hole.
    let c = centres.iter().copied().find(|c| c[0] > 0.).unwrap();
    let wall = body.face_at([c[0] + 3., 0., c[1]], [-1., 0., 0.]).unwrap() as usize;
    let name = body.face_name(wall).cloned().expect("the wall has a unique name");
    let a_is_positive = {
        // Which point made that hole: remove b and see whether the wall is still there.
        let mut probe = Document::from_json(&p.doc.to_json()).unwrap();
        probe.sketch_remove_points(p.sketch, &[b]).unwrap();
        let mesh = p.engine.build(&probe.tagged_solid_of(hole).unwrap()).unwrap();
        circles(&mesh, 6., -H / 2.)[0][0] > 0.
    };
    let (mine, other) = if a_is_positive { (a, b) } else { (b, a) };
    // A third point, made after: the wall keeps its name and its place.
    p.doc.sketch_add_point(p.sketch, [0., 0.], &[]).unwrap();
    let body = p.body(hole);
    let i = body.named_face_index(&name).unwrap();
    let m = body.face_info[i].middle;
    assert!(((m[0] - c[0]).powi(2) + (m[2] - c[1]).powi(2)).sqrt() - 3. < 1e-3, "{m:?}");
    // The other original point goes: still the same hole.
    p.doc.sketch_remove_points(p.sketch, &[other]).unwrap();
    let body = p.body(hole);
    let i = body.named_face_index(&name).unwrap();
    let m = body.face_info[i].middle;
    assert!(((m[0] - c[0]).powi(2) + (m[2] - c[1]).powi(2)).sqrt() - 3. < 1e-3, "{m:?}");
    // Its own point goes: the name says plainly that its face is gone.
    p.doc.sketch_remove_points(p.sketch, &[mine]).unwrap();
    let body = p.body(hole);
    let err = body.named_face_index(&name).unwrap_err();
    assert!(err.is_missing_pick() && err.message.contains("is gone"), "{}", err.message);
}

#[test]
fn neighbours_none_one_forty_and_two_in_one_place() {
    // None: the command says so and the document is unchanged.
    let mut p = plate_with_sketch();
    let before = p.doc.items().to_vec();
    let err = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 5., None).unwrap_err();
    assert_eq!(err, "Sketch 1 has no points.");
    assert_eq!(p.doc.items(), before);
    // Construction geometry and rectangle corners are not positions.
    p.doc.try_sketch_add(p.sketch, solid_engine::Outline::Rect { center: [0., 0.], size: [20., 10.] }).unwrap();
    assert!(p.doc.sketch_hole_points(p.sketch).is_empty());

    // One. Making the Hole is one undo step; suppressed, it passes the plate through.
    let mut p = plate_with_sketch();
    p.point([1., 1.], 10., 10.);
    let before = p.doc.items().to_vec();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 5., None).unwrap();
    let made = p.doc.items().to_vec();
    assert!(p.doc.undo());
    assert_eq!(p.doc.items(), before);
    assert!(p.doc.redo());
    assert_eq!(p.doc.items(), made);
    assert!(p.doc.set_suppressed(hole, true));
    assert!(close(p.body(hole).volume, W * H * D));
    assert!(p.doc.undo());
    assert_eq!(p.doc.hole_positions_text(hole).unwrap(), "At the point of Sketch 1");
    let body = p.body(hole);
    assert!(body.exact && close(body.volume, W * H * D - PI * 6.25 * H), "{}", body.volume);
    // Its last point deleted: the Hole fails, names its sketch and passes its body on.
    let point = p.doc.sketch_hole_points(p.sketch)[0].0;
    p.doc.sketch_remove_points(p.sketch, &[point]).unwrap();
    assert_eq!(p.error(hole), "Hole 1: Sketch 1 has no points.");
    let history = p.doc.build_history(hole, &mut MeshEngine::new(), &|| false).unwrap();
    assert!(history.rows[&hole].reason().is_some_and(|r| r.contains("Sketch 1 has no points")));
    assert!(close(history.rows[&hole].mesh.as_ref().unwrap().volume, W * H * D));

    // Two in one place make one hole.
    let mut p = plate_with_sketch();
    p.point([1., 1.], 10., 10.);
    p.point([1., 1.], 10., 10.);
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 5., Some(4.)).unwrap();
    let body = p.body(hole);
    assert!(close(body.volume, W * H * D - PI * 6.25 * 4.), "{}", body.volume);

}

#[test]
fn neighbours_at_the_edge_of_the_face() {
    // On the edge: half a hole.
    let mut p = plate_with_sketch();
    p.doc.sketch_add_point(p.sketch, [W / 2., 0.], &[]).unwrap();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 8., None).unwrap();
    let body = p.body(hole);
    assert!(close(body.volume, W * H * D - PI * 16. * H / 2.), "{}", body.volume);

    // Just off the face, with another point on it: its axis misses the plate, but its rim
    // takes the plate's side, so it is drilled from where it was put (the ruling on hole3's
    // reviews): the segment of the drill past a chord 0.5 from its centre, through the plate.
    let mut p = plate_with_sketch();
    p.doc.sketch_add_point(p.sketch, [0., 0.], &[]).unwrap();
    p.doc.sketch_add_point(p.sketch, [W / 2. + 0.5, 0.], &[]).unwrap();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 8., None).unwrap();
    let body = p.body(hole);
    let segment = 16. * (0.5f64 / 4.).acos() - 0.5 * (16f64 - 0.25).sqrt();
    assert!(body.exact && close(body.volume, W * H * D - PI * 16. * H - segment * H), "{}", body.volume);
    assert!(body.left_out.is_empty(), "{:?}", body.left_out);
    // Wholly off: left out and said, and the other point is drilled.
    let mut p = plate_with_sketch();
    p.doc.sketch_add_point(p.sketch, [0., 0.], &[]).unwrap();
    p.doc.sketch_add_point(p.sketch, [W / 2. + 5., 0.], &[]).unwrap();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 8., None).unwrap();
    let body = p.body(hole);
    assert!(body.exact && close(body.volume, W * H * D - PI * 16. * H), "{}", body.volume);
    assert_eq!(body.left_out.iter().map(|c| c.kind).collect::<Vec<_>>(), [solid_engine::LeftOutKind::OffPart], "{:?}", body.left_out);
    // A Hole of that one point alone fails and names it, as before.
    let mut p = plate_with_sketch();
    p.doc.sketch_add_point(p.sketch, [W / 2. + 0.5, 0.], &[]).unwrap();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 8., None).unwrap();
    // The point is called by the name Edit Sketch gives it, its id (N-367): the four lines
    // taken from the face's edges hold points 1 to 8, so the one point added is Point 9.
    assert_eq!(p.error(hole), "Hole 1: Point 9 of Sketch 1 is not over the part: its axis misses it.");
    let history = p.doc.build_history(hole, &mut MeshEngine::new(), &|| false).unwrap();
    assert!(close(history.rows[&hole].mesh.as_ref().unwrap().volume, W * H * D), "no hole is made when its one point is off");

    // A counterbore whose seat breaks the edge: centre 4 from the edge, seat radius 5.
    let mut p = plate_with_sketch();
    p.doc.sketch_add_point(p.sketch, [W / 2. - 4., 0.], &[]).unwrap();
    let (spec, diameter) = counterbore_m5();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, spec, diameter, None).unwrap();
    let body = p.body(hole);
    let (r, d) = (5f64, 4f64);
    let outside = r * r * (d / r).acos() - d * (r * r - d * d).sqrt();
    let removed = (PI * r * r - outside) * 5.4 + PI * 2.75f64.powi(2) * (H - 5.4);
    assert!(close(body.volume, W * H * D - removed), "{} {}", body.volume, W * H * D - removed);
}

#[test]
fn a_sketch_on_a_plane_drills_to_the_part_wherever_the_plane_lies() {
    // v0.31 drilled only where the plane touched the part; v0.32 drills to the part from a
    // plane over it, touching it or inside it (N-083). The plate's top is at H.
    use solid_engine::Plane;
    use solid_model::{PlaneSupport, ReferencePlane};
    for offset in [H, H + 5., H / 2.] {
        let mut doc = Document::new();
        let plate = doc.add(ShapeKind::Box);
        doc.set_shape(plate, Shape::Box { width: W, height: H, depth: D });
        let datum = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset }, vec![]).unwrap();
        let sketch = doc.add_sketch_on_plane(datum).unwrap();
        doc.sketch_add_point(sketch, [10., 10.], &[]).unwrap();
        doc.sketch_add_point(sketch, [-20., 5.], &[]).unwrap();
        let hole = doc.hole_at_sketch_points(plate, sketch, HoleSpec::default(), 5., None).unwrap();
        let body = MeshEngine::new().build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
        assert!(body.exact && close(body.volume, W * H * D - 2. * PI * 6.25 * H), "{offset}: {}", body.volume);
        // Blind 4 from the top, wherever the plane is.
        assert!(doc.set_hole(hole, 5., Some(4.)));
        let body = MeshEngine::new().build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
        assert!(body.exact && close(body.volume, W * H * D - 2. * PI * 6.25 * 4.), "{offset}: {}", body.volume);
        assert_eq!(circles(&body, 5., H / 2. - 4.).len(), 2, "{offset}: the floors are 4 below the top");
    }
}

#[test]
fn rolled_back_mirrored_undone_and_deleted() {
    // Made while rolled back to the plate, under a Shell that was already there.
    let mut p = plate_with_sketch();
    p.point([1., 1.], 10., 10.);
    p.point([-1., 1.], 10., 10.);
    let shell = p.doc.shell(p.plate, 1., None).unwrap();
    let before = p.doc.items().to_vec();
    let (plate, sketch) = (p.plate, p.sketch);
    let hole = p.doc.wrap_body(plate, |doc| doc.hole_at_sketch_points(plate, sketch, HoleSpec::default(), 4., None).ok()).unwrap();
    assert_eq!(p.doc.inputs_of(shell)[0].id, hole);
    assert!(close(p.body(hole).volume, W * H * D - 2. * PI * 4. * H));
    assert!(p.doc.undo());
    assert_eq!(p.doc.items(), before);
    assert!(p.doc.redo());
    assert_eq!(p.doc.inputs_of(shell)[0].id, hole);

    // A Mirror of the Hole as a feature repeats every one of its holes.
    let mut p = plate_with_sketch();
    let world = p.doc.item(p.sketch).unwrap().position;
    p.point([1., 1.], 10., 10.);
    p.point([1., -1.], 20., 10.);
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 4., None).unwrap();
    let mirror = p.doc.mirror_with_mode(hole, solid_engine::Plane3::Yz, 0., true, false).unwrap();
    let body = p.body(mirror);
    assert!(close(body.volume, W * H * D - 4. * PI * 4. * H), "{}", body.volume);
    // The Mirror sits at the origin and the Hole carries the plate's place, 5 up.
    assert_eq!(abs_sorted(&circles(&body, 4., 0.)), abs_sorted(&[[40., 20.], [40., 20.], [30., 20.], [30., 20.]]));
    p.doc.sketch_add_point(p.sketch, [5., 0.], &[]).unwrap();
    let body = p.body(mirror);
    assert!(close(body.volume, W * H * D - 6. * PI * 4. * H), "the new hole is mirrored too: {}", body.volume);
    assert!(p.doc.undo());

    // The sketch cannot be deleted while the Hole uses it; deleting the Hole keeps it, in place.
    let err = p.doc.delete_features(&[p.sketch]).unwrap_err();
    // Hole 1 is repeated by the Mirror, so deleting it is not the way out here.
    assert_eq!(err, "Sketch 1 was not deleted: Hole 1 is built on it. Press Shift+Delete to delete the whole part");
    p.doc.delete_features(&[mirror]).unwrap();
    let (_, message, _) = p.doc.delete_features(&[hole]).unwrap();
    assert!(message.contains("Sketch 1 stay"), "{message}");
    assert!(p.doc.parent_of(p.sketch).is_none());
    let kept = p.doc.item(p.sketch).unwrap().position;
    assert!((0..3).all(|i| (kept[i] - world[i]).abs() < 1e-9), "{kept:?} {world:?}");
    assert!(p.doc.undo() && p.doc.undo());
    assert_eq!(p.doc.inputs_of(hole).len(), 2);
    assert!(close(p.body(mirror).volume, W * H * D - 4. * PI * 4. * H));
}

#[test]
fn a_point_on_the_centre_of_a_boss_rim_is_a_concentric_hole_that_follows_the_boss() {
    use solid_engine::Outline;
    use solid_model::{CombineMode, DrawRelation};
    let mut p = plate_with_sketch();
    // A boss: a circle on the plate's top, raised 6.
    p.doc.try_sketch_add(p.sketch, Outline::Circle { center: [20., 0.], radius: 8. }).unwrap();
    let (part, extrude) = p.doc.extrude_on_body(CombineMode::Union, p.plate, p.sketch, 6.).unwrap();
    let boss_sketch = p.sketch;
    let mesh = p.body(part);
    // The Union sits at the origin; the plate inside it carries its place, 5 up.
    let top = H + 6.;
    let f = mesh.face_at([20., top, 0.], [0., 1., 0.]).expect("the boss top") as usize;
    let (name, grid, plane) = mesh.sketch_support(f).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let rim = edges.iter().find(|e| matches!(e.curve, Some(ProjectedCurve::Circle { radius, .. }) if (radius - 8.).abs() < 1e-6))
        .expect("the boss rim").clone();
    let sketch = p.doc.add_sketch(plane);
    p.doc.attach_sketch(sketch, part, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let circle = p.doc.convert_edges(sketch, &[rim], true).unwrap()[0];
    let g = p.doc.sketch_geometry(sketch).unwrap();
    let (_, curve) = g.curves.iter().find(|c| c.0 == circle).unwrap();
    let centre = curve.center().unwrap();
    let at = g.points.iter().find(|q| q.0 == centre).unwrap().1;
    let point = p.doc.sketch_add_point(sketch, at, &[DrawRelation::Coincident(0, centre)]).unwrap();
    assert_eq!(p.doc.sketch_hole_points(sketch).iter().map(|q| q.0).collect::<Vec<_>>(), [point]);
    let (spec, drill) = HoleSpec::preset(HoleKind::Tapped, Metric::named("M4").unwrap());
    let hole = p.doc.hole_at_sketch_points(part, sketch, spec, drill, Some(8.)).unwrap();
    let boss = PI * 64. * 6.;
    let bore = PI * (drill / 2.).powi(2) * 8.;
    let body = p.body(hole);
    assert!(body.exact && close(body.volume, W * H * D + boss - bore), "{}", body.volume);
    let floor = top - 8.;
    let axis = |body: &Mesh| circles(body, drill, floor);
    assert_eq!(axis(&body).len(), 1);
    let before = axis(&body)[0];
    assert!((before[0] - 20.).abs() < 1e-6 && before[1].abs() < 1e-6, "{before:?}");

    // Move the boss: the hole stays on its axis.
    let g = p.doc.sketch_geometry(boss_sketch).unwrap();
    let boss_centre = g.curves.iter().find_map(|(_, c)| c.center()).unwrap();
    p.doc.sketch_move_point(boss_sketch, boss_centre, [-25., 10.]).unwrap();
    let body = p.body(hole);
    assert!(close(body.volume, W * H * D + boss - bore), "{}", body.volume);
    let after = axis(&body);
    assert_eq!(after.len(), 1);
    assert!((after[0][0] + 25.).abs() < 1e-6 && (after[0][1].abs() - 10.).abs() < 1e-6, "{after:?}");
    let _ = extrude;
    // Undo puts the boss back, and the hole with it.
    assert!(p.doc.undo());
    let back = axis(&p.body(hole));
    assert!((back[0][0] - 20.).abs() < 1e-6, "{back:?}");
}

#[test]
fn a_hole_on_a_face_takes_its_positions_from_a_new_sketch_and_undo_puts_it_back() {
    let mut p = plate_with_sketch();
    let at = solid_engine::FacePick { point: [20., H / 2., 10.], normal: [0., 1., 0.] };
    let hole = p.doc.hole(p.plate, 6., None, at).unwrap();
    let single = p.body(hole).volume;
    assert!(close(single, W * H * D - PI * 9. * H));
    let before = p.doc.items().to_vec();
    // The window adds the hole's own position as the first point, in sketch coordinates.
    p.doc.sketch_add_point(p.sketch, [20., -10.], &[]).unwrap();
    p.doc.hole_to_sketch_points(hole, p.sketch).unwrap();
    assert_eq!(p.doc.hole_sketch(hole), Some(p.sketch));
    let body = p.body(hole);
    assert!(close(body.volume, single), "{}", body.volume);
    assert_eq!(abs_sorted(&circles(&body, 6., -H / 2.)), abs_sorted(&[[20., 10.]]));
    p.doc.sketch_add_point(p.sketch, [-20., 0.], &[]).unwrap();
    assert!(close(p.body(hole).volume, W * H * D - 2. * PI * 9. * H));
    // Its X, Y and two-edge placements no longer apply; a repick is refused.
    assert!(!p.doc.set_hole_pick(hole, at));
    // Three steps: the first point, the change of placement, the second point.
    assert!(p.doc.undo() && p.doc.undo() && p.doc.undo());
    assert_eq!(p.doc.items(), before);
}

#[test]
fn the_top_of_a_plate_drilled_at_sketch_points_can_carry_a_new_sketch() {
    let mut p = plate_with_sketch();
    let mut dims = vec![];
    for corner in [[1., 1.], [1., -1.], [-1., 1.], [-1., -1.]] { dims.push(p.point(corner, 10., 10.).1); }
    p.doc.sketch_add_point(p.sketch, [0., 0.], &[]).unwrap();
    let (spec, diameter) = counterbore_m5();
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, spec, diameter, None).unwrap();
    // The demo's part: one hole moved to 15 and the plate grown to 140. One extrusion of
    // these circles lost every face name in the kernel (topology::face::p2, status 1001).
    p.doc.sketch_set_dimension(p.sketch, dims[0][0], 15.).unwrap();
    p.doc.set_shape(p.plate, Shape::Box { width: 140., height: H, depth: D });
    let body = p.body(hole);
    assert!(body.exact);
    let face = body.face_at([-20., H / 2., 8.], [0., 1., 0.]).unwrap() as usize;
    assert!(body.face_names.iter().all(Option::is_some), "every face keeps its name");
    assert!(body.face_name(face).is_some(), "the top face has a unique name");
    assert!(body.sketch_support(face).is_some(), "and can carry a sketch");
}
