//! The seed, drawing plane and gesture are independent. A world axis parallel to the
//! disk's normal passes through its centre. The other axes miss the offset disk.
use super::*;
use crate::tests::temp_place::TempPlace;
use solid_engine::{FacePick, HoleShape, MeshHit, MeshPart, Outline, Plane};
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Seed { Body, FlatHole, RadialHole, Cut, Counterbore }
#[derive(Clone, Copy, Debug)]
enum Reference { Wall, Rim, Straight }
#[derive(Clone, Copy, Debug)]
enum Given { Before(Reference), After(Reference), World(Axis), None, Escape }

const SEEDS: [Seed; 5] = [Seed::Body, Seed::FlatHole, Seed::RadialHole, Seed::Cut, Seed::Counterbore];
const PLANES: [(Plane, bool); 4] = [(Plane::Xz, false), (Plane::Xy, false), (Plane::Yz, false), (Plane::Xy, true)];
const ROUTES: [Given; 11] = [Given::Before(Reference::Wall), Given::Before(Reference::Rim), Given::After(Reference::Wall), Given::After(Reference::Rim),
    Given::Before(Reference::Straight), Given::After(Reference::Straight), Given::World(Axis::X), Given::World(Axis::Y), Given::World(Axis::Z), Given::None, Given::Escape];

const R: f64 = 20.;
const HEIGHT: f64 = 4.;

fn exact(doc: &Document, row: ItemId) -> Arc<Mesh> {
    let mesh = MeshEngine::new().build_within(&doc.tagged_solid_of(row).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

fn document(seed: Seed, plane: Plane, with_straight_edge: bool) -> (Document, ItemId) {
    let mut d = Document::new();
    let sketch = d.add_sketch(plane);
    d.sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: R }).unwrap();
    if with_straight_edge {
        // One axial edge of a square through-opening lies on the centreline.
        d.sketch_add(sketch, Outline::Rect { center: [-2., -2.], size: [4., 4.] }).unwrap();
    }
    let disk = d.extrude(sketch, HEIGHT).unwrap();
    let (u, v, n) = solid_engine::plane_axes(plane);
    let radial: [f64; 3] = std::array::from_fn(|i| (u[i] + v[i]) / 2_f64.sqrt());
    let point = |r: f64, h: f64| std::array::from_fn(|i| r * radial[i] + h * n[i]);
    let row = match seed {
        Seed::Body => disk,
        Seed::FlatHole | Seed::Counterbore => {
            let hole = d.hole(disk, 2., Some(1.5), FacePick { point: point(14., HEIGHT), normal: n }).unwrap();
            if seed == Seed::Counterbore {
                let shape = HoleShape::Counterbore { diameter: 4., depth: 0.5 };
                assert!(d.set_hole_spec(hole, solid_model::HoleSpec { shape, ..Default::default() }, 2., Some(1.5)));
            }
            hole
        }
        Seed::Cut => {
            let sketch = d.add_sketch_placed(plane, point(0., HEIGHT), [0.; 3]).unwrap();
            d.sketch_add(sketch, Outline::Rect { center: [10., 10.], size: [2., 2.] }).unwrap();
            d.extrude_on_body(CombineMode::Cut, disk, sketch, -1.5).unwrap().0
        }
        Seed::RadialHole => {
            let mesh = exact(&d, disk);
            let point = point(R, HEIGHT / 2.);
            let face = mesh.face_at(point, radial).unwrap();
            let pick = mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal: radial }).unwrap().unwrap();
            let hole = d.hole_on_cylinder(disk, pick, 2.).unwrap();
            assert!(d.set_hole(hole, 2., Some(3.)));
            hole
        }
    };
    (d, row)
}

// Centre the disk between its caps. A half-turn about an in-plane world axis maps
// the entry to the opposite cap (or wall); the other angled entries miss this thin disk.
// For the whole body, move the disk clear so its separate solids can be counted.
fn place(d: &mut Document, row: ItemId, seed: Seed, plane: Plane, turned: bool, route: Given) {
    let rotation = match (turned, route) {
        (false, _) => [0.; 3],
        (true, Given::World(Axis::Y)) => [0., 33., 0.],
        (true, Given::World(Axis::Z)) => [0., 90., 33.],
        (true, _) => [33., 0., 0.],
    };
    let frame = solid_engine::SketchFrame { plane, position: [0.; 3], rotation };
    d.set_rotation(row, rotation);
    let offset = if seed == Seed::Body { 100. } else { -HEIGHT / 2. };
    d.set_position(row, frame.axes().2.map(|x| offset * x));
}

fn round(mesh: &Mesh, body: ItemId, edge: bool, diameter: f64) -> PickedPart {
    let target = |r: solid_engine::RoundGeometry| (r.diameter - diameter).abs() < 1e-6;
    if edge {
        let i = (0..mesh.edge_info.len()).find(|&i| mesh.round_edge(i).is_some_and(target)).unwrap();
        PickedPart { body, part: Part::Edge(i as u32), point: mesh.edge_info[i].middle, normal: [0.; 3] }
    } else {
        let i = (0..mesh.face_info.len()).find(|&i| mesh.round_face(i).is_some_and(target)).unwrap();
        PickedPart { body, part: Part::Face(i as u32), point: mesh.face_info[i].middle, normal: [0.; 3] }
    }
}

fn axis_pick(mesh: &Mesh, row: ItemId, reference: Reference) -> PickedPart {
    match reference {
        Reference::Wall | Reference::Rim => round(mesh, row, matches!(reference, Reference::Rim), 2. * R),
        Reference::Straight => {
            let i = (0..mesh.edge_info.len()).find(|&i| mesh.straight_edge(i).is_some_and(|ends|
                ends.iter().any(|point| point.iter().all(|x| x.abs() < 1e-6)) &&
                (mesh.edge_info[i].length - HEIGHT).abs() < 1e-6 &&
                mesh.edge_info[i].middle.iter().filter(|x| x.abs() > 1e-6).count() == 1 &&
                // A cap edge also starts at the origin. Only the vertical edge has
                // two side faces; the cap's id has no generating curve.
                mesh.edge_name_at(i, mesh.edge_info[i].middle).is_some_and(|n| n.faces.iter().all(|f| f.curve.is_some())))).unwrap();
            PickedPart { body: row, part: Part::Edge(i as u32), point: mesh.edge_info[i].middle, normal: [0.; 3] }
        }
    }
}

fn drain(cx: &mut Cx, app: &mut App) {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Wait);
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < until, "waiting for Circular Pattern's worker");
        app.take_built(cx);
        #[cfg(feature = "testtime")]
        solid_engine::testtime::yielded();
        std::thread::yield_now();
    }
}

fn volume_removed(seed: Seed) -> f64 {
    match seed {
        Seed::Body => 0.,
        Seed::FlatHole => PI * 1.5,
        Seed::Counterbore => PI * (1. + 4. * 0.5),
        Seed::Cut => 2. * 2. * 1.5,
        Seed::RadialHole => {
            // Slice the unit-radius blind drill across its width, integrating the curved
            // entry down to the flat bottom at R-3. Substitute x = sin(t).
            let dt = PI / 4096.;
            (0..4096).map(|i| {
                let t = -PI / 2. + (f64::from(i) + 0.5) * dt;
                2. * t.cos().powi(2) * ((R * R - t.sin().powi(2)).sqrt() - (R - 3.)) * dt
            }).sum()
        }
    }
}

fn cell(seed: Seed, plane: Plane, turned: bool, route: Given, json: &str, row: ItemId, mesh: Arc<Mesh>) -> Result<(), String> {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = Document::from_json(json).unwrap();
    let place = TempPlace::new("circular-axis");
    let path = place.join("part.solid");
    app.s.doc.save(&path).unwrap();
    app.s.accept_body(row, Ok(mesh.clone()));
    // A pair about a world axis gives two known cuts even when that axis lies
    // in the plane: one on each cap. Enter the count on the command-first form.
    let pair = matches!(route, Given::World(_));
    if pair {
        app.command(&mut cx, Command::Pattern(PatternTool::Circular));
        app.ui.text_input(&cx, ids!(feature_pick_count)).set_text(&mut cx, "2");
    }
    app.pick_tree_row(&mut cx, row, false, false, false);
    if let Given::Before(edge) = route {
        app.accept_pointer_part(&mut cx, axis_pick(&mesh, row, edge), true);
    }
    let selection = app.s.selected_value();
    if pair {
        assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    } else {
        app.command(&mut cx, Command::Pattern(PatternTool::Circular));
    }
    let automatic = seed == Seed::RadialHole;
    let waits = !automatic && !matches!(route, Given::Before(_));
    let words = format!("Circular Pattern of {}: click a round face or a round edge to turn about its axis, a straight edge to turn about it, or choose X, Y or Z",
        app.s.doc.item(row).unwrap().name);
    if waits {
        let status = app.ui.label(&cx, ids!(status)).text();
        if !app.s.circular_waiting() || app.s.pending_pattern.is_some() || status != words
            || app.ui.label(&cx, ids!(circular_prompt)).text() != status || !app.ui.view(&cx, ids!(circular_choice)).visible() {
            return Err(format!("expected axis question, got {status}"));
        }
        app.s.doc.save(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), json.as_bytes());
        match route {
            Given::After(edge) => app.accept_pointer_part(&mut cx, axis_pick(&mesh, row, edge), false),
            Given::World(axis) => {
                let button = app.ui.button(&cx, ids!(choose_circular_axis)).widget_uid();
                let actions = cx.capture_actions(|cx| cx.widget_action(button, ButtonAction::Clicked(Default::default())));
                app.handle_actions(&mut cx, &actions);
                let index = [Axis::X, Axis::Y, Axis::Z].iter().position(|&a| a == axis).unwrap();
                app.choose_popup_index(&mut cx, index);
            }
            Given::None | Given::Escape => {
                let flat = mesh.face_info.iter().position(|f| f.normal.is_some()).unwrap();
                let f = &mesh.face_info[flat];
                app.accept_pointer_part(&mut cx, PickedPart { body: row, part: Part::Face(flat as u32), point: f.middle, normal: f.normal.unwrap() }, false);
                app.view_pick(&mut cx, None, false, false);
                if !app.s.circular_waiting() || !app.ui.label(&cx, ids!(status)).text().contains("round edge") {
                    return Err("a flat face or empty click ended the question".into());
                }
                if matches!(route, Given::Escape) {
                    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, ..Default::default() }));
                    if app.s.visit.is_some() || app.ui.label(&cx, ids!(status)).text() != "Circular Pattern cancelled" {
                        return Err("Escape did not cancel the axis question".into());
                    }
                }
                app.s.doc.save(&path).unwrap();
                if std::fs::read(path).unwrap() != json.as_bytes() || app.s.selected_value() != selection {
                    return Err("waiting or cancelling changed the saved part or selection".into());
                }
                return Ok(());
            }
            Given::Before(_) => unreachable!(),
        }
    }
    drain(&mut cx, &mut app);
    let id = app.s.doc.roots()[0].id;
    if id == row { return Err(app.ui.label(&cx, ids!(status)).text()); }
    // A radial Hole already supplied its support. Subsequent choices edit that same row.
    if automatic {
        match route {
            Given::World(axis) => app.choose_field_value(&mut cx, id, live_id!(param0), format!("{axis:?}")),
            Given::After(edge) => {
                app.choose_field_value(&mut cx, id, live_id!(param0), "Use Pick".into());
                app.s.accept_body(row, Ok(mesh));
                app.accept_pointer_part(&mut cx, axis_pick(&app.s.bodies[&row].mesh, row, edge), false);
                if app.s.visit.is_some() { return Err(app.ui.label(&cx, ids!(status)).text()); }
            }
            _ => {}
        }
    }
    app.s.doc.save(&path).unwrap();
    let reopened = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let item = reopened.item(id).unwrap();
    let Kind::Pattern { source, pattern, .. } = item.kind else { return Err("missing saved pattern".into()) };
    if source != row { return Err(format!("wrong seed {source}")); }
    let count = if pair { 2 } else if automatic && !matches!(route, Given::Before(_)) { 4 } else { 6 };
    if pattern.count() != count { return Err(format!("wrong count {pattern:?}")); }
    let aligned = match (route, pattern) {
        (Given::World(given), PatternKind::Circular { axis, center, .. }) if given == axis && center == [0.; 3] =>
            !turned && matches!((plane, axis), (Plane::Xy, Axis::Z) | (Plane::Xz, Axis::Y) | (Plane::Yz, Axis::X)),
        (Given::World(_), _) => return Err(format!("wrong world axis {pattern:?}")),
        (_, PatternKind::CircularPick { .. }) => {
            let name = item.pick_names[0].as_ref().unwrap();
            let edge = matches!(route, Given::Before(Reference::Rim | Reference::Straight) | Given::After(Reference::Rim | Reference::Straight));
            if name.faces.len() != if edge { 2 } else { 1 } { return Err(format!("wrong reference {name:?}")); }
            true
        }
        _ => return Err(format!("missing lasting name {pattern:?}")),
    };
    let built = MeshEngine::new().build_within(&reopened.tagged_solid_of(id).unwrap(), crate::worker_failures::GATE_WAIT)
        .map_err(|e| e.message)?;
    if !built.exact { return Err("saved body did not build exactly".into()); }
    let effective = if aligned { count } else { 2 };
    let straight = matches!(route, Given::Before(Reference::Straight) | Given::After(Reference::Straight));
    // The union of the rotated disks fills the square opening; a feature leaves it alone.
    let stock = (PI * R * R - if straight && seed != Seed::Body { 16. } else { 0. }) * HEIGHT;
    let expected = if seed == Seed::Body { stock * if aligned { 1. } else { f64::from(count) } }
        else { stock - f64::from(effective) * volume_removed(seed) };
    let observed = match seed {
        Seed::Body => (0..built.face_info.len()).filter(|&i| built.round_face(i).is_some()).count() as u32,
        // Each square blind cut leaves one 2 x 2 floor, also when the
        // engine has no per-tool Boolean report for a placed operation.
        Seed::Cut => built.face_info.iter().filter(|f| (f.area - 4.).abs() < 1e-6).count() as u32,
        _ => count - built.left_out.iter().filter(|c| c.owner == id).count() as u32,
    };
    let wanted = if seed == Seed::Body { if aligned { 1 } else { count } } else { effective };
    if observed != wanted || (built.volume - expected).abs() > 0.001 {
        return Err(format!("{observed}/{wanted} effective, {} mm3 vs {expected}", built.volume));
    }
    Ok(())
}

#[test]
fn every_seed_on_every_plane_builds_only_about_its_given_axis() {
    let mut failures = Vec::new();
    let mut cells = 0;
    for seed in SEEDS {
        for (plane, turned) in PLANES {
            let (mut disk, row) = document(seed, plane, false);
            let (mut keyed, keyed_row) = document(seed, plane, true);
            assert_eq!(row, keyed_row);
            let meshes = [exact(&disk, row), exact(&keyed, row)];
            for route in ROUTES {
                cells += 1;
                let keyed_edge = matches!(route, Given::Before(Reference::Straight) | Given::After(Reference::Straight))
                    || seed == Seed::Body && matches!(route, Given::Before(_) | Given::After(_));
                let (doc, mesh) = if keyed_edge { (&mut keyed, &meshes[1]) } else { (&mut disk, &meshes[0]) };
                place(doc, row, seed, plane, turned, route);
                if let Err(reason) = cell(seed, plane, turned, route, &doc.to_json(), row, mesh.clone()) {
                    let failure = format!("{seed:?}/{plane:?}/{turned}/{route:?}: {reason}");
                    eprintln!("{failure}");
                    failures.push(failure);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} of {cells} cells failed:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn designers_bushing_keeps_its_saved_axis_and_a_new_bolt_circle_waits_for_the_bore() {
    const ORIGINAL: &str = include_str!("../../../../docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid");
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = Document::from_json(ORIGINAL).unwrap();
    assert_eq!(app.s.doc.to_json(), ORIGINAL);
    let wrong = exact(&app.s.doc, 8);
    assert_eq!(wrong.left_out.iter().filter(|c| c.owner == 8).count(), 3);
    assert!((wrong.volume - 42752.6).abs() < 0.05);

    app.s.doc.delete_features(&[8]).unwrap();
    let before = app.s.doc.to_json();
    let seed = exact(&app.s.doc, 7);
    let bore = round(&seed, 7, false, 24.);
    app.s.accept_body(7, Ok(seed.clone()));
    app.pick_tree_row(&mut cx, 7, false, false, false);
    app.command(&mut cx, Command::Pattern(PatternTool::Circular));
    assert!(app.s.circular_waiting());
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Circular Pattern of Hole 1: click a round face"));
    assert_eq!(app.s.doc.to_json(), before);
    app.accept_pointer_part(&mut cx, bore, false);
    drain(&mut cx, &mut app);
    let id = app.s.doc.roots()[0].id;
    let name = app.s.doc.item(id).unwrap().pick_names[0].as_ref().unwrap();
    assert!(name.description.contains("Revolve 1 along Line 8"), "{}", name.description);
    app.pick_tree_row(&mut cx, id, false, false, false);
    assert_eq!(app.s.displayed_items().iter().map(|i| i.id).collect::<Vec<_>>(), [id]);
    let picked = app.s.doc.to_json();
    let place = TempPlace::new("bushing-circular-axis");
    let path = place.join("bushing.solid");
    app.s.doc.save(&path).unwrap();
    let file = std::fs::read_to_string(&path).unwrap();
    let reopened = Document::from_json(&file).unwrap();
    assert_eq!(reopened.to_json(), file);
    let result = exact(&reopened, id);
    let bores = (0..result.face_info.len()).filter(|&i| result.round_face(i)
        .is_some_and(|f| (f.diameter - 6.6).abs() < 1e-7)).count();
    assert_eq!(bores, 6);
    assert!(result.left_out.is_empty());

    // Revolve the two annuli and the square-minus-quadrant fillet cross section
    // (Pappus). Take away the internal groove, then the six through drills.
    let fillet_moment = 4. * 19. - PI * (20. - 8. / (3. * PI));
    let groove = PI * (13.5_f64.powi(2) - 12_f64.powi(2)) * 3.;
    let holes = 6. * PI * 3.3_f64.powi(2) * 8.;
    let pappus = PI * (8. * (35.*35. - 12.*12.) + 30. * (18.*18. - 12.*12.))
        + 2. * PI * fillet_moment - groove - holes;
    // Independently sum transverse washers along the fillet. z = 2(1-cos(t))
    // puts its outside radius at 20-2 sin(t), removing the endpoint singularity.
    let dt = PI / (2. * 4096.);
    let blended: f64 = (0..4096).map(|i| {
        let t = (f64::from(i) + 0.5) * dt;
        PI * ((20. - 2. * t.sin()).powi(2) - 144.) * 2. * t.sin() * dt
    }).sum();
    let washers = PI * (8. * (1225. - 144. - 6. * 10.89) + 25. * (324. - 144.)
        + 3. * (324. - 182.25)) + blended;
    for hand in [pappus, washers] {
        assert!((hand - 42229.9156).abs() < 0.00005, "{hand}");
        assert!((result.volume - hand).abs() < 0.0005, "built {} vs {hand}", result.volume);
    }

    app.choose_field_value(&mut cx, id, live_id!(param0), "X".into());
    let world = app.s.doc.to_json();
    assert!(world.contains(r#""axis": "x""#));
    app.choose_field_value(&mut cx, id, live_id!(param0), "Use Pick".into());
    assert_eq!(app.s.displayed_items().iter().map(|i| i.id).collect::<Vec<_>>(), [7]);
    app.s.accept_body(7, Ok(seed.clone()));
    app.accept_pointer_part(&mut cx, bore, false);
    assert_eq!(app.s.displayed_items().iter().map(|i| i.id).collect::<Vec<_>>(), [id]);
    assert_eq!(app.s.doc.to_json(), picked);
    app.command(&mut cx, Command::Undo);
    assert_eq!(app.s.doc.to_json(), world);
    app.command(&mut cx, Command::Undo);
    assert_eq!(app.s.doc.to_json(), picked);

    // Rolling back a later feature leaves this pattern on screen and editable.
    let later = app.s.doc.mirror(id, Plane3::Xy, 10., false).unwrap();
    app.pick_tree_row(&mut cx, later, false, false, false);
    app.command(&mut cx, Command::RollBack);
    assert_eq!(app.s.rollback_body(), Some(id));
    app.choose_field_value(&mut cx, id, live_id!(param0), "X".into());
    app.choose_field_value(&mut cx, id, live_id!(param0), "Use Pick".into());
    assert_eq!(app.s.repair_input(), Some(7));
    app.s.accept_body(7, Ok(seed));
    app.accept_pointer_part(&mut cx, bore, false);
    assert_eq!(app.s.rollback, Some(later));
    assert_eq!(app.s.displayed_items().iter().map(|i| i.id).collect::<Vec<_>>(), [id]);
    assert!(matches!(app.s.doc.item(id).unwrap().kind, Kind::Pattern { pattern: PatternKind::CircularPick { .. }, .. }));
    app.s.doc.rename(2, "Bushing");
    app.document_changed(&mut cx);
    let axis = app.ui.text_input(&cx, ids!(param0)).text();
    assert!(axis.contains("Bushing along Line 8"), "{axis}");
}

mod reference_kinds;

#[test]
fn coincident_hole_axes_are_refused_before_or_after_the_question() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 60., height: 10., depth: 60. });
    doc.set_position(stock, [0.; 3]);
    let face = |y| FacePick { point: [8., y, 5.], normal: [0., 1., 0.] };
    let seat = doc.hole(stock, 8., Some(2.), face(5.)).unwrap();
    let drill = doc.hole(seat, 4., Some(2.), face(3.)).unwrap();
    let mesh = exact(&doc, drill);
    let bytes = doc.to_json();
    for diameter in [4., 8.] {
        for rim in [false, true] {
            for before in [false, true] {
                let (mut cx, mut app) = widget_tree_without_a_window();
                app.s.doc = Document::from_json(&bytes).unwrap();
                app.s.accept_body(drill, Ok(mesh.clone()));
                app.pick_tree_row(&mut cx, drill, false, false, false);
                let hit = round(&mesh, drill, rim, diameter);
                if before { app.accept_pointer_part(&mut cx, hit, true); }
                app.command(&mut cx, Command::Pattern(PatternTool::Circular));
                if !before { app.accept_pointer_part(&mut cx, hit, false); }
                drain(&mut cx, &mut app);
                let why = app.ui.label(&cx, ids!(status)).text();
                assert!(why.contains("Hole 2 turns about its own axis there: every copy would land on it"), "{why}");
                assert!(app.s.circular_waiting());
                assert_eq!(app.s.doc.to_json(), bytes);
            }
        }
    }
}

#[test]
fn two_references_ask_for_one_axis_and_the_next_click_finishes() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (doc, row) = document(Seed::FlatHole, Plane::Xy, false);
    app.s.doc = doc;
    let mesh = exact(&app.s.doc, row);
    app.s.accept_body(row, Ok(mesh.clone()));
    app.pick_tree_row(&mut cx, row, false, false, false);
    let wall = round(&mesh, row, false, 2.*R);
    let rim = round(&mesh, row, true, 2.*R);
    for hit in [wall, rim] { app.accept_pointer_part(&mut cx, hit, true); }
    let before = app.s.doc.to_json();
    app.command(&mut cx, Command::Pattern(PatternTool::Circular));
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Pick one round face or edge for the axis"));
    assert!(app.s.circular_waiting());
    assert_eq!(app.s.doc.to_json(), before);
    app.accept_pointer_part(&mut cx, rim, false);
    drain(&mut cx, &mut app);
    let result = exact(&app.s.doc, app.s.doc.roots()[0].id);
    assert!((result.volume - (R*R*HEIGHT - 9.)*PI).abs() < 0.001);
}

#[test]
fn a_body_and_a_circular_cut_cannot_turn_about_their_own_axis() {
    for whole in [false, true] {
        let mut doc = Document::new();
        let cylinder = doc.add(ShapeKind::Cylinder);
        doc.set_shape(cylinder, Shape::Cylinder { radius: 4., height: 30. });
        doc.set_position(cylinder, [0.; 3]);
        let row = if whole { cylinder } else {
            let plate = doc.add(ShapeKind::Box);
            doc.set_position(plate, [0.; 3]);
            doc.combine(CombineMode::Cut, &[plate, cylinder]).unwrap()
        };
        let mesh = exact(&doc, row);
        let hit = round(&mesh, row, false, 8.);
        let bytes = doc.to_json();
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.doc = doc;
        app.s.accept_body(row, Ok(mesh));
        app.pick_tree_row(&mut cx, row, false, false, false);
        app.command(&mut cx, Command::Pattern(PatternTool::Circular));
        app.accept_pointer_part(&mut cx, hit, false);
        drain(&mut cx, &mut app);
        let reason = app.ui.label(&cx, ids!(status)).text();
        assert!(app.s.circular_waiting() && reason.contains("every copy would land on it"), "{reason}");
        assert_eq!(app.s.doc.to_json(), bytes);
    }
}
