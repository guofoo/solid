//! seedoff, ruling 2: a feature repeat with nothing to repeat (its seed, or a row below it, is
//! switched off) claims no cut, addition or count it did not make. The status begins with the
//! receipt (N-116). Unsuppress gives back the rows' words and the saved file's bytes. On `main`
//! the reviewer's enclosure read "Mirror 2 (2 of 2 cut)" and "Hole 1 suppressed. Mirror 2: 2 of 2
//! holes cut".
//!
//! seed1 (N-203): such a row says why, from the state, at every take while it is true. Its row
//! reads "Mirror 1 (Cut 1 is suppressed)", naming the nearest row of its chain below it that is
//! switched off; its panel says what it repeats is suppressed and that it makes nothing until that
//! is enabled; the receipt of the suppression names it ("Cut 1 suppressed. Mirror 1 repeats
//! nothing while it is"), and Undo and Redo of an enabling or a suppression say the same of what
//! they leave idle. It is a state the designer chose, as "(suppressed)" is, not health: the bar
//! says nothing of it at a take after an unrelated edit (the status table's oracle, which every
//! take of `round` runs, treats the mark as it treats "(suppressed)"). The thirteenth by-hand
//! session met the silence on its three parts ("Silently does nothing"): they are here too,
//! through the window's own Suppressed box.
mod table;
use super::*;
use solid_engine::FacePick;
use solid_model::{Axis, CombineMode, PatternKind, Plane3, Shape, ShapeKind};

const ENCLOSURE: &str = include_str!("../../../../crates/model/tests/seed_off/enclosure-utn.solid");
const C_LINK: &str = include_str!("../../../../crates/model/tests/seed_off/by-hand-13-c-link.solid");
const A_SHAFT: &str = include_str!("../../../../crates/model/tests/seed_off/by-hand-13-a-shaft.solid");
const B_FLANGE: &str = include_str!("../../../../crates/model/tests/seed_off/by-hand-13-b-flange.solid");

/// The ways a feature repeat is made in these cells.
#[derive(Clone, Copy, Debug)]
enum Route { Mirror, Linear }

/// A block with a Hole and its Linear Pattern under the seed (so a repeat that took the top of
/// its stock would have something to take), the seed, and two repeats of it by `route`.
fn block(seed: &str, route: Route) -> (String, [ItemId; 3]) {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let under = doc.hole(block, 6., Some(5.), FacePick { point: [-30., 10., -12.], normal: [0., 1., 0.] }).unwrap();
    let under = doc.pattern(under, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let tool = |doc: &mut Document, y: f64| {
        let tool = doc.add(ShapeKind::Box);
        doc.set_shape(tool, Shape::Box { width: 10., height: 8., depth: 10. });
        doc.set_position(tool, [20., y, 10.]);
        tool
    };
    let seed = match seed {
        "Cut" => { let t = tool(&mut doc, 6.); doc.combine(CombineMode::Cut, &[under, t]).unwrap() }
        "Union" => { let t = tool(&mut doc, 14.); doc.combine(CombineMode::Union, &[under, t]).unwrap() }
        _ => doc.hole(under, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap(),
    };
    let (first, second) = match route {
        Route::Mirror => {
            let first = doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
            (first, doc.mirror_with_mode(first, Plane3::Xy, 0., true, false).unwrap())
        }
        Route::Linear => {
            let linear = |doc: &mut Document, of: ItemId, axis: Axis, spacing: f64| {
                let id = doc.pattern(of, PatternKind::Linear { axis, spacing, count: 2 }).unwrap();
                // A Union's pattern is of the whole body unless told: this class is the feature's.
                doc.set_whole_body(id, false);
                id
            };
            let first = linear(&mut doc, seed, Axis::X, 12.);
            (first, linear(&mut doc, first, Axis::Z, -14.))
        }
    };
    (doc.to_json(), [seed, first, second])
}

/// A plain block, a Hole and four repeats of it in a chain (two Linear Patterns, two Mirrors),
/// no two copies touching.
fn four() -> (String, [ItemId; 5]) {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let seed = doc.hole(block, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap();
    let a = doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let b = doc.pattern(a, PatternKind::Linear { axis: Axis::Z, spacing: 6., count: 2 }).unwrap();
    let c = doc.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
    let d = doc.mirror_with_mode(c, Plane3::Xy, 0., true, false).unwrap();
    (doc.to_json(), [seed, a, b, c, d])
}

fn row<'a>(rows: &'a [String], name: &str) -> &'a str {
    rows.iter().find(|r| r.split(" (").next() == Some(name)).unwrap_or_else(|| panic!("no row {name}: {rows:?}"))
}

fn panel(app: &App, cx: &Cx) -> String { app.ui.label(cx, ids!(selection_note)).text() }

/// The panel's sentence for `row`, idle because `off` is switched off. In the panel a notice's
/// last sentence ends with its stop (smalls2, round 2: "... count or plane.").
fn idle_panel(row: &str, off: &str) -> String {
    format!("The repeated feature, {off}, is suppressed: {row} makes nothing until {off} is enabled.")
}

/// Nothing the bar says is about a row that repeats nothing for a row below it switched off.
fn no_idle_sentence(seen: &[(String, Vec<String>)], idle: &[String], what: &str) {
    for (status, _) in seen {
        for name in idle {
            for claim in [format!("{name}:"), format!("{name} repeats"), format!("{name} and "), format!("{name} makes")] {
                assert!(!status.contains(&claim), "{what}: the bar says \"{claim}\": {status}\n{seen:#?}");
            }
        }
        assert!(!status.contains("repeat nothing") && !status.contains("repeats nothing"), "{what}: {status}");
    }
}

/// Suppress one row of the chain and back: what the window says each time.
fn suppress_and_back(file: &str, chain: [ItemId; 3], off: usize, made_here: bool) {
    let (mut cx, mut app) = opened(file);
    // The first edit of a document made without lasting picks gives its Holes theirs; make it
    // first, so that the bytes compared are the bytes this edit leaves.
    if made_here {
        app.s.doc.set_suppressed(chain[off], true);
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
        app.s.doc.set_suppressed(chain[off], false);
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
    }
    let names: Vec<String> = chain.iter().map(|&id| app.s.doc.item(id).unwrap().name.clone()).collect();
    let idle: Vec<String> = names[off + 1..].to_vec();
    let before: Vec<String> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
    let saved = app.s.doc.to_json();
    app.pick(&mut cx, Some(chain[off]), false);
    app.command(&mut cx, Command::Suppress(true));
    let seen = round(&mut app, &mut cx);
    let what = format!("{} off", names[off]);
    // Nothing is said of a repeat that repeats nothing, and no copies are said to add or remove
    // no material. (A live row under the seed may still have its own true count said.)
    for (status, _) in &seen {
        let mut claims: Vec<String> = idle.iter().map(|name| format!("{name}:")).collect();
        claims.extend(["no additional material".into(), "A copy".into()]);
        for claim in claims {
            assert!(!status.contains(&claim), "{what}: the status says \"{claim}\": {status}\n{seen:#?}");
        }
    }
    // The receipt names the repeats it leaves idle (seed1, ruling 3), at every take of the round.
    let receipt = match idle.as_slice() {
        [one] => format!("{} suppressed. {one} repeats nothing while it is", names[off]),
        [one, two] => format!("{} suppressed. {one} and {two} repeat nothing while it is", names[off]),
        _ => unreachable!(),
    };
    for (status, _) in &seen {
        assert!(status == &receipt || status.starts_with(&format!("{receipt}. ")), "{what}: {status}\n{seen:#?}");
    }
    // Each idle row names the row off (seed1, ruling 1), at every take of the round.
    for (_, rows) in &seen {
        assert_eq!(row(rows, &names[off]), format!("{} (suppressed)", names[off]), "{what}");
        for name in &idle {
            assert_eq!(row(rows, name), format!("{name} ({} is suppressed)", names[off]), "{what}: {name}\n{seen:#?}");
        }
    }
    // Its panel says why (ruling 2); selecting it says nothing of it on the bar (ruling 4).
    for (i, name) in idle.iter().enumerate() {
        app.pick(&mut cx, Some(chain[off + 1 + i]), false);
        assert_eq!(panel(&app, &cx), idle_panel(name, &names[off]), "{what}: {name}'s panel");
        let status = app.ui.label(&cx, ids!(status)).text();
        assert_eq!(status, format!("Selected {name}"), "{what}");
    }
    // An unrelated edit (the first row renamed), and its Undo: the bar says nothing of the idle
    // rows at any take, and the marks stand (ruling 4).
    let first = app.s.doc.items()[0].id;
    assert!(!chain.contains(&first));
    let message = crate::fields::apply_field(&mut app.s.doc, first, Field::Name, "Elsewhere");
    app.s.receipt_holds.set(crate::health::Holds { own: Some(first), ..app.s.receipt_holds.get() });
    app.status(&mut cx, &message);
    app.document_changed(&mut cx);
    let added = round(&mut app, &mut cx);
    assert!(added.last().unwrap().0.starts_with("Renamed to Elsewhere"), "{added:#?}");
    no_idle_sentence(&added, &idle, &format!("{what}, a row renamed"));
    app.command(&mut cx, Command::Undo);
    let undone = round(&mut app, &mut cx);
    no_idle_sentence(&undone, &idle, &format!("{what}, the rename undone"));
    for (_, rows) in added.iter().chain(&undone) {
        for name in &idle {
            assert_eq!(row(rows, name), format!("{name} ({} is suppressed)", names[off]), "{what}: {name}");
        }
    }
    // Enabled again: the captions and the file are as they were (the mark gone in that take).
    app.pick(&mut cx, Some(chain[off]), false);
    app.command(&mut cx, Command::Suppress(false));
    let seen = round(&mut app, &mut cx);
    for (status, rows) in &seen {
        assert!(status.starts_with(&format!("{} enabled", names[off])) && !status.contains("repeat"), "{what}, and back on: {status}");
        for name in &idle { assert!(!row(rows, name).contains(" is suppressed)"), "{what}, and back on: {rows:?}"); }
    }
    let after: Vec<String> = seen.last().unwrap().1.clone();
    assert_eq!(after, before, "{what}, and back on");
    assert_eq!(app.s.doc.to_json(), saved, "{what}, and back on: the file");
}

#[test]
fn a_repeat_with_nothing_to_repeat_names_the_row_off_and_claims_no_cut() {
    for off in [0, 1] { suppress_and_back(ENCLOSURE, [8, 9, 10], off, false); }
    for route in [Route::Mirror, Route::Linear] {
        for seed in ["Hole", "Cut", "Union"] {
            let (file, chain) = block(seed, route);
            for off in [0, 1] { suppress_and_back(&file, chain, off, true); }
        }
    }
}

/// Suppress `off` in a document made here, through the command, and the receipt's words.
fn suppressed(app: &mut App, cx: &mut Cx, off: ItemId) -> String {
    app.pick(cx, Some(off), false);
    app.command(cx, Command::Suppress(true));
    let seen = round(app, cx);
    seen.last().unwrap().0.clone()
}

fn history(app: &mut App, cx: &mut Cx, command: Command) -> String {
    app.command(cx, command);
    let seen = round(app, cx);
    seen.last().unwrap().0.clone()
}

/// seed1, ruling 3: one repeat named, two, three, four counted; a chain (both named); a
/// suppression that leaves no repeat idle adds nothing; Undo and Redo say the same.
#[test]
fn the_receipt_of_a_suppression_names_the_repeats_it_leaves_with_nothing_to_repeat() {
    let (file, [hole, a, b, c, d]) = four();
    let (mut cx, mut app) = opened(&file);
    let name = |app: &App, id: ItemId| app.s.doc.item(id).unwrap().name.clone();
    let [nh, na, nb, nc, nd] = [hole, a, b, c, d].map(|id| name(&app, id));
    // The top row: nothing stands on it.
    assert_eq!(suppressed(&mut app, &mut cx, d), format!("{nd} suppressed"));
    history(&mut app, &mut cx, Command::Undo);
    // One, two, three, then four counted.
    assert_eq!(suppressed(&mut app, &mut cx, c), format!("{nc} suppressed. {nd} repeats nothing while it is"));
    history(&mut app, &mut cx, Command::Undo);
    assert_eq!(suppressed(&mut app, &mut cx, b), format!("{nb} suppressed. {nc} and {nd} repeat nothing while it is"));
    history(&mut app, &mut cx, Command::Undo);
    assert_eq!(suppressed(&mut app, &mut cx, a), format!("{na} suppressed. {nb}, {nc} and {nd} repeat nothing while it is"));
    history(&mut app, &mut cx, Command::Undo);
    let receipt = suppressed(&mut app, &mut cx, hole);
    assert_eq!(receipt, format!("{nh} suppressed. 4 rows repeat nothing while it is"));
    for (id, row) in [(a, &na), (b, &nb), (c, &nc), (d, &nd)] {
        assert_eq!(app.s.tree_rows().into_iter().find(|r| r.id == id && !r.heading).unwrap().name, format!("{row} ({nh} is suppressed)"));
    }
    // Enabling says what it says today; Undo of it suppresses again and says so, named; Redo
    // enables and adds nothing; Undo of that, Redo of the suppression the same.
    app.pick(&mut cx, Some(hole), false);
    app.command(&mut cx, Command::Suppress(false));
    let enabled = round(&mut app, &mut cx).last().unwrap().0.clone();
    assert!(enabled.starts_with(&format!("{nh} enabled")) && !enabled.contains("repeat"), "{enabled}");
    let undo = history(&mut app, &mut cx, Command::Undo);
    assert_eq!(undo, format!("Undo edit to {nh}. Selected {nh}. 4 rows repeat nothing while {nh} is suppressed"));
    let redo = history(&mut app, &mut cx, Command::Redo);
    assert!(redo.starts_with(&format!("Redo edit to {nh}. ")) && !redo.contains("repeat"), "{redo}");
    history(&mut app, &mut cx, Command::Undo);
    let undo = history(&mut app, &mut cx, Command::Undo);
    assert!(undo.starts_with(&format!("Undo edit to {nh}. ")) && !undo.contains("repeat"), "{undo}");
    let redo = history(&mut app, &mut cx, Command::Redo);
    assert_eq!(redo, format!("Redo edit to {nh}. Selected {nh}. 4 rows repeat nothing while {nh} is suppressed"));
    history(&mut app, &mut cx, Command::Undo);
    // A row below one already off: what stands on it is already idle, named by the nearer row;
    // nothing is added, and the mark still names the nearer row.
    assert_eq!(suppressed(&mut app, &mut cx, b), format!("{nb} suppressed. {nc} and {nd} repeat nothing while it is"));
    assert_eq!(suppressed(&mut app, &mut cx, hole), format!("{nh} suppressed. {na} repeats nothing while it is"));
    let rows: Vec<String> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
    assert_eq!(row(&rows, &nd), format!("{nd} ({nb} is suppressed)"));
    assert_eq!(row(&rows, &na), format!("{na} ({nh} is suppressed)"));
    assert!(!panel(&app, &cx).contains("makes nothing"), "the suppressed row's panel: {}", panel(&app, &cx));
    // Review AR, finding 3 (N-242): switching off a row that is already idle adds nothing; an
    // enabling that leaves the row idle says so, by the same rule.
    assert_eq!(suppressed(&mut app, &mut cx, a), format!("{na} suppressed"));
    app.pick(&mut cx, Some(a), false);
    app.command(&mut cx, Command::Suppress(false));
    let enabled = round(&mut app, &mut cx).last().unwrap().0.clone();
    assert_eq!(enabled, format!("{na} enabled. {na} repeats nothing while {nh} is suppressed"));
}

/// The thirteenth by-hand session's step, through the window: select the seed in the tree,
/// tick Suppressed in its panel, read the bar, the rows, the repeat's panel and the volume;
/// untick.
fn by_hand(file: &str, seed: &str, repeat: &str, count: Option<&str>, on: f64, off: f64) {
    let (mut cx, mut app) = opened(file);
    let id = |app: &App, name: &str| app.s.doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no {name}")).id;
    let (seed_id, repeat_id) = (id(&app, seed), id(&app, repeat));
    let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let volume = |app: &App| -> f64 {
        let body = &app.s.bodies[&root];
        assert!(body.current && body.mesh.exact, "{seed}: the part is not built exact");
        body.mesh.volume
    };
    let rows = |app: &App| -> Vec<String> { app.s.tree_rows().into_iter().map(|r| r.name).collect() };
    assert!((volume(&app) - on).abs() < 1e-3, "{seed} on: {}", volume(&app));
    let caption = count.map_or(repeat.to_owned(), |count| format!("{repeat} ({count})"));
    assert_eq!(row(&rows(&app), repeat), caption);
    let tick = |app: &mut App, cx: &mut Cx, value: bool| {
        app.pick_tree_row(cx, seed_id, false, false, false);
        assert!(app.ui.widget(cx, ids!(suppressed)).visible(), "{seed}: no Suppressed box");
        let checkbox = app.ui.check_box(cx, ids!(suppressed)).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(checkbox, CheckBoxAction::Change(value)));
        app.handle_actions(cx, &actions);
        round(app, cx)
    };
    let seen = tick(&mut app, &mut cx, true);
    let receipt = format!("{seed} suppressed. {repeat} repeats nothing while it is");
    for (status, rows) in &seen {
        assert!(status == &receipt || status.starts_with(&format!("{receipt}. ")), "{status}\n{seen:#?}");
        assert_eq!(row(rows, seed), format!("{seed} (suppressed)"));
        assert_eq!(row(rows, repeat), format!("{repeat} ({seed} is suppressed)"), "{seen:#?}");
    }
    assert!((volume(&app) - off).abs() < 1e-3, "{seed} off: {} for {off}", volume(&app));
    app.pick_tree_row(&mut cx, repeat_id, false, false, false);
    assert_eq!(panel(&app, &cx), idle_panel(repeat, seed));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Selected {repeat}"));
    let seen = tick(&mut app, &mut cx, false);
    let (status, last) = seen.last().unwrap();
    assert!(status.starts_with(&format!("{seed} enabled")) && !status.contains("repeat"), "{status}");
    assert_eq!(row(last, repeat), caption);
    assert!((volume(&app) - on).abs() < 1e-3, "{seed} on again: {}", volume(&app));
}

/// c-link: Cut 1 and Mirror 1; the session's figures.
#[test]
fn the_link_with_its_cut_suppressed_names_cut_1_on_its_mirror() {
    by_hand(C_LINK, "Cut 1", "Mirror 1", None, 20318.584, 21323.893);
}

/// a-shaft: Hole 1 and Linear Pattern 1; the session's hand figure, no holes, 29374.939.
#[test]
fn the_shaft_with_its_hole_suppressed_names_hole_1_on_its_pattern() {
    by_hand(A_SHAFT, "Hole 1", "Linear Pattern 1", Some("2 of 2 cut"), 28279.782, 29374.939);
}

/// b-flange: Hole 1 and Circular Pattern 1; no holes is the session's hand figure without its
/// six counterbores, 36300 pi less the fillet's 2 pi (55 - 0.44674)(4 - pi) = 113745.579.
#[test]
fn the_flange_with_its_hole_suppressed_names_hole_1_on_its_pattern() {
    by_hand(B_FLANGE, "Hole 1", "Circular Pattern 1", Some("6 of 6 cut"), 103329.314, 113745.579);
}

/// A block whose Fillet 1 fails in the middle of its history (50 mm on a block 20 high), a Hole
/// on what it hands on and a Mirror of the Hole; with `suppressed_top`, a Chamfer on top, off.
fn failing_below_a_chain(suppressed_top: bool) -> String {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let fillet = doc.fillet(block, 50., vec![]).unwrap();
    let hole = doc.hole(fillet, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap();
    let mirror = doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false).unwrap();
    if suppressed_top {
        let chamfer = doc.chamfer(mirror, 1., vec![]).unwrap();
        doc.set_suppressed(chamfer, true);
    }
    doc.to_json()
}

/// seed1, the claim of a part with a failed row (review of the hand-back, A): an idle repeat
/// is not said to be anything the sentence `main` says of it does not already say. The bar's
/// whole sentence at the take the failure is said and at a later take (a rename).
#[test]
fn a_failed_row_beside_an_idle_repeat_keeps_the_parts_sentence() {
    for top in [false, true] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(&failing_below_a_chain(top)).unwrap();
        app.s.worker = Some(display_worker());
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
        let hole = app.s.doc.items().iter().find(|i| i.name == "Hole 1").unwrap().id;
        app.pick(&mut cx, Some(hole), false);
        app.command(&mut cx, Command::Suppress(true));
        let seen = round(&mut app, &mut cx);
        let claim = "Fillet 1 failed and is left out. Every other feature of Part 1 that is not suppressed is built";
        let what = if top { "with Chamfer 1 off on top" } else { "" };
        assert_eq!(seen.last().unwrap().0, format!("Hole 1 suppressed. Mirror 1 repeats nothing while it is. {claim}"), "{what}\n{seen:#?}");
        assert_eq!(row(&seen.last().unwrap().1, "Mirror 1"), "Mirror 1 (Hole 1 is suppressed)");
        let first = app.s.doc.items()[0].id;
        let message = crate::fields::apply_field(&mut app.s.doc, first, Field::Name, "Elsewhere");
        app.s.receipt_holds.set(crate::health::Holds { own: Some(first), ..app.s.receipt_holds.get() });
        app.status(&mut cx, &message);
        app.document_changed(&mut cx);
        let later = round(&mut app, &mut cx);
        assert_eq!(later.last().unwrap().0, format!("Renamed to Elsewhere. {claim}"), "{what}\n{later:#?}");
        assert_eq!(row(&later.last().unwrap().1, "Mirror 1"), "Mirror 1 (Hole 1 is suppressed)");
    }
}

/// seed1 (review of the hand-back, B): the addition is said wherever an act leaves a repeat idle
/// that was not idle, or not there, before it. Undo of the deletion of an idle repeat brings it
/// back idle and says so; Redo of the deletion says nothing of a row that is gone.
#[test]
fn undo_of_deleting_an_idle_repeat_says_it_repeats_nothing_and_redo_does_not() {
    let (file, [hole, _, second]) = block("Hole", Route::Mirror);
    let (mut cx, mut app) = opened(&file);
    suppressed(&mut app, &mut cx, hole);
    app.pick(&mut cx, Some(second), false);
    app.command(&mut cx, Command::Delete);
    let deleted = round(&mut app, &mut cx);
    let (seed, gone) = (app.s.doc.item(hole).unwrap().name.clone(), "Mirror 2");
    assert_eq!(deleted.last().unwrap().0, format!("Removed {gone}. Shift+Delete removes the whole part"));
    assert!(app.s.doc.item(second).is_none());
    let undo = history(&mut app, &mut cx, Command::Undo);
    assert_eq!(undo, format!("Undo deletion of {gone}. Selected {gone}. {gone} repeats nothing while {seed} is suppressed"));
    assert_eq!(row(&app.s.tree_rows().into_iter().map(|r| r.name).collect::<Vec<_>>(), gone), format!("{gone} ({seed} is suppressed)"));
    let redo = history(&mut app, &mut cx, Command::Redo);
    assert_eq!(redo, format!("Redo deletion of {gone}. Nothing selected"));
}

/// seed1 (B): Roll Forward past repeats that repeat nothing, and Whole body unticked on a repeat
/// of a row that is off, leave repeats idle that were not: each says so, naming the row.
#[test]
fn rolling_forward_and_unticking_whole_body_say_what_they_leave_idle() {
    let (file, [hole, first, second]) = block("Hole", Route::Mirror);
    let (mut cx, mut app) = opened(&file);
    suppressed(&mut app, &mut cx, hole);
    let seed = app.s.doc.item(hole).unwrap().name.clone();
    app.pick(&mut cx, Some(first), false);
    let back = history(&mut app, &mut cx, Command::RollBack);
    assert_eq!(back, "Rolled back to before Mirror 1. Roll Forward shows the whole part");
    let forward = history(&mut app, &mut cx, Command::RollForward);
    assert_eq!(forward, format!("Rolled forward to the whole part. Mirror 1 and Mirror 2 repeat nothing while {seed} is suppressed"));
    // Mirror 2 copying the whole body (Mirror 1 under it idle), then its box unticked.
    assert!(app.s.doc.set_whole_body(second, true));
    app.document_changed(&mut cx);
    let rows = round(&mut app, &mut cx).last().unwrap().1.clone();
    assert_eq!(row(&rows, "Mirror 2"), "Mirror 2");
    app.pick_tree_row(&mut cx, second, false, false, false);
    assert!(app.ui.widget(&cx, ids!(whole_body)).visible());
    let checkbox = app.ui.check_box(&cx, ids!(whole_body)).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(checkbox, CheckBoxAction::Change(false)));
    app.handle_actions(&mut cx, &actions);
    let seen = round(&mut app, &mut cx);
    assert_eq!(seen.last().unwrap().0, format!("Repeating the feature on its body. Mirror 2 repeats nothing while {seed} is suppressed"), "{seen:#?}");
    assert_eq!(row(&seen.last().unwrap().1, "Mirror 2"), format!("Mirror 2 ({seed} is suppressed)"));
}

/// Review AR, findings 1 and 2 (N-242): a Linear Pattern made on a Hole that is off claims no
/// copies; a Duplicate of an idle chain names the new idle rows.
#[test]
fn creating_or_duplicating_on_a_row_that_is_off_claims_no_copies_and_names_the_idle_rows() {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let hole = doc.hole(block, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap();
    let (mut cx, mut app) = opened(&doc.to_json());
    suppressed(&mut app, &mut cx, hole);
    app.pick(&mut cx, Some(hole), false);
    app.command(&mut cx, Command::Pattern(crate::patterns::PatternTool::Linear));
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < end, "the Linear Pattern was not made");
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    let seen = round(&mut app, &mut cx);
    let status = &seen.last().unwrap().0;
    assert_eq!(status, "Created Linear Pattern 1. Linear Pattern 1 repeats nothing while Hole 1 is suppressed", "{seen:#?}");
    assert_eq!(row(&seen.last().unwrap().1, "Linear Pattern 1"), "Linear Pattern 1 (Hole 1 is suppressed)");
    // Duplicate the idle Pattern: the copy is new and idle, and named.
    let pattern = app.s.doc.items().iter().find(|i| i.name == "Linear Pattern 1").unwrap().id;
    app.pick(&mut cx, Some(pattern), false);
    let duplicated = history(&mut app, &mut cx, Command::Duplicate);
    assert_eq!(duplicated, "Duplicated. Linear Pattern 1 copy repeats nothing while Hole 2 is suppressed");
}

/// A repeat made by `tool` of the selected row, its axis or plane chosen as the reviewer chose
/// them (Y, Right); the round settled. The bar at its end and the rows.
fn made(app: &mut App, cx: &mut Cx, tool: crate::patterns::PatternTool) -> (String, Vec<String>) {
    use crate::patterns::PatternTool;
    app.command(cx, Command::Pattern(tool));
    let press = |app: &mut App, cx: &mut Cx, name: &[LiveId]| {
        let uid = app.ui.button(cx, name).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, makepad_widgets::ButtonAction::Clicked(Default::default())));
        app.handle_actions(cx, &actions);
    };
    match tool {
        PatternTool::Linear => {}
        PatternTool::Circular => { assert!(app.s.circular_waiting()); press(app, cx, ids!(axis_y)); }
        PatternTool::Mirror => { assert!(app.s.mirror_waiting()); press(app, cx, ids!(mirror_right)); }
    }
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < end, "the {tool:?} was not made");
        app.take_built(cx);
        std::thread::yield_now();
    }
    round(app, cx).pop().unwrap()
}

/// Round 3, item 2 (review AR, finding 1): on an 80 x 20 x 40 block with Hole 1 off and
/// selected, Mirror (Right plane), Linear Pattern and Circular Pattern (Y axis) each claim no
/// copy and give no advice; the bar names the new row idle, and the part is the block, 64000.
/// A Mirror of a Linear Pattern that is idle names the Mirror the same way.
#[test]
fn a_repeat_made_on_a_row_that_is_off_claims_no_copy_whatever_its_kind() {
    use crate::patterns::PatternTool;
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let hole = doc.hole(block, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap();
    let file = doc.to_json();
    for (tool, name) in [(PatternTool::Mirror, "Mirror 1"), (PatternTool::Linear, "Linear Pattern 1"), (PatternTool::Circular, "Circular Pattern 1")] {
        let (mut cx, mut app) = opened(&file);
        suppressed(&mut app, &mut cx, hole);
        app.pick(&mut cx, Some(hole), false);
        let (status, rows) = made(&mut app, &mut cx, tool);
        assert_eq!(status, format!("Created {name}. {name} repeats nothing while Hole 1 is suppressed"), "{tool:?}");
        assert_eq!(row(&rows, name), format!("{name} (Hole 1 is suppressed)"));
        let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
        let body = &app.s.bodies[&root];
        assert!(body.current && body.mesh.exact && (body.mesh.volume - 64000.).abs() < 1e-6, "{tool:?}: {}", body.mesh.volume);
    }
    // A Mirror of an idle Linear Pattern.
    let pattern = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let (mut cx, mut app) = opened(&doc.to_json());
    suppressed(&mut app, &mut cx, hole);
    app.pick(&mut cx, Some(pattern), false);
    let (status, rows) = made(&mut app, &mut cx, PatternTool::Mirror);
    assert_eq!(status, "Created Mirror 1. Mirror 1 repeats nothing while Hole 1 is suppressed");
    assert_eq!(row(&rows, "Mirror 1"), "Mirror 1 (Hole 1 is suppressed)");
}

/// Round 3, item 2 (review AR, the Cut case): the link with Cut 1 off and its Mirror deleted;
/// Cut 1 selected, Mirror, Right plane. No advice to change the plane is given of a Cut that is
/// off (no plane can bring it back), and no copy is claimed.
#[test]
fn a_mirror_of_a_cut_that_is_off_gives_no_advice_to_change_the_plane() {
    let (mut cx, mut app) = opened(C_LINK);
    let id = |app: &App, name: &str| app.s.doc.items().iter().find(|i| i.name == name).unwrap().id;
    let cut = id(&app, "Cut 1");
    suppressed(&mut app, &mut cx, cut);
    let mirror = id(&app, "Mirror 1");
    app.pick(&mut cx, Some(mirror), false);
    let deleted = history(&mut app, &mut cx, Command::Delete);
    assert!(deleted.starts_with("Removed Mirror 1"), "{deleted}");
    app.pick(&mut cx, Some(cut), false);
    let (status, _) = made(&mut app, &mut cx, crate::patterns::PatternTool::Mirror);
    for claim in ["Change the mirror plane", "no additional material", "repeated once", "Tick Whole body"] {
        assert!(!status.contains(claim), "the bar says \"{claim}\": {status}");
    }
    assert_eq!(status, "Created Mirror 1. Mirror 1 repeats nothing while Cut 1 is suppressed");
}

/// Nothing the window says, in any take of the round, is the one rule's sentence.
fn silent(seen: &[(String, Vec<String>)], what: &str) {
    for (status, _) in seen {
        assert!(!status.contains("nothing while"), "{what}: nothing became idle and the bar says: {status}\n{seen:#?}");
    }
}

/// The file chosen in Open's panel, as its answer comes to the window (the panel itself is not
/// opened); a document with changes asks first, and is answered.
fn open_file(app: &mut App, cx: &mut Cx, path: &std::path::Path) -> Vec<(String, Vec<String>)> {
    app.s.asked = Some(Asked::Open(app.s.doc.revision()));
    app.handle_actions(cx, &[Box::new(FileDialogAction::FileSelected { id: id!(dialog), paths: vec![path.to_owned()] })]);
    if app.s.confirm_discard == Some(Discard::Open) { app.command(cx, Command::Discard(Discard::Open)); }
    crate::tests::wait_for_file(cx, app);
    round(app, cx)
}

/// Round 3, item 4 (N-242): the set kept between refreshes (`State::idle_seen`) is state, and
/// state can be stale. A file opened with idle repeats says nothing of them, from a document
/// with none idle and after New; the set is live after an open (enabling says nothing, the
/// suppression says it again); an edit that is refused says nothing and does not advance the
/// set past what the receipt said (the suppression after it still says it); Undo of the edit
/// that made the repeats idle, then the same edit again, says it again.
#[test]
fn opening_a_document_with_idle_repeats_says_nothing_of_them() {
    let folder = crate::tests::temp_place::TempPlace::new("seed-off-open");
    let (file, [hole, first, second]) = block("Hole", Route::Mirror);
    let mut off = Document::from_json(&file).unwrap();
    assert!(off.set_suppressed(hole, true));
    let path = folder.join("idle.solid");
    off.save(&path).unwrap();
    let marks = |app: &App| {
        let rows: Vec<String> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
        for id in [first, second] {
            let name = &app.s.doc.item(id).unwrap().name;
            assert_eq!(row(&rows, name), format!("{name} (Hole 2 is suppressed)"));
        }
    };
    // From a document with nothing idle (the set holds none).
    let (mut cx, mut app) = opened(&file);
    assert_eq!(app.s.idle_seen, Some(Vec::new()));
    let seen = open_file(&mut app, &mut cx, &path);
    silent(&seen, "opened");
    assert!(seen.last().unwrap().0.starts_with("Opened idle.solid"), "{seen:#?}");
    marks(&app);
    let name = app.s.doc.item(hole).unwrap().name.clone();
    assert_eq!(name, "Hole 2");
    // The set is live: enabling says nothing; switching off again names both.
    app.pick(&mut cx, Some(hole), false);
    app.command(&mut cx, Command::Suppress(false));
    silent(&round(&mut app, &mut cx), "enabled after the open");
    let said = format!("{name} suppressed. Mirror 1 and Mirror 2 repeat nothing while it is");
    assert_eq!(suppressed(&mut app, &mut cx, hole), said);
    // Refused edits, with Hole 2 on: Suppress with nothing selected, a size that is not a
    // number. Neither says the sentence; the suppression after them says it whole.
    history(&mut app, &mut cx, Command::Undo);
    app.pick(&mut cx, None, false);
    app.command(&mut cx, Command::Suppress(true));
    let refused = round(&mut app, &mut cx);
    silent(&refused, "Suppress with nothing selected");
    assert!(!app.s.doc.item(hole).unwrap().suppressed);
    let message = crate::fields::apply_field(&mut app.s.doc, hole, Field::Size(0), "abc");
    app.status(&mut cx, &message);
    app.document_changed(&mut cx);
    let refused = round(&mut app, &mut cx);
    silent(&refused, "a size that is not a number");
    assert_eq!(suppressed(&mut app, &mut cx, hole), said);
    // Undo of it, then the same edit again: said again.
    let undo = history(&mut app, &mut cx, Command::Undo);
    assert!(!undo.contains("nothing while"), "{undo}");
    assert_eq!(suppressed(&mut app, &mut cx, hole), said);
    // New, then the file again: nothing said of what was idle or of what is.
    app.command(&mut cx, Command::Discard(Discard::New));
    if app.s.confirm_discard == Some(Discard::New) { app.command(&mut cx, Command::Discard(Discard::New)); }
    let new = round(&mut app, &mut cx);
    silent(&new, "New");
    assert!(app.s.doc.items().is_empty() && new.last().unwrap().0.starts_with("New document"), "{new:#?}");
    silent(&open_file(&mut app, &mut cx, &path), "opened after New");
    marks(&app);
}

/// When the stock shrinks past the Hole, the display answer temporarily
/// hides an idle mark behind "(checking)". The history restores the mark.
/// This edit did not make the repeat idle a second time.
#[test]
fn a_check_during_an_edit_does_not_make_an_old_idle_mark_new() {
    use crate::answer_gate::{Answer, AnswerGate};
    let (file, [_, pattern, _, _, mirror]) = four();
    let mut doc = Document::from_json(&file).unwrap();
    assert!(doc.set_suppressed(pattern, true));
    let (mut cx, mut app) = opened(&doc.to_json());
    let stock = app.s.doc.items()[0].id;
    let mark = |app: &App| app.s.marked_rows().into_iter().find(|r| !r.heading && r.id == mirror).unwrap().mark;
    assert_eq!(mark(&app), Mark::Idle(pattern));
    app.s.gate = Some(AnswerGate::holding_all());
    type_size(&mut app, &mut cx, stock, "7");
    let order = orders::Order::Whole(&[&[Answer::Display], &[Answer::Nested], &[Answer::History]]);
    let seen = orders::round_in_order(&mut app, &mut cx, order, 1);
    assert!(seen.iter().any(|(_, rows)| rows.iter().any(|row| row == "Mirror 2 (checking)")), "{seen:?}");
    assert_eq!(mark(&app), Mark::Idle(pattern));
    assert!(seen.last().unwrap().0.contains("Hole 1 failed"), "{seen:?}");
    for (status, _) in seen { assert!(!status.contains("nothing while"), "{status}"); }
}
