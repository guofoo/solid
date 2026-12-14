//! N-175 (4). Counts are on the tree. A combine or repeat can also have
//! a warning with no count, so read the row's panel as well. Never ask the
//! status for its classification or its list of notices. A row the tree shows
//! "ends elsewhere" or "end face gone" (N-180), or "edge split" (N-294), is a notice of the same kind, under
//! the same cap of three and in the same tree order (N-201). A repeat the tree shows "(X is
//! suppressed)" is a state, as "(suppressed)" is, and no notice (seed1, N-203).
use super::*;
use solid_model::{CombineMode, Kind, Plane3};

/// Take once, including the final drain after a gated round. Polling an empty
/// mailbox cannot change a build notice.
pub(in crate::refresh::tests) fn take(app: &mut App, cx: &mut Cx) {
    let before = combine::TAKES.get();
    app.take_built(cx);
    if combine::TAKES.get() != before {
        check(app, &app.ui.label(cx, ids!(status)).text());
    }
}

fn panel_warning(s: &State, id: ItemId, caption: &str) -> Option<String> {
    let item = s.doc.item(id)?;
    if let Some((cut, of)) = count_in(caption).filter(|(cut, of)| cut < of) {
        let words = s.combination_notice(id).unwrap_or_else(|| panic!("no panel count for {caption}"));
        assert!(words.starts_with(&format!("{cut} of {of} ")), "{caption}: {words}");
        return Some(words);
    }
    let words = s.combination_notice(id)?;
    if matches!(item.kind, Kind::Combine { .. }) {
        // Density is a property of the combination, never a build warning.
        return match s.combination_density_notice(id) {
            Some(density) => words.strip_prefix(&format!("{density}. ")).map(str::to_owned),
            None => Some(words),
        };
    }
    s.repeat_notice(id).map(|_| words)
}

/// The panel's words of a row whose caption on the tree says an edge it stores "ends
/// elsewhere" or its "end face gone" (N-180): a sentence about each such edge, then what the
/// row's kind offers to keep it as it is now. Read where the designer reads them, the row's
/// panel, whose words and the status's are both made by `State::counted`; the caption and the
/// sentence's shape are checked here, the whole words in the named cells.
fn unheld_warning(s: &State, id: ItemId, caption: &str) -> String {
    let item = s.doc.item(id).unwrap();
    let words = s.combination_notice(id).unwrap_or_else(|| panic!("no panel words for {caption}"));
    let door = match item.kind {
        Kind::Fillet { .. } | Kind::Chamfer { .. } => "Open Edges and press Return to keep it as it is now",
        // N-294: a sketch's line on an edge picked whole that has split, following the nearer
        // piece; with an end of another kind as well, the split's sentence and its door come
        // last (N-316: each sentence is followed by its own door, each door said once).
        Kind::Sketch(_) if caption.ends_with("(edge split)") || words.contains(" split; ") => "Edit Sketch, click its line, press Replace Reference and click the piece it should follow",
        Kind::Sketch(_) => "Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now",
        _ => panic!("{caption}: a row of this kind stores no edge"),
    };
    assert!(words.starts_with("The edge ") && words.ends_with(door), "{caption}: {words}");
    for door in ["press Replace Reference and click the same edge", "press Replace Reference and click the piece"] {
        assert!(words.matches(door).count() <= 1, "{caption}: a door said twice: {words}");
    }
    words
}

pub(in crate::refresh::tests) fn check(app: &App, status: &str) { check_rows(app, app.s.tree_rows(), status) }

/// The oracle on the rows given (the tree's own, or the tree's with one caption put wrong by a
/// cell that shows a fault is caught).
fn check_rows(app: &App, rows: Vec<crate::object_list::ObjectRow>, status: &str) {
    let s = &app.s;
    let held = s.editor.is_some() || s.delete_question.is_some() || s.confirm_discard.is_some();
    let in_receipt = app.edit_status.as_ref().and_then(|edit| edit.holds.notice);
    let mut total = 0usize;
    let mut end = 0;
    for row in rows.into_iter().filter(|r| !r.heading) {
        let item = s.doc.item(row.id).unwrap();
        let caption = row.name.strip_prefix(&item.name).unwrap();
        // A designer can call a seed "waiting room" or "failed attempt". Only
        // the typed mark says which state has precedence. Check the cause and
        // spelling independently, including a false idle caption on a live row.
        let live = matches!(row.mark, Mark::Built | Mark::Building);
        let off = s.doc.repeats_nothing_for(row.id).filter(|_| !item.suppressed);
        match row.mark {
            Mark::Idle(cause) => {
                assert_eq!(Some(cause), off, "wrong idle cause on {}", row.name);
                let name = &s.doc.item(cause).unwrap().name;
                assert_eq!(caption, format!(" ({name} is suppressed)"), "wrong mark on {}: {status}", item.name);
            }
            Mark::Built | Mark::Building => {
                assert!(off.is_none(), "{} repeats nothing and is not marked so: {status}", item.name);
                assert!(!caption.ends_with(" is suppressed)"), "{} is not idle and reads {:?}: {status}", item.name, row.name);
            }
            Mark::Waiting(_) | Mark::Checking | Mark::Failed | Mark::RolledBack | Mark::Suppressed => {}
        }
        let unheld = live && caption.starts_with(" (") && (caption.contains("ends elsewhere") || caption.contains("end face gone") || caption.contains("edge split"));
        if !unheld && !matches!(item.kind, Kind::Combine { .. } | Kind::Pattern { .. } | Kind::Mirror { .. } | Kind::Hole { .. }) { continue; }
        let eligible = live && !held && in_receipt != Some(row.id);
        let warning = eligible.then(|| if unheld { Some(unheld_warning(s, row.id, &row.name)) } else { panel_warning(s, row.id, &row.name) }).flatten();
        let prefix = format!("{}: ", item.name);
        let named = status.split(&prefix).skip(1).filter(|text| by_count(text)
            || text.starts_with("The cut ") || text.starts_with("The tool adds ")
            || text.starts_with("The bodies ") || text.starts_with("The copies ")
            || text.starts_with("A copy ") || text.starts_with("The repeated feature ") || text.starts_with("The repeated feature,")
            || text.starts_with("The edge ")).count();
        if let Some(words) = warning {
            total += 1;
            if total <= 3 {
                let expected = format!("{prefix}{words}");
                assert!(named <= 1, "duplicate notice for {} in {status}", row.name);
                assert_eq!(status.matches(&expected).count(), 1, "expected {expected:?} once in {status:?}");
                end += status[end..].find(&expected).unwrap_or_else(|| panic!("out of tree order: {status}")) + expected.len();
                continue;
            }
        }
        if row.mark != Mark::Failed {
            assert_eq!(named, 0, "unexpected notice for {} in {status}", row.name);
        }
    }
    let extra = total.saturating_sub(3);
    assert_eq!(status.matches(" more row").count(), usize::from(extra > 0), "{total} notices: {status}");
    if extra > 0 {
        let suffix = if extra == 1 { "1 more row has a notice".into() } else { format!("{extra} more rows have notices") };
        assert!(status[end..].contains(&suffix), "expected {suffix:?} in {status:?}");
    }
}

#[test]
fn selecting_a_short_row_says_its_count_once_without_its_name() {
    let (mut cx, mut app) = plate_with_a_point_off();
    select(&mut app, &mut cx, "Hole 1").unwrap();
    let expected = app.s.combination_notice(by_name(&app, "Hole 1")).unwrap();
    assert!(expected.starts_with("4 of 5 holes cut"), "{expected}");
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Selected Hole 1. {expected}"));
    for (status, _) in round(&mut app, &mut cx) {
        assert_eq!(status, format!("Selected Hole 1. {expected}"));
    }
}

fn empty() -> (Cx, App) {
    let (cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    (cx, app)
}

fn apart(app: &mut App, cx: &mut Cx, n: usize) -> String {
    for _ in 0..n {
        let a = app.s.doc.add(ShapeKind::Box);
        let b = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(a, [0.; 3]);
        app.s.doc.set_position(b, [60., 0., 0.]);
        app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    }
    rename_plate(app, cx)
}

#[test]
fn combine_warnings_past_three_are_counted_in_every_order() {
    run_named(&[
        Named { name: "four unions", start: empty, edit: |app, cx| apart(app, cx, 4), own: Some("Plate"),
            has: &["Union 1: The bodies do not touch", "Union 2: The bodies do not touch",
                "Union 3: The bodies do not touch", "1 more row has a notice"], not: &["Union 4:"], panel: &[] },
        Named { name: "five unions", start: empty, edit: |app, cx| apart(app, cx, 5), own: Some("Plate"),
            has: &["Union 1: The bodies do not touch", "Union 2: The bodies do not touch",
                "Union 3: The bodies do not touch", "2 more rows have notices"], not: &["Union 4:", "Union 5:"], panel: &[] },
    ]);
}

fn mirror(app: &mut App, cx: &mut Cx) -> String {
    let stock = app.s.doc.add(ShapeKind::Box);
    let tool = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_position(stock, [0.; 3]);
    app.s.doc.set_position(tool, [0., 16., 0.]);
    let seed = app.s.doc.combine(CombineMode::Union, &[stock, tool]).unwrap();
    app.s.doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
    rename_plate(app, cx)
}

#[test]
fn a_repeat_that_adds_nothing_is_said_in_every_order() {
    run_named(&[Named { name: "a mirror on its seed", start: empty, edit: mirror, own: Some("Plate"),
        has: &["Mirror 1:", "no additional material"], not: &["Union 1:"], panel: &[] }]);
}

/// The bracket with Extrude 1 reversed, as its panel's check box does it: Union 1's bodies
/// apart, Mirror 1's pieces apart, Sketch 4's line and Fillet 1's edge ending elsewhere.
fn bracket_reversed(app: &mut App, cx: &mut Cx) -> String {
    let id = by_name(app, "Extrude 1");
    assert!(app.s.doc.set_extrusion_reversed(id, true));
    app.status(cx, "Extrusion direction reversed");
    app.document_changed(cx);
    "Extrusion direction reversed".into()
}

macro_rules! bracket_sketch_4 { () => { "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now" } }

/// N-201, the meanings table's bench (review of the merge of smalls1): four notices, the
/// fourth an unheld end, counted and not said.
#[test]
fn an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order() {
    run_named(&[Named { name: "the bracket reversed", start: bracket, edit: bracket_reversed, own: None,
        has: &["Extrusion direction reversed", "Union 1: The bodies do not touch",
            "Mirror 1: The repeated feature leaves pieces that do not touch", concat!("Sketch 4: ", bracket_sketch_4!()), "1 more row has a notice"],
        not: &["Fillet 1:", "Chamfer 1:"], panel: &[("Sketch 4", bracket_sketch_4!())] }]);
}

const G1: &str = include_str!("../../../../../docs/notes/2026-12-07/review-ag-2-parts/s1-h0-left-line-dragged-to-6.solid");
macro_rules! g1_fillet { () => { "The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to end, 44 mm. Open Edges and press Return to keep it as it is now" } }

/// Review AG's G1 (its Cut 1 removes nothing, its Fillet 1 ends elsewhere) and, after it, two
/// parts of two boxes apart joined by a Union.
fn g1_and_two_unions_apart() -> (Cx, App) {
    let (mut cx, mut app) = orders::opened_as_saved(G1);
    for _ in 0..2 {
        let a = app.s.doc.add(ShapeKind::Box);
        let b = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(a, [0., 0., 300.]);
        app.s.doc.set_position(b, [60., 0., 300.]);
        app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    }
    app.document_changed(&mut cx);
    (cx, app)
}

/// N-201: an unheld end among the three notices said (Cut 1's, Fillet 1's, Union 1's), and
/// Union 2's the one counted.
#[test]
fn an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order() {
    run_named(&[Named { name: "G1 and two unions apart", start: g1_and_two_unions_apart,
        edit: |app, cx| typed(app, cx, "Box 2", Field::Name, "Plate"), own: Some("Plate"),
        has: &["Renamed to Plate", "Cut 1: The cut removes no material", concat!("Fillet 1: ", g1_fillet!()),
            "Union 1: The bodies do not touch", "1 more row has a notice"],
        not: &["Union 2:"], panel: &[("Fillet 1", g1_fillet!())] }]);
}

/// Review AR (N-242): an idle Mirror ahead of three and of four Unions apart. The bar says the
/// three real notices, and "1 more row has a notice" only for four: no place is kept for the
/// idle row. The oracle rejects the idle row's panel sentence said on the bar.
#[test]
fn an_idle_repeat_takes_no_place_among_the_three_notices() {
    for n in [3, 4] {
        let (mut cx, mut app) = empty();
        app.s.doc = Document::from_json(include_str!("../../../../../crates/model/tests/seed_off/by-hand-13-c-link.solid")).unwrap();
        assert!(app.s.doc.set_suppressed(5, true));
        for _ in 0..n {
            let a = app.s.doc.add(ShapeKind::Box);
            let b = app.s.doc.add(ShapeKind::Box);
            app.s.doc.set_position(a, [0.; 3]);
            app.s.doc.set_position(b, [60., 0., 0.]);
            app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        }
        app.document_changed(&mut cx);
        let seen = round(&mut app, &mut cx);
        let status = &seen.last().unwrap().0;
        for i in 1..=3 { assert!(status.contains(&format!("Union {i}: The bodies do not touch")), "{n}: {status}"); }
        assert_eq!(status.contains("1 more row has a notice"), n == 4, "{n}: {status}");
        assert!(!status.contains("Mirror 1"), "{n}: {status}");
        let row = app.s.tree_rows().into_iter().find(|r| r.name.starts_with("Mirror 1")).unwrap().name;
        assert_eq!(row, "Mirror 1 (Cut 1 is suppressed)");
        let wrong = format!("{status}. Mirror 1: The repeated feature, Cut 1, is suppressed: Mirror 1 makes nothing until Cut 1 is enabled");
        let app = std::panic::AssertUnwindSafe(&app);
        assert!(std::panic::catch_unwind(|| check(&app, &wrong)).is_err(), "{n}: the oracle let the idle row's sentence through");
    }
}

/// Round 3, item 3 (N-242): the oracle's "idle" is the model's. A live Union with a notice whose
/// caption a fault ended in " is suppressed)" is caught: with its notice said, by its caption;
/// with its notice left out (as if the fault excused it), by the notice as well.
#[test]
fn a_live_row_marked_idle_by_a_fault_is_not_excused() {
    let (mut cx, mut app) = empty();
    app.s.doc.add(ShapeKind::Box);
    let a = app.s.doc.add(ShapeKind::Box);
    let b = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_position(a, [0.; 3]);
    app.s.doc.set_position(b, [60., 0., 0.]);
    let union = app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    let said = typed(&mut app, &mut cx, "Box 1", Field::Name, "Plate");
    let seen = round(&mut app, &mut cx);
    let status = seen.last().unwrap().0.clone();
    assert_eq!(status, format!("{said}. Union 1: The bodies do not touch"));
    check(&app, &status);
    let faulty = |rows: Vec<crate::object_list::ObjectRow>| rows.into_iter().map(|mut row| {
        if row.id == union && !row.heading { row.name = "Union 1 (Box 2 is suppressed)".into(); }
        row
    }).collect::<Vec<_>>();
    let app = std::panic::AssertUnwindSafe(&app);
    for status in [status.clone(), said.clone()] {
        let rows = faulty(app.s.tree_rows());
        assert!(std::panic::catch_unwind(|| check_rows(&app, rows, &status)).is_err(),
            "the oracle excused a live row marked idle by a fault, the bar saying {status:?}");
    }
}
