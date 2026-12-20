//! Review CH (the reviewer's own probes; not part of the branch). Each test writes a table to
//! REVIEW_CH_OUT, named with REVIEW_CH_TAG (main or trial), and asserts nothing about the
//! branch: the tables are compared between main and the trial.
use super::*;
use solid_engine::{Constraint, Engine, FacePick, MeshEngine, Outline, Plane, ProjectedCurve};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::collections::HashSet;

fn out(name: &str, lines: &[String]) {
    let dir = std::path::PathBuf::from(std::env::var("REVIEW_CH_OUT").expect("REVIEW_CH_OUT"));
    let tag = std::env::var("REVIEW_CH_TAG").expect("REVIEW_CH_TAG");
    std::fs::write(dir.join(format!("{name}-{tag}.tsv")), lines.join("\n") + "\n").unwrap();
    for l in lines { eprintln!("CH {name} {l}"); }
}

pub(super) fn boxed(doc: &mut Document, size: [f64; 3], pos: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    doc.set_position(id, pos);
    id
}

/// A sketch on XY at `z` following the outline line x = `x` of each of `stocks` (the first is
/// the one tied to), with a 10 x 10 rectangle whose corner (x, y0 + 5) is on that line.
pub(super) fn follow(doc: &mut Document, stocks: &[(ItemId, f64)], z: f64, y0: f64) -> (ItemId, u32) {
    let mut engine = MeshEngine::new();
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0., 0., 0.]).unwrap();
    let ids: Vec<_> = stocks.iter().map(|s| s.0).collect();
    let query = doc.sketch_projection_query(sk, &ids, &HashSet::new(), &HashSet::new()).unwrap();
    let mesh = engine.build(&query).unwrap();
    let mut first = None;
    for &(stock, x) in stocks {
        let edge = mesh.sketch_edges.iter()
            .find(|e| e.unique && e.source == Some(stock) && matches!(e.curve,
                Some(ProjectedCurve::Line { a, b }) if (a[0] - x).abs() < 1e-6 && (b[0] - x).abs() < 1e-6))
            .unwrap_or_else(|| panic!("line x = {x} of {stock}"));
        let c = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
        first.get_or_insert(c);
    }
    let curve = first.unwrap();
    let x = stocks[0].1;
    let g0 = doc.sketch_geometry(sk).unwrap();
    let before: HashSet<u32> = g0.curves.iter().map(|(c, _)| *c).collect();
    let before_points: HashSet<u32> = g0.points.iter().map(|(p, _)| *p).collect();
    doc.sketch_add(sk, Outline::Rect { center: [x - 5., y0], size: [10., 10.] }).unwrap();
    let g = doc.sketch_geometry(sk).unwrap();
    let corner = g.points.iter().find(|(id, p)| !before_points.contains(id) && (p[0] - x).abs() < 1e-6 && (p[1] - y0 - 5.).abs() < 1e-6).unwrap().0;
    let sides: Vec<u32> = g.curves.iter().map(|(c, _)| *c).filter(|c| !before.contains(c)).collect();
    doc.sketch_constrain(sk, Constraint::PointOn(corner, curve)).unwrap();
    let mut fixed = 0;
    for side in sides {
        if fixed == 2 { break; }
        if doc.sketch_constrain(sk, Constraint::Length(side, 10.)).is_ok() { fixed += 1; }
    }
    (sk, curve)
}

const KINDS: &[&str] = &[
    "none", "fillet200", "chamfer200", "shell50", "hole_off", "fillet1_chamfer200",
    "fillet200_chamfer200", "unrelated_fillet200", "cut_blind_empty", "intersect_disjoint",
    "fillet200_intersect_disjoint", "cut_removes_edge", "cut_removes_edge_fillet200",
];

/// Applies a kind of feature to the followed Box after the sketch exists. Returns the ids added.
fn apply(doc: &mut Document, b: ItemId, kind: &str) -> Vec<ItemId> {
    let mut added = Vec::new();
    match kind {
        "none" => {}
        "fillet200" => added.extend(doc.fillet(b, 200., vec![])),
        "chamfer200" => added.extend(doc.chamfer(b, 200., vec![])),
        "shell50" => added.extend(doc.shell(b, 50., None)),
        "hole_off" => {
            let h = doc.hole(b, 4., Some(10.), FacePick { point: [0., 0., 15.], normal: [0., 0., 1.] }).unwrap();
            assert!(doc.set_hole_pick(h, FacePick { point: [300., 0., 15.], normal: [0., 0., 1.] }));
            added.push(h);
        }
        "fillet1_chamfer200" => {
            let f = doc.fillet(b, 1., vec![]).unwrap();
            added.push(f);
            added.extend(doc.chamfer(f, 200., vec![]));
        }
        "fillet200_chamfer200" => {
            let f = doc.fillet(b, 200., vec![]).unwrap();
            added.push(f);
            added.extend(doc.chamfer(f, 200., vec![]));
        }
        "unrelated_fillet200" => {
            let o = boxed(doc, [5., 5., 5.], [300., 80., 0.]);
            added.extend(doc.fillet(o, 200., vec![]));
        }
        "cut_blind_empty" => {
            let big = boxed(doc, [300., 300., 300.], [0., 0., 0.]);
            added.extend(doc.combine(CombineMode::Cut, &[b, big]));
        }
        "intersect_disjoint" => {
            let far = boxed(doc, [10., 10., 10.], [500., 0., 0.]);
            added.extend(doc.combine(CombineMode::Intersect, &[b, far]));
        }
        "fillet200_intersect_disjoint" => {
            let f = doc.fillet(b, 200., vec![]).unwrap();
            added.push(f);
            let far = boxed(doc, [10., 10., 10.], [500., 0., 0.]);
            added.extend(doc.combine(CombineMode::Intersect, &[f, far]));
        }
        "cut_removes_edge" => {
            let tool = boxed(doc, [10., 40., 40.], [20., 0., 0.]);
            added.extend(doc.combine(CombineMode::Cut, &[b, tool]));
        }
        "cut_removes_edge_fillet200" => {
            let tool = boxed(doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            added.push(c);
            added.extend(doc.fillet(c, 200., vec![]));
        }
        _ => unreachable!(),
    }
    added
}

fn route_doc(kind: &str, used: bool) -> (Document, ItemId, Option<ItemId>) {
    let (doc, sk, ext, _) = route_doc_curve(kind, used);
    (doc, sk, ext)
}

fn route_doc_curve(kind: &str, used: bool) -> (Document, ItemId, Option<ItemId>, u32) {
    let mut doc = Document::new();
    let b = boxed(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let (sk, curve) = follow(&mut doc, &[(b, 20.)], 30., 0.);
    let ext = used.then(|| doc.extrude(sk, 3.).unwrap());
    let added = apply(&mut doc, b, kind);
    assert!(kind == "none" || !added.is_empty(), "{kind}: nothing added");
    (Document::from_json(&doc.to_json()).unwrap(), sk, ext, curve)
}

/// What a person reads about the sketch at rest: its row, its failure, what it waits for, the
/// bar after a click on its row, and the Extrude's row and volume.
fn read(app: &mut App, cx: &mut Cx, sk: ItemId, ext: Option<ItemId>) -> String {
    let rows = app.s.tree_rows();
    let name = |id: ItemId| rows.iter().find(|r| !r.heading && r.id == id).map(|r| r.name.clone()).unwrap_or("-".into());
    let sk_row = name(sk);
    let ext_row = ext.map(name).unwrap_or("-".into());
    let fail = app.s.build_failure(sk).map(|e| e.message.clone());
    let cause = app.s.failed_input(sk).map(|i| i.name.clone());
    let vol = ext.and_then(|e| app.s.bodies.get(&e).map(|b| format!("{:.3}", b.mesh.volume)));
    row(app, cx, sk, 1);
    let bar = app.status_text();
    format!("row={sk_row}\tfail={fail:?}\tcause={cause:?}\text_row={ext_row}\text_vol={vol:?}\tbar={bar}")
}

fn verdict(kind: &str, line: &str) -> &'static str {
    let gone = line.contains("is gone");
    let failed = line.contains("(failed)");
    let waiting = line.contains("(waiting");
    match kind {
        "cut_removes_edge" | "cut_removes_edge_fillet200" => if gone { "gone-as-expected" } else { "CHECK" },
        "cut_blind_empty" | "intersect_disjoint" | "fillet200_intersect_disjoint" =>
            if gone { "WRONG-gone" } else if waiting { "waits" } else { "CHECK" },
        _ => if gone { "WRONG-gone" } else if failed || waiting { "WRONG-failed" } else { "clean" },
    }
}

#[test]
fn ch_routes() {
    let mut lines = Vec::new();
    for &kind in KINDS {
        for used in [true, false] {
            let (doc, sk, ext) = route_doc(kind, used);
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let line = read(&mut app, &mut cx, sk, ext);
            lines.push(format!("{kind}\tused={used}\t{}\t{line}", verdict(kind, &line)));
        }
    }
    out("routes", &lines);
}

fn next(rng: &mut u64) -> u64 {
    *rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *rng >> 33
}

/// Lets one message of a kind chosen at random through at a time, among the kinds waiting,
/// until no worker has anything still to answer; then settles.
pub(super) fn random_round(app: &mut App, cx: &mut Cx, rng: &mut u64) -> Vec<Mail> {
    let end = std::time::Instant::now() + worker_failures::GATE_WAIT;
    let mut taken = Vec::new();
    loop {
        let waiting = app.s.gate_waiting();
        if waiting.is_empty() {
            let busy = !app.s.root_builds.pending.is_empty() || !app.s.nested_builds.pending.is_empty()
                || app.s.gate_has_all(Mail::History) == Some(false) && app.s.history.receive.is_some();
            if !busy { break; }
            assert!(std::time::Instant::now() < end, "random round: nothing came");
            worker_notice::wait(end, format_args!("review ch random round"));
            continue;
        }
        let kind = waiting[next(rng) as usize % waiting.len()];
        app.s.gate_release_some(kind, 1);
        app.handle_event(cx, &Event::Signal);
        app.s.gate_hold_all();
        taken.push(kind);
        assert!(taken.len() < 500, "random round: too many messages");
    }
    settle(app, cx);
    taken
}

/// A sketch following the outline of two parts: Box A (Fillet 200 fails on it) and Box B.
fn two_parts(used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let a = boxed(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let bb = boxed(&mut doc, [20., 20., 20.], [100., 0., 0.]);
    let (sk, _) = follow(&mut doc, &[(a, 20.), (bb, 110.)], 30., 0.);
    let ext = used.then(|| doc.extrude(sk, 3.).unwrap());
    doc.fillet(a, 200., vec![]).unwrap();
    (Document::from_json(&doc.to_json()).unwrap(), sk, ext)
}

/// Box -> Sketch 1 -> Extrude 1 (part 2) -> Sketch 2 -> Extrude 2 (part 3) -> Sketch 3 (the one
/// read) -> Extrude 3 if used; then Fillet 200 on the Box.
fn chain3(used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let b = boxed(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let (s1, _) = follow(&mut doc, &[(b, 20.)], 30., 0.);
    let e1 = doc.extrude(s1, 3.).unwrap();
    let (s2, _) = follow(&mut doc, &[(e1, 20.)], 40., -1.);
    let e2 = doc.extrude(s2, 3.).unwrap();
    let (s3, _) = follow(&mut doc, &[(e2, 20.)], 50., -2.);
    let ext = used.then(|| doc.extrude(s3, 3.).unwrap());
    doc.fillet(b, 200., vec![]).unwrap();
    (Document::from_json(&doc.to_json()).unwrap(), s3, ext)
}

fn two_failed(used: bool) -> (Document, ItemId, Option<ItemId>) {
    route_doc("fillet200_chamfer200", used)
}

#[test]
fn ch_orders_random() {
    let seeds: u64 = std::env::var("REVIEW_CH_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut lines = Vec::new();
    let mut summary = Vec::new();
    for (name, make) in [("two_parts", two_parts as fn(bool) -> (Document, ItemId, Option<ItemId>)), ("chain3", chain3), ("two_failed", two_failed)] {
        for used in [true, false] {
            let (doc, sk, ext) = make(used);
            let mut wrong = 0;
            for seed in 0..seeds {
                let mut rng = 0x9e3779b97f4a7c15 ^ (seed * 7919 + 1);
                let (mut cx, mut app) = reentry::start(doc.build_snapshot());
                let taken = random_round(&mut app, &mut cx, &mut rng);
                let line = read(&mut app, &mut cx, sk, ext);
                let bad = verdict("fillet200", &line) != "clean"
                    || ext.is_some() && !line.contains("ext_vol=Some(\"300.000\")");
                if bad { wrong += 1; }
                let order: String = taken.iter().map(|k| match k { Mail::Display => 'D', Mail::Nested => 'N', Mail::History => 'H' }).collect();
                lines.push(format!("{name}\tused={used}\tseed={seed}\t{}\torder={order}\t{line}", if bad { "WRONG" } else { "clean" }));
            }
            summary.push(format!("SUMMARY\t{name}\tused={used}\twrong={wrong}/{seeds}"));
        }
    }
    lines.extend(summary);
    out("orders", &lines);
}

fn jobs(app: &App) -> (usize, usize, u64) {
    let g = app.s.gate.as_ref().unwrap();
    (g.root_jobs, g.nested_jobs, app.s.nested_builds.revision)
}

fn delta(a: (usize, usize, u64), b: (usize, usize, u64)) -> String {
    format!("root+{} nested+{} rev+{}", b.0 - a.0, b.1 - a.1, b.2 - a.2)
}

/// Settles, then settles twice more: what the two extra settles send is a loop's sign.
fn settle_counted(app: &mut App, cx: &mut Cx, lines: &mut Vec<String>, what: &str) {
    let a = jobs(app);
    settle(app, cx);
    let b = jobs(app);
    settle(app, cx);
    settle(app, cx);
    let c = jobs(app);
    lines.push(format!("{what}\tsettle: {}\textra settles: {}", delta(a, b), delta(b, c)));
}

/// History delivered one message at a time after the display and nested answers.
fn histories_one_by_one(app: &mut App, cx: &mut Cx, lines: &mut Vec<String>, what: &str) {
    deliver(app, cx, Mail::Display);
    deliver(app, cx, Mail::Nested);
    let mut n = 0;
    while app.s.gate_histories() > 0 || app.s.gate_has_all(Mail::History) == Some(false) {
        if app.s.gate_histories() == 0 { wait(app, Mail::History); continue; }
        let a = jobs(app);
        let omitted_before = app.s.history.omitted_items().len();
        app.s.gate_release_some(Mail::History, 1);
        app.handle_event(cx, &Event::Signal);
        app.s.gate_hold_all();
        n += 1;
        lines.push(format!("{what}\thistory answer {n} (left out now {} before {omitted_before})\t{}",
            app.s.history.omitted_items().len(), delta(a, jobs(app))));
        assert!(n < 20);
    }
    let a = jobs(app);
    deliver(app, cx, Mail::Nested);
    lines.push(format!("{what}\tnested replies after the histories\t{}", delta(a, jobs(app))));
}

fn deliver(app: &mut App, cx: &mut Cx, kind: Mail) {
    wait(app, kind);
    app.s.gate_release(kind);
    app.handle_event(cx, &Event::Signal);
    app.s.gate_hold_all();
}

fn edit(app: &mut App, cx: &mut Cx, f: impl FnOnce(&mut Document)) {
    app.input_scope(cx, |app, cx| {
        f(&mut app.s.doc);
        app.document_changed(cx);
    });
}

#[test]
fn ch_refresh_counts() {
    let mut lines = Vec::new();
    // Two parts each with a failed Fillet, one free sketch following both.
    {
        let mut doc = Document::new();
        let a = boxed(&mut doc, [40., 20., 30.], [0., 0., 0.]);
        let bb = boxed(&mut doc, [20., 20., 20.], [100., 0., 0.]);
        let (sk, _) = follow(&mut doc, &[(a, 20.), (bb, 110.)], 30., 0.);
        doc.fillet(a, 200., vec![]).unwrap();
        doc.fillet(bb, 200., vec![]).unwrap();
        let doc = Document::from_json(&doc.to_json()).unwrap();
        let (mut cx, mut app) = reentry::start(doc);
        histories_one_by_one(&mut app, &mut cx, &mut lines, "two_parts_two_failed_free");
        settle_counted(&mut app, &mut cx, &mut lines, "two_parts_two_failed_free");
        let l = read(&mut app, &mut cx, sk, None);
        lines.push(format!("two_parts_two_failed_free\tat rest\t{l}"));
    }
    // Two failed features on one stock, free.
    {
        let (doc, sk, _) = route_doc("fillet200_chamfer200", false);
        let (mut cx, mut app) = reentry::start(doc);
        histories_one_by_one(&mut app, &mut cx, &mut lines, "one_stock_two_failed_free");
        settle_counted(&mut app, &mut cx, &mut lines, "one_stock_two_failed_free");
        let l = read(&mut app, &mut cx, sk, None);
        lines.push(format!("one_stock_two_failed_free\tat rest\t{l}"));
    }
    // The walk-up, free: repaired and made again, Undo and Redo.
    {
        let (doc, sk, _) = route_doc("fillet200", false);
        let f = doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
        let (mut cx, mut app) = reentry::start(doc);
        histories_one_by_one(&mut app, &mut cx, &mut lines, "walkup_free");
        settle_counted(&mut app, &mut cx, &mut lines, "walkup_free first");
        app.s.gate_hold_all();
        edit(&mut app, &mut cx, |d| { assert!(d.set_fillet(f, 1.)); });
        settle_counted(&mut app, &mut cx, &mut lines, "walkup_free repaired (r=1)");
        lines.push(format!("walkup_free repaired\tat rest\t{}", read(&mut app, &mut cx, sk, None)));
        app.s.gate_hold_all();
        edit(&mut app, &mut cx, |d| { assert!(d.set_fillet(f, 200.)); });
        histories_one_by_one(&mut app, &mut cx, &mut lines, "walkup_free made again (r=200)");
        settle_counted(&mut app, &mut cx, &mut lines, "walkup_free made again (r=200)");
        lines.push(format!("walkup_free made again\tat rest\t{}", read(&mut app, &mut cx, sk, None)));
        app.s.gate_hold_all();
        button(&mut app, &mut cx, ids!(undo));
        settle_counted(&mut app, &mut cx, &mut lines, "walkup_free undo");
        lines.push(format!("walkup_free undo\tat rest\t{}", read(&mut app, &mut cx, sk, None)));
        app.s.gate_hold_all();
        button(&mut app, &mut cx, ids!(redo));
        histories_one_by_one(&mut app, &mut cx, &mut lines, "walkup_free redo");
        settle_counted(&mut app, &mut cx, &mut lines, "walkup_free redo");
        lines.push(format!("walkup_free redo\tat rest\t{}", read(&mut app, &mut cx, sk, None)));
    }
    // Edit Sketch pressed before the history comes.
    {
        let (doc, sk, _) = route_doc("fillet200", false);
        let (mut cx, mut app) = reentry::start(doc);
        deliver(&mut app, &mut cx, Mail::Display);
        deliver(&mut app, &mut cx, Mail::Nested);
        let a = jobs(&app);
        request(&mut app, &mut cx, Toolbar, sk, sk);
        let bar = app.status_text();
        lines.push(format!("edit_open_free\tEdit Sketch pressed\t{}\tbar={bar}", delta(a, jobs(&app))));
        histories_one_by_one(&mut app, &mut cx, &mut lines, "edit_open_free");
        settle_counted(&mut app, &mut cx, &mut lines, "edit_open_free");
        lines.push(format!("edit_open_free\tat rest\teditor={:?}\tfail={:?}\tbar={}",
            app.s.editor.as_ref().map(|e| e.id), app.s.build_failure(sk).map(|e| e.message.clone()), app.status_text()));
    }
    out("counts", &lines);
}

/// Steps where main reads right; then the walk-up; then a curve whose edge is truly gone.
#[test]
fn ch_save_bytes() {
    let mut lines = Vec::new();
    let dir = std::path::PathBuf::from(std::env::var("REVIEW_CH_OUT").unwrap());
    let tag = std::env::var("REVIEW_CH_TAG").unwrap();
    for kind in ["none", "unrelated_fillet200", "fillet200", "cut_removes_edge"] {
        for action in ["release", "delete"] {
            let (doc, sk, ext, curve) = route_doc_curve(kind, true);
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let before = read(&mut app, &mut cx, sk, ext);
            request(&mut app, &mut cx, Toolbar, sk, ext.unwrap());
            settle(&mut app, &mut cx);
            let opened = app.s.editor.as_ref().map(|e| e.id) == Some(sk);
            let open_bar = app.status_text();
            if opened {
                app.s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(curve)];
                if action == "release" { button(&mut app, &mut cx, ids!(release_edge)); }
                else { button(&mut app, &mut cx, ids!(delete)); }
            }
            let receipt = app.status_text();
            if opened { button(&mut app, &mut cx, ids!(finish_sketch)); }
            settle(&mut app, &mut cx);
            let after = read(&mut app, &mut cx, sk, ext);
            let json = app.s.doc.save_snapshot().into_document().to_json();
            let file = format!("save-{kind}-{action}-{tag}.json");
            std::fs::write(dir.join(&file), &json).unwrap();
            lines.push(format!("{kind}\t{action}\topened={opened}\tbefore: {before}\topen_bar={open_bar}\treceipt={receipt}\tafter: {after}\tfile={file}"));
        }
    }
    out("save", &lines);
}

/// The documents of three cells, for the windows.
#[test]
fn ch_write_docs() {
    let dir = std::path::PathBuf::from(std::env::var("REVIEW_CH_OUT").unwrap());
    for kind in ["fillet1_chamfer200", "fillet200_intersect_disjoint", "cut_removes_edge_fillet200"] {
        for used in [true, false] {
            let (doc, _, _) = route_doc(kind, used);
            std::fs::write(dir.join(format!("route-{kind}-{}.solid", if used { "used" } else { "free" })), doc.to_json()).unwrap();
        }
    }
}

/// A free sketch whose followed edge a built Cut truly removed, with a failing Fillet or
/// Chamfer above: what the row says, and whether Release Reference and Delete still work.
#[test]
fn ch_gone_free() {
    let mut lines = Vec::new();
    let dir = std::path::PathBuf::from(std::env::var("REVIEW_CH_OUT").unwrap());
    let tag = std::env::var("REVIEW_CH_TAG").unwrap();
    for kind in ["cut_removes_edge", "cut_removes_edge_fillet200", "fillet1_chamfer200"] {
        for action in ["release", "delete"] {
            let (doc, sk, _, curve) = route_doc_curve(kind, false);
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let before = read(&mut app, &mut cx, sk, None);
            request(&mut app, &mut cx, Toolbar, sk, sk);
            settle(&mut app, &mut cx);
            let opened = app.s.editor.as_ref().map(|e| e.id) == Some(sk);
            let open_bar = app.status_text();
            if opened {
                app.s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(curve)];
                if action == "release" { button(&mut app, &mut cx, ids!(release_edge)); }
                else { button(&mut app, &mut cx, ids!(delete)); }
            }
            let receipt = app.status_text();
            if opened { button(&mut app, &mut cx, ids!(finish_sketch)); }
            settle(&mut app, &mut cx);
            let after = read(&mut app, &mut cx, sk, None);
            let json = app.s.doc.save_snapshot().into_document().to_json();
            let file = format!("gonefree-{kind}-{action}-{tag}.json");
            std::fs::write(dir.join(&file), &json).unwrap();
            lines.push(format!("{kind}\t{action}\topened={opened}\tbefore: {before}\topen_bar={open_bar}\treceipt={receipt}\tafter: {after}\tfile={file}"));
        }
    }
    out("gonefree", &lines);
}
