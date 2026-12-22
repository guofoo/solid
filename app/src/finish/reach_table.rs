//! chainsay1 (N-339): what the window says of how far a Fillet or a Chamfer runs, by every
//! route a finish gets its picks, on parts built from real documents, against figures written
//! by hand. A cell is a route by a part by Fillet or Chamfer; it asserts the line said of the
//! picks before the build, the receipt, the row's line once the build has answered (no pick
//! between), that the count before is the count after and the build's own (`finish_runs`), and
//! the volume built against the hand figure.
use super::*;
use solid_model::Document;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    /// The tool opened, edges clicked, Return.
    ToolThenClick,
    /// The edges selected, then the tool: the feature is made at once.
    SelectedThenTool,
    /// Edges on a finish made on the part's seed edge: the picks added, Finish.
    EdgesAdd,
    /// Edges on a finish made on the seed and the picks: the seed taken away, Finish.
    EdgesTakeAway,
    /// Use Pick on the finish made on the seed and suppressed: the picks clicked, Use Pick.
    UsePick,
    /// The part's row selected, the tool, Return: every edge, and no figure.
    EveryEdge,
}

const ROUTES: [Route; 6] = [Route::ToolThenClick, Route::SelectedThenTool, Route::EdgesAdd, Route::EdgesTakeAway, Route::UsePick, Route::EveryEdge];
const TOOLS: [Finish; 2] = [Finish::Fillet, Finish::Chamfer];

/// A piece of a run as a hand figure takes it: a straight edge, or a convex arc of `radius`
/// turning through `turn` radians (the finish's section swept round the arc's axis).
#[derive(Clone, Copy, Debug)]
enum Piece { Line(f64), Arc { radius: f64, turn: f64 } }
use Piece::{Arc as Bend, Line};

/// What a set of picks runs to, written by hand: the edges and the pieces of the run.
struct Run { edges: usize, pieces: &'static [Piece] }

impl Run {
    fn length(&self) -> f64 {
        self.pieces.iter().map(|p| match *p { Line(l) => l, Bend { radius, turn } => radius * turn }).sum()
    }
    /// The volume a Fillet of radius 2 or a Chamfer of 1 takes off along the run: the section's
    /// area, swept along each piece at its centroid (Pappus).
    fn removal(&self, tool: Finish) -> f64 {
        let (area, centroid) = match tool {
            Finish::Fillet => { let r = 2.; ((1. - PI / 4.) * r * r, r * (10. - 3. * PI) / (12. - 3. * PI)) }
            _ => { let s = 1.; (s * s / 2., s / 3.) }
        };
        self.pieces.iter().map(|p| match *p { Line(l) => area * l, Bend { radius, turn } => area * turn * (radius - centroid) }).sum()
    }
}

struct Case {
    name: &'static str,
    text: &'static str,
    /// Rows deleted before the cell, so that the finish is made on `body`, the part's root.
    remove: &'static [ItemId],
    body: ItemId,
    points: &'static [[f64; 3]],
    /// The picks' length, mm, as the window measures them.
    picked: f64,
    /// The run of the picks: what the finish takes.
    run: Run,
    /// A body of triangles: it has no runs, and the finish on it takes the picks alone.
    triangles: bool,
    /// The exact kernel refuses the run, and the window shows the finish on a body of
    /// triangles: after the answer, how far it runs on is not known (N-340).
    refused: bool,
    /// A further edge, for the Edges and Use Pick routes, with its length and its run.
    seed: [f64; 3],
    seed_mm: f64,
    seed_run: Run,
    /// The seed's run and the picks' meet nowhere: the two removals add.
    apart: bool,
}

const LUG: &str = include_str!("../../../docs/notes/2026-12-13/by-hand-15-parts/a-step1.solid.unchecked");
const NOTCHED: &str = include_str!("../../../docs/notes/2026-12-13/by-hand-15-parts/a-link.solid.unchecked");
const LINK: &str = include_str!("../../../docs/notes/2026-12-11/by-hand-13-parts/s7-fillet.solid.unchecked");

/// The lug's run from its front-right vertical edge: the two front verticals (8 mm each), the
/// two quarter arcs r2 where Fillet 1 meets the top, the top's two 28 mm lines and its
/// half-circle of r20: 16 + 6.283 + 56 + 62.832 = 141.115.
const LUG_RUN: Run = Run { edges: 7, pieces: &[Line(16.), Bend { radius: 2., turn: PI / 2. }, Bend { radius: 2., turn: PI / 2. }, Line(56.), Bend { radius: 20., turn: PI }] };
/// The link's top loop: two 70 mm lines and two half-circles of r12: 140 + 75.398 = 215.398.
const LINK_LOOP: Run = Run { edges: 4, pieces: &[Line(140.), Bend { radius: 12., turn: 2. * PI }] };
/// The plate's outline: 64 + 64 + 24 + 24 mm lines and four quarter arcs of r8: 226.265.
const PLATE_LOOP: Run = Run { edges: 8, pieces: &[Line(176.), Bend { radius: 8., turn: 2. * PI }] };
/// The branch's run: the front top edge's two halves and the foot circle's two arcs of r10.
const BRANCH_RUN: Run = Run { edges: 4, pieces: &[Line(60.), Bend { radius: 10., turn: 2. * PI }] };
/// The slot's outline: two 40 mm lines and two half-circles of r8: 130.265.
const SLOT_LOOP: Run = Run { edges: 4, pieces: &[Line(80.), Bend { radius: 8., turn: 2. * PI }] };

fn cases() -> Vec<Case> {
    vec![
        Case { name: "lug", text: LUG, remove: &[], body: 4, points: &[[20., 4., 0.]], picked: 8., run: LUG_RUN, triangles: false, refused: false,
            seed: [0., 0., 0.], seed_mm: 40., seed_run: Run { edges: 1, pieces: &[Line(40.)] }, apart: false },
        Case { name: "link", text: LINK, remove: &[8], body: 7, points: &[[35., 10., 0.], [35., 10., -24.]], picked: 140., run: LINK_LOOP, triangles: false, refused: false,
            seed: [35., 0., 0.], seed_mm: 70., seed_run: LINK_LOOP, apart: true },
        Case { name: "box", text: include_str!("reach_parts/box.solid"), remove: &[], body: 1, points: &[[0., 5., 20.]], picked: 60.,
            run: Run { edges: 1, pieces: &[Line(60.)] }, triangles: false, refused: false, seed: [0., 5., -20.], seed_mm: 60., seed_run: Run { edges: 1, pieces: &[Line(60.)] }, apart: true },
        Case { name: "plate r8", text: include_str!("reach_parts/plate-r8.solid"), remove: &[], body: 2, points: &[[0., 8., 20.]], picked: 64.,
            run: PLATE_LOOP, triangles: false, refused: false, seed: [0., 0., 20.], seed_mm: 64., seed_run: PLATE_LOOP, apart: true },
        Case { name: "slot", text: include_str!("reach_parts/slot.solid"), remove: &[], body: 2, points: &[[0., 10., 8.]], picked: 40.,
            run: SLOT_LOOP, triangles: false, refused: false, seed: [0., 0., 8.], seed_mm: 40., seed_run: SLOT_LOOP, apart: true },
        // The notch cuts the top front line: the 22 mm piece runs no further.
        Case { name: "run cut by a notch", text: NOTCHED, remove: &[4], body: 7, points: &[[9.293677001974235, 10., 0.]], picked: 22.,
            run: Run { edges: 1, pieces: &[Line(22.)] }, triangles: false, refused: false, seed: [-16., 10., 0.], seed_mm: 8., seed_run: Run { edges: 1, pieces: &[Line(8.)] }, apart: true },
        Case { name: "body of triangles", text: include_str!("reach_parts/torus-box.solid"), remove: &[], body: 4, points: &[[0., 23., 20.]], picked: 60.,
            run: Run { edges: 1, pieces: &[Line(60.)] }, triangles: true, refused: false, seed: [0., 23., -20.], seed_mm: 60., seed_run: Run { edges: 1, pieces: &[Line(60.)] }, apart: true },
        // A box joined to a cylinder whose foot circle touches the box's front top edge at
        // (0, 5, 20): four edge ends meet there, all tangent. The run of the edge's left half
        // is both halves and the circle's two arcs, 30 + 30 + 47.124 + 15.708 = 122.832; the
        // exact kernel cannot close the corner there.
        Case { name: "branch", text: include_str!("reach_parts/branch.solid"), remove: &[], body: 3, points: &[[-15., 5., 20.]], picked: 30.,
            run: BRANCH_RUN, triangles: false, refused: true, seed: [0., 5., -20.], seed_mm: 60., seed_run: Run { edges: 1, pieces: &[Line(60.)] }, apart: true },
    ]
}

fn mm(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) { text.pop(); }
    text
}

fn edges(n: usize) -> String { if n == 1 { "1 edge".into() } else { format!("{n} edges") } }

/// "Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all".
fn runs_on(name: &str, picks: usize, all: usize, length: f64) -> String {
    let them = if picks == 1 { "it" } else { "them" };
    format!("{name} runs on from {them} round the edges tangent to {them}: {}, {} mm in all", edges(all), mm(length))
}

/// The count a line says: the run's where it says one, else the picks'.
fn count_said(line: &str) -> usize {
    let number = |text: &str| text.split(' ').next().and_then(|n| n.parse().ok());
    match line.rsplit_once("tangent to it: ").or_else(|| line.rsplit_once("tangent to them: ")) {
        Some((_, all)) => number(all).unwrap_or_else(|| panic!("no count in {line:?}")),
        None => number(line.trim_start_matches("Picked: ").trim_start_matches("Selected: ")).unwrap_or_else(|| panic!("no count in {line:?}")),
    }
}

struct Window { cx: Cx, app: App }

impl Window {
    fn open(case: &Case, prepare: impl FnOnce(&mut Document)) -> Self {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let mut doc = Document::from_json(case.text).unwrap();
        if !case.remove.is_empty() { doc.delete_unasked(case.remove, &Default::default()).unwrap(); }
        prepare(&mut doc);
        app.s.doc = doc;
        app.s.worker = Some(crate::replies::display_worker());
        app.document_changed(&mut cx);
        let mut w = Self { cx, app };
        w.settle("the part opened");
        w
    }

    /// Every answer taken as the window takes it, until nothing is waited on.
    fn settle(&mut self, what: &str) {
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        loop {
            crate::tests::frame_for_asked_field(&mut self.cx, &mut self.app);
            self.app.handle_signal(&mut self.cx);
            let s = &self.app.s;
            let rows = s.tree_rows();
            let quiet = s.pending_modifier.is_none() && !s.edge_edit.as_ref().is_some_and(|e| e.submitted)
                && s.root_builds.pending.is_empty() && s.nested_builds.pending.is_empty() && !self.app.input_is_held()
                && !rows.iter().any(|r| r.name.contains("(checking)") || r.build_note.is_some());
            if quiet { return; }
            assert!(std::time::Instant::now() < until, "{what}: waiting for the answers to be taken");
            std::thread::yield_now();
        }
    }

    fn run(&mut self, command: Command) { self.app.command(&mut self.cx, command); }

    /// An edge of `on` at `at`, as a click on it gives it.
    fn click(&mut self, on: ItemId, at: [f64; 3], additive: bool) {
        // Use Pick on a part's last row, off: that row is drawn as the body it passes on.
        let on = if self.app.s.bodies.contains_key(&on) { on } else { self.app.s.sketch_pick_target.unwrap_or(on) };
        let body = self.app.s.bodies.get(&on).unwrap_or_else(|| panic!("no body drawn for row {on}"));
        assert!(body.current, "row {on} is not drawn as it is");
        let edge = body.mesh.edge_at(at).unwrap_or_else(|| panic!("no edge of row {on} at {at:?}"));
        self.run(Command::Part(Some(PickedPart { body: on, part: Part::Edge(edge), point: at, normal: [0., 1., 0.] }), additive));
    }

    fn note(&self) -> String { self.app.ui.label(&self.cx, ids!(selection_note)).text() }
    fn status(&self) -> String { self.app.ui.label(&self.cx, ids!(status)).text() }
    /// The row's line under its edge count, as the panel shows it now.
    fn row_line(&self) -> Option<String> {
        let line = self.app.ui.label(&self.cx, ids!(edges_said));
        self.app.ui.widget(&self.cx, ids!(edges_said)).visible().then(|| line.text())
    }
    fn size(&mut self, tool: Finish) {
        let size = if tool == Finish::Fillet { "2" } else { "1" };
        self.app.ui.text_input(&self.cx, ids!(feature_pick_value)).set_text(&mut self.cx, size);
    }
    /// Row `id`'s body as drawn: whether it is exact, and its volume.
    fn volume(&self, id: ItemId) -> Option<(bool, f64)> {
        self.app.s.bodies.get(&id).filter(|b| b.current).map(|b| (b.mesh.exact, b.mesh.volume))
    }
}

fn label(tool: Finish) -> &'static str { if tool == Finish::Fillet { "Fillet" } else { "Chamfer" } }

fn made(doc: &mut Document, tool: Finish, body: ItemId, points: Vec<[f64; 3]>) -> ItemId {
    match tool { Finish::Fillet => doc.fillet(body, 2., points), _ => doc.chamfer(body, 1., points) }.unwrap()
}

/// One cell: what it saw, or what was wrong.
fn cell(case: &Case, input_volume: (bool, f64), route: Route, tool: Finish) -> Result<(), String> {
    let what = format!("{} / {route:?} / {}", case.name, label(tool));
    let mut failures = Vec::new();
    let mut check = |ok: bool, message: String| if !ok { failures.push(message) };
    // The picks the finish ends with, and the line before, by route.
    let (n, picked_mm, run_edges, run_mm) = match route {
        Route::EdgesAdd => (case.points.len() + 1, case.picked + case.seed_mm, case.run.edges + case.seed_run.edges, case.run.length() + case.seed_run.length()),
        _ => (case.points.len(), case.picked, case.run.edges, case.run.length()),
    };
    let body = case.body;
    let seed = case.seed;
    let picks: Vec<[f64; 3]> = case.points.to_vec();
    let mut w = match route {
        Route::EdgesAdd => Window::open(case, |doc| { made(doc, tool, body, vec![seed]); }),
        Route::EdgesTakeAway => Window::open(case, |doc| { made(doc, tool, body, std::iter::once(seed).chain(picks.iter().copied()).collect()); }),
        Route::UsePick => Window::open(case, |doc| { let f = made(doc, tool, body, vec![seed]); assert!(doc.set_suppressed(f, true)); }),
        _ => Window::open(case, |_| {}),
    };
    let existing = w.app.s.doc.items().iter().find(|i| w.app.s.doc.finish_edges(i.id).is_some_and(|e| e.input == body)).map(|i| i.id);
    let name = match existing {
        Some(id) => w.app.s.doc.item(id).unwrap().name.clone(),
        None => w.app.s.doc.new_feature_tag(label(tool)).label,
    };
    let said_run = run_edges > n && !case.triangles;
    // The length of edges drawn in triangles is said "about" (as before this piece).
    let about = if case.triangles { "about " } else { "" };
    let before_words = if said_run { format!("{}, {} mm. {}", edges(n), mm(picked_mm), runs_on(&name, n, run_edges, run_mm)) }
        else { format!("{}, {about}{} mm in all", edges(n), mm(picked_mm)) };
    // The line before as the route shows it: Edges on a drawing of triangles lights no edge and
    // says nothing of its picks (as before this piece), and so says no figure.
    let line_before = |before: &Option<String>| before.as_deref() == Some(&format!("Picked: {before_words}"));
    // The route: the line before, then the act that makes or changes the feature.
    let mut before = None;
    match route {
        Route::ToolThenClick => {
            w.run(Command::Finish(tool));
            w.size(tool);
            for (k, &p) in case.points.iter().enumerate() { w.click(body, p, k > 0); }
            before = Some(w.note());
            check(line_before(&before), format!("{what}: the line before is {before:?}, not \"Picked: {before_words}\""));
            assert!(w.app.feature_pick_key(&mut w.cx, KeyCode::ReturnKey), "{what}: Return");
        }
        Route::SelectedThenTool => {
            for (k, &p) in case.points.iter().enumerate() { w.click(body, p, k > 0); }
            // A selection is not a finish's: its line is as it was.
            let selected = w.note();
            let plain = format!("Selected: {}, {about}{} mm in all", edges(n), mm(picked_mm));
            check(selected == plain, format!("{what}: the selection's line is {selected:?}, not {plain:?}"));
            w.run(Command::Finish(tool));
        }
        Route::EdgesAdd | Route::EdgesTakeAway => {
            let id = existing.unwrap();
            w.run(Command::Pick(Some(id), false));
            w.run(Command::EditEdges);
            w.settle("Edges opened");
            if route == Route::EdgesAdd {
                for &p in case.points { w.click(body, p, false); }
            } else {
                w.click(body, seed, false);
            }
            if case.triangles {
                // Edges changes a finish's edges on an exact body only: on a drawing of
                // triangles the click is refused (as before this piece), and no figure is said.
                let refused = w.status();
                check(refused.ends_with("click again when it is drawn") && !refused.contains("runs on") && w.note().is_empty(),
                    format!("{what}: the click in Edges said {refused:?}, the panel {:?}", w.note()));
                return if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) };
            }
            before = Some(w.note());
            check(line_before(&before), format!("{what}: the line before is {before:?}, not \"Picked: {before_words}\""));
            w.run(Command::FinishEdges);
        }
        Route::UsePick => {
            let id = existing.unwrap();
            w.run(Command::Pick(Some(id), false));
            w.run(Command::UsePick);
            w.settle("Use Pick opened");
            for (k, &p) in case.points.iter().enumerate() { w.click(body, p, k > 0); }
            before = Some(w.note());
            check(line_before(&before), format!("{what}: the line before is {before:?}, not \"Picked: {before_words}\""));
            w.run(Command::UsePick);
        }
        Route::EveryEdge => {
            w.run(Command::Pick(Some(body), false));
            w.run(Command::Finish(tool));
            w.size(tool);
            let every = w.status();
            check(every.contains("Return takes every edge") && !every.contains("runs on"), format!("{what}: the tool says {every:?}"));
            assert!(w.app.feature_pick_key(&mut w.cx, KeyCode::ReturnKey), "{what}: Return");
        }
    }
    // The receipt, taken as the window takes the build's answer.
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while w.app.s.pending_modifier.is_some() || w.app.s.edge_edit.as_ref().is_some_and(|e| e.submitted) {
        assert!(std::time::Instant::now() < until, "{what}: waiting for the build's answer");
        w.app.handle_signal(&mut w.cx);
        std::thread::yield_now();
    }
    let receipt = w.status();
    let id = existing.unwrap_or_else(|| w.app.s.properties_row().map(|r| r.0).unwrap());
    match route {
        Route::ToolThenClick | Route::SelectedThenTool => {
            let picks = if n == 1 { "pick" } else { "picks" };
            let created = if said_run {
                format!("Created {name}, which runs on round the edges tangent to the {picks}: {}, {} mm in all", edges(run_edges), mm(run_mm))
            } else { format!("Created {name}") };
            check(receipt == created || receipt == format!("{created}. Its exact body is still being built"),
                format!("{what}: the receipt is {receipt:?}, not {created:?}"));
        }
        // On triangles, or on the branch, a finish of every edge may not be made (as before
        // this piece): no run said.
        Route::EveryEdge if (case.triangles || case.refused) && !receipt.starts_with("Created") => {
            check(!receipt.contains("runs on"), format!("{what}: the receipt is {receipt:?}"));
            return if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) };
        }
        Route::EveryEdge => check(receipt.starts_with(&format!("Created {name}")) && !receipt.contains("runs on"), format!("{what}: the receipt is {receipt:?}")),
        _ => check(!receipt.contains("runs on"), format!("{what}: the receipt {receipt:?} says a run")),
    }
    // The row's line once the part's build has answered, with no pick between.
    w.settle("the part built");
    check(w.app.s.properties_row().map(|r| r.0) == Some(id), format!("{what}: the panel is not {name}'s"));
    let after = w.row_line();
    let finish_run = w.app.s.finish_run(id);
    let Some((exact, built)) = w.volume(id) else {
        failures.push(format!("{what}: no body of {name} drawn ({:?})", w.app.s.bodies.keys().collect::<Vec<_>>()));
        return Err(failures.join("\n"));
    };
    if route == Route::EveryEdge {
        check(after.as_deref().is_none_or(|l| !l.contains("runs on")), format!("{what}: the row says {after:?}"));
        check(finish_run.is_none(), format!("{what}: every edge has a run {finish_run:?}"));
        return if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) };
    }
    let picked_words = format!("{} picked", edges(n));
    if case.refused || case.triangles {
        // The finish is on a body of triangles (the kernel refused the run, or the part is of
        // triangles): the row says the picks and that how far it runs on is not known.
        let them = if n == 1 { "it" } else { "them" };
        let unknown = format!(". How far {name} runs on round the edges tangent to {them} is not known on an approximate body");
        check(after.as_deref().is_some_and(|l| l.starts_with(&picked_words) && l.ends_with(&unknown) && !l.contains(" mm")),
            format!("{what}: the row says {after:?}, not the picks and {unknown:?}"));
        check(finish_run.is_none() && !exact, format!("{what}: the build ran {finish_run:?}, exact={exact}"));
        // The bar does not leave the receipt's run standing.
        let bar = w.status();
        check(!bar.contains("runs on from"), format!("{what}: the bar still says {bar:?}"));
        if case.refused && matches!(route, Route::ToolThenClick | Route::SelectedThenTool) {
            let picks = if n == 1 { "pick" } else { "picks" };
            let expected = format!("Created {name}. The run round the edges tangent to the {picks} is not known on an approximate body");
            check(bar == expected, format!("{what}: the bar says {bar:?}, expected {expected:?}"));
        }
        if case.triangles {
            // The finish on triangles takes the picks alone: within 1% of the hand figure.
            let removal = case.run.removal(tool);
            let want = input_volume.1 - removal;
            check((built - want).abs() <= 0.01 * removal, format!("{what}: built {built:.3}, by hand {want:.3} ({:.3} less {removal:.3})", input_volume.1));
        }
        return if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) };
    }
    match &after {
        Some(line) if said_run => check(line.starts_with(&picked_words) && line.ends_with(&format!(". {}", runs_on(&name, n, run_edges, run_mm))),
            format!("{what}: the row says {line:?}, not the run {}", runs_on(&name, n, run_edges, run_mm))),
        Some(line) => check(line.starts_with(&picked_words) && !line.contains("runs on"), format!("{what}: the row says {line:?}")),
        None => check(false, format!("{what}: the row says nothing of its edges")),
    }
    // One count: before, after, and the build's own.
    let after_count = after.as_deref().map(count_said);
    if let Some(before) = &before { check(Some(count_said(before)) == after_count, format!("{what}: {before:?} before, {after:?} after")); }
    match finish_run {
        Some(run) => {
            check(Some(run.edges) == after_count && run.edges == run_edges, format!("{what}: the build ran {run:?}, the row says {after_count:?}, by hand {run_edges}"));
            check((run.length - run_mm).abs() < 5e-3, format!("{what}: the build's run is {} mm, by hand {}", run.length, mm(run_mm)));
        }
        None => check(false, format!("{what}: the build gave no run")),
    }
    // The volume against the hand figure: the input's, less the finish's section along the run.
    let hand = match route {
        Route::EdgesAdd if !case.apart => None,
        Route::EdgesAdd => Some(case.run.removal(tool) + case.seed_run.removal(tool)),
        _ => Some(case.run.removal(tool)),
    };
    if let Some(removal) = hand {
        let (input_exact, input) = input_volume;
        let want = input - removal;
        check(exact == input_exact, format!("{what}: built exact={exact}, its input exact={input_exact}"));
        check((built - want).abs() <= 0.01, format!("{what}: built {built:.3}, by hand {want:.3} ({input:.3} less {removal:.3})"));
    }
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}

fn table(case: &str) {
    let case = cases().into_iter().find(|c| c.name == case).unwrap();
    // The body the finish is made on, as the part opens.
    let input = Window::open(&case, |_| {}).volume(case.body).expect("the part's body drawn");
    let mut failed = Vec::new();
    let mut count = 0;
    for route in ROUTES {
        for tool in TOOLS {
            count += 1;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cell(&case, input, route, tool)));
            match result {
                Ok(Ok(())) => {}
                Ok(Err(e)) => failed.push(e),
                Err(panic) => failed.push(format!("{} / {route:?} / {}: {}", case.name, label(tool),
                    panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
            }
        }
    }
    assert!(failed.is_empty(), "{} of {count} cells of the {} failed:\n{}", failed.len(), case.name, failed.join("\n"));
}

#[test]
fn the_lug_says_its_run_by_every_route() {
    // 7 edges, 141.115 mm; the Fillet built is 17344.726 mm3 (by hand: 17463.451 less 118.725).
    table("lug");
    let case = &cases()[0];
    let mut w = Window::open(case, |_| {});
    for &p in case.points { w.click(4, p, false); }
    w.run(Command::Finish(Finish::Fillet));
    w.settle("the lug's Fillet");
    let id = w.app.s.properties_row().unwrap().0;
    let (exact, volume) = w.volume(id).unwrap();
    assert!(exact && (volume - 17344.726).abs() < 0.01, "the lug's Fillet built {volume:.3}");
}

#[test]
fn the_link_says_its_run_by_every_route() { table("link"); }

#[test]
fn the_box_says_its_picks_alone_by_every_route() { table("box"); }

#[test]
fn the_plate_says_its_run_by_every_route() { table("plate r8"); }

#[test]
fn the_slot_says_its_run_by_every_route() { table("slot"); }

#[test]
fn a_run_cut_by_a_notch_says_its_picks_alone_by_every_route() { table("run cut by a notch"); }

#[test]
fn a_body_of_triangles_says_its_picks_and_no_run_by_every_route() { table("body of triangles"); }

#[test]
fn a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known() { table("branch"); }

// Review BJ. The front edge of the branch touches the foot circle at
// its midpoint. The exact build refuses this run after the first receipt.
#[test]
fn all_three_failures_stay_on_the_bar_after_the_stack_chamfer() {
    use makepad_widgets::ui_checks::UiCheckTarget;
    let mut branch = cases().into_iter().find(|c| c.name == "branch").unwrap();
    branch.text = include_str!("../../../docs/notes/2026-12-14/review-bj-evidence/stack.solid.unchecked");
    let mut w = Window::open(&branch, |_| {});
    crate::refresh::tests::round(&mut w.app, &mut w.cx);
    let mut target = UiCheckTarget::new(&mut w.cx);
    let bar = w.app.ui.widget(&w.cx, ids!(status_bar));
    target.draw(&mut w.cx, &bar, dvec2(760., 40.));
    w.run(Command::Finish(Finish::Chamfer));
    w.size(Finish::Chamfer);
    w.click(branch.body, branch.points[0], false);
    assert!(w.app.feature_pick_key(&mut w.cx, KeyCode::ReturnKey));
    w.settle("Chamfer 1 and the build of the three failed parts");
    for _ in 0..3 {
        target.draw(&mut w.cx, &bar, dvec2(760., 40.));
        w.app.refit_bar(&mut w.cx);
    }
    let mut expected = "Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body".to_owned();
    for n in 2..=4 {
        expected.push_str(&format!(". Fillet {n} failed. The edge is no longer at the stored point. Pick it again. Showing Box {n}"));
    }
    assert_eq!(w.status(), expected);
    let hint = w.app.ui.label(&w.cx, ids!(hint));
    assert!(hint.visible());
    assert_eq!(hint.area().rect(&w.cx).size.x, 0.);
    let width = w.app.ui.label(&w.cx, ids!(status)).area().rect(&w.cx).size.x;
    assert_eq!(w.app.bar_lines(&mut w.cx, &expected, width), 3);
}
