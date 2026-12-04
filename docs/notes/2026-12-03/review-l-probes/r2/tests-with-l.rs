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
    app.s.selection = vec![f];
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
    assert_eq!(app.s.picks.len(), 1);
    assert_eq!(app.s.repair_input(), Some(b), "the view shows the box before the Fillet");
    assert_eq!(count(&app, &cx), "1 edge");
    assert!(app.ui.widget(&cx, ids!(finish_edges)).visible());
    let right = edge(&app, b, TOP_RIGHT);
    app.command(&mut cx, Command::Part(Some(right), false));
    assert!(status(&app, &cx).starts_with("Added "), "{}", status(&app, &cx));
    assert_eq!(count(&app, &cx), "2 edges");
    app.command(&mut cx, Command::Part(Some(right), false));
    assert!(status(&app, &cx).starts_with("Took away "));
    assert_eq!(app.s.picks.len(), 1);
    let front = edge(&app, b, TOP_FRONT);
    app.command(&mut cx, Command::Part(Some(front), false));
    assert_eq!(status(&app, &cx), "A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet 1");
    assert_eq!(app.s.picks.len(), 1);
    // A face, or another part, is refused in words.
    let face = PickedPart { part: Part::Face(0), ..front };
    app.command(&mut cx, Command::Part(Some(face), false));
    assert_eq!(status(&app, &cx), "Click an edge: Fillet 1 rounds edges");
    app.command(&mut cx, Command::Part(Some(PickedPart { body: f + 100, ..right }), false));
    assert!(status(&app, &cx).starts_with("That edge is on another part"));
    // The same edge added and taken away: Finish makes no edit.
    app.command(&mut cx, Command::FinishEdges);
    assert_eq!(status(&app, &cx), "Fillet 1 keeps its 1 edge: nothing changed");
    assert!(app.s.edge_edit.is_none() && app.s.repair_view.is_none() && app.s.picks.is_empty());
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
            assert!(app.s.picks.iter().all(|p| p.body != b || !matches!(p.part, Part::Edge(_))), "way {way}: the lit edges are not the next command's picks");
        }
        if way < 2 { assert_eq!(status(&app, &cx), "Fillet 1 kept its edges"); }
        if way == 2 {
            // Plane opened on its own, and a click is Plane's, not an edge for the Fillet.
            app.command(&mut cx, Command::Part(Some(right), false));
            assert!(!status(&app, &cx).starts_with("Added"), "{}", status(&app, &cx));
            assert!(app.s.edge_edit.is_none());
        }
    }
}

#[test]
fn a_rolled_back_or_suppressed_fillet_says_in_one_sentence_how_to_change_its_edges() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (b, f) = filleted(&mut app);
    app.s.rollback = Some(f);
    app.s.selection = vec![f];
    let message = app.s.start_edge_edit();
    assert_eq!(message, "Roll Forward to the end of the part, then press Edges to change the edges of Fillet 1");
    assert!(app.s.edge_edit.is_none());
    app.s.rollback = None;
    app.s.selection = vec![b];
    assert_eq!(app.s.start_edge_edit(), "Select one Fillet or Chamfer, then press Edges");
    // A suppressed Fillet: said plainly, and nothing is lit or refused as another part.
    app.s.doc.set_suppressed(f, true);
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    assert_eq!(status(&app, &cx), "Fillet 1 is suppressed: Unsuppress it, then press Edges to change its edges");
    assert!(app.s.edge_edit.is_none() && app.s.picks.is_empty());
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
    assert_eq!(app.s.selection, [f]);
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
        app.s.selection = vec![f];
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
        assert!(click(&mut app, &mut cx, b, new).starts_with("Added "));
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
        app.s.selection = vec![f];
        app.refresh_panels(&mut cx);
        assert_eq!(count(&app, &cx), "every edge");
        exact_input(&mut app, b);
        let json = app.s.doc.to_json();
        app.command(&mut cx, Command::EditEdges);
        assert!(status(&app, &cx).starts_with(&format!("{kind} 1 rounds every edge of its part: 12 edges.")), "{}", status(&app, &cx));
        assert_eq!(app.s.picks.len(), 12, "every edge is lit");
        assert_eq!(count(&app, &cx), "12 edges");
        // Taken away and put back: nothing changed.
        let once = click(&mut app, &mut cx, b, TOP_FRONT);
        assert!(once.starts_with("Took away ") && once.contains("lists the other 11 by name"), "{once}");
        assert_eq!((app.s.picks.len(), count(&app, &cx)), (11, "11 edges".to_string()));
        assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Added "));
        assert_eq!(app.s.picks.len(), 12);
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
        assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Added "));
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
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        let entered = status(&app, &cx);
        let words = app.s.doc.finish_edges(f).unwrap().names[0].clone().unwrap().description;
        assert!(entered.contains("1 lost") && entered.to_lowercase().contains(&words.to_lowercase()) && entered.contains("Take Away Lost"), "{entered}");
        assert!(app.s.picks.is_empty(), "nothing is lit in the lost edge's place");
        assert_eq!(count(&app, &cx), "1 edge, 1 lost");
        assert!(app.ui.widget(&cx, ids!(take_away_lost)).visible());
        // A click where the lost edge lay adds the copy's edge as an edge of its own.
        assert!(click(&mut app, &mut cx, c, at).starts_with("Added "));
        assert!(click(&mut app, &mut cx, c, at).starts_with("Took away "));
        assert!(click(&mut app, &mut cx, c, [0., 10., -10.]).starts_with("Added "));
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
        app.s.selection = vec![f];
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
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    assert_eq!(count(&app, &cx), "2 edges, 1 lost");
    assert_eq!(app.s.picks.len(), 1);
    assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Added "));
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
    assert!(!status(&app, &cx).starts_with("Added") && !status(&app, &cx).starts_with("Took away"), "{}", status(&app, &cx));
    app.command(&mut cx, Command::Plane);
    assert!(app.s.edge_edit.is_none());
    app.command(&mut cx, Command::Part(Some(front), false));
    assert!(!status(&app, &cx).starts_with("Added"), "{}", status(&app, &cx));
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
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        assert!(click(&mut app, &mut cx, stock, second).starts_with("Added "), "{which}: {}", status(&app, &cx));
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
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Added "));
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
    app.s.selection = vec![f];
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
    app.s.selection = vec![g];
    app.command(&mut cx, Command::EditEdges);
    assert!(!status(&app, &cx).contains("lost"), "{}", status(&app, &cx));
    exact_input(&mut app, b);
    app.refresh_scene_selection(&mut cx);
    assert!(status(&app, &cx).contains("2 edges, 1 lost") && status(&app, &cx).contains("Take Away Lost"), "{}", status(&app, &cx));
}

/// The kinds of drawing Edges can be shown on. A new kind is a new row of the table below:
/// `drawn` and `says_lost` match on every kind.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drawn { PreviewUnnamed, PreviewStaleNames, Exact, Approximate }
const DRAWN: [Drawn; 4] = [Drawn::PreviewUnnamed, Drawn::PreviewStaleNames, Drawn::Exact, Drawn::Approximate];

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
            Drawn::Exact => MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).unwrap(),
            Drawn::Approximate => {
                let mut mesh = (*MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).unwrap()).clone();
                mesh.exact = false;
                Arc::new(mesh)
            }
        }
    }

    /// Only the exact body answers whether a named edge is lost (review I3, the ruling).
    fn answers(self) -> bool {
        match self { Drawn::Exact => true, Drawn::PreviewUnnamed | Drawn::PreviewStaleNames | Drawn::Approximate => false }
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
            app.s.accept_body(b, Ok(drawn.of(&app.s.doc, b)));
            app.s.selection = vec![f];
            app.command(&mut cx, Command::EditEdges);
            let entered = status(&app, &cx);
            assert!(!entered.contains("lost") && !count(&app, &cx).contains("lost"), "{row}: entering says {entered}");
            assert!(!app.ui.widget(&cx, ids!(take_away_lost)).visible(), "{row}");
            assert_eq!(entered.contains("Checking"), !drawn.answers(), "{row}: {entered}");
            assert_eq!(app.s.take_away_lost_edge(), "No edge of Fillet 1 is lost", "{row}");
            // A click: on a drawing that is not exact nothing is lit as a member and the click
            // is refused; on the exact body the back bottom edge, lit, is taken away.
            if !drawn.answers() {
                assert!(app.s.picks.is_empty(), "{row}: nothing lit as a member while checking");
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
        app.s.accept_body(b, Ok(drawn.of(&app.s.doc, b)));
        app.s.selection = vec![f];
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
        app.s.accept_body(input, Ok(drawn.of(&app.s.doc, input)));
        app.s.selection = vec![chamfer];
        app.command(&mut cx, Command::EditEdges);
        assert_eq!(count(&app, &cx), "2 edges", "{drawn:?}: {}", status(&app, &cx));
        assert!(!status(&app, &cx).contains("lost"), "{drawn:?}: {}", status(&app, &cx));
        if drawn.answers() {
            assert_eq!(app.s.picks.len(), 2, "both rims lit");
            let rim = app.s.picks[0];
            app.command(&mut cx, Command::Part(Some(rim), false));
            assert!(status(&app, &cx).starts_with("Took away "), "{}", status(&app, &cx));
            app.command(&mut cx, Command::Part(Some(rim), false));
            assert!(status(&app, &cx).starts_with("Added "), "{}", status(&app, &cx));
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
    app.s.selection = vec![f];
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
            app.s.accept_body(cut, Ok(drawn.of(&app.s.doc, cut)));
            app.s.selection = vec![f];
            app.command(&mut cx, Command::EditEdges);
            if !drawn.answers() {
                assert!(app.s.picks.is_empty(), "{row}: nothing lit as a member while checking");
                assert!(click(&mut app, &mut cx, cut, at).starts_with("Chamfer 1 changes its edges on the exact body"), "{row}");
                assert_eq!(count(&app, &cx), "2 edges", "{row}: the set is unchanged");
                // The exact body arrives, and the same click acts on its answer.
                app.s.accept_body(cut, Ok(exact.clone()));
                app.refresh_scene_selection(&mut cx);
            }
            assert_eq!(app.s.picks.len(), 2, "{row}: both members lit where the build finds them");
            let said = click(&mut app, &mut cx, cut, at);
            let changed = if matches!(clicked, Clicked::LitMember | Clicked::RealMember) { "Took away " } else { "Added " };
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

// ---- review L probes (throw-away) ----
fn l_preview(doc: &solid_model::Document, id: ItemId) -> Arc<Mesh> {
    MeshEngine::mesh_only().build(&doc.tagged_solid_of(id).unwrap()).unwrap()
}
fn l_names(m: &Mesh, pts: &[[f64; 3]]) -> Vec<Option<solid_engine::PickName>> {
    pts.iter().map(|&p| m.edge_name(m.edge_at(p).unwrap() as usize)).collect()
}
fn l_desc(doc: &solid_model::Document, f: ItemId) -> String {
    let s = doc.finish_edges(f).unwrap();
    format!("points={:?} names={:?}", s.points, s.names.iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect::<Vec<_>>())
}

/// L1: while checking (preview after widening), the person clicks the real front/right edge,
/// which the preview does not light. Then the exact body arrives, then Finish.
#[test]
fn l1_add_during_checking_the_edge_the_set_already_holds() {
    use solid_model::Shape;
    const FR: [f64; 3] = [20., 0., 15.];
    const BB: [f64; 3] = [0., -10., -15.];
    for commit in ["window", "meshonly"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
        let names = l_names(&named, &[FR, BB]);
        let f = app.s.doc.fillet(b, 1., vec![FR, BB]).unwrap();
        app.s.doc.set_pick_names(f, names.clone());
        app.s.doc.set_shape(b, Shape::Box { width: 60., height: 20., depth: 30. });
        let hand = 60. * 20. * 30. - 80. * (1. - PI / 4.);
        println!("L1 {commit} before v={} hand={hand}", volume(&app.s.doc, f));
        app.s.accept_body(b, Ok(l_preview(&app.s.doc, b)));
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        println!("L1 {commit} enter: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        let s = click(&mut app, &mut cx, b, [30., 0., 15.]);
        println!("L1 {commit} click real FR on preview: {s} | {}", count(&app, &cx));
        app.s.accept_body(b, Ok(MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap()));
        app.refresh_scene_selection(&mut cx);
        println!("L1 {commit} exact arrives: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        if commit == "meshonly" {
            app.s.modifier_worker = Some(solid_engine::TaskWorker::new(Box::new(MeshEngine::mesh_only()), Box::new(|| {})).unwrap());
        }
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        println!("L1 {commit} finish: {} | saved {}", status(&app, &cx), l_desc(&app.s.doc, f));
        let built = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).map(|m| m.volume);
        println!("L1 {commit} build after: {built:?} hand={hand}");
        let re = reopened(&app.s.doc);
        println!("L1 {commit} reopened build: {:?}", MeshEngine::new().build(&re.tagged_solid_of(f).unwrap()).map(|m| m.volume));
    }
}

/// L2: a stored point that, on the preview, lies on another edge than its name's. A notch cut
/// into a plate; Chamfer its left/bottom edge and a far edge; the notch moved 8 to the left so
/// that the stale point of the left/bottom edge lies on the notch's right/bottom edge.
#[test]
fn l2_a_click_during_checking_on_the_edge_lit_at_a_stale_point() {
    use solid_model::{CombineMode, Shape};
    for action in ["click-lit", "none"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let d = &mut app.s.doc;
        let a = d.add(ShapeKind::Box);
        d.set_shape(a, Shape::Box { width: 60., height: 10., depth: 30. });
        d.set_position(a, [0.; 3]);
        let c = d.add(ShapeKind::Box);
        d.set_shape(c, Shape::Box { width: 8., height: 6., depth: 6. });
        d.set_position(c, [0., 5., 15.]);
        let cut = d.combine(CombineMode::Cut, &[a, c]).unwrap();
        let old = MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
        let left_bottom = [-4., 2., 13.5];
        let far = [0., -5., -15.];
        let pts = vec![left_bottom, far];
        let ns = l_names(&old, &pts);
        println!("L2 names {:?}", ns.iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect::<Vec<_>>());
        let ch = d.chamfer(cut, 0.5, pts.clone()).unwrap();
        d.set_pick_names(ch, ns.clone());
        let v0 = volume(d, ch);
        d.set_position(c, [-8., 5., 15.]);
        let v1 = MeshEngine::new().build(&d.tagged_solid_of(ch).unwrap()).map(|m| m.volume);
        println!("L2 {action} v before move={v0} after move build={v1:?}");
        let prev = l_preview(&app.s.doc, cut);
        let exact = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cut).unwrap()).unwrap();
        println!("L2 preview stored_edges={:?}", prev.stored_edges(&pts, &ns, ([0.; 3], [0.; 3])));
        println!("L2 exact stored_edges={:?}", exact.stored_edges(&pts, &ns, ([0.; 3], [0.; 3])));
        println!("L2 edge at stale point on exact: {:?} name {:?}", exact.edge_at(left_bottom), exact.edge_at(left_bottom).and_then(|e| exact.edge_name(e as usize)).map(|n| n.description));
        app.s.accept_body(cut, Ok(prev));
        app.s.selection = vec![ch];
        app.command(&mut cx, Command::EditEdges);
        println!("L2 {action} enter: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        if action == "click-lit" {
            let s = click(&mut app, &mut cx, cut, left_bottom);
            println!("L2 {action} click edge lit at stale point: {s}");
        }
        app.s.accept_body(cut, Ok(exact.clone()));
        app.refresh_scene_selection(&mut cx);
        println!("L2 {action} exact: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        println!("L2 {action} finish: {} | saved {}", status(&app, &cx), l_desc(&app.s.doc, ch));
        println!("L2 {action} build after: {:?}", MeshEngine::new().build(&app.s.doc.tagged_solid_of(ch).unwrap()).map(|m| m.volume));
    }
}

/// L3: Undo and Redo of an Edges edit made with a mesh-only commit, and a new Fillet made with
/// a mesh-only answer: are the names kept?
#[test]
fn l3_undo_redo_and_a_new_fillet_keep_names() {
    use solid_model::Shape;
    const FR: [f64; 3] = [20., 0., 15.];
    const BB: [f64; 3] = [0., -10., -15.];
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let named = exact_input(&mut app, b);
    let names = l_names(&named, &[FR, BB]);
    let f = app.s.doc.fillet(b, 1., vec![FR, BB]).unwrap();
    app.s.doc.set_pick_names(f, names.clone());
    let j0 = app.s.doc.to_json();
    app.s.modifier_worker = Some(solid_engine::TaskWorker::new(Box::new(MeshEngine::mesh_only()), Box::new(|| {})).unwrap());
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    click(&mut app, &mut cx, b, FR);
    app.command(&mut cx, Command::FinishEdges);
    answered(&mut app, &mut cx);
    println!("L3 after edit: {}", l_desc(&app.s.doc, f));
    let j1 = app.s.doc.to_json();
    app.command(&mut cx, Command::Undo);
    println!("L3 undo same bytes as before={} : {}", app.s.doc.to_json() == j0, l_desc(&app.s.doc, f));
    app.command(&mut cx, Command::Redo);
    println!("L3 redo same bytes as after={} : {}", app.s.doc.to_json() == j1, l_desc(&app.s.doc, f));
    app.s.doc.set_shape(b, Shape::Box { width: 40., height: 28., depth: 38. });
    let hand = 40. * 28. * 38. - 40. * (1. - PI / 4.);
    println!("L3 resized: {:?} hand={hand}", MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).map(|m| m.volume));
}
