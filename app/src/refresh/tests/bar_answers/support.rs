//! N-372. Click the displayed mesh via its viewport actions and press
//! the actual toolbar buttons. Never install a selection or a tool.
use super::*;
use solid_viewport::Part;

fn view(app: &mut App, cx: &mut Cx, hit: Option<PickedPart>, additive: bool) {
    let viewport = app.ui.solid_viewport(cx, ids!(viewport)).widget_uid();
    let actions = cx.capture_actions(|cx| {
        cx.widget_action(
            viewport,
            ViewportAction::Pick {
                id: hit.map(|p| p.body),
                additive,
            },
        );
        if let Some(PickedPart {
            body,
            part,
            point,
            normal,
        }) = hit
        {
            cx.widget_action(
                viewport,
                ViewportAction::PickPart {
                    body,
                    part,
                    point,
                    normal,
                    additive,
                },
            );
        }
    });
    app.handle_actions(cx, &actions);
}

fn returned(app: &mut App, cx: &mut Cx, path: &[LiveId], text: &str) {
    let input = app.ui.text_input(cx, path);
    input.set_key_focus(cx);
    app.type_into_field(&input, cx, text);
    assert_eq!(input.text(), text);
    let actions = cx.capture_actions(|cx| {
        cx.widget_action(
            input.widget_uid(),
            TextInputAction::Returned(text.to_string(), Default::default()),
        )
    });
    app.handle_actions(cx, &actions);
}

#[test]
fn first_loft_section() {
    let (mut cx, mut app) = orders::opened_as_saved(BOX);
    round(&mut app, &mut cx);
    press(&mut app, &mut cx, ids!(loft));
    key(&mut app, &mut cx, KeyCode::ReturnKey);
    assert_eq!(app.status_text(), "Pick the first closed sketch section for Loft.");
}

fn radial_stock() -> String {
    use solid_engine::Engine;
    let mut doc = Document::new();
    let cylinder = doc.add(solid_model::ShapeKind::Cylinder);
    doc.set_shape(cylinder, solid_model::Shape::Cylinder { radius: 10., height: 40. });
    doc.set_position(cylinder, [0.; 3]);
    let stock = solid_engine::MeshEngine::new().build(&doc.tagged_solid_of(cylinder).unwrap()).unwrap();
    let point = [10., -10., 0.];
    let normal = [1., 0., 0.];
    let face = stock.face_at(point, normal).unwrap();
    let pick = stock.cylinder_hole_pick(solid_engine::MeshHit {
        part: solid_engine::MeshPart::Face(face), point, normal,
    }).unwrap().unwrap();
    doc.hole_on_cylinder(cylinder, pick, 2.).unwrap();
    doc.to_json()
}

#[test]
fn nonzero_spacing_receipt() {
    let radial = radial_stock();
    let mut wrong = Vec::new();
    for (part, seed, direction) in [
        (BOX, "Box 1", "X"),
        (BOX, "Box 1", "the picked edge"),
        (radial.as_str(), "Hole 1", "the cylinder axis"),
    ] {
        for (typed, expected) in [("0.000001", "0.000001"), ("4.12345678", "4.123457")] {
            let (mut cx, mut app) = orders::opened_as_saved(part);
            round(&mut app, &mut cx);
            let id = named(&app, seed);
            press(&mut app, &mut cx, ids!(linear_pattern));
            click(&mut app, &mut cx, id, false, false, 1);
            if direction == "the picked edge" {
                pick(&mut app, &mut cx, Edge("Box 1 edge (front / top)"));
            }
            if seed == "Hole 1" {
                let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
                while app.s.cylinder_hole_guide(id).is_none() {
                    assert!(std::time::Instant::now() < end, "waiting for the cylinder guide");
                    app.handle_signal(&mut cx);
                    std::thread::yield_now();
                }
            }
            returned(&mut app, &mut cx, ids!(feature_pick_value), typed);
            returned(&mut app, &mut cx, ids!(feature_pick_count), "3");
            // For a Hole, Solid replaces the creation sentence with the count cut.
            // Read the actual pending creation as well as the final words.
            let pending = (seed == "Hole 1").then(|| app.s.pending_pattern.as_ref().unwrap().cylinder_spacing_words());
            finish_pending(&mut app, &mut cx);
            let receipt = app.status_text();
            let want = format!("Linear Pattern 1: 3 of {seed} along {direction}, {expected} mm apart");
            let row = app.s.tree_rows().into_iter().find(|r| !r.heading && r.name.starts_with("Linear Pattern 1"));
            let field = app.ui.text_input(&cx, ids!(param1)).text();
            eprintln!("{want} => {receipt}, row {:?}, spacing {field}", row.as_ref().map(|r| &r.name));
            let caption = row.as_ref().map(|r| r.name.as_str());
            let final_words = match (seed, typed) {
                ("Hole 1", "0.000001") => ("Linear Pattern 1 (1 of 3 cut)", "Linear Pattern 1: 2 copies of Hole 1. Tick Whole body to copy the part. 1 of 3 holes cut"),
                ("Hole 1", _) => ("Linear Pattern 1 (3 of 3 cut)", "Linear Pattern 1: 2 copies of Hole 1. Tick Whole body to copy the part. 3 of 3 holes cut"),
                _ => ("Linear Pattern 1", want.as_str()),
            };
            if pending.as_deref().is_some_and(|s| s != want) || !receipt.starts_with(final_words.1)
                || field != expected || caption != Some(final_words.0) {
                wrong.push(format!("{want}: got {pending:?}, {receipt}, {caption:?}, spacing {field}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn finish_pending(app: &mut App, cx: &mut Cx) {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.pending_face_sketch.is_some()
        || app.pending_plane.is_some()
        || app.s.pending_feature_name().is_some()
        || app.input_is_held()
        || !quiet(app)
    {
        assert!(
            std::time::Instant::now() < end,
            "waiting for the feature and its display: {}",
            app.status_text()
        );
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_signal(cx);
        std::thread::yield_now();
    }
}

#[test]
fn new_midplane_on_perpendicular_faces() {
    let (mut cx, mut app) = orders::opened_as_saved(BOX);
    round(&mut app, &mut cx);
    press(&mut app, &mut cx, ids!(add_plane));
    for normal in [[0., 0., 1.], [0., 1., 0.]] {
        let (i, face) = app.s.bodies[&1]
            .mesh
            .face_info
            .iter()
            .enumerate()
            .find(|(_, f)| f.normal == Some(normal))
            .unwrap();
        let hit = PickedPart {
            body: 1,
            part: Part::Face(i as u32),
            point: face.middle,
            normal,
        };
        view(&mut app, &mut cx, Some(hit), true);
    }
    finish_pending(&mut app, &mut cx);
    assert_eq!(app.status_text(), "The two plane faces are not parallel.");
}

use crate::answer_gate::{AnswerGate, ANSWERS};
const LINE: &str = "Line: click the corners. Return closes the outline";
const FIXED: &str="Sketch fixed where the face is now. The face has no lasting name because its body is built from triangles. It will not follow the part. Use Replace Reference when the face can be named.";
const PROMPT: &str = "Click a flat face or a plane to start a sketch on it.";
const REBUILT: &str = "The displayed part changed while it was being rebuilt. Pick it again";

#[derive(Clone, Copy, Debug)]
enum Target {
    Face(&'static str),
    Edge(&'static str),
    Row(&'static str),
    Heading,
    Miss,
    Rolled,
    TopBeforeRoll,
}
use Target::*;

fn named(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap().id
}

fn mesh_pick(app: &App, name: &str, edge: bool) -> PickedPart {
    let mut available = vec![];
    for root in app.s.doc.roots() {
        let body = root.id;
        let Some(b) = app.s.bodies.get(&body) else { continue };
        let m = &b.mesh;
        for i in 0..if edge { m.edge_info.len() } else { m.face_info.len() } {
            let (part, point, normal) = if edge {
                (Part::Edge(i as u32), m.edge_info[i].middle, [0.; 3])
            } else {
                let f = &m.face_info[i];
                (Part::Face(i as u32), f.middle, f.normal.unwrap_or([1., 0., 0.]))
            };
            let hit = PickedPart {
                body,
                part,
                point,
                normal,
            };
            if let Ok(words) = app.s.part_words(&hit) {
                if words == name {
                    return hit;
                }
                available.push(words);
            }
        }
    }
    panic!("no {name} among {available:?}");
}

fn pick(app: &mut App, cx: &mut Cx, target: Target) {
    match target {
        Face(name) | Edge(name) => {
            let hit = mesh_pick(app, name, matches!(target, Edge(_)));
            view(app, cx, Some(hit), false);
        }
        Heading => click(app, cx, 1, true, false, 1),
        Row(name) => click(app, cx, named(app, name), false, false, 1),
        Rolled => click(app, cx, named(app, "Fillet 1"), false, false, 1),
        TopBeforeRoll => {
            let body = app.s.rollback_body().unwrap();
            let (i, f) = app.s.bodies[&body]
                .mesh
                .face_info
                .iter()
                .enumerate()
                .find(|(_, f)| f.normal == Some([0., 1., 0.]))
                .unwrap();
            let hit = PickedPart {
                body,
                part: Part::Face(i as u32),
                point: f.middle,
                normal: f.normal.unwrap(),
            };
            view(app, cx, Some(hit), false);
        }
        Miss => view(app, cx, None, false),
    }
}

fn check(app: &mut App, cx: &mut Cx, label: &str, before: &str, want: &str, armed: bool, failures: &mut Vec<String>) {
    finish_pending(app, cx);
    let mut target = UiCheckTarget::new(cx);
    let bar = draw(app, cx, &mut target, 760);
    let open = want == LINE || want == FIXED;
    let correct = if open || label.starts_with("unbuilt ") {
        bar == want
    } else {
        bar == want || bar.starts_with(&format!("{}. ", want.trim_end_matches('.')))
    };
    if !correct
        || app.s.picking_sketch_support() != armed
        || app.ui.button(cx, ids!(sketch_on_face)).open() != armed
        || app.s.editor.is_some() != open
        || (!open && app.s.doc.to_json() != before)
    {
        failures.push(format!(
            "{label}: got {bar:?}, expected {want:?}, picker={}, editor={}, changed={}",
            app.s.picking_sketch_support(),
            app.s.editor.is_some(),
            app.s.doc.to_json() != before
        ));
    }
}

// Several needs a selection before the press: the armed picker replaces
// its one operand on every click. The two sketch-row cancellations have
// no direction. Unavailable (a mesh no longer displayed), Lost (the hit
// disappeared without a new pick intent) and DuringSolve (an open editor)
// cannot be generated by a new click in the displayed scene on these
// routes. Changed can be the next answer when a preview is replaced.
// The targets of the 29 pairs in the measurement. Names come from the
// actual hit on the built mesh. The expected words are independent literals.
#[test]
fn supports_on_both_routes() {
    let cases = [
        ("front", BOX, Face("the front of Box 1"), LINE),
        ("rollback", measured_part!("a-done"), TopBeforeRoll, LINE),
        ("plane", measured_part!("plane"), Row("Plane 1"), LINE),
        ("hidden plane", measured_part!("planeoff"), Row("Plane 1"), LINE),
        ("top", measured_part!("cylinder"), Face("the top of Cylinder 1"), LINE),
        ("nested", measured_part!("a-done"), Face("the top of Extrude 1"), LINE),
        (
            "import",
            measured_part!("import"),
            Face("the imported face 4 of bracket"),
            LINE,
        ),
        (
            "triangle",
            measured_part!("approx"),
            Face("flat face on Fillet 1"),
            FIXED,
        ),
        (
            "cone",
            measured_part!("cone"),
            Face("the wall of Cone 1"),
            "The wall of Cone 1 is curved.",
        ),
        (
            "frustum",
            measured_part!("frustum"),
            Face("the imported face 1 of replay-cone"),
            "The imported face 1 of replay-cone is curved.",
        ),
        (
            "cylinder",
            measured_part!("cylinder"),
            Face("the wall of Cylinder 1"),
            "The wall of Cylinder 1 is curved.",
        ),
        (
            "sphere",
            measured_part!("sphere"),
            Face("the wall of Sphere 1"),
            "The wall of Sphere 1 is curved.",
        ),
        (
            "fillet",
            measured_part!("a-done"),
            Face("the blend of Fillet 1"),
            "The blend of Fillet 1 is curved.",
        ),
        (
            "hole",
            measured_part!("a-done"),
            Face("the wall of Hole 1, copy 2 of Linear Pattern 1"),
            "The wall of Hole 1, copy 2 of Linear Pattern 1 is curved.",
        ),
        (
            "curved triangles",
            measured_part!("approx"),
            Face("curved face on Fillet 1"),
            "That face on Fillet 1 is curved.",
        ),
        ("hidden view", measured_part!("hidden"), Miss, "No face here."),
        ("empty", BOX, Miss, "No face here."),
        (
            "hidden row",
            measured_part!("hidden"),
            Row("Box 1"),
            "Part 1 is hidden. Show Part 1, then press Sketch on Face and click a flat face.",
        ),
        (
            "rolled",
            measured_part!("a-done"),
            Rolled,
            "Fillet 1 is rolled back. Roll forward, then press Sketch on Face and click a flat face.",
        ),
        (
            "edge",
            BOX,
            Edge("Box 1 edge (front / top)"),
            "You picked Box 1 edge (front / top). Click inside a flat face.",
        ),
        (
            "corner",
            BOX,
            Edge("Box 1 edge (front / top)"),
            "You picked Box 1 edge (front / top). Click inside a flat face.",
        ),
        (
            "rim",
            measured_part!("a-done"),
            Edge("edge at Extrude 1 top / Fillet 1 blend"),
            "You picked edge at Extrude 1 top / Fillet 1 blend. Click inside a flat face.",
        ),
        (
            "sketch",
            measured_part!("plainunder"),
            Row("Sketch 6"),
            "Sketch 6 is a sketch.",
        ),
        (
            "failed sketch",
            measured_part!("lost"),
            Row("Sketch 3"),
            "Sketch 3 is a sketch.",
        ),
        ("heading", BOX, Heading, "Part 1 is a heading."),
        ("body", BOX, Row("Box 1"), "You clicked the Box 1 row."),
        (
            "failed",
            measured_part!("F"),
            Row("Fillet 2"),
            "You clicked the Fillet 2 row.",
        ),
        (
            "plane lost",
            measured_part!("badplane"),
            Row("Plane 1"),
            "Plane 1 lost its reference. Press Escape, select Plane 1 and press Use Pick.",
        ),
        (
            "unbuilt",
            measured_part!("badbody"),
            Row("Extrude 1"),
            "The selected body could not be built: Cannot build this sketch because two outlines overlap. Click a flat face or a plane to start a sketch on it. Extrude 1 failed. Cannot build this sketch because two outlines overlap. Nothing of Part 2 is shown",
        ),
    ];
    let mut failures = vec![];
    let mut cells = 0;
    for (case, source, target, expected) in cases {
        // Give even a sphere and a hidden-only scene somewhere to go next.
        let extra;
        let source = if matches!(case, "sphere" | "hidden view") {
            let mut doc = Document::from_json(source).unwrap();
            doc.add(solid_model::ShapeKind::Box);
            extra = doc.to_json();
            &extra
        } else { source };
        for first in [true, false] {
            let (mut cx, mut app) = orders::opened_as_saved(source);
            let cx = &mut cx;
            round(&mut app, cx);
            if matches!(target, Rolled | TopBeforeRoll) {
                let id = named(&app, "Fillet 1");
                click(&mut app, cx, id, false, false, 1);
                press(&mut app, cx, ids!(roll_back));
                settle(&mut app, cx);
            }
            let before = app.s.doc.to_json();
            if first {
                press(&mut app, cx, ids!(sketch_on_face));
            }
            pick(&mut app, cx, target);
            if !first {
                press(&mut app, cx, ids!(sketch_on_face));
            }
            let cancel = first && matches!(target, Row("Sketch 6" | "Sketch 3"));
            let want = match target {
                Row(name) if cancel => format!("Selected {name}. Sketch on Face cancelled"),
                Miss if !first => PROMPT.to_string(),
                _ if expected.ends_with("is curved.")
                    || expected.ends_with("is a sketch.")
                    || expected.ends_with("heading.")
                    || expected.ends_with(" row.")
                    || matches!(target, Miss) =>
                {
                    format!("{expected} {PROMPT}")
                }
                _ => expected.to_string(),
            };
            let armed = !(cancel || expected == LINE || expected == FIXED);
            check(
                &mut app,
                cx,
                &format!("{case} tool-first={first}"),
                &before,
                &want,
                armed,
                &mut failures,
            );
            if armed {
                let label = format!("{case} tool-first={first}");
                follow(&mut app, cx, &label, case, &mut failures);
            }
            cells += 1;
        }
    }
    eprintln!("support {cells} cells, {} faults", failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn rebuilding_on_both_routes() {
    let mut cells = 0;
    let mut failures = vec![];
    for order in [Order::Press, Order::Pick, Order::Clear] {
        during_rebuild(order, &mut failures);
        cells += 1;
    }
    eprintln!("support {cells} cells, {} faults", failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[derive(Debug, Clone, Copy)]
enum Order {
    Press,
    Pick,
    Clear,
    BeforeReplacement,
}

#[test]
fn a_click_before_replacement_with_no_selected_body_asks_to_wait() {
    let mut failures = vec![];
    during_rebuild(Order::BeforeReplacement, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn several_rows_do_not_identify_one_face() {
    let (mut cx, mut app) = orders::opened_as_saved(measured_part!("pair"));
    round(&mut app, &mut cx);
    let before = app.s.doc.to_json();
    click(&mut app, &mut cx, 1, false, false, 1);
    click(&mut app, &mut cx, 2, false, true, 1);
    press(&mut app, &mut cx, ids!(sketch_on_face));
    let mut failures = vec![];
    check(
        &mut app,
        &mut cx,
        "two rows",
        &before,
        "More than one item is selected. Click one flat face or one plane.",
        true,
        &mut failures,
    );
    follow(&mut app, &mut cx, "several", "several", &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn during_rebuild(order: Order, failures: &mut Vec<String>) {
    let (mut cx, mut app) = orders::opened_as_saved(measured_part!("lc2"));
    let cx = &mut cx;
    round(&mut app, cx);
    let id = named(&app, "Chamfer 1");
    click(&mut app, cx, id, false, false, 1);
    app.s.gate = Some(AnswerGate::holding_all());
    type_field(&mut app, cx, Field::Size(0), "2.8", true);
    let before = app.s.doc.to_json();
    assert!(app.s.root_builds.pending.contains(&id));
    if matches!(order, Order::Clear | Order::BeforeReplacement) {
        key(&mut app, cx, KeyCode::Escape);
    }
    if !matches!(order, Order::Pick) {
        press(&mut app, cx, ids!(sketch_on_face));
    }
    // A cleared selection lets the press through. In the measured
    // successful ordering the new mesh is displayed before the hit.
    if matches!(order, Order::Clear) {
        for kind in ANSWERS {
            app.s.gate_release(kind);
        }
        finish_pending(&mut app, cx);
    }
    let (i, f) = app.s.bodies[&id]
        .mesh
        .face_info
        .iter()
        .enumerate()
        .filter(|(_, f)| f.normal == Some([0., 1., 0.]))
        .max_by(|a, b| a.1.area.total_cmp(&b.1.area))
        .unwrap();
    let hit = PickedPart {
        body: id,
        part: Part::Face(i as u32),
        point: f.middle,
        normal: f.normal.unwrap(),
    };
    view(&mut app, cx, Some(hit), false);
    if matches!(order, Order::Pick) {
        press(&mut app, cx, ids!(sketch_on_face));
    }
    if matches!(order, Order::Press) {
        assert!(app.held_part_picks(), "{}", app.status_text());
    }
    for kind in ANSWERS {
        app.s.gate_release(kind);
    }
    let answer = match order {
        Order::Press => REBUILT,
        Order::BeforeReplacement => "The selected body was rebuilding. Click a flat face when it is ready.",
        Order::Clear | Order::Pick => LINE,
    };
    check(
        &mut app,
        cx,
        &format!("{order:?}"),
        &before,
        answer,
        answer != LINE,
        failures,
    );
    if answer != LINE {
        follow(&mut app, cx, &format!("{order:?}"), "rebuilt", failures);
    }
}

// Take the next pick from the displayed flat faces. An approximate body
// can open a fixed sketch, so check the editor as well as its words.
fn click_flat(app: &mut App, cx: &mut Cx) {
    let hit = app.s.scene_bodies().into_iter()
        .filter_map(|r| app.s.bodies.get(&r.id).map(|b| (r.id, &b.mesh)))
        .flat_map(|(body, m)| m.face_info.iter().enumerate().filter_map(move |(i, f)| {
            let part = Part::Face(i as u32);
            let normal = m.flat_face_normal(solid_engine::MeshPart::Face(i as u32))?;
            Some((f.area, PickedPart { body, part, point: f.middle, normal }))
        })).max_by(|a,b| a.0.total_cmp(&b.0)).expect("a flat face to click").1;
    view(app, cx, Some(hit), false);
}

fn follow(app: &mut App, cx: &mut Cx, label: &str, case: &str, failures: &mut Vec<String>) {
    let words = app.status_text();
    match case {
        "hidden row" | "rolled" => {
            if case == "hidden row" {
                let mut target = UiCheckTarget::new(cx);
                hidden::show_part(app, cx, &mut target, 1, true);
            } else {
                press(app, cx, ids!(roll_forward));
                settle(app, cx);
            }
            let step = app.status_text();
            eprintln!("{label} {step}");
            assert!(step.contains("Sketch on Face cancelled"), "{step}");
            // Only repeat the press if the direction includes it.
            if words.contains("press Sketch on Face") {
                press(app, cx, ids!(sketch_on_face));
            }
        }
        "plane lost" => {
            key(app, cx, KeyCode::Escape);
            pick(app, cx, Row("Plane 1"));
            assert!(app.ui.widget(cx, ids!(use_pick)).visible());
            press(app, cx, ids!(use_pick));
            finish_pending(app, cx);
            let step = app.status_text();
            eprintln!("{label} {step}");
            assert!(step.starts_with("Click the new flat face"), "{step}");
            click_flat(app, cx);
            finish_pending(app, cx);
            let plane = named(app, "Plane 1");
            assert!(app.s.plane_frame(plane).is_some(), "{}", app.status_text());
            assert!(app.status_text().starts_with("Updated Plane 1"), "{}", app.status_text());
            key(app, cx, KeyCode::Escape);
            pick(app, cx, Row("Plane 1"));
            press(app, cx, ids!(sketch_on_face));
        }
        _ => (),
    }
    if case != "plane lost" {
        click_flat(app, cx);
    }
    finish_pending(app, cx);
    if app.status_text().starts_with("The body changed. Pick a flat face again.") {
        eprintln!("{label} next: {}", app.status_text());
        click_flat(app, cx);
        finish_pending(app, cx);
    }
    let result = app.status_text();
    eprintln!("{label} followed => {result}");
    if app.s.editor.is_none() || app.s.picking_sketch_support() ||
        !(result.starts_with(LINE) || result.starts_with(FIXED)) {
        failures.push(format!("{label}: followed {words:?} to {result:?}"));
    }
}

#[test]
fn a_plane_still_building_can_be_clicked_when_ready() {
    for first in [true, false] {
        let (mut cx, mut app) = orders::opened_as_saved(measured_part!("plane"));
        app.s.gate = Some(AnswerGate::holding_all());
        let id = named(&app, "Plane 1");
        assert!(app.s.nested_builds.pending.contains(&id));
        if first { press(&mut app, &mut cx, ids!(sketch_on_face)); }
        pick(&mut app, &mut cx, Row("Plane 1"));
        if !first { press(&mut app, &mut cx, ids!(sketch_on_face)); }
        let words = app.status_text();
        for kind in ANSWERS {
            app.s.gate_release(kind);
        }
        finish_pending(&mut app, &mut cx);
        assert!(app.s.plane_frame(id).is_some());
        // The first answer can still be on the bar after the worker
        // finishes. It must describe the click, not claim work continues.
        assert!(!app.status_text().contains("is being built"), "{}", app.status_text());
        assert!(words.starts_with("Plane 1 was still being built. Click its row again when it is ready."), "{words}");
        pick(&mut app, &mut cx, Row("Plane 1"));
        finish_pending(&mut app, &mut cx);
        assert!(app.s.editor.is_some(), "{}", app.status_text());
    }
}

#[test]
fn circular_sweep_beside_its_field() {
    let (mut cx, mut app) = orders::opened_as_saved(BOX);
    round(&mut app, &mut cx);
    press(&mut app, &mut cx, ids!(circular_pattern));
    pick(&mut app, &mut cx, Row("Box 1"));
    returned(&mut app, &mut cx, ids!(feature_pick_value), "120.12345678");
    returned(&mut app, &mut cx, ids!(feature_pick_count), "4");
    press(&mut app, &mut cx, ids!(axis_y));
    finish_pending(&mut app, &mut cx);
    let field = app.ui.text_input(&cx, ids!(param4)).text();
    assert_eq!(field, "120.123457");
    assert!(app.status_text().starts_with(&format!(
        "Circular Pattern 1: 4 of Box 1 about Y through the world origin, over {field} degrees"
    )), "{}", app.status_text());
}

#[test]
fn rib_thickness_beside_its_field() {
    use solid_engine::{Plane, Segment};
    let mut doc = Document::new();
    let section = doc.add_sketch(Plane::Xy);
    let corners = [[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.], [0., 0.]];
    doc.sketch_add_path(section, [0.; 2], &corners.map(|to| Segment::Line { to }), &[]).unwrap();
    let stock = doc.extrude(section, 80.).unwrap();
    doc.set_extrude(stock, 80., true);
    let path = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(path, [6., 36.], &[Segment::Line { to: [36., 6.] }], &[]).unwrap();
    let (mut cx, mut app) = orders::opened_as_saved(&doc.to_json());
    round(&mut app, &mut cx);
    press(&mut app, &mut cx, ids!(rib));
    click(&mut app, &mut cx, path, false, false, 1);
    click(&mut app, &mut cx, stock, false, false, 1);
    returned(&mut app, &mut cx, ids!(feature_pick_value), "7");
    finish_pending(&mut app, &mut cx);
    assert!(app.status_text().starts_with("Rib 1:"), "{}", app.status_text());
    returned(&mut app, &mut cx, ids!(param0), "7.12345678");
    finish_pending(&mut app, &mut cx);
    let field = app.ui.text_input(&cx, ids!(param0)).text();
    assert_eq!(field, "7.123457");
    assert_eq!(app.status_text(), format!("Thickness {field} mm"));
}

// Every direction with a name goes through the window's own three-line fit.
// Include an unbroken wide name: clipping at the last word is no substitute
// for keeping both identifying ends of the name.
#[test]
fn every_named_direction_keeps_its_step() {
    use crate::finish::Obstacle::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let mut target = UiCheckTarget::new(&mut cx);
    let mut faults = vec![];
    let mut cells = 0;
    for length in [20, 56, 72, 118] {
        let name = format!("Left{}#832", "W".repeat(length - 8));
        for (why, step) in [
            (Hidden(name.clone()), "then press Sketch on Face and click a flat face."),
            (Rolled(name.clone()), "Roll forward, then press Sketch on Face and click a flat face."),
            (LostPlane(name.clone()), "and press Use Pick."),
            (BuildingPlane(name.clone()), "Click its row again when it is ready."),
            (UnavailablePlane(name.clone()), "Click another plane or a flat face."),
            (Unavailable(name.clone()), "Click a face on the displayed part."),
            (Curved { name: None, origin: format!("of {name}") }, PROMPT),
            (Curved { name: Some(name.clone()), origin: String::new() }, PROMPT),
            (Edge(format!("an edge of {name}")), "Click inside a flat face."),
            (Heading(name.clone()), PROMPT),
            (Row(name.clone()), PROMPT),
            (Sketch(name.clone()), PROMPT),
        ] {
            let words = why.words();
            app.status(&mut cx, &words);
            for width in [483, 600, 760, 1320] {
                cells += 1;
                let bar = draw(&mut app, &mut cx, &mut target, width);
                if bar != words || !bar.ends_with(step) || !bar.contains("#832") || !bar.contains("Left") {
                    faults.push(format!("{width} x {length}, wanted {step:?}, got {bar:?}"));
                }
            }
        }
    }
    eprintln!("named directions: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// The seed spans X=70..130, Z=-20..20. At 120 degrees the far corner
// contributes 130*sin(60)+20*cos(60) to Z and 130/2+20*sin(60) to -X.
// With the last copy on the first, only two boxes contribute volume.
#[test]
fn sweep_words_identify_the_built_arrangement() {
    let mut wrong = vec![];
    for edit in [false, true] {
        for (typed, number, arrangement, size) in [
            ("359.9999996", "360", "stops short", "260 x 10 x 40 mm, volume 48000 mm3"),
            ("360", "360", "full circle", "212.321 x 10 x 245.167 mm, volume 72000 mm3"),
            ("360.0000004", "", "", ""),
            ("359.999999", "359.999999", "", "260 x 10 x 40 mm, volume 48000 mm3"),
            ("120", "120", "", "212.321 x 10 x 142.583 mm, volume 72000 mm3"),
        ] {
            let (mut cx, mut app) = orders::opened_as_saved(BOX);
            let cx = &mut cx;
            round(&mut app, cx);
            click(&mut app, cx, 1, false, false, 1);
            type_field(&mut app, cx, Field::Position(0), "100", true);
            finish_pending(&mut app, cx);
            key(&mut app, cx, KeyCode::Escape);
            press(&mut app, cx, ids!(circular_pattern));
            pick(&mut app, cx, Row("Box 1"));
            returned(&mut app, cx, ids!(feature_pick_value), if edit { "180" } else { typed });
            returned(&mut app, cx, ids!(feature_pick_count), "3");
            if !edit && number.is_empty() {
                let bar = app.status_text();
                if !bar.contains("at most 360 degrees") || app.s.doc.items().len() != 1 {
                    wrong.push(format!("create {typed}: {bar}"));
                }
                continue;
            }
            press(&mut app, cx, ids!(axis_y));
            finish_pending(&mut app, cx);
            if edit {
                returned(&mut app, cx, ids!(param4), typed);
                finish_pending(&mut app, cx);
            }
            let bar = app.status_text();
            let field = app.ui.text_input(cx, ids!(param4)).text();
            if number.is_empty() {
                if field != "180" || !bar.contains("at most 360 degrees") {
                    wrong.push(format!("edit {typed}: {field} {bar}"));
                }
                continue;
            }
            let item = app.s.doc.item(2).unwrap();
            let row = app.s.tree_rows().into_iter().find(|r| r.id == 2 && !r.heading).unwrap().construction;
            let panel = app.ui.label(cx, ids!(size_heading)).text();
            let built = app.s.measure(item);
            if field != number || !bar.contains(&format!("{number} degrees")) || size != built
                || ![bar.as_str(), row, &panel].iter().all(|s| s.contains(arrangement))
            {
                wrong.push(format!("edit={edit} {typed}: {bar} | {row} | {panel} | {field} | {built}"));
            }
        }
    }
    eprintln!("sweep: 10 cells, {} faults", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn thresholds_in_other_size_fields() {
    use solid_engine::{Outline, Plane};
    let mut doc = Document::new();
    let mut profile = |center| {
        let id = doc.add_sketch(Plane::Xy);
        doc.sketch_add(id, Outline::Rect { center, size: [4., 5.] }).unwrap();
        id
    };
    let a = profile([12., 10.]);
    let b = profile([20., 30.]);
    let turn = doc.revolve(a, 90.).unwrap();
    let boss = doc.extrude(b, 10.).unwrap();
    let cone = doc.add(ShapeKind::Cone);
    doc.set_shape(cone, Shape::Cone { radius: 10., top_radius: 2., height: 20. });
    let (mut cx, mut app) = orders::opened_as_saved(&doc.to_json());
    let mut faults = vec![];
    for (id, index, typed, shown, side) in [
        (turn, 0, "359.9999996", "360", "partial turn"),
        (turn, 0, "360", "360", "full turn"),
        (boss, 1, "0.0000009", "0", "positive draft"),
        (boss, 1, "-0.0000009", "0", "negative draft"),
        (boss, 1, "0", "0", "no draft"),
        (cone, 1, "0.0000009", "0", "flat top"),
        (cone, 1, "0", "0", "pointed"),
        (cone, 1, "9.9999996", "10", "narrows"),
        (cone, 1, "10", "10", "cylindrical"),
        (cone, 1, "10.0000004", "10", "widens"),
    ] {
        finish_pending(&mut app, &mut cx);
        click(&mut app, &mut cx, id, false, false, 1);
        let key = app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Size(index)).unwrap().0;
        use crate::refresh::tests::field_numbers::intent::{type_and_leave, Leave};
        type_and_leave(&mut app, &mut cx, key, &[typed], Leave::Return);
        finish_pending(&mut app, &mut cx);
        let item = app.s.doc.item(id).unwrap();
        let actual = match &item.kind {
            solid_model::Kind::Revolve { angle, .. } => *angle,
            solid_model::Kind::Extrude { draft, .. } => *draft,
            solid_model::Kind::Shape(Shape::Cone { top_radius, .. }) => *top_radius,
            _ => unreachable!(),
        };
        // Annulus pi*(14²-10²)*5, prism 4*5*10, cone pi*10²*20/3
        // and frustum pi*20*(100+10r+r²)/3. The very short turn, the
        // drafted rectangles and tiny top are approximate meshes here.
        let size = match side {
            "partial turn" => "about 28 x 5 x 28 mm, about 1508 mm3",
            "full turn" => "28 x 5 x 28 mm, volume 1507.964 mm3",
            "positive draft" | "negative draft" => "about 4 x 5 x 10 mm, about 200 mm3",
            "no draft" => "4 x 5 x 10 mm, volume 200 mm3",
            "flat top" => "about 20 x 20 x 20 mm, about 2100 mm3",
            "pointed" => "20 x 20 x 20 mm, volume 2094.395 mm3",
            "narrows" | "cylindrical" => "20 x 20 x 20 mm, volume 6283.185 mm3",
            "widens" => "20 x 20 x 20 mm, volume 6283.186 mm3",
            _ => unreachable!(),
        };
        let built = app.s.measure(item);
        assert!(built.starts_with(size), "{typed}: {built}");
        let row = app.s.tree_rows().into_iter().find(|r| r.id == id && !r.heading).unwrap().construction;
        let panel = app.ui.label(&cx, ids!(size_heading)).text();
        let field = &app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Size(index)).unwrap().2;
        let bar = app.status_text();
        if actual != typed.parse::<f64>().unwrap() || field != shown || !bar.contains(shown)
            || ![bar.as_str(), &panel, row].iter().all(|s| s.contains(side))
        {
            faults.push(format!("{typed} expected {side}: {bar} | {panel} | {row} | {field} | {actual}"));
        }
    }
    eprintln!("thresholds: 10 cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
