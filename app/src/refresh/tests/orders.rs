//! What the settled status says does not depend on which answer the window took first
//! (refreshflake, ruling C1; refreshflake2, ruling S3). A round's answers are the display
//! worker's bodies, the nested worker's bodies and the failed parts' histories; each is held at
//! the window (`answer_gate`) and let through in the orders generated below, and the status and
//! the tree the round settles on are compared. At the end of a round every row the tree marks
//! "(failed)", in any part, is named once by the notice after the edit's receipt (or counted in
//! an "and N other features"); no sample blames a row that does not fail; and every count of
//! waiting rows the status gives is the tree's.
//!
//! The first case is the one a busy machine found (review AA, 2026-12-05): rolled back above a
//! Chamfer that then fails, the history of the shown body answered before the nested worker's
//! answer for the Chamfer, and nothing named it. The two-part rounds are review AD's: a nested
//! answer taken between the two parts' histories, and the status named only the second part.
use super::*;
use crate::answer_gate::{Answer, AnswerGate, ANSWERS};
use Answer::{Display, History, Nested};

type Seen = Vec<(String, Vec<String>)>;

/// One way the window can take a round's answers.
#[derive(Clone, Copy, Debug)]
pub(super) enum Order {
    /// Batches of kinds, each kind let through whole for one take, in turn; then the rest as it
    /// comes. A history is asked for only when a failed body has been taken, so it comes after
    /// the display worker's answer; within one take the window reads the display worker's
    /// bodies, then the histories, then the nested worker's bodies.
    Whole(&'static [&'static [Answer]]),
    /// One message per take, the kinds in turn in this order; a kind with nothing waiting is
    /// passed over.
    InTurn([Answer; 3]),
    /// The display worker's answers whole; then the histories, cut into takes where the bits
    /// of the mask say (bit i: a new take after the i-th history), with one nested and one
    /// display message, where there is one, between two takes of histories.
    Cut(u32),
    /// The display worker's answers whole, then each history in a take of its own, then the
    /// nested worker's answers one at a time: a waiting row answered after every history
    /// (refreshflake2, ruling S2).
    HistoriesFirst,
}

/// The kinds taken whole: every order of the three kinds in which the history follows the
/// display worker's answer, a take or two kinds to a take. A sixth, the nested worker's
/// answers and then the display worker's with the histories in one take, cannot happen: the
/// histories are asked for in that take and come in a later one (it is `[N], [D], [H]`).
pub(super) const WHOLE: [Order; 5] = [
    Order::Whole(&[&[Display], &[Nested], &[History]]),
    Order::Whole(&[&[Display], &[History], &[Nested]]),
    Order::Whole(&[&[Nested], &[Display], &[History]]),
    Order::Whole(&[&[Display, Nested], &[History]]),
    Order::Whole(&[&[Display], &[Nested, History]]),
];

/// Every order of the three kinds, one message at a time in turn.
const IN_TURN: [[Answer; 3]; 6] = [
    [Display, Nested, History], [Display, History, Nested], [Nested, Display, History],
    [Nested, History, Display], [History, Display, Nested], [History, Nested, Display],
];

/// The orders of a round with this many histories: the kinds whole, in turn, and every cut of
/// the histories into takes.
pub(super) fn orders(histories: usize) -> Vec<Order> {
    let mut orders = WHOLE.to_vec();
    orders.extend(IN_TURN.map(Order::InTurn));
    if histories > 1 {
        orders.extend((0..1u32 << (histories - 1)).map(Order::Cut));
        orders.push(Order::HistoriesFirst);
    }
    orders
}

fn hold(app: &mut App) {
    match app.s.gate.as_mut() {
        Some(_) => app.s.gate_hold_all(),
        None => app.s.gate = Some(AnswerGate::holding_all()),
    }
}

thread_local! { static TRACE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

fn sample(app: &mut App, cx: &mut Cx, seen: &mut Seen) {
    let rows: Vec<_> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
    if TRACE.get() {
        let marked: Vec<_> = rows.iter().filter(|r| r.contains(" (")).collect();
        eprintln!("    {}\n        {marked:?}", app.ui.label(cx, ids!(status)).text());
    }
    seen.push((app.ui.label(cx, ids!(status)).text(), rows));
    #[cfg(feature = "testtime")]
    if let Some((status, rows)) = seen.last() {
        solid_engine::testtime::observation("ordered", combine::TAKES.get(), status, rows);
    }
}

/// Let these through, take once, hold again, and look.
fn take(app: &mut App, cx: &mut Cx, seen: &mut Seen, release: &[(Answer, Option<usize>)]) {
    if TRACE.get() {
        let waiting = app.s.gate_waiting();
        let histories = app.s.gate_histories();
        eprintln!("  take {release:?}: waiting {waiting:?}, {histories} histories, root pending {}, nested pending {}, request {:?}, root rev {} doc {}",
            app.s.root_builds.pending.len(), app.s.nested_builds.pending.len(), app.s.history.request, app.s.root_builds.revision, app.s.doc.revision());
    }
    for &(answer, count) in release {
        match count {
            Some(count) => app.s.gate_release_some(answer, count),
            None => app.s.gate_release(answer),
        }
    }
    health_table::notices::take(app, cx);
    app.s.gate_hold_all();
    sample(app, cx, seen);
}

fn wait_for_all(app: &mut App, answer: Answer, order: Order, seen: &Seen) {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Wait);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.gate_has_all(answer) == Some(false) {
        assert!(std::time::Instant::now() < end, "waiting for every {answer:?} answer of the round in {order:?}: {seen:#?}");
        crate::tests::worker_notice::wait(end, format_args!("every {answer:?} answer in {order:?}, seen {seen:#?}"));
    }
}

/// The display worker's answers taken whole until no shown part is building (a failure can
/// send the parts again, at a new revision), and every history of the present round in the
/// gate.
fn display_then_histories(app: &mut App, cx: &mut Cx, seen: &mut Seen, order: Order) {
    loop {
        wait_for_all(app, Display, order, seen);
        take(app, cx, seen, &[(Display, None)]);
        if app.s.root_builds.pending.is_empty() { break; }
    }
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Wait);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.history.request.as_ref().is_none_or(|(revision, document, _)| *revision != app.s.root_builds.revision || *document != app.s.doc.revision())
        || app.s.gate_has_all(History) == Some(false) {
        assert!(std::time::Instant::now() < end, "{order:?}: waiting for the histories of the present round: {seen:#?}");
        crate::tests::worker_notice::wait(end, format_args!("histories of the present round in {order:?}, seen {seen:#?}"));
    }
}

/// The round after an edit, its answers taken in `order`: every sample the window showed.
/// `histories` is the number of histories the round asks for at once (for `Cut`).
pub(super) fn round_in_order(app: &mut App, cx: &mut Cx, order: Order, histories: usize) -> Seen {
    let counted = |cell: &'static std::thread::LocalKey<std::cell::Cell<usize>>| cell.with(std::cell::Cell::get);
    use crate::combine::{tree::MARKS, TAKES, TREES};
    use crate::health::SENTENCES;
    let before = [&TAKES, &MARKS, &TREES, &SENTENCES].map(counted);
    let seen = take_in_order(app, cx, order, histories);
    if std::env::var_os("SOLID_ORDERS_COST").is_some() {
        let [takes, marks, trees, sentences] = [&TAKES, &MARKS, &TREES, &SENTENCES].map(counted);
        eprintln!("cost {order:?}: {} takes that changed the window, {} walks of the marks, {} trees set, {} parts' sentences made",
            takes - before[0], marks - before[1], trees - before[2], sentences - before[3]);
    }
    seen
}

fn take_in_order(app: &mut App, cx: &mut Cx, order: Order, histories: usize) -> Seen {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Gate);
    hold(app);
    let mut seen = Seen::new();
    match order {
        Order::Whole(batches) => for batch in batches {
            for &answer in *batch { wait_for_all(app, answer, order, &seen); }
            let release: Vec<_> = batch.iter().map(|&answer| (answer, None)).collect();
            take(app, cx, &mut seen, &release);
        },
        Order::InTurn(kinds) => {
            let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
            #[cfg(feature = "testtime")]
            let mut wait_span = None;
            let mut next = 0;
            loop {
                let waiting = app.s.gate_waiting();
                let Some(at) = (0..3).map(|i| (next + i) % 3).find(|&i| waiting.contains(&kinds[i])) else {
                    #[cfg(feature = "testtime")]
                    wait_span.get_or_insert_with(|| solid_engine::testtime::span(solid_engine::testtime::Phase::Wait));
                    if quiet(app) { break; }
                    let before = combine::TAKES.get();
                    health_table::notices::take(app, cx);
                    assert!(std::time::Instant::now() < end, "{order:?}: nothing came and the round is not over: {seen:#?}");
                    if combine::TAKES.get() == before {
                        crate::tests::worker_notice::wait(end, format_args!("{order:?} next gated answer, seen {seen:#?}"));
                    }
                    continue;
                };
                #[cfg(feature = "testtime")]
                drop(wait_span.take());
                next = at + 1;
                take(app, cx, &mut seen, &[(kinds[at], Some(1))]);
            }
        }
        Order::Cut(mask) => {
            display_then_histories(app, cx, &mut seen, order);
            assert_eq!(app.s.gate_histories(), histories, "{order:?}: the round asked for another number of histories");
            let mut group = 1;
            for i in 0..histories {
                let last = i + 1 == histories;
                if !last && mask & (1 << i) == 0 { group += 1; continue; }
                take(app, cx, &mut seen, &[(History, Some(group))]);
                group = 1;
                if last { break; }
                for kind in [Nested, Display] {
                    if app.s.gate_waiting().contains(&kind) { take(app, cx, &mut seen, &[(kind, Some(1))]); }
                }
            }
        }
        Order::HistoriesFirst => {
            display_then_histories(app, cx, &mut seen, order);
            assert_eq!(app.s.gate_histories(), histories, "{order:?}: the round asked for another number of histories");
            for _ in 0..histories { take(app, cx, &mut seen, &[(History, Some(1))]); }
            while app.s.gate_waiting().contains(&Nested) { take(app, cx, &mut seen, &[(Nested, Some(1))]); }
        }
    }
    for answer in ANSWERS { app.s.gate_release(answer); }
    seen.extend(round(app, cx));
    seen
}

/// The settled status names every failed row of the tree once, after the receipt.
fn named_once(receipt: &str, status: &str, rows: &[String]) -> Result<(), String> {
    let Some(notice) = status.strip_prefix(receipt) else { return Err(format!("the status does not begin with the receipt \"{receipt}\": {status}")) };
    let failed: Vec<_> = rows.iter().filter_map(|r| r.split_once(" (failed").map(|(name, _)| name)).collect();
    let unnamed = failed.iter().filter(|name| !notice.contains(*name)).count();
    let counted = notice.split_once(" other features").and_then(|(head, _)| head.rsplit(' ').next()?.parse::<usize>().ok()).unwrap_or(0);
    if unnamed > counted { return Err(format!("{unnamed} failed rows of {failed:?} are not named: {status}")); }
    // A name is said where it is not followed by more of a name ("Extrude 1" in "Extrude 12").
    let said = |name: &str| notice.match_indices(name).filter(|(at, _)| !notice[at + name.len()..].starts_with(|c: char| c.is_alphanumeric())).count();
    if let Some(twice) = failed.iter().find(|name| said(name) > 1) {
        return Err(format!("{twice} is named twice: {status}"));
    }
    if failed.is_empty() { return Err(format!("no row reads failed: {rows:?}")); }
    // Every sample after the receipt keeps it whole (N-116), checked by `every_order`.
    for row in rows.iter().filter(|r| !r.contains(" (failed")) {
        let name = row.split(" (").next().unwrap();
        if [" failed", " could not be built", " lost", " and "].iter().any(|claim| notice.contains(&format!("{name}{claim}"))) {
            return Err(format!("{name} is said to fail and the tree does not mark it: {status}"));
        }
    }
    Ok(())
}

/// Every count of waiting rows the status gives for a failed feature is the number of rows the
/// tree shows waiting for it then; a count for "failed inputs" is no more than the tree shows
/// waiting in all.
fn counts_shown(seen: &Seen, receipt: &str) -> Result<(), String> {
    for (status, rows) in seen {
        // The receipt is what the person did, whatever its words: the counts follow it.
        let alone = !receipt.is_empty() && status == receipt.trim_end_matches(". ");
        let said = if alone { "" } else { status.strip_prefix(receipt).unwrap_or(status) };
        let joined = said.replace(" failed, and ", " failed. ");
        let sentences: Vec<_> = joined.split(". ").collect();
        for pair in sentences.windows(2) {
            let words: Vec<_> = pair[1].split_whitespace().collect();
            let (said, object) = match words.as_slice() {
                [n, "features", "wait", "for", object @ ..] | [n, "feature", "waits", "for", object @ ..] => (n.parse::<usize>().ok(), object.join(" ")),
                _ => (None, String::new()),
            };
            let Some(said) = said else { continue };
            if object == "failed inputs" {
                let all = rows.iter().filter(|r| r.contains(" (waiting for ")).count();
                if said > all { return Err(format!("the status says {said} wait for failed inputs, the tree shows {all} waiting: {status}\n{rows:?}")); }
                continue;
            }
            let Some(cause) = pair[0].strip_suffix(" failed") else { continue };
            if cause.contains(" other feature") { continue; }
            let shown: usize = cause.split(" and ").map(|cause| rows.iter().filter(|r| r.contains(&format!(" (waiting for {cause})"))).count()).sum();
            if said != shown { return Err(format!("the status says {said} wait for {cause}, the tree shows {shown}: {status}\n{rows:?}")); }
        }
    }
    Ok(())
}

/// Every "Showing X" of the settled status names a row of the tree that built: not one that
/// failed, waits, is suppressed or rolled back (by-hand session 11, question e).
fn shown_built(status: &str, rows: &[String]) -> Result<(), String> {
    for (at, _) in status.match_indices("Showing ") {
        let rest = &status[at + "Showing ".len()..];
        let name = rest.split(". ").next().unwrap().trim_end_matches('.');
        let row = rows.iter().find(|r| *r == name || r.starts_with(&format!("{name} (")))
            .ok_or_else(|| format!("the status shows {name}, which the tree does not hold: {status}"))?;
        if [" (failed", " (waiting for ", " (suppressed)", " (rolled back)"].iter().any(|mark| row.starts_with(&format!("{name}{mark}"))) {
            return Err(format!("the status shows {name}, and the tree has {row}: {status}"));
        }
    }
    Ok(())
}

/// A hidden part shows nothing (N-159, review AI finding 2): no "Showing X" of its rows and no
/// "Nothing of P is shown"; where its last row failed, "P is hidden" is said.
fn hidden_shows_nothing(app: &App, status: &str) -> Result<(), String> {
    let rows = app.s.tree_rows();
    let mut part: Option<(String, bool)> = None;
    let mut last_failed = false;
    let check = |part: &Option<(String, bool)>, last_failed: bool| -> Result<(), String> {
        let Some((name, false)) = part else { return Ok(()) };
        if status.contains(&format!("Nothing of {name} is shown")) { return Err(format!("nothing of {name} is said to be shown, and it is hidden: {status}")); }
        if last_failed && !status.contains(&format!("{name} is hidden")) { return Err(format!("{name} is hidden and its last row failed: \"{name} is hidden\" is not said: {status}")); }
        Ok(())
    };
    for row in &rows {
        if row.heading || row.depth == 0 {
            check(&part, last_failed)?;
            part = Some((row.name.split(" (").next().unwrap().to_owned(), row.visible));
            last_failed = false;
            continue;
        }
        let name = row.name.split(" (").next().unwrap();
        if part.as_ref().is_some_and(|(_, visible)| !visible) && status.contains(&format!("Showing {name}")) {
            return Err(format!("Showing {name}, of a hidden part: {status}"));
        }
        if row.depth == 1 { last_failed = row.name.contains(" (failed"); }
    }
    check(&part, last_failed)
}

/// A round: where it starts, the edit, the rows that fail, the receipt and how many histories
/// it asks for at once.
pub(super) struct Round {
    name: &'static str,
    start: fn() -> (Cx, App),
    edit: fn(&mut App, &mut Cx),
    failing: &'static [&'static str],
    receipt: &'static str,
    histories: usize,
}

/// Each order from a fresh window: the same settled status and tree, which names every failed
/// row once; no sample blames a row that does not fail; every count is the tree's. The number
/// of orders taken.
fn every_order(round: &Round) -> usize {
    let mut faults = Vec::new();
    let mut settled: Vec<(Order, (String, Vec<String>))> = Vec::new();
    let orders = orders(round.histories);
    for &order in &orders {
        #[cfg(feature = "testtime")]
        let fixture = solid_engine::testtime::fixture(round.name);
        let (mut cx, mut app) = (round.start)();
        #[cfg(feature = "testtime")]
        drop(fixture);
        (round.edit)(&mut app, &mut cx);
        let trace = std::env::var("SOLID_ORDERS_TRACE").is_ok_and(|name| name == round.name);
        if trace { eprintln!("{}, {order:?}:", round.name); }
        TRACE.set(trace);
        let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| round_in_order(&mut app, &mut cx, order, round.histories)));
        let Ok(seen) = taken else {
            faults.push(format!("{}, {order:?}: the round panicked (above)", round.name));
            continue;
        };
        if std::panic::catch_unwind(|| assert_round(&seen, round.failing)).is_err() {
            faults.push(format!("{}, {order:?}: a sample blamed a row that does not fail (above)", round.name));
        }
        let (status, rows) = seen.last().unwrap().clone();
        if trace { eprintln!("settled: {status}"); }
        if let Err(fault) = named_once(round.receipt, &status, &rows) { faults.push(format!("{}, {order:?}: {fault}", round.name)); }
        if let Err(fault) = shown_built(&status, &rows) { faults.push(format!("{}, {order:?}: {fault}", round.name)); }
        if let Err(fault) = hidden_shows_nothing(&app, &status) { faults.push(format!("{}, {order:?}: {fault}", round.name)); }
        if let Err(fault) = counts_shown(&seen, round.receipt) { faults.push(format!("{}, {order:?}: {fault}", round.name)); }
        if let Some((status, _)) = seen.iter().skip_while(|(s, _)| round.receipt.is_empty() || !s.starts_with(round.receipt)).find(|(s, _)| !s.starts_with(round.receipt)) {
            faults.push(format!("{}, {order:?}: the receipt was lost: {status}", round.name));
        }
        // The whole settled status, nothing stripped (status1, N-137 point 4).
        settled.push((order, (status.clone(), rows)));
    }
    if let Some((first, first_end)) = settled.first() {
        for (order, end) in &settled[1..] {
            if end != first_end { faults.push(format!("{}: {order:?} settles on {end:?}\n    {first:?} on {first_end:?}", round.name)); }
        }
    }
    assert!(faults.is_empty(), "{} faults in {} orders:\n{}", faults.len(), orders.len(), faults.join("\n"));
    orders.len()
}

/// The designer's bracket rolled back to before Cut 1: Chamfer 1 is above the bar and the
/// body shown is Hole 1's, which stands on it.
pub(super) fn rolled_back_bracket() -> (Cx, App) {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick(&mut cx, Some(CUT), false);
    app.command(&mut cx, Command::RollBack);
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

fn chamfer_too_large(app: &mut App, cx: &mut Cx) { type_size(app, cx, CHAMFER, "15"); }

/// Fillet 1 too large too, and Chamfer 1 typed last.
fn fillet_and_chamfer_too_large(app: &mut App, cx: &mut Cx) {
    let _ = crate::fields::apply_field(&mut app.s.doc, FILLET, Field::Size(0), "50");
    type_size(app, cx, CHAMFER, "15");
}

fn broken_bracket_opened() -> (Cx, App) { broken_bracket() }

fn nothing(_: &mut App, _: &mut Cx) {}

fn satellite_on_face() -> (Cx, App) { bracket_with_a_satellite(false) }

fn satellite_on_plane() -> (Cx, App) { bracket_with_a_satellite(true) }

fn by_name(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no row {name}")).id
}

/// `start` with `boxes` more parts beside it, each a Box with a 1 mm Fillet, built.
pub(super) fn with_boxes(start: (Cx, App), boxes: usize, hidden: bool) -> (Cx, App) {
    let (mut cx, mut app) = start;
    for _ in 0..boxes {
        let part = app.s.doc.add(ShapeKind::Box);
        let root = app.s.doc.fillet(part, 1., vec![]).unwrap();
        // Visibility is the root's (`Document::set_visible`): the Box under the Fillet is not
        // what the window hides (review AI, finding 2: this round hid nothing).
        if hidden { app.s.doc.set_visible(root, false); }
    }
    app.document_changed(&mut cx);
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

fn bracket_and_a_box() -> (Cx, App) { with_boxes(opened(BRACKET), 1, false) }

pub(super) fn bracket_and_two_boxes() -> (Cx, App) { with_boxes(opened(BRACKET), 2, false) }

fn bracket_and_a_hidden_box() -> (Cx, App) { with_boxes(opened(BRACKET), 1, true) }

fn broken_bracket_and_a_box() -> (Cx, App) { with_boxes(opened(BRACKET), 1, false) }

/// The designer's bracket and a Duplicate of it (Fillet 1 copy, Chamfer 2, Sketch 5 its first
/// profile), built.
fn two_brackets() -> (Cx, App) {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick(&mut cx, Some(FILLET), false);
    app.command(&mut cx, Command::Duplicate);
    assert_round(&round(&mut app, &mut cx), &[]);
    assert_eq!(app.s.doc.roots().iter().filter(|r| r.is_body()).count(), 2, "Duplicate made no second part");
    (cx, app)
}

/// Each Box's Fillet set to 50 mm, and Chamfer 1 typed last.
fn boxes_and_chamfer_fail(app: &mut App, cx: &mut Cx) {
    for n in 2..=3 {
        if let Some(id) = app.s.doc.items().iter().find(|i| i.name == format!("Fillet {n}")).map(|i| i.id) {
            let _ = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), "50");
        }
    }
    type_size(app, cx, CHAMFER, "15");
}

fn both_chamfers_fail(app: &mut App, cx: &mut Cx) {
    let second = by_name(app, "Chamfer 2");
    let _ = crate::fields::apply_field(&mut app.s.doc, second, Field::Size(0), "15");
    type_size(app, cx, CHAMFER, "15");
}

/// The bracket's first profile opened, and the Box's Fillet set to 50 mm.
fn first_profile_and_box_fail(app: &mut App, cx: &mut Cx) {
    let id = by_name(app, "Fillet 2");
    let _ = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), "50");
    break_first_profile(app, cx);
}

/// The two brackets with Chamfer 2 suppressed: one row fewer waits in the second.
fn two_brackets_one_suppressed() -> (Cx, App) {
    let (mut cx, mut app) = two_brackets();
    let chamfer = by_name(&app, "Chamfer 2");
    app.s.doc.set_suppressed(chamfer, true);
    app.document_changed(&mut cx);
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

/// Both brackets' first profiles opened: two first solids, each with rows that wait, 12 for
/// the first and 11 for the second.
fn both_first_profiles_fail(app: &mut App, cx: &mut Cx) {
    let second = by_name(app, "Sketch 5");
    app.s.doc.sketch_remove_curve(second, 6).unwrap();
    break_first_profile(app, cx);
}

const ROUNDS_ONE_PART: [Round; 7] = [
    Round { name: "rolled back", start: rolled_back_bracket, edit: chamfer_too_large, failing: &["Chamfer 1"], receipt: "Size 15 mm. ", histories: 1 },
    Round { name: "not rolled back", start: || opened(BRACKET), edit: chamfer_too_large, failing: &["Chamfer 1"], receipt: "Size 15 mm. ", histories: 1 },
    Round { name: "two, rolled back", start: rolled_back_bracket, edit: fillet_and_chamfer_too_large, failing: &["Chamfer 1", "Fillet 1"], receipt: "Size 15 mm. ", histories: 1 },
    Round { name: "a part with two causes", start: || opened(BRACKET), edit: fillet_and_chamfer_too_large, failing: &["Chamfer 1", "Fillet 1"], receipt: "Size 15 mm. ", histories: 1 },
    Round { name: "first solid, opened broken", start: broken_bracket_opened, edit: nothing, failing: &["Extrude 1"], receipt: "", histories: 1 },
    Round { name: "first solid, broken by an edit", start: || opened(BRACKET), edit: break_first_profile, failing: &["Extrude 1"], receipt: "", histories: 1 },
    Round { name: "satellite on a face", start: satellite_on_face, edit: break_first_profile, failing: &["Extrude 1"], receipt: "", histories: 2 },
];

const ROUNDS_MORE_PARTS: [Round; 7] = [
    Round { name: "satellite on a plane", start: satellite_on_plane, edit: break_first_profile, failing: &["Extrude 1"], receipt: "", histories: 2 },
    Round { name: "the bracket and a box", start: bracket_and_a_box, edit: boxes_and_chamfer_fail, failing: &["Chamfer 1", "Fillet 2"], receipt: "Size 15 mm. ", histories: 2 },
    Round { name: "two brackets", start: two_brackets, edit: both_chamfers_fail, failing: &["Chamfer 1", "Chamfer 2"], receipt: "Size 15 mm. ", histories: 2 },
    Round { name: "three parts", start: bracket_and_two_boxes, edit: boxes_and_chamfer_fail, failing: &["Chamfer 1", "Fillet 2", "Fillet 3"], receipt: "Size 15 mm. ", histories: 3 },
    Round { name: "a failing part that is not shown", start: bracket_and_a_hidden_box, edit: boxes_and_chamfer_fail, failing: &["Chamfer 1", "Fillet 2"], receipt: "Size 15 mm. ", histories: 2 },
    Round { name: "a first solid beside another failing part", start: broken_bracket_and_a_box, edit: first_profile_and_box_fail, failing: &["Extrude 1", "Fillet 2"], receipt: "", histories: 2 },
    Round { name: "two first solids", start: two_brackets_one_suppressed, edit: both_first_profiles_fail, failing: &["Extrude 1", "Extrude 4"], receipt: "", histories: 2 },
];

/// Every round asked for is run, and what failed in each is said together.
fn run(rounds: &[Round], which: &[usize]) {
    let mut failed = Vec::new();
    for &i in which {
        let round = &rounds[i];
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| every_order(round))) {
            Ok(count) => eprintln!("orders: {} held in {count} orders", round.name),
            Err(_) => failed.push(round.name),
        }
    }
    assert!(failed.is_empty(), "rounds that did not hold: {failed:?}");
}

#[test]
fn rolled_back_above_a_feature_that_fails_names_it_in_every_order() { run(&ROUNDS_ONE_PART, &[0]); }

#[test]
fn the_part_not_rolled_back_names_its_failure_once_in_every_order() { run(&ROUNDS_ONE_PART, &[1]); }

#[test]
fn two_failures_one_above_and_one_below_the_bar_in_every_order() { run(&ROUNDS_ONE_PART, &[2]); }

#[test]
fn a_part_with_two_causes_in_every_order() { run(&ROUNDS_ONE_PART, &[3]); }

#[test]
fn a_first_solid_that_cannot_build_in_every_order() { run(&ROUNDS_ONE_PART, &[4, 5]); }

#[test]
fn the_status_counts_the_waiting_rows_in_every_order() {
    run(&ROUNDS_ONE_PART, &[6]);
    run(&ROUNDS_MORE_PARTS, &[0]);
}

#[test]
fn two_parts_that_fail_in_one_edit_are_both_named_in_every_order() { run(&ROUNDS_MORE_PARTS, &[1, 2]); }

#[test]
fn three_parts_that_fail_in_one_edit_are_all_named_in_every_order() { run(&ROUNDS_MORE_PARTS, &[3]); }

#[test]
fn a_failing_part_that_is_not_shown_is_named_in_every_order() { run(&ROUNDS_MORE_PARTS, &[4]); }

#[test]
fn a_first_solid_beside_another_failing_part_in_every_order() { run(&ROUNDS_MORE_PARTS, &[5, 6]); }

// Review of refreshflake2 by the architect (2026-12-06), questions a to c: the parts'
// sentences must not be taken apart and put together as text. Each round is built through the
// document's commands and taken in every order.

/// A row's name, through the Name field as a person types it, with its receipt.
fn rename(app: &mut App, cx: &mut Cx, name: &str, to: &str) {
    let id = by_name(app, name);
    let message = crate::fields::apply_field(&mut app.s.doc, id, Field::Name, to);
    assert_eq!(message, format!("Renamed to {to}"));
    app.status(cx, &message);
    app.document_changed(cx);
}

/// (a) The bracket and a box, Chamfer 1 named "Boss. Left" and Fillet 2 "Boss. Right": names
/// that hold a full stop and a space, in two parts.
fn bosses_with_full_stops() -> (Cx, App) {
    let (mut cx, mut app) = bracket_and_a_box();
    rename(&mut app, &mut cx, "Chamfer 1", "Boss. Left");
    rename(&mut app, &mut cx, "Fillet 2", "Boss. Right");
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

fn both_bosses_fail(app: &mut App, cx: &mut Cx) {
    let right = by_name(app, "Boss. Right");
    let _ = crate::fields::apply_field(&mut app.s.doc, right, Field::Size(0), "50");
    type_size(app, cx, CHAMFER, "15");
}

/// (b) Two boxes made by the same steps fail for the same reason, with nothing said before:
/// no receipt, the edit made to the document alone.
fn both_boxes_fail_unsaid(app: &mut App, cx: &mut Cx) {
    for name in ["Fillet 2", "Fillet 3"] {
        let id = by_name(app, name);
        let _ = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), "50");
    }
    app.document_changed(cx);
}

/// (c) A receipt that holds what the status says of the part a moment before it says the
/// tree's count: a row renamed so, after the first profile was opened.
fn receipt_holds_the_count(app: &mut App, cx: &mut Cx) {
    break_first_profile(app, cx);
    rename(app, cx, "Sketch 3", "Extrude 1 failed. 11 features wait for it here");
}

const ROUNDS_TEXT: [Round; 3] = [
    Round { name: "names with full stops", start: bosses_with_full_stops, edit: both_bosses_fail, failing: &["Boss. Left", "Boss. Right"], receipt: "Size 15 mm. ", histories: 2 },
    Round { name: "two boxes alike, nothing said before", start: bracket_and_two_boxes, edit: both_boxes_fail_unsaid, failing: &["Fillet 2", "Fillet 3"], receipt: "", histories: 2 },
    Round { name: "a receipt that holds the count", start: || opened(BRACKET), edit: receipt_holds_the_count, failing: &["Extrude 1"], receipt: "Renamed to Extrude 1 failed. 11 features wait for it here. ", histories: 1 },
];

#[test]
fn a_name_with_a_full_stop_is_said_whole_in_every_order() { run(&ROUNDS_TEXT, &[0]); }

#[test]
fn two_parts_that_fail_alike_are_both_said_in_every_order() { run(&ROUNDS_TEXT, &[1]); }

#[test]
fn a_receipt_that_holds_the_parts_words_stands_in_every_order() { run(&ROUNDS_TEXT, &[2]); }

// The eleventh by-hand session (2026-12-06), question e: "Showing X" names the row whose body is
// on the screen, the last row of the part that built; a failed, waiting, suppressed or rolled
// back row is never named. Its three parts, as saved (`shown_parts`).
use super::shown_parts::{HINGE, LINK_REDRAW, TWOFAIL};

/// A document as saved, failing or not, opened and taken as it comes.
pub(super) fn opened_as_saved(text: &str) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(text).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    (cx, app)
}

/// A size field of the row so named, typed as a person types it, with its receipt.
fn typed(app: &mut App, cx: &mut Cx, name: &str, field: usize, text: &str, receipt: &str) {
    let id = by_name(app, name);
    let message = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(field), text);
    assert_eq!(message, receipt);
    app.status(cx, &message);
    app.document_changed(cx);
}

/// `parts/twofail.solid` with both boxes 20 mm high again: a Box 40 x
/// 20 x 30 with Fillet 1 (R3, top front edge) and Hole 1 (5 mm, Through All), and a second Box
/// with Fillet 2, built.
pub(super) fn twofail_built() -> (Cx, App) {
    let (mut cx, mut app) = opened_as_saved(TWOFAIL);
    round(&mut app, &mut cx);
    for name in ["Box 1", "Box 2"] { typed(&mut app, &mut cx, name, 1, "20", "Height 20 mm"); }
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

/// The session's steps: Box 1's width typed 10 (Hole 1 fails), then its height 2 (Fillet 1 too).
fn box_narrow_and_low(app: &mut App, cx: &mut Cx) {
    let id = by_name(app, "Box 1");
    assert_eq!(crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), "10"), "Width 10 mm");
    typed(app, cx, "Box 1", 1, "2", "Height 2 mm");
}

/// `parts/hinge.solid` rolled back at Hole 1.
fn hinge_rolled_back() -> (Cx, App) {
    let (mut cx, mut app) = opened(HINGE);
    let hole = by_name(&app, "Hole 1");
    app.pick(&mut cx, Some(hole), false);
    app.command(&mut cx, Command::RollBack);
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

fn draft_thirty(app: &mut App, cx: &mut Cx) { typed(app, cx, "Extrude 2", 1, "30", "Draft 30 degrees"); }

const ROUNDS_SHOWN: [Round; 3] = [
    Round { name: "two failures in a box", start: twofail_built, edit: box_narrow_and_low, failing: &["Fillet 1", "Hole 1"], receipt: "Height 2 mm. ", histories: 1 },
    Round { name: "a hinge rolled back, its tool drafted", start: hinge_rolled_back, edit: draft_thirty, failing: &["Extrude 2", "Union 1", "Linear Pattern 1"], receipt: "Draft 30 degrees. ", histories: 1 },
    Round { name: "the link redrawn", start: || opened_as_saved(LINK_REDRAW), edit: nothing,
        failing: &["Sketch 2", "Sketch 3", "Sketch 4", "Hole 1", "Hole 2", "Hole 3", "Fillet 1", "Chamfer 1", "Union 1", "Union 2", "Cut 1"], receipt: "", histories: 1 },
];

#[test]
fn a_box_whose_fillet_and_hole_fail_shows_the_box_in_every_order() { run(&ROUNDS_SHOWN, &[0]); }

#[test]
fn a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order() { run(&ROUNDS_SHOWN, &[1]); }

#[test]
fn the_redrawn_link_shows_the_row_that_built_in_every_order() { run(&ROUNDS_SHOWN, &[2]); }
