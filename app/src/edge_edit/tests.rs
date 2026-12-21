use super::*;
use crate::tests::widget_tree_without_a_window;
use solid_engine::Engine;
use std::f64::consts::PI;

const TOP_FRONT: [f64; 3] = [0., 10., 15.];
const TOP_RIGHT: [f64; 3] = [20., 10., 0.];
const TOP_BACK: [f64; 3] = [0., 10., -15.];

/// A box with a Fillet on its top front edge, and the box before the Fillet built.
fn filleted(app: &mut App) -> (ItemId, ItemId) {
    let b = app.s.doc.add(ShapeKind::Box);
    let f = app.s.doc.fillet(b, 2., vec![TOP_FRONT]).unwrap();
    built_input(app, b);
    app.s.set_input_rows(vec![f]);
    (b, f)
}

fn built_input(app: &mut App, b: ItemId) {
    let mesh = MeshEngine::new().build(&app.s.doc.solid_of(b).unwrap()).unwrap();
    app.s.bodies.insert(b, BuiltBody { current: true, view: Arc::new(view_mesh(&mesh)), mesh });
}

/// The body before the feature as the display worker draws it exactly, with lasting names.
fn exact_input(app: &mut App, b: ItemId) -> Arc<Mesh> {
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
    assert!(mesh.exact && mesh.has_named_topology(), "an exact drawing with names");
    app.s.accept_body(b, Ok(mesh.clone()));
    mesh
}

fn edge(app: &App, body: ItemId, at: [f64; 3]) -> PickedPart {
    let id = app.s.bodies[&body].mesh.edge_at(at).unwrap();
    PickedPart { body, part: Part::Edge(id), point: at, normal: [0., 1., 0.] }
}

fn click(app: &mut App, cx: &mut Cx, body: ItemId, at: [f64; 3]) -> String {
    let hit = edge(app, body, at);
    app.command(cx, Command::Part(Some(hit), false));
    status(app, cx)
}

fn status(app: &App, cx: &Cx) -> String { app.ui.label(cx, ids!(status)).text() }
fn count(app: &App, cx: &Cx) -> String { app.ui.label(cx, ids!(edges_count)).text() }

/// Finish was pressed: the answer is taken as the window takes it, with the input queue in
/// between, until the edit is over and nothing is held.
fn answered(app: &mut App, cx: &mut Cx) {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.edge_edit.as_ref().is_some_and(|e| e.submitted) || app.input_is_held() {
        assert!(std::time::Instant::now() < until, "waiting for the answer to Finish in Edges");
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_signal(cx);
        std::thread::yield_now();
    }
}

/// Finish was pressed: until its build's answer has been taken (`finish_modifier` takes the
/// pending edit before it reads the answer, whatever the answer then does).
fn answer_taken(app: &mut App, cx: &mut Cx) {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_modifier.is_some() {
        assert!(std::time::Instant::now() < until, "waiting for the build's answer to Finish in Edges to be taken");
        app.handle_signal(cx);
        std::thread::yield_now();
    }
}

/// Finish, with the display worker on: the edit's round of builds runs as in the window.
/// These tests draw the bodies they click on themselves, so the worker starts only here.
fn finish_with_round(app: &mut App, cx: &mut Cx) {
    app.s.worker = Some(display_worker());
    app.command(cx, Command::FinishEdges);
}

/// The part's round of builds after the edit has ended, and whether the row failed in it. A
/// row's failure is known only then; a status line is not a fact to wait on, as the round's
/// own messages may follow the answer's.
fn failed_in_round(app: &mut App, cx: &mut Cx, id: ItemId) -> bool {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.part_round_running(id) || app.input_is_held() {
        assert!(std::time::Instant::now() < until, "waiting for the round of builds of the part of row {id}");
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_signal(cx);
        std::thread::yield_now();
    }
    let root = combine::root_of(&app.s.doc, id).unwrap().id;
    assert!(app.s.root_builds.submitted.iter().flatten().any(|(r, _)| *r == root), "a round of row {id}'s part ran");
    let failed = app.s.failure_text(id).is_some();
    // The rest of a test draws its bodies itself again.
    app.s.worker = None;
    failed
}

fn volume(doc: &solid_model::Document, id: ItemId) -> f64 {
    let mesh = MeshEngine::new().build_within(&doc.tagged_solid_of(id).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    assert!(mesh.exact, "an exact body");
    mesh.volume
}

fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 1e-3 + 1e-6 * b.abs() }

fn reopened(doc: &solid_model::Document) -> solid_model::Document {
    solid_model::Document::from_json(&doc.to_json()).unwrap()
}

#[test]
fn edges_lights_the_fillets_edge_and_a_click_adds_or_takes_one_away_but_not_the_last() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (b, f) = filleted(&mut app);
    let revision = app.s.doc.revision();
    app.command(&mut cx, Command::EditEdges);
    assert!(status(&app, &cx).starts_with("Fillet 1: 1 edge. Click an edge to add it"));
    assert_eq!(app.s.inputs().parts().len(), 1);
    assert_eq!(app.s.repair_input(), Some(b), "the view shows the box before the Fillet");
    assert_eq!(count(&app, &cx), "1 edge");
    assert!(app.ui.widget(&cx, ids!(finish_edges)).visible());
    let right = edge(&app, b, TOP_RIGHT);
    app.command(&mut cx, Command::Part(Some(right), false));
    assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
    assert_eq!(count(&app, &cx), "2 edges");
    app.command(&mut cx, Command::Part(Some(right), false));
    assert!(status(&app, &cx).starts_with("Took away "));
    assert_eq!(app.s.inputs().parts().len(), 1);
    let front = edge(&app, b, TOP_FRONT);
    app.command(&mut cx, Command::Part(Some(front), false));
    assert_eq!(status(&app, &cx), "A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet 1");
    assert_eq!(app.s.inputs().parts().len(), 1);
    // A face, or another part, is refused in words.
    let face = PickedPart { part: Part::Face(0), ..front };
    app.command(&mut cx, Command::Part(Some(face), false));
    assert_eq!(status(&app, &cx), "Click an edge: Fillet 1 rounds edges");
    app.command(&mut cx, Command::Part(Some(PickedPart { body: f + 100, ..right }), false));
    assert!(status(&app, &cx).starts_with("That edge is on another part"));
    // The same edge added and taken away: Finish makes no edit.
    app.command(&mut cx, Command::FinishEdges);
    assert_eq!(status(&app, &cx), "Fillet 1 keeps its 1 edge: nothing changed");
    assert!(app.s.edge_edit.is_none() && app.s.repair_view.is_none() && app.s.inputs().parts().is_empty());
    assert_eq!(app.s.doc.revision(), revision);
}

#[test]
fn escape_cancel_or_another_command_keeps_the_feature_as_it_was() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (b, _) = filleted(&mut app);
    let before = app.s.doc.items().to_vec();
    for way in 0..4 {
        built_input(&mut app, b);
        app.command(&mut cx, Command::EditEdges);
        let right = edge(&app, b, TOP_RIGHT);
        app.command(&mut cx, Command::Part(Some(right), false));
        match way {
            0 => app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
                key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
            })),
            1 => { app.command(&mut cx, Command::CancelEdges); }
            2 => { app.command(&mut cx, Command::Fit); assert!(app.s.edge_edit.is_some()); app.command(&mut cx, Command::Plane); }
            _ => { app.command(&mut cx, Command::Fit); assert!(app.s.edge_edit.is_some()); app.command(&mut cx, Command::Suppress(true)); }
        }
        assert!(app.s.edge_edit.is_none(), "way {way}");
        if way < 3 {
            assert_eq!(app.s.doc.items(), before.as_slice(), "way {way}");
            assert!(app.s.inputs().parts().iter().all(|p| p.body != b || !matches!(p.part, Part::Edge(_))), "way {way}: the lit edges are not the next command's picks");
        }
        if way < 2 { assert_eq!(status(&app, &cx), "Fillet 1 kept its edges. Edges cancelled"); }
        if way == 2 {
            // Plane opened on its own, and a click is Plane's, not an edge for the Fillet.
            app.command(&mut cx, Command::Part(Some(right), false));
            assert!(!status(&app, &cx).starts_with("Picked:"), "{}", status(&app, &cx));
            assert!(app.s.edge_edit.is_none());
        }
    }
}

#[test]
fn a_rolled_back_or_suppressed_fillet_says_in_one_sentence_how_to_change_its_edges() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (b, f) = filleted(&mut app);
    app.s.rollback = Some(f);
    app.s.set_input_rows(vec![f]);
    let message = app.s.start_edge_edit();
    assert_eq!(message, "Roll Forward to the end of the part, then press Edges to change the edges of Fillet 1");
    assert!(app.s.edge_edit.is_none());
    app.s.rollback = None;
    app.s.set_input_rows(vec![b]);
    assert_eq!(app.s.start_edge_edit(), "Select one Fillet or Chamfer, then press Edges");
    // A suppressed Fillet: said plainly, and nothing is lit or refused as another part.
    app.s.doc.set_suppressed(f, true);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert_eq!(status(&app, &cx), "Fillet 1 is suppressed: Unsuppress it, then press Edges to change its edges");
    assert!(app.s.edge_edit.is_none() && app.s.inputs().parts().is_empty());
}

#[test]
fn finish_applies_the_new_set_as_one_edit_that_one_undo_takes_back() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (b, f) = filleted(&mut app);
    app.command(&mut cx, Command::EditEdges);
    click(&mut app, &mut cx, b, TOP_RIGHT);
    finish_with_round(&mut app, &mut cx);
    assert!(status(&app, &cx).starts_with("Building Fillet 1 with 2 edges"), "{}", status(&app, &cx));
    answered(&mut app, &mut cx);
    assert!(!failed_in_round(&mut app, &mut cx, f), "the Fillet builds with its two edges");
    assert_eq!(app.s.doc.finish_edges(f).unwrap().points.len(), 2);
    assert_eq!(app.s.inputs().rows(), [f]);
    app.command(&mut cx, Command::Undo);
    assert_eq!(app.s.doc.finish_edges(f).unwrap().points, [TOP_FRONT]);
}

/// Ruling 1 (review I2, finding 3): the drawing is replaced while the edges are chosen (the
/// preview, then the exact body, whose edges are numbered otherwise). Finish applies exactly
/// what was chosen, and with nothing chosen makes no edit and no Undo step.
#[test]
fn finish_applies_what_was_chosen_when_the_exact_body_replaces_the_preview() {
    for chamfer in [false, true] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let solid = app.s.doc.tagged_solid_of(b).unwrap();
        let preview = MeshEngine::mesh_only().build(&solid).unwrap();
        let exact = MeshEngine::new().build(&solid).unwrap();
        // An edge whose number in the exact drawing belongs to another edge of the preview.
        let (old, new) = preview.edge_info.iter().enumerate().find_map(|(i, e)| {
            let j = exact.edge_at(e.middle)? as usize;
            let other = exact.edge_info.get(i)?;
            (j != i && (e.length - other.length).abs() > 1.).then_some((e.middle, other.middle))
        }).expect("the two drawings number their edges differently");
        let f = if chamfer { app.s.doc.chamfer(b, 1., vec![old]) } else { app.s.doc.fillet(b, 1., vec![old]) }.unwrap();
        app.s.set_input_rows(vec![f]);
        // Untouched: no edit, no Undo step, across the change of drawing.
        app.s.accept_body(b, Ok(preview.clone()));
        app.command(&mut cx, Command::EditEdges);
        app.s.accept_body(b, Ok(exact.clone()));
        let (json, revision, undo) = (app.s.doc.to_json(), app.s.doc.revision(), app.s.doc.undo_description());
        app.command(&mut cx, Command::FinishEdges);
        assert!(status(&app, &cx).ends_with("keeps its 1 edge: nothing changed"), "{}", status(&app, &cx));
        assert!(app.s.edge_edit.is_none());
        assert_eq!((app.s.doc.to_json(), app.s.doc.revision(), app.s.doc.undo_description()), (json.clone(), revision, undo));
        // Add one edge, take the old one away, on the new drawing: both apply.
        app.s.accept_body(b, Ok(preview.clone()));
        app.command(&mut cx, Command::EditEdges);
        app.s.accept_body(b, Ok(exact.clone()));
        assert!(click(&mut app, &mut cx, b, new).starts_with("Picked: "));
        assert!(click(&mut app, &mut cx, b, old).starts_with("Took away "));
        finish_with_round(&mut app, &mut cx);
        assert!(status(&app, &cx).contains("with 1 edge"), "{}", status(&app, &cx));
        answered(&mut app, &mut cx);
        assert!(!failed_in_round(&mut app, &mut cx, f), "the Fillet builds");
        let stored = app.s.doc.finish_edges(f).unwrap();
        assert_eq!(stored.points.len(), 1);
        assert_eq!(exact.edge_at(stored.points[0]), exact.edge_at(new), "the chosen edge is stored, not the old one");
        assert!(stored.names[0].is_some(), "with its lasting name");
        let length = exact.edge_info[exact.edge_at(new).unwrap() as usize].length;
        let removed = if chamfer { length / 2. } else { length * (1. - PI / 4.) };
        let v = volume(&app.s.doc, f);
        assert!(close(v, 24000. - removed), "{v} against {}", 24000. - removed);
        // One Undo takes it back, Redo applies it again, and the file keeps it.
        let edited = app.s.doc.to_json();
        app.command(&mut cx, Command::Undo);
        assert_eq!(app.s.doc.to_json(), json);
        app.command(&mut cx, Command::Redo);
        assert_eq!(app.s.doc.to_json(), edited);
        assert_eq!(reopened(&app.s.doc).finish_edges(f).unwrap(), app.s.doc.finish_edges(f).unwrap());
    }
}

/// Ruling 2 (finding 7): a Fillet of all edges stores no list. Edges lights and counts every
/// edge it rounds; taking one away stores the others by name.
#[test]
fn a_finish_on_every_edge_shows_every_edge_and_taking_one_away_keeps_the_others() {
    // Hand figures for a 40 x 20 x 30 block, size 2. Rounded on every edge it is the
    // block's Minkowski rounding: inner block, faces, quarter cylinders, sphere. With the top
    // front edge (40) left sharp, its middle 36 keeps (1 - pi/4) r^2 per length, and each of
    // its two corners, where only the two other edges are rounded, keeps the solid common to
    // two quarter cylinders, 16/3 = 2 r^3 / 3, in place of the sphere's eighth, pi r^3 / 6.
    // Chamfered, the middle keeps a^2 / 2 per length, and each corner a^3 / 3 in place of a^3 / 4.
    let r: f64 = 2.;
    let (x, y, z) = (40. - 2. * r, 20. - 2. * r, 30. - 2. * r);
    let rounded = x * y * z + 2. * r * (x * y + y * z + x * z) + PI * r * r * (x + y + z) + 4. / 3. * PI * r.powi(3);
    let fillet_sharp_front = rounded + 36. * r * r * (1. - PI / 4.) + 2. * (2. / 3. - PI / 6.) * r.powi(3);
    let chamfered = 24000. - 4. * (x + y + z) * r * r / 2. - 8. * (r.powi(3) - r.powi(3) / 4.);
    let chamfer_sharp_front = chamfered + 36. * r * r / 2. + 2. * (1. / 3. - 1. / 4.) * r.powi(3);
    for (chamfer, all, one_kept) in [(false, rounded, fillet_sharp_front), (true, chamfered, chamfer_sharp_front)] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let f = if chamfer { app.s.doc.chamfer(b, r, vec![]) } else { app.s.doc.fillet(b, r, vec![]) }.unwrap();
        let kind = if chamfer { "Chamfer" } else { "Fillet" };
        assert!(close(volume(&app.s.doc, f), all), "{kind} on every edge: {} against {all}", volume(&app.s.doc, f));
        app.s.set_input_rows(vec![f]);
        app.refresh_panels(&mut cx);
        assert_eq!(count(&app, &cx), "every edge");
        exact_input(&mut app, b);
        let json = app.s.doc.to_json();
        app.command(&mut cx, Command::EditEdges);
        assert!(status(&app, &cx).starts_with(&format!("{kind} 1 rounds every edge of its part: 12 edges.")), "{}", status(&app, &cx));
        assert_eq!(app.s.inputs().parts().len(), 12, "every edge is lit");
        assert_eq!(count(&app, &cx), "12 edges");
        // Taken away and put back: nothing changed.
        let once = click(&mut app, &mut cx, b, TOP_FRONT);
        assert!(once.starts_with("Took away ") && once.contains("lists the other 11 by name"), "{once}");
        assert_eq!((app.s.inputs().parts().len(), count(&app, &cx)), (11, "11 edges".to_string()));
        assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Picked: "));
        assert_eq!(app.s.inputs().parts().len(), 12);
        app.command(&mut cx, Command::FinishEdges);
        assert!(status(&app, &cx).ends_with("nothing changed"), "{}", status(&app, &cx));
        assert_eq!(app.s.doc.to_json(), json);
        // Taken away: the 11 others are stored by name, and the volume is theirs.
        exact_input(&mut app, b);
        app.command(&mut cx, Command::EditEdges);
        let once = click(&mut app, &mut cx, b, TOP_FRONT);
        assert!(once.contains("lists the other 11 by name"), "{once}");
        let second = click(&mut app, &mut cx, b, TOP_BACK);
        assert!(!second.contains("by name"), "said once: {second}");
        assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Picked: "));
        finish_with_round(&mut app, &mut cx);
        answered(&mut app, &mut cx);
        assert!(!failed_in_round(&mut app, &mut cx, f), "{kind} builds on the 11 edges");
        let stored = app.s.doc.finish_edges(f).unwrap();
        assert_eq!(stored.points.len(), 11);
        assert!(stored.names.iter().all(Option::is_some), "every edge kept by its lasting name");
        let v = volume(&app.s.doc, f);
        assert!(close(v, one_kept), "{kind} without the top front edge: {v} against {one_kept}");
        assert_eq!(reopened(&app.s.doc).finish_edges(f).unwrap(), stored);
        app.command(&mut cx, Command::Undo);
        assert_eq!(app.s.doc.to_json(), json);
        app.command(&mut cx, Command::Redo);
        assert_eq!(app.s.doc.finish_edges(f).unwrap(), stored);
    }
}

/// Ruling 3 (finding 8): an edge whose lasting name is gone is shown as lost, kept exactly as
/// stored when another edge is added, never bound by place to an edge that lies there, and
/// taken out only by name.
#[test]
fn a_lost_edge_is_shown_as_lost_kept_as_stored_and_taken_out_only_by_name() {
    use solid_model::{CombineMode, Shape};
    for chamfer in [false, true] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let d = &mut app.s.doc;
        let a = d.add(ShapeKind::Box);
        d.set_shape(a, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(a, [0.; 3]);
        let copy = d.duplicate(&[a])[0];
        d.set_position(copy, [50., 0., 0.]);
        let both = d.combine(CombineMode::Union, &[a, copy]).unwrap();
        let t = d.add(ShapeKind::Box);
        d.set_shape(t, Shape::Box { width: 24., height: 24., depth: 24. });
        d.set_position(t, [50., 0., 0.]);
        let c = d.combine(CombineMode::Cut, &[both, t]).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(c).unwrap()).unwrap();
        let at = [0., 10., 10.];
        let name = m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
        let f = if chamfer { d.chamfer(c, 1., vec![at]) } else { d.fillet(c, 1., vec![at]) }.unwrap();
        d.set_pick_names(f, vec![Some(name.clone())]);
        // The copy takes the original's place: the named edge is gone, another lies there.
        d.set_position(a, [50., 0., 0.]);
        d.set_position(copy, [0., 0., 0.]);
        assert!(MeshEngine::new().build(&d.tagged_solid_of(f).unwrap()).is_err(), "the feature fails and asks for a replacement");
        exact_input(&mut app, c);
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx, Command::EditEdges);
        let entered = status(&app, &cx);
        let words = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap().description;
        assert!(entered.contains("1 lost") && entered.to_lowercase().contains(&words.to_lowercase()) && entered.contains("Take Away Lost"), "{entered}");
        assert!(app.s.inputs().parts().is_empty(), "nothing is lit in the lost edge's place");
        assert_eq!(count(&app, &cx), "1 edge, 1 lost");
        assert!(app.ui.widget(&cx, ids!(take_away_lost)).visible());
        // A click where the lost edge lay adds the copy's edge as an edge of its own.
        assert!(click(&mut app, &mut cx, c, at).starts_with("Picked: "));
        assert!(click(&mut app, &mut cx, c, at).starts_with("Took away "));
        assert!(click(&mut app, &mut cx, c, [0., 10., -10.]).starts_with("Picked: "));
        assert_eq!(count(&app, &cx), "2 edges, 1 lost");
        finish_with_round(&mut app, &mut cx);
        answered(&mut app, &mut cx);
        let stored = app.s.doc.finish_edges(f).unwrap();
        assert_eq!(stored.points.len(), 2);
        assert_eq!(stored.points[0], at, "the lost edge keeps its place in the set");
        assert_eq!(stored.names[0].as_ref().map(|n| &n.faces), Some(&name.faces), "and its own name, not the copy's");
        assert!(failed_in_round(&mut app, &mut cx, f), "the Fillet fails: its lost edge is not bound to the copy's");
        assert_eq!(reopened(&app.s.doc).finish_edges(f).unwrap(), stored);
        // Taken out by name.
        exact_input(&mut app, c);
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx, Command::EditEdges);
        assert!(app.s.edge_edit.is_some(), "{}", status(&app, &cx));
        app.command(&mut cx, Command::TakeAwayLostEdge);
        assert!(status(&app, &cx).starts_with(&format!("Took away the lost edge, {words}")), "{}", status(&app, &cx));
        assert_eq!(count(&app, &cx), "1 edge");
        assert!(!app.ui.widget(&cx, ids!(take_away_lost)).visible());
        finish_with_round(&mut app, &mut cx);
        answered(&mut app, &mut cx);
        assert!(!failed_in_round(&mut app, &mut cx, f), "the Fillet builds");
        let stored = app.s.doc.finish_edges(f).unwrap();
        assert_eq!(stored.points.len(), 1);
        assert_ne!(stored.names[0].as_ref().map(|n| &n.faces), Some(&name.faces));
        let removed = if chamfer { 20. / 2. } else { 20. * (1. - PI / 4.) };
        let v = volume(&app.s.doc, f);
        assert!(close(v, 8000. - removed), "{v} against {}", 8000. - removed);
    }
}

/// Ruling 3, a lost rim: the Hole that made it is taken out from under the Fillet.
#[test]
fn a_rim_whose_hole_is_gone_stays_in_the_set_when_an_edge_is_added() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let b = d.add(ShapeKind::Box);
    let h = d.hole(b, 8., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let m = MeshEngine::new().build(&d.tagged_solid_of(h).unwrap()).unwrap();
    let points = [[4., 10., 0.], [0., 10., -15.]];
    let f = d.fillet(h, 1., points.to_vec()).unwrap();
    let names: Vec<_> = points.iter().map(|&p| m.edge_name(m.edge_at(p).unwrap() as usize)).collect();
    d.set_pick_names(f, names.clone());
    assert!(d.release(h), "the Hole is taken out");
    exact_input(&mut app, b);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert_eq!(count(&app, &cx), "2 edges, 1 lost");
    assert_eq!(app.s.inputs().parts().len(), 1);
    assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Picked: "));
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    assert!(failed_in_round(&mut app, &mut cx, f), "the Fillet fails while its rim is lost");
    let stored = app.s.doc.finish_edges(f).unwrap();
    assert_eq!(stored.points.len(), 3, "the rim stays in the set");
    assert_eq!(stored.points[0], points[0]);
    assert_eq!(stored.names[0].as_ref().map(|n| &n.faces), names[0].as_ref().map(|n| &n.faces));
}

/// Ruling 4 (finding 16): after Finish the edit is over. A click before the answer waits in
/// the input queue and is then an ordinary click; the next command is never in Edges.
#[test]
fn a_click_before_finishs_answer_waits_and_is_an_ordinary_click() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (b, f) = filleted(&mut app);
    app.command(&mut cx, Command::EditEdges);
    click(&mut app, &mut cx, b, TOP_RIGHT);
    app.command(&mut cx, Command::FinishEdges);
    let building = status(&app, &cx);
    assert!(building.starts_with("Building Fillet 1 with 2 edges"), "{building}");
    let front = edge(&app, b, TOP_FRONT);
    app.command(&mut cx, Command::Part(Some(front), false));
    assert!(app.input_is_held(), "the click waits for the answer");
    assert_eq!(status(&app, &cx), building, "and is not taken as an edge for the Fillet");
    answered(&mut app, &mut cx);
    assert!(app.s.edge_edit.is_none());
    assert_eq!(app.s.doc.finish_edges(f).unwrap().points.len(), 2);
    assert!(!status(&app, &cx).starts_with("Picked:") && !status(&app, &cx).starts_with("Took away"), "{}", status(&app, &cx));
    app.command(&mut cx, Command::Plane);
    assert!(app.s.edge_edit.is_none());
    app.command(&mut cx, Command::Part(Some(front), false));
    assert!(!status(&app, &cx).starts_with("Picked:"), "{}", status(&app, &cx));
}

/// The neighbours: a Fillet or a Chamfer that a Mirror or a Pattern repeats, a Fillet along a
/// Hole's rim; each changed, Undo and Redo, the part resized, the file read back (from review
/// I2's probe `ri2_edge_change_resizes_and_repeats`).
#[test]
fn changed_edges_follow_repeats_rims_and_a_resized_part() {
    use solid_model::{Axis, PatternKind, Shape};
    for which in ["fillet", "chamfer", "mirror", "linear", "rim"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(b, [0.; 3]);
        let rim = which == "rim";
        let stock = if rim { app.s.doc.hole(b, 8., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap() } else { b };
        let m = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let first = if rim { [4., 10., 0.] } else { TOP_FRONT };
        let second = if rim { [4., -10., 0.] } else { TOP_BACK };
        let f = if which == "chamfer" { app.s.doc.chamfer(stock, 1., vec![first]) } else { app.s.doc.fillet(stock, 1., vec![first]) }.unwrap();
        app.s.doc.set_pick_names(f, vec![m.edge_name(m.edge_at(first).unwrap() as usize)]);
        let root = match which {
            "mirror" => app.s.doc.mirror(f, solid_engine::Plane3::Yz, 45., true).unwrap(),
            "linear" => app.s.doc.pattern(f, PatternKind::Linear { axis: Axis::X, spacing: 65., count: 2 }).unwrap(),
            _ => f,
        };
        let copies = if f != root { 2. } else { 1. };
        // A rim of radius 4 rounded with radius 1 (Pappus): the section taken away is the unit
        // square from 4 to 5 out from the axis less a quarter disc centred at 5, whose first
        // moment about the axis is 4.5 - (5 pi / 4 - 1/3); swept through 2 pi.
        let hand = |w: f64, n: f64| if rim {
            let loss = 2. * PI * (5. * (1. - PI / 4.) - (0.5 - 1. / 3.));
            w * 20. * 30. - 20. * 16. * PI - n * loss
        } else {
            copies * (w * 20. * 30. - n * w * if which == "chamfer" { 0.5 } else { 1. - PI / 4. })
        };
        assert!(close(volume(&app.s.doc, root), hand(40., 1.)), "{which} initial {}", volume(&app.s.doc, root));
        exact_input(&mut app, stock);
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx, Command::EditEdges);
        assert!(click(&mut app, &mut cx, stock, second).starts_with("Picked: "), "{which}: {}", status(&app, &cx));
        let before = app.s.doc.to_json();
        finish_with_round(&mut app, &mut cx);
        answered(&mut app, &mut cx);
        assert!(!failed_in_round(&mut app, &mut cx, f), "{which}: the feature builds with two edges");
        assert_eq!(app.s.doc.finish_edges(f).unwrap().points.len(), 2, "{which}");
        let edited = app.s.doc.to_json();
        assert!(close(volume(&app.s.doc, root), hand(40., 2.)), "{which} edited {}", volume(&app.s.doc, root));
        assert!(app.s.doc.item(f).unwrap().pick_names.iter().all(Option::is_some), "{which}: names kept");
        app.command(&mut cx, Command::Undo);
        assert_eq!(app.s.doc.to_json(), before, "{which}: one Undo");
        app.command(&mut cx, Command::Redo);
        assert_eq!(app.s.doc.to_json(), edited, "{which}: Redo");
        let mut opened = reopened(&app.s.doc);
        opened.set_shape(b, Shape::Box { width: 44., height: 20., depth: 30. });
        assert!(close(volume(&opened, root), hand(44., 2.)), "{which} resized {}", volume(&opened, root));
    }
}

/// Edges entered, then the part resized by a field before Finish: the edges added keep
/// their names and follow the part.
#[test]
fn edges_chosen_then_the_part_resized_before_finish_follow_the_part() {
    use solid_model::Shape;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let m = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
    let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    app.s.doc.set_pick_names(f, vec![m.edge_name(m.edge_at(TOP_FRONT).unwrap() as usize)]);
    exact_input(&mut app, b);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Picked: "));
    app.s.doc.set_shape(b, Shape::Box { width: 44., height: 20., depth: 30. });
    exact_input(&mut app, b);
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    assert!(!failed_in_round(&mut app, &mut cx, f), "the Fillet builds on the resized part");
    assert_eq!(app.s.doc.finish_edges(f).unwrap().points.len(), 2);
    let hand = 44. * 600. - 2. * 44. * (1. - PI / 4.);
    assert!(close(volume(&app.s.doc, f), hand), "{} against {hand}", volume(&app.s.doc, f));
}

/// Edges pressed before the body before the feature is drawn: when it arrives, the status
/// counts every edge, or names an edge that is lost, once.
#[test]
fn the_status_counts_every_edge_or_names_a_lost_one_when_the_body_arrives() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let f = app.s.doc.fillet(b, 2., vec![]).unwrap();
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert!(status(&app, &cx).starts_with("Fillet 1 rounds every edge of its part. Click a lit edge"), "{}", status(&app, &cx));
    exact_input(&mut app, b);
    app.refresh_scene_selection(&mut cx);
    assert!(status(&app, &cx).starts_with("Fillet 1 rounds every edge of its part: 12 edges."), "{}", status(&app, &cx));
    app.status(&mut cx, "something else");
    app.refresh_scene_selection(&mut cx);
    assert_eq!(status(&app, &cx), "something else", "said once");
    app.command(&mut cx, Command::CancelEdges);
    // A rim whose Hole is gone, named when the body arrives.
    let b = app.s.doc.add(ShapeKind::Box);
    let h = app.s.doc.hole(b, 8., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let m = MeshEngine::new().build(&app.s.doc.tagged_solid_of(h).unwrap()).unwrap();
    let rim = [4., 10., 0.];
    let g = app.s.doc.fillet(h, 1., vec![rim, TOP_BACK]).unwrap();
    app.s.doc.set_pick_names(g, [rim, TOP_BACK].iter().map(|&p| m.edge_name(m.edge_at(p).unwrap() as usize)).collect());
    assert!(app.s.doc.release(h));
    app.s.bodies.clear();
    app.s.set_input_rows(vec![g]);
    app.command(&mut cx, Command::EditEdges);
    assert!(!status(&app, &cx).contains("lost"), "{}", status(&app, &cx));
    exact_input(&mut app, b);
    app.refresh_scene_selection(&mut cx);
    assert!(status(&app, &cx).contains("2 edges, 1 lost") && status(&app, &cx).contains("Take Away Lost"), "{}", status(&app, &cx));
}

/// The kinds of drawing Edges can be shown on. A new kind is a new row of the table below:
/// `drawn` and `says_lost` match on every kind.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drawn { PreviewUnnamed, PreviewStaleNames, Exact, Approximate, StaleExact }
const DRAWN: [Drawn; 5] = [Drawn::PreviewUnnamed, Drawn::PreviewStaleNames, Drawn::Exact, Drawn::Approximate, Drawn::StaleExact];

impl Drawn {
    fn of(self, doc: &solid_model::Document, id: ItemId) -> Arc<Mesh> {
        match self {
            Drawn::PreviewUnnamed => MeshEngine::mesh_only().build(&doc.solid_of(id).unwrap()).unwrap_or_else(|_| {
                let mut mesh = (*Drawn::PreviewStaleNames.of(doc, id)).clone();
                mesh.edge_names.clear();
                Arc::new(mesh)
            }),
            // A part on a sketched face has its preview from the command's engine.
            Drawn::PreviewStaleNames => MeshEngine::mesh_only().build(&doc.tagged_solid_of(id).unwrap())
                .or_else(|_| MeshEngine::for_command().build(&doc.tagged_solid_of(id).unwrap())).unwrap(),
            Drawn::Exact | Drawn::StaleExact => MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).unwrap(),
            Drawn::Approximate => {
                let mut mesh = (*MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).unwrap()).clone();
                mesh.exact = false;
                Arc::new(mesh)
            }
        }
    }

    /// Only the exact body of the present revision answers whether a named edge is lost
    /// (review I3, the ruling; review L, the second round).
    fn answers(self) -> bool {
        match self { Drawn::Exact => true, Drawn::PreviewUnnamed | Drawn::PreviewStaleNames | Drawn::Approximate | Drawn::StaleExact => false }
    }

    /// Draw it for row `id`: an exact body left from before an edit upstream is not current.
    fn show(self, app: &mut App, id: ItemId) {
        let mesh = self.of(&app.s.doc, id);
        app.s.accept_body(id, Ok(mesh));
        if self == Drawn::StaleExact { app.s.bodies.get_mut(&id).unwrap().current = false; }
    }
}

/// The engines a commit can be checked by: the window's, and mesh-only (no names in its answer).
#[derive(Clone, Copy, Debug)]
enum Commit { Window, MeshOnly }
const COMMITS: [Commit; 2] = [Commit::Window, Commit::MeshOnly];

/// Review I3's third test to keep, generated from the lists: a Fillet on two named edges of a
/// box widened from 40 to 60 (both names still on the exact body, the stored points not), for
/// every kind of drawing at entry and every commit engine. At each moment (entering, each
/// click, the body replaced, Finish, the answer) Edges says "lost" only on the exact body's
/// answer, which the build gives too; the untouched edge keeps its stored name through a
/// commit without names, and builds after a resize.
#[test]
fn lost_is_said_on_the_exact_bodys_answer_and_a_commit_keeps_the_untouched_name() {
    use solid_model::Shape;
    const FRONT_RIGHT: [f64; 3] = [20., 0., 15.];
    const BACK_BOTTOM: [f64; 3] = [0., -10., -15.];
    let mut rows = 0;
    for drawn in DRAWN {
        for commit in COMMITS {
            rows += 1;
            let row = format!("{drawn:?} / {commit:?}");
            let (mut cx, mut app) = widget_tree_without_a_window();
            let b = app.s.doc.add(ShapeKind::Box);
            let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
            let names: Vec<_> = [FRONT_RIGHT, BACK_BOTTOM].iter().map(|&p| named.edge_name(named.edge_at(p).unwrap() as usize)).collect();
            let f = app.s.doc.fillet(b, 1., vec![FRONT_RIGHT, BACK_BOTTOM]).unwrap();
            app.s.doc.set_pick_names(f, names.clone());
            app.s.doc.set_shape(b, Shape::Box { width: 60., height: 20., depth: 30. });
            // The build's answer on the exact input: both found, the Fillet builds.
            let exact = Drawn::Exact.of(&app.s.doc, b);
            assert!(MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).is_ok(), "{row}: the Fillet builds");
            assert!(exact.stored_edges(&[FRONT_RIGHT, BACK_BOTTOM], &names, ([0.; 3], [0.; 3])).iter().all(|e| matches!(e, StoredEdge::Found(..))), "{row}");
            // Entering, on this kind of drawing.
            drawn.show(&mut app, b);
            app.s.set_input_rows(vec![f]);
            app.command(&mut cx, Command::EditEdges);
            let entered = status(&app, &cx);
            assert!(!entered.contains("lost") && !count(&app, &cx).contains("lost"), "{row}: entering says {entered}");
            assert!(!app.ui.widget(&cx, ids!(take_away_lost)).visible(), "{row}");
            assert_eq!(entered.contains("Checking"), !drawn.answers(), "{row}: {entered}");
            assert_eq!(app.s.take_away_lost_edge(), "No edge of Fillet 1 is lost", "{row}");
            // A click: on a drawing that is not exact nothing is lit as a member and the click
            // is refused; on the exact body the back bottom edge, lit, is taken away.
            if !drawn.answers() {
                assert!(app.s.inputs().parts().is_empty(), "{row}: nothing lit as a member while checking");
                let refused = click(&mut app, &mut cx, b, BACK_BOTTOM);
                assert_eq!(refused, "Fillet 1 changes its edges on the exact body, which is still being built: click again when it is drawn", "{row}");
                assert_eq!(count(&app, &cx), "2 edges", "{row}");
                app.s.accept_body(b, Ok(Drawn::Exact.of(&app.s.doc, b)));
                app.refresh_scene_selection(&mut cx);
            }
            let clicked = click(&mut app, &mut cx, b, BACK_BOTTOM);
            assert!(clicked.starts_with("Took away ") && !clicked.contains("lost"), "{row}: {clicked}");
            // The body replaced by a preview: still one edge, none lost, no click acts.
            app.s.accept_body(b, Ok(Drawn::PreviewStaleNames.of(&app.s.doc, b)));
            app.refresh_scene_selection(&mut cx);
            assert!(!status(&app, &cx).contains("lost") && !count(&app, &cx).contains("lost"), "{row}: replaced, {}", status(&app, &cx));
            assert_eq!(count(&app, &cx), "1 edge", "{row}");
            assert!(click(&mut app, &mut cx, b, [0., 10., -15.]).starts_with("Fillet 1 changes its edges on the exact body"), "{row}");
            assert_eq!(count(&app, &cx), "1 edge", "{row}");
            // Finish, and the answer from this commit engine.
            if matches!(commit, Commit::MeshOnly) {
                app.s.modifier_worker = Some(solid_engine::TaskWorker::new(Box::new(MeshEngine::mesh_only()), Box::new(|| {})).unwrap());
            }
            app.command(&mut cx, Command::FinishEdges);
            answered(&mut app, &mut cx);
            let stored = app.s.doc.finish_edges(f).unwrap();
            assert_eq!(stored.points.len(), 1, "{row}");
            assert_eq!(stored.names[0].as_ref().map(|n| &n.faces), names[0].as_ref().map(|n| &n.faces), "{row}: the untouched edge keeps its name");
            assert_eq!(reopened(&app.s.doc).finish_edges(f).unwrap(), stored, "{row}");
            // Resized: the name finds the edge; 60 x 28 x 38 less a 28 mm straight round.
            app.s.doc.set_shape(b, Shape::Box { width: 60., height: 28., depth: 38. });
            let hand = 60. * 28. * 38. - 28. * (1. - PI / 4.);
            let v = volume(&app.s.doc, f);
            assert!(close(v, hand), "{row}: {v} against {hand}");
        }
    }
    assert_eq!(rows, DRAWN.len() * COMMITS.len());
}

/// A genuine loss on each kind of drawing: lost only on the exact body, where the build
/// fails for the same edge; on any other drawing it is still being checked.
#[test]
fn a_genuine_loss_is_said_only_where_the_build_fails_for_it() {
    for drawn in DRAWN {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let d = &mut app.s.doc;
        let b = d.add(ShapeKind::Box);
        let h = d.hole(b, 8., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(h).unwrap()).unwrap();
        let points = [[4., 10., 0.], TOP_BACK];
        let f = d.fillet(h, 1., points.to_vec()).unwrap();
        d.set_pick_names(f, points.iter().map(|&p| m.edge_name(m.edge_at(p).unwrap() as usize)).collect());
        assert!(d.release(h));
        let build = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap());
        assert!(build.is_err(), "{drawn:?}: the build fails for the rim");
        drawn.show(&mut app, b);
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx, Command::EditEdges);
        let said = count(&app, &cx);
        assert_eq!(said == "2 edges, 1 lost", drawn.answers(), "{drawn:?}: {said}");
        assert_eq!(app.ui.widget(&cx, ids!(take_away_lost)).visible(), drawn.answers(), "{drawn:?}");
        app.command(&mut cx, Command::CancelEdges);
    }
}

/// The designer's split clamp (by-hand session 8): a 1 mm Chamfer on both rims of a bore that a
/// slit interrupts, the bore taken from 20 to 24. The Chamfer is built, so Edges shows its two
/// edges and none lost, on the preview and on the exact body; one taken out and put back is
/// no change, and the volume is the same.
#[test]
fn the_clamps_chamfer_on_two_interrupted_rims_shows_two_edges_none_lost() {
    let text = include_str!("clamp.solid")
        .replace(r#""type": "circle", "center": 1, "radius": 10.0"#, r#""type": "circle", "center": 1, "radius": 12.0"#)
        .replace(r#""type": "diameter", "curve": 1, "value": 20.0"#, r#""type": "diameter", "curve": 1, "value": 24.0"#);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::from_json(&text).unwrap();
    let (input, chamfer) = (11, 12);
    let built = volume(&app.s.doc, chamfer);
    let before = volume(&app.s.doc, input);
    assert!(built < before, "the Chamfer is built and removes {}", before - built);
    let json = app.s.doc.to_json();
    for drawn in DRAWN {
        drawn.show(&mut app, input);
        app.s.set_input_rows(vec![chamfer]);
        app.command(&mut cx, Command::EditEdges);
        assert_eq!(count(&app, &cx), "2 edges", "{drawn:?}: {}", status(&app, &cx));
        assert!(!status(&app, &cx).contains("lost"), "{drawn:?}: {}", status(&app, &cx));
        if drawn.answers() {
            assert_eq!(app.s.inputs().parts().len(), 2, "both rims lit");
            let rim = app.s.inputs().parts()[0];
            app.command(&mut cx, Command::Part(Some(rim), false));
            assert!(status(&app, &cx).starts_with("Took away "), "{}", status(&app, &cx));
            app.command(&mut cx, Command::Part(Some(rim), false));
            assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
            app.command(&mut cx, Command::FinishEdges);
            assert!(status(&app, &cx).ends_with("nothing changed"), "{}", status(&app, &cx));
            assert_eq!(app.s.doc.to_json(), json);
            assert!(close(volume(&app.s.doc, chamfer), built));
        } else {
            app.command(&mut cx, Command::CancelEdges);
        }
    }
}

/// Edges names the edge under the pointer before the click, as the changelog says.
#[test]
fn edges_names_the_edge_under_the_pointer() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    exact_input(&mut app, b);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let at = edge(&app, b, TOP_BACK);
    app.part_hover(&mut cx, Some(solid_viewport::view::PartHit { body: b, part: at.part, point: at.point, normal: at.normal }));
    let words = app.s.part_words(&at).unwrap();
    assert!(status(&app, &cx).starts_with(&format!("Under the pointer: {words}. Fillet 1: 1 edge")), "{}", status(&app, &cx));
}

/// What a click does, for every kind of drawing, every moment and every kind of click (review
/// L): (a) an edge lit as a member, (b) a member at its real place, which the stored point no
/// longer marks, (c) the edge lying where a member's stored point is, (d) an edge not in the
/// set. The part: a plate 60 x 10 x 30 notched by a box 8 x 6 x 6, a Chamfer of 0.5 on the
/// notch's left bottom edge (a concave edge 3 long: it adds 0.125 per mm) and on the plate's
/// far bottom edge (convex, 60 long: it removes 7.5); then the notch moves 8 to the left, so
/// that the left bottom edge's stored point lies on the notch's right bottom edge. Review L's
/// probes `l1` and `l2` are rows (b) and (c) on the previews.
#[test]
fn a_click_acts_only_on_what_the_build_answers_for_every_drawing_and_click() {
    use solid_model::{CombineMode, Shape};
    #[derive(Clone, Copy, Debug)]
    enum Clicked { LitMember, RealMember, AtStalePoint, Outside }
    const CLICKS: [Clicked; 4] = [Clicked::LitMember, Clicked::RealMember, Clicked::AtStalePoint, Clicked::Outside];
    const LEFT_BOTTOM: [f64; 3] = [-4., 2., 13.5];
    const FAR: [f64; 3] = [0., -5., -15.];
    // The plate less the notch (8 x 3 x 3 inside the plate): 18,000 - 72.
    let notched = 18000. - 72.;
    let mut rows = 0;
    for drawn in DRAWN {
        for clicked in CLICKS {
            rows += 1;
            let row = format!("{drawn:?} / {clicked:?}");
            let (mut cx, mut app) = widget_tree_without_a_window();
            let d = &mut app.s.doc;
            let plate = d.add(ShapeKind::Box);
            d.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 30. });
            d.set_position(plate, [0.; 3]);
            let cutter = d.add(ShapeKind::Box);
            d.set_shape(cutter, Shape::Box { width: 8., height: 6., depth: 6. });
            d.set_position(cutter, [0., 5., 15.]);
            let cut = d.combine(CombineMode::Cut, &[plate, cutter]).unwrap();
            let before = MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
            let names: Vec<_> = [LEFT_BOTTOM, FAR].iter().map(|&p| before.edge_name(before.edge_at(p).unwrap() as usize)).collect();
            let f = d.chamfer(cut, 0.5, vec![LEFT_BOTTOM, FAR]).unwrap();
            d.set_pick_names(f, names.clone());
            d.set_position(cutter, [-8., 5., 15.]);
            assert!(close(volume(&app.s.doc, f), notched - 7.5 + 0.375), "{row}: both edges after the move");
            let exact = Drawn::Exact.of(&app.s.doc, cut);
            let (at, expected) = match clicked {
                Clicked::LitMember => (FAR, (vec![names[0].clone()], notched + 0.375)),
                Clicked::RealMember => ([-12., 2., 13.5], (vec![names[1].clone()], notched - 7.5)),
                Clicked::AtStalePoint => (LEFT_BOTTOM, (vec![names[0].clone(), names[1].clone(),
                    exact.edge_name(exact.edge_at(LEFT_BOTTOM).unwrap() as usize)], notched - 7.5 + 0.75)),
                Clicked::Outside => ([0., 5., -15.], (vec![names[0].clone(), names[1].clone(),
                    exact.edge_name(exact.edge_at([0., 5., -15.]).unwrap() as usize)], notched - 15. + 0.375)),
            };
            // Entering on this drawing: a click acts only where the build answers.
            drawn.show(&mut app, cut);
            app.s.set_input_rows(vec![f]);
            app.command(&mut cx, Command::EditEdges);
            if !drawn.answers() {
                assert!(app.s.inputs().parts().is_empty(), "{row}: nothing lit as a member while checking");
                assert!(click(&mut app, &mut cx, cut, at).starts_with("Chamfer 1 changes its edges on the exact body"), "{row}");
                assert_eq!(count(&app, &cx), "2 edges", "{row}: the set is unchanged");
                // The exact body arrives, and the same click acts on its answer.
                app.s.accept_body(cut, Ok(exact.clone()));
                app.refresh_scene_selection(&mut cx);
            }
            assert_eq!(app.s.inputs().parts().len(), 2, "{row}: both members lit where the build finds them");
            let said = click(&mut app, &mut cx, cut, at);
            let changed = if matches!(clicked, Clicked::LitMember | Clicked::RealMember) { "Took away " } else { "Picked: " };
            assert!(said.starts_with(changed), "{row}: {said}");
            app.command(&mut cx, Command::FinishEdges);
            answered(&mut app, &mut cx);
            let stored = app.s.doc.finish_edges(f).unwrap();
            let faces = |n: &[Option<solid_engine::PickName>]| n.iter().map(|n| n.as_ref().map(|n| (n.faces.clone(), n.ends.clone()))).collect::<Vec<_>>();
            assert_eq!(faces(&stored.names), faces(&expected.0), "{row}: the saved names");
            let v = volume(&app.s.doc, f);
            assert!(close(v, expected.1), "{row}: {v} against {}", expected.1);
        }
    }
    assert_eq!(rows, DRAWN.len() * CLICKS.len());
}

/// The part's history as the display worker answers it, installed for `root`; and a second
/// build of it for the test to read.
fn history_of(app: &mut App, root: ItemId) -> solid_model::HistoryBuild {
    let build = || app.s.doc.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let (installed, read) = (build(), build());
    app.s.history.parts.insert(root, installed);
    read
}

/// What the feature stands on is the build's answer (review L, edges4; N-050). A Chamfer on a
/// Fillet that failed but passes its body on has a body: Edges works on it, the set changes
/// and the volume is the hand figure. A Fillet on a first feature that did not build has none:
/// refused in words that name it. Before the history answers, an input that failed is waited
/// for: refused as while checking.
#[test]
fn edges_stands_on_the_body_the_build_gives_the_feature() {
    // A failed finish passes its body on.
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let failed = app.s.doc.fillet(b, 1., vec![[0., 0., 0.]]).unwrap();
    let c = app.s.doc.chamfer(failed, 1., vec![TOP_FRONT]).unwrap();
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
    app.s.doc.set_pick_names(c, vec![mesh.edge_name(mesh.edge_at(TOP_FRONT).unwrap() as usize)]);
    let history = history_of(&mut app, c);
    assert!(history.rows[&failed].failure.is_some() && history.rows[&c].failure.is_none(), "the Fillet fails, the Chamfer builds");
    app.s.failures.insert(failed, history.rows[&failed].failure.clone().unwrap());
    app.s.accept_body(failed, Ok(history.rows[&failed].mesh.clone().expect("the failed Fillet passes its body on")));
    app.s.set_input_rows(vec![c]);
    app.command(&mut cx, Command::EditEdges);
    assert!(status(&app, &cx).starts_with("Chamfer 1: 1 edge. Click an edge"), "{}", status(&app, &cx));
    assert_eq!(app.s.inputs().parts().len(), 1);
    assert!(click(&mut app, &mut cx, failed, TOP_BACK).starts_with("Picked: "), "{}", status(&app, &cx));
    app.command(&mut cx, Command::FinishEdges);
    answered(&mut app, &mut cx);
    assert_eq!(app.s.doc.finish_edges(c).unwrap().points.len(), 2);
    let built = app.s.doc.build_history(c, &mut MeshEngine::new(), &|| false).unwrap();
    let v = built.rows[&c].mesh.as_ref().unwrap().volume;
    assert!(close(v, 24000. - 2. * 40. * 0.5), "two edges of 40 chamfered 1: {v}");

    // A body that is not there (an Intersect of two parts apart): the Fillet on it has
    // nothing to stand on.
    let (mut cx, mut app) = widget_tree_without_a_window();
    let a0 = app.s.doc.add(ShapeKind::Box);
    let far = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_position(far, [1000., 0., 0.]);
    let a = app.s.doc.combine(solid_model::CombineMode::Intersect, &[a0, far]).unwrap();
    let f = app.s.doc.fillet(a, 1., vec![TOP_FRONT]).unwrap();
    let json = app.s.doc.to_json();
    // Before the history answers, the failed input is waited for.
    app.s.failures.insert(a, solid_engine::BuildError::new("Intersect 1 leaves nothing."));
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert!(status(&app, &cx).contains("Checking its edges on the exact body"), "{}", status(&app, &cx));
    let hit = PickedPart { body: a, part: Part::Edge(0), point: TOP_FRONT, normal: [0., 1., 0.] };
    app.command(&mut cx, Command::Part(Some(hit), false));
    assert!(status(&app, &cx).starts_with("Fillet 1 changes its edges on the exact body"), "{}", status(&app, &cx));
    // The window's state, by the window's road: the same part opened and built by its round on
    // the display worker; its history answers no body, and the Fillet is recorded as waiting for
    // Intersect 1 (the state above was made by hand, before any answer).
    app.command(&mut cx, Command::CancelEdges);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::from_json(&json).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    crate::refresh::tests::round(&mut app, &mut cx);
    app.s.worker = None;
    app.s.set_input_rows(vec![f]);
    assert!(app.s.failures.contains_key(&f), "the Fillet is recorded with its input's failure");
    assert_eq!(app.s.history.row(f).and_then(|r| r.waiting_for), Some(a), "the Fillet waits for Intersect 1");
    app.command(&mut cx, Command::EditEdges);
    // The refusal says Intersect 1's failure; the rest of its part's sentence follows, as the
    // window says it (N-301; review AS's fourth look, 3: an empty view, and "1 feature waits for
    // Intersect 1" once).
    let said = "Intersect 1 did not build, so Fillet 1 has no body to stand on and its edges cannot be changed until it does. \
        Escape keeps Fillet 1 as it was. 1 feature waits for Intersect 1";
    assert_eq!(status(&app, &cx), said);
    assert!(app.s.inputs().parts().is_empty(), "nothing lit");
    app.command(&mut cx, Command::Part(Some(hit), false));
    assert_eq!(status(&app, &cx), said);
    app.command(&mut cx, Command::FinishEdges);
    assert_eq!(app.s.doc.to_json(), json);
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. }));
    assert!(app.s.edge_edit.is_none());
    assert_eq!(app.s.doc.to_json(), json);
}

/// Review L, second round, the third place an answer's names replace a feature's: Edges'
/// Finish answered without names (the answer's names cleared, as an approximate body's or the
/// mesh-only engine's are) keeps the untouched edge's name as stored, and the Fillet, read back
/// from its file and resized, builds. Without `kept_names` this row fails.
#[test]
fn edges_finish_answered_without_names_keeps_the_untouched_name() {
    use solid_model::Shape;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
    let names: Vec<_> = [TOP_FRONT, TOP_BACK].iter().map(|&p| named.edge_name(named.edge_at(p).unwrap() as usize)).collect();
    let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT, TOP_BACK]).unwrap();
    app.s.doc.set_pick_names(f, names.clone());
    exact_input(&mut app, b);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Took away "));
    let edit = app.s.edge_edit.as_mut().unwrap();
    let (points, sent): (Vec<_>, Vec<_>) = edit.set().into_iter().map(|s| (s.point, s.name.clone())).unzip();
    edit.submitted = true;
    let job = app.s.edge_set_job(f, points, sent).unwrap();
    let (id, recipe) = job.bodies.into_iter().next().unwrap();
    let mut mesh = (*MeshEngine::new().build(&recipe).unwrap()).clone();
    mesh.captured = vec![None; mesh.captured.len().max(1)];
    let answer = solid_engine::Built { revision: job.revision, bodies: vec![(id, Ok(Arc::new(mesh)))] };
    assert_eq!(app.s.finish_modifier(answer.into()).as_deref(), Some("Fillet 1 now has 1 edge"));
    let stored = app.s.doc.finish_edges(f).unwrap();
    assert_eq!(stored.names, [names[0].clone()], "the untouched edge keeps its name");
    let mut doc = solid_model::Document::from_json(&app.s.doc.to_json()).unwrap();
    doc.set_shape(b, Shape::Box { width: 40., height: 28., depth: 38. });
    let built = MeshEngine::new().build(&doc.tagged_solid_of(f).unwrap()).unwrap_or_else(|e| panic!("{}", e.message));
    let hand = 40. * 28. * 38. - 40. * (1. - PI / 4.);
    assert!(built.exact && close(built.volume, hand), "{} against {hand}", built.volume);
}

/// N-171 (2), review AG's H2 by its steps through the panel: on G1's part (the block's left
/// line dragged past the hole, Fillet 1's piece found as the 44 mm edge left), Edges says the
/// edge ends elsewhere and how Return keeps it. Another edge added, the lit one taken away and
/// clicked again, the other taken away, Return: the file holds the edge's own name, the row is
/// plain, the volume is the same. Then the shortest door: Edges and Return alone. One Undo
/// brings the old name back.
#[test]
fn one_edges_session_keeps_an_edge_that_ends_elsewhere_as_it_is_now() {
    let parts = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/notes/2026-12-07/review-ag-2-parts");
    for shortest in [false, true] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.doc = solid_model::Document::open(&parts.join("s1-h0-left-line-dragged-to-6.solid")).unwrap();
        let f = app.s.doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
        let input = app.s.doc.finish_edges(f).unwrap().input;
        let old = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap();
        let mesh = exact_input(&mut app, input);
        assert!(mesh.unheld_end(&old, &[]).is_some(), "the stored piece ends elsewhere");
        let before = volume(&app.s.doc, f);
        assert!(close(before, 34700. - 44. * (4. - PI)), "{before}");
        // The part as the window holds it: the row says it, with the door.
        let root = combine::root_of(&app.s.doc, f).unwrap().id;
        let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(root).unwrap()).unwrap();
        app.s.accept_body(root, Ok(part));
        assert!(app.s.tree_rows().iter().any(|r| r.id == f && r.name == "Fillet 1 (ends elsewhere)"));
        assert!(app.s.row_notes(f).is_some_and(|(_, w)| w.ends_with("Open Edges and press Return to keep it as it is now")), "{:?}", app.s.row_notes(f));
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx, Command::EditEdges);
        let entered = status(&app, &cx);
        assert!(entered.starts_with("Fillet 1: The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to end, 44 mm; Return keeps it as it is now. Fillet 1: 1 edge."), "{entered}");
        assert_eq!(count(&app, &cx), "1 edge, 1 ending elsewhere");
        if !shortest {
            let lit = app.s.inputs().parts()[0];
            let Part::Edge(e) = lit.part else { panic!("an edge is lit") };
            let other = mesh.every_finish_edge().into_iter().find(|(o, _)| *o != e).unwrap();
            let other = PickedPart { body: input, part: Part::Edge(other.0), point: other.1, normal: [0.; 3] };
            app.command(&mut cx, Command::Part(Some(other), false));
            assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
            assert_eq!(count(&app, &cx), "2 edges, 1 ending elsewhere");
            app.command(&mut cx, Command::Part(Some(lit), false));
            assert!(status(&app, &cx).starts_with("Took away "), "{}", status(&app, &cx));
            app.command(&mut cx, Command::Part(Some(lit), false));
            assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
            app.command(&mut cx, Command::Part(Some(other), false));
            assert!(status(&app, &cx).starts_with("Took away "), "{}", status(&app, &cx));
            assert_eq!(count(&app, &cx), "1 edge, 1 ending elsewhere");
        }
        finish_with_round(&mut app, &mut cx);
        assert!(status(&app, &cx).starts_with("Building Fillet 1 with 1 edge"), "{}", status(&app, &cx));
        answered(&mut app, &mut cx);
        assert!(!failed_in_round(&mut app, &mut cx, f), "the Fillet builds");
        let kept = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap();
        assert_ne!(kept, old);
        let mesh = exact_input(&mut app, input);
        assert!(mesh.unheld_end(&kept, &[]).is_none(), "the edge's own name: {kept:?}");
        assert_eq!(reopened(&app.s.doc).finish_edges(f).unwrap().names[0].as_ref(), Some(&kept), "the file holds it");
        assert!(app.s.bodies.get(&root).is_some_and(|b| b.current), "the round drew the part again");
        assert!(app.s.row_notes(f).is_none(), "{:?}", app.s.row_notes(f));
        assert!(app.s.tree_rows().iter().any(|r| r.id == f && r.name == "Fillet 1"));
        let after = volume(&app.s.doc, f);
        assert!(close(after, before), "{after} against {before}");
        app.command(&mut cx, Command::Undo);
        assert_eq!(app.s.doc.finish_edges(f).unwrap().names[0].as_ref(), Some(&old), "one Undo brings the old name back");
    }
}

/// N-176 (3), review AG's F4: where the build fails, the names Return sends are what the file
/// keeps (the build's answer names nothing), so `kept()` is what stores the edge as it is now.
/// G1's Fillet made 30 mm, which the 20 mm block cannot take: Edges, Return: the row fails
/// for its radius, and the file holds the edge's own name; one Undo brings the old one back.
/// The stored name is read as soon as the answer is taken (the architect's ruling (a) on
/// N-176's F4): with `set()` in `kept()`'s place the old name is sent, the document refuses a
/// pick that changes nothing, and this assertion says so at once.
#[test]
fn a_kept_edge_is_stored_as_it_is_now_when_the_fillet_cannot_be_built() {
    let parts = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/notes/2026-12-07/review-ag-2-parts");
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::open(&parts.join("s1-h0-left-line-dragged-to-6.solid")).unwrap();
    let f = app.s.doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
    assert!(app.s.doc.set_fillet(f, 30.));
    let input = app.s.doc.finish_edges(f).unwrap().input;
    let old = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap();
    let mesh = exact_input(&mut app, input);
    assert!(mesh.unheld_end(&old, &[]).is_some(), "the stored piece ends elsewhere");
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert_eq!(count(&app, &cx), "1 edge, 1 ending elsewhere");
    finish_with_round(&mut app, &mut cx);
    answer_taken(&mut app, &mut cx);
    let kept = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap();
    assert_ne!(kept, old, "the old name is stored; the bar reads {:?}, Edges still open: {}", status(&app, &cx), app.s.edge_edit.is_some());
    assert!(mesh.unheld_end(&kept, &[]).is_none(), "the edge's own name: {kept:?}");
    answered(&mut app, &mut cx);
    let said = status(&app, &cx);
    assert!(said.starts_with("Fillet 1 now has 1 edge, and it failed: "), "{said}");
    app.command(&mut cx, Command::Undo);
    assert_eq!(app.s.doc.finish_edges(f).unwrap().names[0].as_ref(), Some(&old));
}

/// The architect's ruling (b) on N-176's F4: an answer the document refuses ends Edges as
/// every other answer does, and the window answers what follows. No gesture on the window is
/// known to reach it (`kept()`, and an edge put back as it was stored, leave nothing the
/// document would refuse), so the set is made here as the refusal needs it: the box's two
/// edges taken away and added again as they were stored, a change to Edges and none to the
/// document. Return: the build answers, the document refuses, Edges ends, nothing is held, the
/// file is as it was, and Edges pressed again is answered.
#[test]
fn an_answer_the_document_refuses_ends_edges_and_the_window_answers() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
    let names: Vec<_> = [TOP_FRONT, TOP_BACK].iter().map(|&p| named.edge_name(named.edge_at(p).unwrap() as usize)).collect();
    let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT, TOP_BACK]).unwrap();
    app.s.doc.set_pick_names(f, names);
    exact_input(&mut app, b);
    let json = app.s.doc.to_json();
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert!(status(&app, &cx).starts_with("Fillet 1: 2 edges"), "{}", status(&app, &cx));
    let edit = app.s.edge_edit.as_mut().unwrap();
    edit.out = vec![true; edit.stored.len()];
    edit.added = edit.stored.clone();
    assert!(!app.s.edges_unchanged(), "Edges holds a change");
    finish_with_round(&mut app, &mut cx);
    assert!(status(&app, &cx).starts_with("Building Fillet 1 with 2 edges"), "{}", status(&app, &cx));
    answer_taken(&mut app, &mut cx);
    assert!(status(&app, &cx).starts_with("The feature could not use those edges"), "{}", status(&app, &cx));
    assert!(app.s.edge_edit.is_none(), "the refusal ends Edges");
    assert!(!app.input_is_held(), "nothing waits for an answer that has come");
    assert_eq!(app.s.doc.to_json(), json, "the file is as it was");
    app.s.worker = None;
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert!(status(&app, &cx).starts_with("Fillet 1: 2 edges"), "Edges is answered again: {}", status(&app, &cx));
}

/// N-180 (3), review AG's F2 by its steps: on G1's part, Fillet 1 made 30 mm, which the 20 mm
/// block cannot take; the row fails. Edges says where the edge no longer ends and its length,
/// in the sketch's form: nothing is rounded, so nothing says it is.
#[test]
fn a_failed_fillet_says_in_edges_only_the_length_of_its_edge() {
    let parts = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/notes/2026-12-07/review-ag-2-parts");
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::open(&parts.join("s1-h0-left-line-dragged-to-6.solid")).unwrap();
    let f = app.s.doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
    assert!(app.s.doc.set_fillet(f, 30.));
    let input = app.s.doc.finish_edges(f).unwrap().input;
    exact_input(&mut app, input);
    // The row fails as the window's build answers it.
    let root = combine::root_of(&app.s.doc, f).unwrap().id;
    assert_eq!(root, f, "Fillet 1 is the part");
    let error = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).err().expect("a 30 mm Fillet on a 20 mm block fails");
    app.s.accept_body(f, Err(error));
    let failed = app.s.failure_text(f).expect("the row has failed");
    assert!(failed.starts_with("The face of Extrude 1 is 20 mm wide beside this edge. A 30 mm fillet needs 30 mm."), "{failed}");
    assert!(app.s.row_notes(f).is_none(), "a failed row's notice is its failure: {:?}", app.s.row_notes(f));
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let entered = status(&app, &cx);
    assert!(entered.starts_with("Fillet 1: The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the edge is 44 mm now; Return keeps it as it is now. Fillet 1: 1 edge."), "{entered}");
    assert!(!entered.contains("rounded"), "{entered}");
    assert_eq!(count(&app, &cx), "1 edge, 1 ending elsewhere");
}

/// N-180 (2), the coordinator's ruling on Edges' count: counted per edge, an edge with an end
/// whose face is still made "ending elsewhere", one whose every such end is no longer made
/// "whose end face is gone", both in that order. A block 100 x 40 x 20, circle A on its front
/// line and circle C on its back line (one Cut), a 1 mm Fillet on the left piece of the top
/// front edge and of the top back edge. Circle C moved off the back line into the block: the
/// back edge is whole and ends elsewhere. Circle A deleted: the front edge is whole and its end
/// face is gone. Each alone and both: the row's caption, its volume by hand, the count, and the
/// status's sentences, each edge's own.
#[test]
fn edges_counts_each_kind_of_unheld_end_by_edge() {
    use solid_model::CombineMode;
    let (front, back) = ([-40., -20., 20.], [-40., 20., 20.]);
    let elsewhere = "The edge Extrude 1 edge (Line 3 / end) no longer ends at the side of Extrude 2 along Circle 2 where it was picked; it is rounded from end to end, 100 mm";
    let gone = "The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 100 mm now";
    let both = format!("{gone}. {elsewhere}");
    for (form, delete_a, move_c, caption, count_words, sentences) in [
        ("the first kind alone", false, true, "ends elsewhere", "2 edges, 1 ending elsewhere", elsewhere),
        ("the second kind alone", true, false, "end face gone", "2 edges, 1 whose end face is gone", gone),
        ("both", true, true, "ends elsewhere", "2 edges, 1 ending elsewhere, 1 whose end face is gone", both.as_str()),
    ] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let d = &mut app.s.doc;
        let s1 = d.add_sketch(solid_engine::Plane::Xy);
        d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let s2 = d.add_sketch(solid_engine::Plane::Xy);
        d.sketch_add(s2, solid_engine::Outline::Circle { center: [-20., -20.], radius: 5. }).unwrap();
        d.sketch_add(s2, solid_engine::Outline::Circle { center: [-20., 20.], radius: 5. }).unwrap();
        let e2 = d.extrude(s2, 40.).unwrap();
        let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
        let mesh = exact_input(&mut app, cut);
        let names: Vec<_> = [front, back].iter().map(|p| mesh.edge_name(mesh.edge_at(*p).unwrap() as usize)).collect();
        assert!(names.iter().all(|n| n.as_ref().is_some_and(|n| n.ends.len() == 2)), "{names:?}");
        let f = app.s.doc.fillet(cut, 1., vec![front, back]).unwrap();
        app.s.doc.set_pick_names(f, names);
        let circle = |doc: &solid_model::Document, y: f64| {
            let g = doc.sketch_geometry(s2).unwrap();
            g.curves.iter().find_map(|(id, c)| match c {
                solid_engine::Curve::Circle { center, .. } if g.points.iter().any(|p| p.0 == *center && (p.1[1] - y).abs() < 1e-9) => Some((*id, *center)),
                _ => None,
            }).unwrap()
        };
        if move_c {
            let (_, centre) = circle(&app.s.doc, 20.);
            app.s.doc.sketch_move_point(s2, centre, [-20., 0.]).unwrap();
        }
        if delete_a {
            let (a, _) = circle(&app.s.doc, -20.);
            app.s.doc.sketch_remove_curve(s2, a).unwrap();
        }
        exact_input(&mut app, cut);
        let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
        let hole = PI * 25. * 20.;
        let round = 1. - PI / 4.;
        let by_hand = 80000. - if delete_a { 0. } else { hole / 2. } - if move_c { hole } else { hole / 2. }
            - round * (if delete_a { 100. } else { 25. } + if move_c { 100. } else { 25. });
        assert!(close(part.volume, by_hand), "{form}: {} by hand {by_hand}", part.volume);
        app.s.accept_body(f, Ok(part));
        assert!(app.s.tree_rows().iter().any(|r| r.id == f && r.name == format!("Fillet 1 ({caption})")), "{form}: {:?}",
            app.s.tree_rows().iter().map(|r| r.name.clone()).collect::<Vec<_>>());
        let (_, words) = app.s.row_notes(f).unwrap();
        assert_eq!(words, format!("{sentences}. Open Edges and press Return to keep it as it is now"), "{form}");
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx, Command::EditEdges);
        assert_eq!(count(&app, &cx), count_words, "{form}");
        let entered = status(&app, &cx);
        assert!(entered.starts_with(&format!("Fillet 1: {sentences}; Return keeps it as it is now. Fillet 1: 2 edges.")), "{form}: {entered}");
        let (said_elsewhere, said_gone) = (entered.matches("no longer ends at").count(), entered.matches("and that face is gone").count());
        assert_eq!((said_elsewhere, said_gone), (move_c as usize, delete_a as usize), "{form}: {entered}");
    }
}

/// N-180 (2), the Fillet's door for the second kind: review AG's F1 (two circles on the front
/// line of a 100 x 40 x 20 block, Fillet 1 on the left piece, circle A deleted), which says its
/// end face is gone. Edges and Return: the file holds the edge's own name, the row is plain,
/// the volume is the same; one Undo brings the old name back.
#[test]
fn return_in_edges_keeps_an_edge_whose_end_face_is_gone_as_it_is_now() {
    use solid_model::CombineMode;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(solid_engine::Plane::Xy);
    for x in [-20., 20.] { d.sketch_add(s2, solid_engine::Outline::Circle { center: [x, -20.], radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    let at = [-40., -20., 20.];
    let mesh = exact_input(&mut app, cut);
    let old = mesh.edge_name(mesh.edge_at(at).unwrap() as usize).unwrap();
    let f = app.s.doc.fillet(cut, 1., vec![at]).unwrap();
    app.s.doc.set_pick_names(f, vec![Some(old.clone())]);
    let g = app.s.doc.sketch_geometry(s2).unwrap();
    let a = g.curves.iter().find_map(|(id, c)| match c {
        solid_engine::Curve::Circle { center, .. } if g.points.iter().any(|p| p.0 == *center && p.1[0] < 0.) => Some(*id),
        _ => None,
    }).unwrap();
    app.s.doc.sketch_remove_curve(s2, a).unwrap();
    let mesh = exact_input(&mut app, cut);
    assert!(mesh.unheld_end(&old, &[]).is_some_and(|u| !u.ends_elsewhere() && !u.gone.is_empty()), "its end face is gone");
    let before = volume(&app.s.doc, f);
    let by_hand = 80000. - PI * 25. / 2. * 20. - 65. * (1. - PI / 4.);
    // The round's end meets the remaining circle's curved wall: about 0.002 mm3 off a square end.
    assert!((before - by_hand).abs() < 0.005, "{before} by hand {by_hand}");
    let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
    app.s.accept_body(f, Ok(part));
    assert!(app.s.tree_rows().iter().any(|r| r.id == f && r.name == "Fillet 1 (end face gone)"));
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    assert_eq!(count(&app, &cx), "1 edge, 1 whose end face is gone");
    assert!(status(&app, &cx).starts_with("Fillet 1: The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 65 mm now; Return keeps it as it is now. Fillet 1: 1 edge."), "{}", status(&app, &cx));
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    assert!(!failed_in_round(&mut app, &mut cx, f), "the Fillet builds");
    let kept = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap();
    assert_ne!(kept, old);
    let mesh = exact_input(&mut app, cut);
    assert!(mesh.unheld_end(&kept, &[]).is_none(), "the edge's own name: {kept:?}");
    assert_eq!(reopened(&app.s.doc).finish_edges(f).unwrap().names[0].as_ref(), Some(&kept), "the file holds it");
    assert!(app.s.row_notes(f).is_none(), "{:?}", app.s.row_notes(f));
    assert!(app.s.tree_rows().iter().any(|r| r.id == f && r.name == "Fillet 1"));
    let after = volume(&app.s.doc, f);
    assert!(close(after, before), "{after} against {before}");
    app.command(&mut cx, Command::Undo);
    assert_eq!(app.s.doc.finish_edges(f).unwrap().names[0].as_ref(), Some(&old), "one Undo brings the old name back");
}

/// Review AL's two-picks part, made here: a block 100 x 40 x 20 (Sketch 1, Extrude 1); Cut 1,
/// a cylinder of radius 5 across the middle of the top front edge, which leaves it in two
/// pieces; Cut 2, a 10 mm box in the back left corner of the top; a 2 mm Fillet on both pieces,
/// each named from the build. Cut 1 is then suppressed: the two stored picks are found as the
/// one whole edge. The Fillet's input body is drawn exactly and the Fillet built.
fn two_picks_as_one(app: &mut App) -> (ItemId, ItemId, ItemId, Vec<Option<PickName>>) {
    use solid_model::CombineMode;
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let groove = d.add(ShapeKind::Cylinder);
    d.set_shape(groove, solid_model::Shape::Cylinder { radius: 5., height: 40. });
    d.set_position(groove, [0., -20., 20.]);
    let cut1 = d.combine(CombineMode::Cut, &[e1, groove]).unwrap();
    let corner = d.add(ShapeKind::Box);
    d.set_shape(corner, solid_model::Shape::Box { width: 10., height: 10., depth: 10. });
    d.set_position(corner, [-45., 15., 20.]);
    let cut2 = d.combine(CombineMode::Cut, &[cut1, corner]).unwrap();
    let mesh = exact_input(app, cut2);
    let points = [[-30., -20., 20.], [30., -20., 20.]];
    let names: Vec<_> = points.iter().map(|&p| mesh.edge_name(mesh.edge_at(p).unwrap() as usize)).collect();
    assert!(names.iter().all(|n| n.as_ref().is_some_and(|n| n.ends.len() == 2)) && names[0] != names[1], "two pieces: {names:?}");
    let f = app.s.doc.fillet(cut2, 2., points.to_vec()).unwrap();
    app.s.doc.set_pick_names(f, names.clone());
    assert!(app.s.doc.set_suppressed(cut1, true));
    exact_input(app, cut2);
    let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
    app.s.accept_body(f, Ok(part));
    app.s.set_input_rows(vec![f]);
    (cut1, cut2, f, names)
}

/// Review AL, finding 1, and the architect's ruling: Edges counts and writes by edge of the
/// body shown. Two stored picks found as one edge are one edge in the panel's count, in the
/// count of ends not held, in the receipt of Return and in the guard on the last edge; Return
/// writes one name for it, once; until Return the stored picks are not touched (Escape, Undo of
/// Return, and the dividing row unsuppressed with no Return between). Each form on the saved
/// file, the words and the volume by hand: the block, less the corner box's 10 x 10 x 5 in the
/// block, less a 2 mm round along all 100 mm, 100 (4 - pi).
#[test]
fn two_stored_picks_found_as_one_edge_are_one_edge_until_return_writes_one_name() {
    let single_round = 80000. - 500. - 100. * (4. - PI);
    let mut faults = vec![];
    for form in ["Return", "Escape", "Undo of Return", "unsuppressed, no Return", "a click on the lit edge"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (cut1, cut2, f, stored) = two_picks_as_one(&mut app);
        let saved = app.s.doc.to_json();
        let v = volume(&app.s.doc, f);
        if (v - single_round).abs() > 1e-3 { faults.push(format!("{form}: {v} before, by hand {single_round}")); }
        app.command(&mut cx, Command::EditEdges);
        let (lit, counted) = (app.s.inputs().parts().len(), count(&app, &cx));
        if lit != 1 || counted != "1 edge, 1 whose end face is gone" { faults.push(format!("{form}: Edges lights {lit}, counts {counted:?}")); }
        let entered = status(&app, &cx);
        if !entered.contains(". Fillet 1: 1 edge. Click an edge") || entered.matches("and that face is gone").count() != 1 {
            faults.push(format!("{form}: entering Edges says {entered:?}"));
        }
        let names_now = |app: &App| reopened(&app.s.doc).finish_edges(f).unwrap().names;
        match form {
            "Escape" => {
                app.command(&mut cx, Command::CancelEdges);
                if app.s.doc.to_json() != saved { faults.push(format!("{form}: the file changed")); }
                if names_now(&app) != stored { faults.push(format!("{form}: {:?}", names_now(&app))); }
            }
            "unsuppressed, no Return" => {
                app.command(&mut cx, Command::CancelEdges);
                assert!(app.s.doc.set_suppressed(cut1, false));
                // Both pieces are found again, each by its own stored pick, and rounded.
                let mesh = exact_input(&mut app, cut2);
                let edges = app.s.doc.finish_edges(f).unwrap();
                let found = mesh.stored_edges(&edges.points, &edges.names, edges.input_pose);
                let lit: std::collections::HashSet<_> = found.iter().filter_map(|e| e.lit().map(|(e, _)| e)).collect();
                if names_now(&app) != stored || lit.len() != 2 { faults.push(format!("{form}: {} names, found as {lit:?}", names_now(&app).len())); }
                let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap());
                if part.is_err() { faults.push(format!("{form}: the Fillet fails: {part:?}")); }
            }
            "a click on the lit edge" => {
                // The one edge is both stored picks, and the last edge: the guard answers, in its
                // own words (the row's notice follows them as health, as after any receipt).
                let message = click(&mut app, &mut cx, cut2, [0., -20., 20.]);
                if !message.starts_with("A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet 1.") || app.s.inputs().parts().len() != 1
                    || count(&app, &cx) != "1 edge, 1 whose end face is gone" {
                    faults.push(format!("{form}: {message:?}, {} lit", app.s.inputs().parts().len()));
                }
                app.command(&mut cx, Command::CancelEdges);
                if names_now(&app) != stored { faults.push(format!("{form}: {:?}", names_now(&app))); }
            }
            _ => {
                finish_with_round(&mut app, &mut cx);
                if !status(&app, &cx).starts_with("Building Fillet 1 with 1 edge") { faults.push(format!("{form}: Return says {:?}", status(&app, &cx))); }
                answered(&mut app, &mut cx);
                let receipt = status(&app, &cx);
                if !receipt.starts_with("Fillet 1 now has 1 edge") { faults.push(format!("{form}: the receipt {receipt:?}")); }
                if failed_in_round(&mut app, &mut cx, f) { faults.push(format!("{form}: the Fillet fails")); }
                // One name, the edge's own as it is now, once, in the saved file.
                let written = names_now(&app);
                let mesh = exact_input(&mut app, cut2);
                if written.len() != 1 || written[0].as_ref().is_none_or(|n| mesh.unheld_end(n, &[]).is_some()) {
                    faults.push(format!("{form}: the file holds {written:?}"));
                }
                let v = volume(&app.s.doc, f);
                if (v - single_round).abs() > 1e-3 { faults.push(format!("{form}: {v} after Return, by hand {single_round}")); }
                if form == "Undo of Return" {
                    app.command(&mut cx, Command::Undo);
                    if names_now(&app) != stored { faults.push(format!("{form}: {:?}", names_now(&app))); }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Review AL's sixth point: the guard on a failed row's words held for a Chamfer by a test of
/// its own (item C held the Fillet's only). A block 100 x 40 x 20, two r5 circles on its front
/// line at x -20 and 20 (one Cut), a Chamfer on the right piece of the top front edge, named
/// from the build; the right circle deleted, so the piece runs 65 mm to the left circle's wall
/// and its end face is gone. Made 1 mm, the Chamfer builds and Edges says it is bevelled; made
/// 30 mm, it cannot be cut across the 20 mm face, fails, and Edges says only the length. Each
/// with the volume by hand: the block less the half hole left, 80000 - 25 pi / 2 x 20; less the
/// 1 mm bevel along 65 mm, 65 x 0.5 (its end on the circle's curved wall, about 0.01 off).
#[test]
fn a_failed_chamfer_says_in_edges_only_the_length_and_a_built_one_that_it_is_bevelled() {
    use solid_model::CombineMode;
    let bare = 80000. - PI * 25. / 2. * 20.;
    let gone = "Chamfer 1: The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; ";
    let mut faults = vec![];
    for (size, words, by_hand, tolerance) in [
        (1., "it is bevelled from end to end, 65 mm now; Return keeps it as it is now. Chamfer 1: 1 edge.", bare - 65. * 0.5, 0.02),
        (30., "the edge is 65 mm now; Return keeps it as it is now. Chamfer 1: 1 edge.", bare, 1e-3),
    ] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let d = &mut app.s.doc;
        let s1 = d.add_sketch(solid_engine::Plane::Xy);
        d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let s2 = d.add_sketch(solid_engine::Plane::Xy);
        for x in [-20., 20.] { d.sketch_add(s2, solid_engine::Outline::Circle { center: [x, -20.], radius: 5. }).unwrap(); }
        let e2 = d.extrude(s2, 40.).unwrap();
        let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
        let at = [40., -20., 20.];
        let mesh = exact_input(&mut app, cut);
        let name = mesh.edge_name(mesh.edge_at(at).unwrap() as usize).unwrap();
        let c = app.s.doc.chamfer(cut, 1., vec![at]).unwrap();
        app.s.doc.set_pick_names(c, vec![Some(name)]);
        let g = app.s.doc.sketch_geometry(s2).unwrap();
        let right = g.curves.iter().find_map(|(id, curve)| match curve {
            solid_engine::Curve::Circle { center, .. } if g.points.iter().any(|p| p.0 == *center && p.1[0] > 0.) => Some(*id),
            _ => None,
        }).unwrap();
        app.s.doc.sketch_remove_curve(s2, right).unwrap();
        if size != 1. { assert!(app.s.doc.set_chamfer(c, size)); }
        exact_input(&mut app, cut);
        let part = MeshEngine::new().build_within(&app.s.doc.tagged_solid_of(c).unwrap(), crate::worker_failures::GATE_WAIT);
        let failed = part.is_err();
        let v = match &part { Ok(m) => m.volume, Err(_) => volume(&app.s.doc, cut) };
        app.s.accept_body(c, part);
        if failed != (size > 20.) { faults.push(format!("{size} mm: failed {failed}: {:?}", app.s.failure_text(c))); }
        if (v - by_hand).abs() > tolerance { faults.push(format!("{size} mm: {v}, by hand {by_hand}")); }
        app.s.set_input_rows(vec![c]);
        app.command(&mut cx, Command::EditEdges);
        let entered = status(&app, &cx);
        if !entered.starts_with(&format!("{gone}{words}")) { faults.push(format!("{size} mm: Edges says {entered:?}")); }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Review AL's second read, finding 2, and the architect's ruling (N-214): an edge found by
/// several stored picks carries every unheld end of those picks. The two-circle block, the two
/// outer pieces of its top front edge picked (left, then right, or right, then left); the right
/// circle moved to (20, 0), into the block, and the left deleted: both picks are found as the
/// whole 100 mm edge, the left with its end face gone, the right ending elsewhere (its circle's
/// wall is still made). Edges counts the one edge by the row caption's precedence, "ending
/// elsewhere", and says each sentence once: the same words as the row's own notice, in either
/// order of the picks, for a Fillet and a Chamfer. The volume by hand: the block, less the
/// moved circle's half in it, 500 pi, less a 1 mm round, 100 (1 - pi / 4), or bevel, 50, along
/// the 100 mm.
#[test]
fn an_edge_found_from_two_picks_carries_both_kinds_of_end_in_either_order() {
    use solid_model::CombineMode;
    let mut faults = vec![];
    for (row, round) in [("Fillet 1", true), ("Chamfer 1", false)] {
        let mut kinds = Vec::new();
        for gone_first in [true, false] {
            let cell = format!("{row}, the {} pick first", if gone_first { "deleted circle's" } else { "moved circle's" });
            let (mut cx, mut app) = widget_tree_without_a_window();
            let d = &mut app.s.doc;
            let s1 = d.add_sketch(solid_engine::Plane::Xy);
            d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
            let e1 = d.extrude(s1, 20.).unwrap();
            let s2 = d.add_sketch(solid_engine::Plane::Xy);
            for x in [-20., 20.] { d.sketch_add(s2, solid_engine::Outline::Circle { center: [x, -20.], radius: 5. }).unwrap(); }
            let e2 = d.extrude(s2, 40.).unwrap();
            let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
            let mut points = vec![[-40., -20., 20.], [40., -20., 20.]];
            if !gone_first { points.reverse(); }
            let mesh = exact_input(&mut app, cut);
            let names: Vec<_> = points.iter().map(|&p| mesh.edge_name(mesh.edge_at(p).unwrap() as usize)).collect();
            let f = if round { app.s.doc.fillet(cut, 1., points) } else { app.s.doc.chamfer(cut, 1., points) }.unwrap();
            app.s.doc.set_pick_names(f, names);
            let g = app.s.doc.sketch_geometry(s2).unwrap();
            let circles: Vec<_> = g.curves.iter().filter_map(|(id, c)| match c {
                solid_engine::Curve::Circle { center, .. } => g.points.iter().find(|p| p.0 == *center).map(|p| (*id, *center, p.1[0])),
                _ => None,
            }).collect();
            for &(id, centre, x) in &circles {
                if x > 0. { app.s.doc.sketch_move_point(s2, centre, [x, 0.]).unwrap(); } else { app.s.doc.sketch_remove_curve(s2, id).unwrap(); }
            }
            exact_input(&mut app, cut);
            let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
            let by_hand = 80000. - 500. * PI - if round { 100. * (1. - PI / 4.) } else { 50. };
            if (part.volume - by_hand).abs() > 1e-3 { faults.push(format!("{cell}: {}, by hand {by_hand}", part.volume)); }
            app.s.accept_body(f, Ok(part));
            // The row's notice, as its panel says it: both sentences, then the door.
            let notice = app.s.combination_notice(f).unwrap_or_default();
            let door = ". Open Edges and press Return to keep it as it is now";
            let Some(sentences) = notice.strip_suffix(door) else { faults.push(format!("{cell}: the row says {notice:?}")); continue };
            if sentences.matches("no longer ends at").count() != 1 || sentences.matches("and that face is gone").count() != 1 {
                faults.push(format!("{cell}: the row says {notice:?}"));
            }
            app.s.set_input_rows(vec![f]);
            app.command(&mut cx, Command::EditEdges);
            let (lit, counted, entered) = (app.s.inputs().parts().len(), count(&app, &cx), status(&app, &cx));
            if lit != 1 || counted != "1 edge, 1 ending elsewhere" { faults.push(format!("{cell}: Edges lights {lit}, counts {counted:?}")); }
            let expected = format!("{row}: {sentences}; Return keeps it as it is now. {row}: 1 edge. Click an edge");
            if !entered.starts_with(&expected) { faults.push(format!("{cell}: Edges says {entered:?}, not {expected:?}")); }
            let mut said: Vec<_> = sentences.split(". The edge ").map(|s| s.trim_start_matches("The edge ").to_owned()).collect();
            said.sort();
            kinds.push((counted, said));
        }
        if kinds.len() == 2 && kinds[0] != kinds[1] { faults.push(format!("{row}: the two orders differ: {kinds:?}")); }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The block of review AL's kinds of end: 100 x 40 x 20 (Sketch 1, Extrude 1), less Extrude 2's
/// circles of radius 5 at `circles` (Sketch 2, one Cut), with a 1 mm Fillet or Chamfer on the
/// edges at `points`, each named from the build. Returns the Cut, Sketch 2 and the row.
fn kinds_block(app: &mut App, circles: &[[f64; 2]], points: &[[f64; 3]], round: bool) -> (ItemId, ItemId, ItemId) {
    use solid_model::CombineMode;
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(solid_engine::Plane::Xy);
    for &center in circles { d.sketch_add(s2, solid_engine::Outline::Circle { center, radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    let mesh = exact_input(app, cut);
    let names: Vec<_> = points.iter().map(|&p| mesh.edge_name(mesh.edge_at(p).unwrap() as usize)).collect();
    assert!(names.iter().all(Option::is_some), "{names:?}");
    let f = if round { app.s.doc.fillet(cut, 1., points.to_vec()) } else { app.s.doc.chamfer(cut, 1., points.to_vec()) }.unwrap();
    app.s.doc.set_pick_names(f, names);
    (cut, s2, f)
}

/// The circle of Sketch 2 whose centre is at `at`.
fn circle_of(doc: &solid_model::Document, s2: ItemId, at: [f64; 2]) -> (u32, u32) {
    let g = doc.sketch_geometry(s2).unwrap();
    g.curves.iter().find_map(|(id, c)| match c {
        solid_engine::Curve::Circle { center, .. } if g.points.iter().any(|p| p.0 == *center && p.1 == at) => Some((*id, *center)),
        _ => None,
    }).unwrap()
}

/// The guard that no sentence of one place stands twice (review AL's fifth read, N-254), the
/// application's own test (`tests::status`) over any text a table reads: a row's notice, its
/// panel, a status. What it finds is the cell's fault. Each place it reads is printed, "said
/// once: {cell}: {place}", so a run counts the cells it ran over.
pub(super) fn said_once(cell: &str, place: &str, text: &str, faults: &mut Vec<String>) {
    eprintln!("said once: {cell}: {place}");
    if let Some(twice) = crate::tests::status::said_twice(text) { faults.push(format!("{cell}: {place} says {twice:?} twice: {text:?}")); }
}

/// One cell of the table of edges found from several picks: the part made, its changes, then
/// the row's notice, its panel and Edges' status each said against `sentences`, each sentence
/// exactly once; the counts; the volume by hand; then Return, the receipt, the file written,
/// its reopening, and the row plain after it.
#[allow(clippy::too_many_arguments)]
fn edges_cell(cell: &str, circles: &[[f64; 2]], points: &[[f64; 3]], round: bool, deleted: &[[f64; 2]], moved: &[([f64; 2], [f64; 2])],
    sentences: &[String], counted: &str, edges: usize, by_hand: f64, tolerance: f64, faults: &mut Vec<String>) {
    let (cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, f) = kinds_block(&mut app, circles, points, round);
    for &(from, to) in moved { let (_, centre) = circle_of(&app.s.doc, s2, from); app.s.doc.sketch_move_point(s2, centre, to).unwrap(); }
    for &at in deleted { let (id, _) = circle_of(&app.s.doc, s2, at); app.s.doc.sketch_remove_curve(s2, id).unwrap(); }
    edges_cell_on(cell, cx, app, cut, f, sentences, counted, edges, by_hand, tolerance, faults);
}

/// [`edges_cell`] on a document made already: `f` the Fillet or Chamfer on the body `cut`.
#[allow(clippy::too_many_arguments)]
pub(super) fn edges_cell_on(cell: &str, mut cx: Cx, mut app: App, cut: ItemId, f: ItemId, sentences: &[String], counted: &str, edges: usize,
    by_hand: f64, tolerance: f64, faults: &mut Vec<String>) {
    exact_input(&mut app, cut);
    let part = match MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()) {
        Ok(part) => part,
        Err(e) => { faults.push(format!("{cell}: the row fails: {}", e.message)); return; }
    };
    if (part.volume - by_hand).abs() > tolerance { faults.push(format!("{cell}: {}, by hand {by_hand}", part.volume)); }
    let before = part.volume;
    app.s.accept_body(f, Ok(part));
    let row = app.s.doc.item(f).unwrap().name.clone();
    let door = ". Open Edges and press Return to keep it as it is now";
    let said = sentences.join(". ");
    let once = |text: &str, place: &str, faults: &mut Vec<String>| {
        for s in sentences { if text.matches(s.as_str()).count() != 1 { faults.push(format!("{cell}: {place} says {s:?} {} times: {text:?}", text.matches(s.as_str()).count())); } }
    };
    // The row's notice and its panel.
    let notes = app.s.row_notes(f).map(|(_, words)| words).unwrap_or_default();
    if notes != format!("{said}{door}") { faults.push(format!("{cell}: the row says {notes:?}, not {:?}", format!("{said}{door}"))); }
    once(&notes, "the row", faults);
    said_once(cell, "the row's notice", &notes, faults);
    let panel = app.s.combination_notice(f).unwrap_or_default();
    if panel != format!("{said}{door}") { faults.push(format!("{cell}: the panel says {panel:?}")); }
    once(&panel, "the panel", faults);
    said_once(cell, "the panel", &panel, faults);
    // The row selected: the status says each sentence once, under the application's own guard
    // against a repeated sentence (`tests::status`), whose panic is this cell's fault.
    let picked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        app.command(&mut cx, Command::Pick(Some(f), false));
        status(&app, &cx)
    }));
    match picked {
        Ok(selected) => { once(&selected, "the selection's status", faults); said_once(cell, "the selection's status", &selected, faults); }
        Err(e) => faults.push(format!("{cell}: selected, the status repeats a sentence: {:?}",
            e.downcast_ref::<String>().map(String::as_str).unwrap_or("(no message)").chars().take(160).collect::<String>())),
    }
    // Edges.
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let (lit, count_words, entered) = (app.s.inputs().parts().len(), count(&app, &cx), status(&app, &cx));
    if lit != edges || count_words != counted { faults.push(format!("{cell}: Edges lights {lit}, counts {count_words:?}, not {edges} and {counted:?}")); }
    let expected = format!("{row}: {said}; Return keeps it as it is now. {row}: {}. Click an edge", if edges == 1 { "1 edge".into() } else { format!("{edges} edges") });
    if !entered.starts_with(&expected) { faults.push(format!("{cell}: Edges says {entered:?}, not {expected:?}")); }
    once(&entered, "Edges", faults);
    said_once(cell, "Edges", &entered, faults);
    // Return: one name for each edge, the edge's own as it is now, in the file and on reopening.
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    let receipt = status(&app, &cx);
    let has = if edges == 1 { "1 edge".into() } else { format!("{edges} edges") };
    if !receipt.starts_with(&format!("{row} now has {has}")) { faults.push(format!("{cell}: the receipt {receipt:?}")); }
    if failed_in_round(&mut app, &mut cx, f) { faults.push(format!("{cell}: {row} fails after Return")); }
    let written = app.s.doc.finish_edges(f).unwrap().names;
    let mesh = exact_input(&mut app, cut);
    if written.len() != edges || written.iter().any(|n| n.as_ref().is_none_or(|n| mesh.unheld_end(n, &[]).is_some())) {
        faults.push(format!("{cell}: the file holds {written:?}"));
    }
    let again = reopened(&app.s.doc);
    if again.finish_edges(f).unwrap().names != written || again.to_json() != app.s.doc.to_json() { faults.push(format!("{cell}: reopened, it differs")); }
    if let Some(notes) = app.s.row_notes(f) { faults.push(format!("{cell}: after Return the row says {notes:?}")); }
    let after = volume(&app.s.doc, f);
    if (after - before).abs() > 1e-3 { faults.push(format!("{cell}: {after} after Return, {before} before")); }
    eprintln!("{cell}: {entered:?}; {count_words}; {before:.3} mm3");
}

/// Review AL's third read, finding 2, and the ruling (N-223): one merged record of an edge's
/// unheld ends, the faces it no longer ends at and the gone faces each once, and one model
/// function that says it, for the row's notice, its panel and Edges. Generated from the lists:
/// picks found as one edge (1, 2, 3); the kinds of end (ending elsewhere, end face gone, both;
/// for three, the reviewer's overlap: the outer picks one kind each and the middle both); the
/// order of the picks; Fillet and Chamfer. The block's top front edge is in three pieces
/// between the circles at x -20 and 20 (left, middle, right); the right circle is moved to
/// (20, 0), inside the block, and the left deleted, as each cell needs (a third circle stays
/// wholly inside at (0, 5)). The volume by hand:
/// 80000, less 250 pi for each circle half on the front line and 500 pi for one wholly inside,
/// less the 1 mm round, 1 - pi / 4 a mm, or bevel, 0.5 a mm, along the edge (an end on a
/// circle's wall is about 0.002 mm3 off a square end for the round, 0.01 for the bevel).
#[test]
fn an_edge_found_from_several_picks_says_each_end_once_by_every_count_kind_order_and_row() {
    let (l, m, r) = ([-40., -20., 20.], [0., -20., 20.], [40., -20., 20.]);
    let (left, right) = ([-20., -20.], [20., -20.]);
    let subject = "The edge Extrude 1 edge (Line 1 / end)";
    let mut faults = vec![];
    let mut cells = 0;
    for round in [true, false] {
        let (done, per_mm, end_off) = if round { ("rounded", 1. - PI / 4., 0.005) } else { ("bevelled", 0.5, 0.02) };
        // The faces it no longer ends at, each once, in the order of the picks that say them.
        let elsewhere = |len: u32, circles: &[u32]| {
            let at: Vec<String> = circles.iter().map(|c| format!("the side of Extrude 2 along Circle {c}")).collect();
            format!("{subject} no longer ends at {} where it was picked; it is {done} from end to end, {len} mm", at.join(" and "))
        };
        let gone = |len: u32| format!("{subject} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is {done} from end to end, {len} mm now");
        let inside = |c: [f64; 2]| (c, [c[0], 0.]);
        // (picks, kind, picked, circles deleted, circles moved inside, the edge's length, the
        // circles whose walls it no longer ends at, in the picks' order, whether it ended at a
        // deleted one, circles cut whole, circles cut half). The edge runs to a block's end or to
        // a circle's wall: 100 or 65 mm. The middle piece alone with one kind is refused (N-151),
        // so a pair with one kind is the outer two.
        for (n, kind, picked, deleted, moved, len, elsewhere_at, was_gone, whole_holes, half_holes) in [
            (1, "ending elsewhere", vec![r], vec![left], vec![inside(right)], 100, vec![2], false, 1., 0.),
            (1, "end face gone", vec![l], vec![left], vec![], 65, vec![], true, 0., 1.),
            (1, "both", vec![m], vec![left], vec![inside(right)], 100, vec![2], true, 1., 0.),
            (2, "ending elsewhere", vec![l, r], vec![], vec![inside(left), inside(right)], 100, vec![1, 2], false, 2., 0.),
            (2, "end face gone", vec![l, r], vec![left, right], vec![], 100, vec![], true, 0., 0.),
            (2, "both", vec![l, r], vec![left], vec![inside(right)], 100, vec![2], true, 1., 0.),
            (3, "the overlap", vec![l, m, r], vec![left], vec![inside(right)], 100, vec![2], true, 1., 0.),
        ] {
            for reversed in if n == 1 { vec![false] } else { vec![false, true] } {
                let mut points = picked.clone();
                let mut circles = elsewhere_at.clone();
                if reversed { points.reverse(); circles.reverse(); }
                let cell = format!("{}, {n} pick{}, {kind}{}", if round { "Fillet" } else { "Chamfer" }, if n == 1 { "" } else { "s" },
                    if reversed { ", reversed" } else { "" });
                // One record: the faces it no longer ends at first, then the gone ones.
                let mut sentences = vec![];
                if !circles.is_empty() { sentences.push(elsewhere(len, &circles)); }
                if was_gone { sentences.push(gone(len)); }
                let counted = if !circles.is_empty() { "1 edge, 1 ending elsewhere" } else { "1 edge, 1 whose end face is gone" };
                // A third circle, wholly inside the block at (0, 5), keeps Sketch 2 a profile when
                // both on the front line are deleted.
                let by_hand = 80000. - (whole_holes + 1.) * 500. * PI - half_holes * 250. * PI - len as f64 * per_mm;
                edges_cell(&cell, &[left, right, [0., 5.]], &points, round, &deleted, &moved,
                    &sentences, counted, 1, by_hand, if len == 100 { 1e-3 } else { end_off }, &mut faults);
                cells += 1;
            }
        }
    }
    assert_eq!(cells, 22);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The reviewer's other parts of finding 2, made here as `kinds.rs` makes them: `held`, the
/// overlap's two outer picks and the top back edge, held, on a Chamfer (two edges, one ending
/// elsewhere; 80000 - 500 pi - 2 x 50 = 78329.204); `opposite`, a third circle at (0, 20) on
/// the back line, the outer pieces of the top front and the top back edges picked, reversed,
/// both front circles deleted and the back one moved to (0, 0), on a Fillet (two edges, one of
/// each kind; 80000 - 500 pi - 2 x 100 (1 - pi / 4) = 78386.283); `tricap`, the overlap with
/// three more parts, each a Union of two 10 mm cubes apart, whose notices with the Fillet's are
/// more than the three said (one Fillet edge after Return, and the three Unions).
#[test]
fn the_reviewers_held_opposite_and_tricap_say_each_end_once() {
    let mut faults = vec![];
    let front = "The edge Extrude 1 edge (Line 1 / end)";
    let back = "The edge Extrude 1 edge (Line 3 / end)";
    // held
    let sentences = [
        format!("{front} no longer ends at the side of Extrude 2 along Circle 2 where it was picked; it is bevelled from end to end, 100 mm"),
        format!("{front} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is bevelled from end to end, 100 mm now"),
    ];
    edges_cell("held", &[[-20., -20.], [20., -20.]], &[[-40., -20., 20.], [40., -20., 20.], [0., 20., 20.]], false, &[[-20., -20.]],
        &[([20., -20.], [20., 0.])], &sentences, "2 edges, 1 ending elsewhere", 2, 80000. - 500. * PI - 100., 1e-3, &mut faults);
    // opposite
    let sentences = [
        format!("{back} no longer ends at the side of Extrude 2 along Circle 3 where it was picked; it is rounded from end to end, 100 mm"),
        format!("{front} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 100 mm now"),
    ];
    let mut points = vec![[-40., -20., 20.], [40., -20., 20.], [-40., 20., 20.], [40., 20., 20.]];
    points.reverse();
    edges_cell("opposite", &[[-20., -20.], [20., -20.], [0., 20.]], &points, true, &[[-20., -20.], [20., -20.]], &[([0., 20.], [0., 0.])],
        &sentences, "2 edges, 1 ending elsewhere, 1 whose end face is gone", 2, 80000. - 500. * PI - 200. * (1. - PI / 4.), 1e-3, &mut faults);
    // tricap
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, f) = kinds_block(&mut app, &[[-20., -20.], [20., -20.]], &[[-40., -20., 20.], [0., -20., 20.], [40., -20., 20.]], true);
    let (_, centre) = circle_of(&app.s.doc, s2, [20., -20.]);
    app.s.doc.sketch_move_point(s2, centre, [20., 0.]).unwrap();
    let (id, _) = circle_of(&app.s.doc, s2, [-20., -20.]);
    app.s.doc.sketch_remove_curve(s2, id).unwrap();
    let mut unions = vec![];
    for k in 0..3 {
        let cubes: Vec<_> = [0., 60.].iter().map(|&x| {
            let c = app.s.doc.add(ShapeKind::Box);
            app.s.doc.set_shape(c, solid_model::Shape::Box { width: 10., height: 10., depth: 10. });
            app.s.doc.set_position(c, [x, 0., 300. + k as f64 * 40.]);
            c
        }).collect();
        unions.push(app.s.doc.combine(solid_model::CombineMode::Union, &cubes).unwrap());
    }
    exact_input(&mut app, cut);
    for &u in &unions { exact_input(&mut app, u); }
    let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
    let by_hand = 80000. - 500. * PI - 100. * (1. - PI / 4.);
    if (part.volume - by_hand).abs() > 1e-3 { faults.push(format!("tricap: {}, by hand {by_hand}", part.volume)); }
    app.s.accept_body(f, Ok(part));
    let sentences = [
        format!("{front} no longer ends at the side of Extrude 2 along Circle 2 where it was picked; it is rounded from end to end, 100 mm"),
        format!("{front} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 100 mm now"),
    ];
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let entered = status(&app, &cx);
    for s in &sentences { if entered.matches(s.as_str()).count() != 1 { faults.push(format!("tricap: Edges says {s:?} {} times: {entered:?}", entered.matches(s.as_str()).count())); } }
    if count(&app, &cx) != "1 edge, 1 ending elsewhere" { faults.push(format!("tricap: counts {:?}", count(&app, &cx))); }
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    if failed_in_round(&mut app, &mut cx, f) { faults.push("tricap: the Fillet fails after Return".into()); }
    let written = reopened(&app.s.doc).finish_edges(f).unwrap().names;
    if written.len() != 1 || unions.iter().any(|&u| app.s.doc.item(u).is_none()) { faults.push(format!("tricap: after Return {written:?}")); }
    eprintln!("tricap: {entered:?}");
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Review AL's third read, finding 4, and the ruling (N-223): the window's own caller of a lost
/// edge's words. The block's row named "the edge"; the middle piece of the top front edge
/// picked, the left circle deleted, so the pick's ends are refused (N-151) and it is lost:
/// Edges' status names the block's row as written, after the sentence's own start. With the
/// raw words passed (the old caller) it said "1 lost. the edge edge (Line 1 / end)".
#[test]
fn edges_says_a_lost_edge_on_a_row_named_the_edge_with_its_own_start() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, f) = kinds_block(&mut app, &[[-20., -20.], [20., -20.]], &[[0., -20., 20.]], true);
    let block = app.s.doc.items().iter().find(|i| i.name == "Extrude 1").unwrap().id;
    app.s.doc.rename_row(block, "the edge").unwrap();
    let (id, _) = circle_of(&app.s.doc, s2, [-20., -20.]);
    app.s.doc.sketch_remove_curve(s2, id).unwrap();
    exact_input(&mut app, cut);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let entered = status(&app, &cx);
    let expected = "Fillet 1: 1 edge, 1 lost. The edge the edge edge (Line 1 / end) has changed its ends; it stays as saved until another edge is added and Take Away Lost takes it out.";
    assert!(entered.starts_with(expected), "{entered:?}, not {expected:?}");
}

mod unheld;
mod split;
mod promises;

const S9_LOSTPLUS4: &str = include_str!("../../../docs/notes/2026-12-13/by-hand-15-parts/s9-lostplus4.solid.unchecked");

/// On `s9-lostplus4` as `app` has it, Edges on Fillet 1 ("2 edges, 1 lost"), the piece taken away, Return: the bar.
/// The piece is given back too.
fn s9_taken_away(cx: &mut Cx, app: &mut App) -> (String, [f64; 3]) {
    let (input, f) = (8, 4);
    exact_input(app, input);
    app.s.set_input_rows(vec![f]);
    app.command(cx, Command::EditEdges);
    assert_eq!(count(app, cx), "2 edges, 1 lost", "{}", status(app, cx));
    let [piece] = app.s.inputs().parts()[..] else { panic!("one piece lit: {:?}", app.s.inputs().parts()) };
    app.command(cx, Command::Part(Some(piece), false));
    assert!(status(app, cx).starts_with("Took away "), "{}", status(app, cx));
    finish_with_round(app, cx);
    answered(app, cx);
    assert!(failed_in_round(app, cx, f), "Fillet 1 fails with its lost edge");
    (status(app, cx), piece.point)
}

/// The fifteenth by-hand session (N-290): on `s9-lostplus4`, Edges on Fillet 1 ("2 edges, 1
/// lost"), the piece taken away, Return, added back, Return. The receipt carries the row's
/// failure, so the health does not say it again (the session's bar said it twice, "... Undo
/// takes the edit back. Fillet 1 failed. Fillet 1: ... needs a replacement"); the rest of the
/// part's sentence, which body the view shows, is said once (N-301: round 4 left it out too).
/// The whole bar is asserted at each Return.
#[test]
fn a_failed_edges_receipt_says_the_rows_failure_once() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::from_json(S9_LOSTPLUS4).unwrap();
    let (input, f) = (8, 4);
    let (first, at) = s9_taken_away(&mut cx, &mut app);
    assert_eq!(first, "Fillet 1 now has 1 edge, and it failed: Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. \
        The saved pick needs a replacement. Undo takes the edit back. Showing Mirror 1");
    exact_input(&mut app, input);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let back = click(&mut app, &mut cx, input, at);
    assert!(back.starts_with("Picked: "), "{back}");
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    assert!(failed_in_round(&mut app, &mut cx, f), "Fillet 1 fails with its lost edge");
    let said = status(&app, &cx);
    let failure = app.s.failure_text(f).unwrap();
    // The row's failure's first sentence, which the receipt and the row's piece both began with.
    let head = failure.split(". ").next().unwrap();
    assert_eq!(head, "Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends");
    for bar in [&first, &said] {
        assert_eq!(bar.matches(head).count(), 1, "the row's failure once: {bar}");
        assert_eq!(bar.matches("Showing Mirror 1").count(), 1, "the body shown, once: {bar}");
    }
    assert_eq!(said, "Fillet 1 now has 2 edges, and it failed: Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. \
        The saved pick needs a replacement. Undo takes the edit back. Showing Mirror 1");
}

/// The same with a row added after the failed Fillet in the saved part (N-301: what follows the
/// failure stays). No row this build makes from the part waits for Fillet 1: a Mirror 2 of its
/// whole body builds on the body Fillet 1 passes on, and a Chamfer 1 on it whose pick is on no
/// edge fails on its own. The receipt said Fillet 1's failure; the rest of the part's sentence
/// is said: "Every other feature of Part 1 is built" with the Mirror, both failures and the body
/// shown with the Chamfer.
#[test]
fn a_failed_edges_receipt_keeps_the_rest_of_its_parts_sentence() {
    let receipt = "Fillet 1 now has 1 edge, and it failed: Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. \
        The saved pick needs a replacement. Undo takes the edit back";
    for (row, rest) in [
        (r#""name": "Mirror 2",
      "mirror": {"source": 4, "whole_body": true, "plane": "xz", "offset": 0.0, "keep": true},"#, "Every other feature of Part 1 is built"),
        (r#""name": "Chamfer 1",
      "chamfer": {"source": 4, "size": 1.0, "edges": [[100.0, 100.0, 100.0]]},"#, "Fillet 1 and Chamfer 1 failed. Showing Mirror 1"),
    ] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let added = format!(r#"    }},
    {{
      "id": 9,
      {row}
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }}
  ]
}}
"#);
        let end = S9_LOSTPLUS4.rfind("    }\n  ]\n}").expect("the part's last row");
        let text = format!("{}{added}", &S9_LOSTPLUS4[..end]).replacen(r#""next_id": 9"#, r#""next_id": 10"#, 1);
        app.s.doc = solid_model::Document::from_json(&text).unwrap();
        assert_eq!(app.s.doc.items().len(), 9);
        let (bar, _) = s9_taken_away(&mut cx, &mut app);
        assert!(app.s.marked_rows().iter().all(|r| !matches!(r.mark, crate::combine::tree::Mark::Waiting(_))), "a row waits");
        assert_eq!(bar, format!("{receipt}. {rest}"));
    }
}
