//! N-178. Read the actual inputs as well as testing the formatters. A refresh can
//! overwrite a worker's value, so read both deliveries independently.
use super::*;
use crate::tests::widget_tree_without_a_window;
use solid_engine::{Engine, FacePick, MeshHit, MeshPart, Plane, SketchFrame};

fn check(app: &App, cx: &Cx, stage: &str, fields: &[(&[LiveId], &str)]) {
    let wrong: Vec<_> = fields.iter().filter_map(|(path, expected)| {
        let text = app.ui.text_input(cx, path).text();
        (text != *expected).then(|| format!("{:?}: {text:?}, expected {expected:?}", path[0]))
    }).collect();
    assert!(wrong.is_empty(), "{stage}: {}", wrong.join(", "));
}

#[test]
fn placement_and_attached_placement() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let top = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(top as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = app.s.doc.add_sketch(plane);
    app.s.doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let position = [20.00002, 19.9996, 0.123456];
    let rotation = [1.0004, 2.0005, 3.0006];
    app.s.doc.set_position(stock, position);
    app.s.doc.set_rotation(stock, rotation);
    app.s.sketch_frames.insert(sketch, SketchFrame { plane, position: rotation, rotation: position });
    let mut wrong = Vec::new();
    for (id, expected) in [(stock, [position, rotation]), (sketch, [rotation, position])] {
        app.pick(&mut cx, Some(id), false);
        for (path, value) in [ids!(pos_x), ids!(pos_y), ids!(pos_z), ids!(rot_x), ids!(rot_y), ids!(rot_z)]
            .into_iter().zip(expected.into_iter().flatten()) {
            let text = app.ui.text_input(&cx, path).text();
            if text != value.to_string() { wrong.push((id, path[0], text, value)); }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn picked_sketch_point() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let sketch = app.s.inputs().rows()[0];
    let point = app.s.doc.sketch_add_point(sketch, [20.00002, 19.9996], &[]).unwrap();
    app.s.select_sketch(Some(dimensions::Pick::Point(point)), false);
    app.refresh_panels(&mut cx);
    check(&app, &cx, "U and V", &[(ids!(param0), "20.00002"), (ids!(param1), "19.9996")]);
}

#[test]
fn section_offset() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.toggle_section(&mut cx);
    app.move_section(&mut cx, 8.201903);
    check(&app, &cx, "section", &[(ids!(section_offset), "8.201903")]);
}

#[test]
fn radial_hole_before_the_guide() { radial_hole(false); }

#[test]
fn radial_hole_when_the_guide_arrives() { radial_hole(true); }

fn radial_hole(guide: bool) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_shape(stock, Shape::Cylinder { radius: 22.5, height: 40. });
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let point = [22.5, 0., 0.];
    let normal = [1., 0., 0.];
    let face = mesh.face_at(point, normal).unwrap();
    let mut pick = mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal }).unwrap().unwrap();
    pick.location.from_end = 9.837769;
    pick.location.angle = 19.9996;
    let hole = app.s.doc.hole_on_cylinder(stock, pick, 4.2).unwrap();
    app.pick(&mut cx, Some(hole), false);
    if guide {
        app.s.hole_inputs.insert(stock, mesh);
        assert!(app.s.cylinder_hole_guide(hole).is_some());
        app.refresh_measure(&mut cx);
    }
    check(&app, &cx, "round face", &[(ids!(param2), "9.837769"), (ids!(param3), "19.9996")]);
}

#[test]
fn flat_hole_worker_reply() { flat_hole(false, false); }

#[test]
fn flat_hole_panel_refresh() { flat_hole(false, true); }

#[test]
fn edge_distances_worker_reply() { flat_hole(true, false); }

#[test]
fn edge_distances_panel_refresh() { flat_hole(true, true); }

fn flat_hole(edges: bool, refresh: bool) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let at = FacePick { point: [8.00002, 10., -3.123456], normal: [0., 1., 0.] };
    let hole = app.s.doc.hole(stock, 3., None, at).unwrap();
    if edges {
        let face = mesh.face_at(at.point, at.normal).unwrap();
        let grid = solid_engine::HolePlacement::new(&mesh, solid_engine::placement_matrix([0.; 3], [0.; 3]),
            at, mesh.face_name(face as usize)).unwrap();
        let picks = [[20., 10., 0.], [0., 10., -15.]].map(|p| grid.edge_at(mesh.edge_at(p).unwrap() as usize, p).unwrap());
        let (_, names) = grid.from_edges(&picks).unwrap();
        app.s.doc.set_pick_names(hole, names);
    }
    app.s.hole_inputs.insert(stock, mesh);
    app.pick(&mut cx, Some(hole), false);
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.shown_hole_face.is_none() {
        assert!(std::time::Instant::now() < deadline, "waiting for the flat Hole's coordinates");
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    if refresh { app.refresh_panels(&mut cx); }
    let [x, y] = if edges { ["11.99998", "11.876544"] } else { ["8.00002", "3.123456"] };
    check(&app, &cx, "flat face", &[(ids!(param2), x), (ids!(param3), y)]);
}
