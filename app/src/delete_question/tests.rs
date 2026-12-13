use super::*;
use crate::tests::widget_tree_without_a_window;
use crate::object_list::ObjectListWidgetRefExt;
use solid_model::{CombineMode, ShapeKind};

fn choose(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let button = app.ui.button(cx, path);
    let actions = cx.capture_actions(|cx| {
        cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
    });
    app.handle_actions(cx, &actions);
}

fn escape(app: &mut App, cx: &mut Cx) {
    app.handle_event(cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
    }));
}

/// A block with a keyway cut by a tool and a Chamfer named on the tool's faces.
fn keyway(app: &mut App) -> (u64, u64, u64) {
    let block = app.s.doc.add(ShapeKind::Box);
    let tool = app.s.doc.add(ShapeKind::Box);
    let cut = app.s.doc.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let chamfer = app.s.doc.chamfer(cut, 0.5, vec![[1., 2., 3.]]).unwrap();
    let face = |item| solid_engine::SurfaceName { item, role: "side".into(), curve: None, parents: vec![] };
    app.s.doc.set_pick_names(chamfer, vec![Some(solid_engine::PickName::new(vec![face(tool), face(block)], "an edge".into()))]);
    (block, cut, chamfer)
}

#[test]
fn delete_asks_in_a_bar_and_yes_removes_every_named_row_in_one_undo_step() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (block, cut, chamfer) = keyway(&mut app);
    let before = app.s.doc.items().to_vec();
    app.s.set_input_rows(vec![cut]);
    app.command(&mut cx, Command::Delete);
    assert!(app.ui.view(&cx, ids!(delete_prompt)).visible());
    assert_eq!(app.ui.label(&cx, ids!(delete_question)).text(), "Delete Cut 1 and what is built on it: Chamfer 1? Box 2 goes with them");
    assert_eq!(app.ui.button(&cx, ids!(delete_confirm)).text(), "Delete 3");
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Nothing is deleted yet: answer Delete 3 or Cancel above");
    assert_eq!(app.s.doc.items(), before.as_slice());
    // The selected row stays blue. The question names its dependents.
    let marked: Vec<_> = app.s.tree_rows().into_iter().filter(|r| r.selected).map(|r| r.id).collect();
    assert_eq!(marked, [cut]);
    let mut removing = app.ui.object_list(&cx, ids!(object_list)).removal_rows();
    removing.sort_unstable();
    assert_eq!(removing, [app.s.doc.inputs_of(cut)[1].id, chamfer]);
    // A way of looking leaves the question; yes takes all three rows in one step.
    app.command(&mut cx, Command::Fit);
    assert!(app.s.delete_question.is_some());
    choose(&mut app, &mut cx, ids!(delete_confirm));
    assert!(!app.ui.view(&cx, ids!(delete_prompt)).visible());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Deleted 3 rows: Cut 1, Box 2 and Chamfer 1");
    assert!(app.s.doc.item(chamfer).is_none());
    assert!(app.s.inputs().rows().is_empty() && app.s.doc.item(block).is_some());
    app.command(&mut cx, Command::Undo);
    assert_eq!(app.s.doc.items(), before.as_slice());
    app.command(&mut cx, Command::Redo);
    assert!(app.s.doc.item(cut).is_none() && app.s.doc.item(chamfer).is_none());
}

#[test]
fn cancel_escape_or_another_command_while_asked_deletes_nothing() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (_, cut, _) = keyway(&mut app);
    let before = app.s.doc.items().to_vec();
    for answer in 0..3 {
        app.s.set_input_rows(vec![cut]);
        app.command(&mut cx, Command::Delete);
        assert!(app.s.delete_question.is_some());
        match answer {
            0 => choose(&mut app, &mut cx, ids!(delete_cancel)),
            1 => escape(&mut app, &mut cx),
            _ => { app.command(&mut cx, Command::Add(ShapeKind::Sphere)); }
        }
        assert!(app.s.delete_question.is_none(), "answer {answer}");
        assert!(!app.ui.view(&cx, ids!(delete_prompt)).visible());
        if answer < 2 {
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Delete cancelled. Nothing was deleted");
            assert_eq!(app.s.doc.items(), before.as_slice());
        }
    }
    // The Sphere came; the keyway and its Chamfer stayed.
    assert_eq!(app.s.doc.items().len(), before.len() + 1);
    // A yes that arrives after the question was withdrawn deletes nothing.
    app.command(&mut cx, Command::AnswerDelete(DeleteAnswer::All));
    assert_eq!(app.s.doc.items().len(), before.len() + 1);
}

#[test]
fn delete_only_the_selected_row_leaves_what_names_its_faces_to_fail() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (block, cut, chamfer) = keyway(&mut app);
    app.s.set_input_rows(vec![cut]);
    app.command(&mut cx, Command::Delete);
    assert!(app.ui.widget(&cx, ids!(delete_alone)).visible());
    assert_eq!(app.ui.button(&cx, ids!(delete_alone)).text(), "Delete Cut 1 only");
    choose(&mut app, &mut cx, ids!(delete_alone));
    assert!(app.s.doc.item(cut).is_none());
    assert_eq!(app.s.doc.inputs_of(chamfer)[0].id, block, "the Chamfer stays, on the block");
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Removed Cut 1"));
}

#[test]
fn delete_with_nothing_built_on_it_does_not_ask() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (_, cut, chamfer) = keyway(&mut app);
    app.s.set_input_rows(vec![chamfer]);
    app.command(&mut cx, Command::Delete);
    assert!(app.s.delete_question.is_none());
    assert!(app.s.doc.item(chamfer).is_none());
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Removed Chamfer 1"));
    app.s.set_input_rows(vec![cut]);
    app.command(&mut cx, Command::DeletePart);
    choose(&mut app, &mut cx, ids!(delete_confirm));
    assert!(app.s.delete_question.is_none() && app.s.doc.items().is_empty());
}

#[test]
fn a_feature_in_a_rolled_back_part_asks_the_same_and_the_rollback_ends_with_its_row() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (_, cut, chamfer) = keyway(&mut app);
    app.s.set_input_rows(vec![chamfer]);
    app.command(&mut cx, Command::RollBack);
    app.s.set_input_rows(vec![cut]);
    app.command(&mut cx, Command::Delete);
    assert!(app.ui.label(&cx, ids!(delete_question)).text().contains(": Chamfer 1?"));
    choose(&mut app, &mut cx, ids!(delete_confirm));
    assert!(app.s.doc.item(chamfer).is_none());
    assert!(app.s.rollback.is_none_or(|id| app.s.doc.item(id).is_some()));
}

#[test]
fn the_question_marks_every_feature_for_a_selected_heading_and_cancel_keeps_the_file() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (_, _, tip) = keyway(&mut app);
    let before = app.s.doc.to_json();
    app.pick_tree_row(&mut cx, tip, true, false, false);
    app.command(&mut cx, Command::Delete);
    let list = app.ui.object_list(&cx, ids!(object_list));
    let mut removing = list.removal_rows();
    removing.sort_unstable();
    let all: Vec<_> = app.s.doc.items().iter().map(|item| item.id).collect();
    assert_eq!(removing, all);
    assert_eq!(list.lit_rows().iter().map(|row| (row.id, row.heading)).collect::<Vec<_>>(), [(tip, true)]);
    choose(&mut app, &mut cx, ids!(delete_cancel));
    assert!(list.removal_rows().is_empty());
    let place = crate::tests::temp_place::TempPlace::new("heading-delete-question");
    let path = place.join("cancelled.solid");
    app.s.doc.save(&path).unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), before);
}

/// The ninth by-hand session's bushing, in the window (delete4): the foot Fillet goes without the
/// grease Hole, which is measured from the free end, as the part the window built says; the
/// receipt stays on the status when the part is built again, and a notice ("Cut 1: The cut
/// removes no material") follows it, never takes its place.
#[test]
fn the_bushings_fillet_goes_alone_and_its_receipt_stays_when_the_part_is_built_again() {
    const BUSHING: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/bushing-changed.solid");
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::from_json(BUSHING).unwrap();
    app.s.worker = Some(crate::replies::display_worker());
    let built = |app: &mut App, cx: &mut Cx, what: &str| {
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        loop {
            app.take_built(cx);
            let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
            if app.s.root_builds.pending.is_empty() && app.s.bodies.get(&root).is_some_and(|b| b.current && b.mesh.exact) {
                return app.s.bodies[&root].mesh.volume;
            }
            assert!(std::time::Instant::now() < until, "{what}: waiting for the exact part");
            std::thread::yield_now();
        }
    };
    app.document_changed(&mut cx);
    assert!((built(&mut app, &mut cx, "the bushing") - 49074.2005).abs() < 0.01);
    let id = |app: &App, name: &str| app.s.doc.items().iter().find(|i| i.name == name).map(|i| i.id);
    let (fillet, hole) = (id(&app, "Fillet 1").unwrap(), id(&app, "Hole 2").unwrap());
    assert_eq!(app.s.measured_ends().get(&hole), Some(&vec![]), "Hole 2 is measured from the end Revolve 1 makes");
    app.command(&mut cx, Command::Pick(Some(fillet), false));
    app.command(&mut cx, Command::Delete);
    assert!(!app.ui.view(&cx, ids!(delete_prompt)).visible(), "{}", app.ui.label(&cx, ids!(delete_question)).text());
    let receipt = app.ui.label(&cx, ids!(status)).text();
    assert!(receipt.starts_with("Removed Fillet 1") && !receipt.contains("Hole 2"), "{receipt}");
    let volume = built(&mut app, &mut cx, "the Fillet deleted");
    assert!((volume - 48974.71).abs() < 0.01, "{volume}");
    assert!(id(&app, "Hole 2").is_some() && id(&app, "Fillet 1").is_none());
    // The receipt stands. Cut 1 removes no material: a notice that says something did nothing
    // is health and follows the receipt while it stands (N-165), so Delete's hint, said only
    // while nothing follows the receipt, is not.
    let settled = app.ui.label(&cx, ids!(status)).text();
    assert_eq!(receipt, "Removed Fillet 1. Shift+Delete removes the whole part");
    crate::tests::status::receipt("Removed Fillet 1", &settled);
    assert_eq!(settled, "Removed Fillet 1. Cut 1: The cut removes no material");
}

/// The ruling on review AL's third read (N-223): a rolled-back row is live. A cylinder of
/// radius 20 and height 20 with two notches at its top rim (Box 1 cut on +X by Cut 1, Box 2 on
/// +Z by Cut 2) and a 1 mm Chamfer on the piece of the rim between them, named from the build;
/// the bar rolled back to Cut 2 (Cut 2 and Chamfer 1 rolled back). Delete on Cut 1 names the
/// Chamfer: Cut 2 still splits the rim when the bar rolls forward, so "only" would leave it
/// failed. "Delete 3" takes Cut 1, Box 1 and Chamfer 1; rolled forward, the part is the
/// cylinder less one notch, 8000 pi - 3 (3 sqrt 391 + 400 asin 0.15 - 102) = 25080.096.
#[test]
fn a_rolled_back_divider_is_live_and_delete_names_the_chamfer_it_splits() {
    use solid_engine::Engine;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let stock = d.add(ShapeKind::Cylinder);
    d.set_shape(stock, solid_model::Shape::Cylinder { radius: 20., height: 20. });
    d.set_position(stock, [0.; 3]);
    let mut body = stock;
    let mut cuts = vec![];
    for at in [[20., 10., 0.], [0., 10., 20.]] {
        let tool = d.add(ShapeKind::Box);
        d.set_shape(tool, solid_model::Shape::Box { width: 6., height: 6., depth: 6. });
        d.set_position(tool, at);
        body = d.combine(CombineMode::Cut, &[body, tool]).unwrap();
        cuts.push(body);
    }
    let at = [200f64.sqrt(), 10., 200f64.sqrt()];
    let mesh = solid_engine::MeshEngine::new().build(&d.tagged_solid_of(body).unwrap()).unwrap();
    let name = mesh.edge_name(mesh.edge_at(at).unwrap() as usize).unwrap();
    let chamfer = d.chamfer(body, 1., vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name)]);
    app.s.set_input_rows(vec![cuts[1]]);
    app.command(&mut cx, Command::RollBack);
    assert_eq!(app.s.rollback, Some(cuts[1]));
    app.s.set_input_rows(vec![cuts[0]]);
    app.command(&mut cx, Command::Delete);
    assert_eq!(app.ui.label(&cx, ids!(delete_question)).text(), "Delete Cut 1 and what is built on it: Chamfer 1? Box 1 goes with them");
    assert_eq!(app.ui.button(&cx, ids!(delete_confirm)).text(), "Delete 3");
    choose(&mut app, &mut cx, ids!(delete_confirm));
    assert!(app.s.doc.item(chamfer).is_none() && app.s.doc.item(cuts[0]).is_none() && app.s.doc.item(cuts[1]).is_some());
    app.command(&mut cx, Command::RollForward);
    let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let volume = solid_engine::MeshEngine::new().build(&app.s.doc.tagged_solid_of(root).unwrap()).unwrap().volume;
    let by_hand = std::f64::consts::PI * 8000. - 3. * (3. * 391f64.sqrt() + 400. * 0.15f64.asin() - 102.);
    assert!((volume - by_hand).abs() < 1e-3 && (volume - 25080.096).abs() < 1e-3, "{volume}, by hand {by_hand}");
}
