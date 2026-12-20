//! Review CH, second read (the reviewer's own probes; not part of the branch). Tables go to
//! REVIEW_CH_OUT, named with REVIEW_CH_TAG; nothing is asserted about the branch.
use super::*;
use super::review_ch::{boxed, follow};
use solid_engine::FacePick;
use solid_model::{CombineMode, Document, ItemId};


fn rng_next(rng: &mut u64) -> u64 {
    *rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *rng >> 33
}

/// Lets one message of a random waiting kind through at a time while any is waiting; when
/// none is, settles (what is still to come then arrives in the workers' own order).
fn random_round(app: &mut App, cx: &mut Cx, rng: &mut u64) -> Vec<Mail> {
    let mut taken = Vec::new();
    for _ in 0..50 {
        loop {
            let waiting = app.s.gate_waiting();
            if waiting.is_empty() { break; }
            let kind = waiting[rng_next(rng) as usize % waiting.len()];
            app.s.gate_release_some(kind, 1);
            app.handle_event(cx, &Event::Signal);
            app.s.gate_hold_all();
            taken.push(kind);
            assert!(taken.len() < 500, "random round: too many messages");
        }
        // Nothing waiting: look again after the workers have had a turn (no wait on the clock).
        std::thread::yield_now();
    }
    settle(app, cx);
    taken
}

fn out(name: &str, lines: &[String]) {
    let dir = std::path::PathBuf::from(std::env::var("REVIEW_CH_OUT").expect("REVIEW_CH_OUT"));
    let tag = std::env::var("REVIEW_CH_TAG").expect("REVIEW_CH_TAG");
    std::fs::write(dir.join(format!("{name}-{tag}.tsv")), lines.join("\n") + "\n").unwrap();
}

/// Routes of my own: (name, the class a hand reading of the history gives).
const ROUTES2: &[(&str, &str)] = &[
    ("none", "clean"),
    ("fillet200", "clean"),
    ("shell50", "clean"),
    ("hole_off", "clean"),
    ("fillet200_shell50", "clean"),
    ("shell50_fillet200", "clean"),
    ("cut_removes_edge", "gone"),
    ("cut_removes_edge_shell50", "gone"),
    ("cut_removes_edge_hole_off", "gone"),
    ("cut_removes_edge_fillet200_chamfer200", "gone"),
    ("intersect_disjoint", "waits:Intersect 1"),
    ("shell50_intersect_disjoint", "waits:Intersect 1"),
    ("hole_off_intersect_disjoint", "waits:Intersect 1"),
    ("intersect_disjoint_fillet200", "waits:Intersect 1"),
    ("two_stocks_none", "clean"),
    ("two_stocks_fillet200_second", "clean"),
    ("two_stocks_shell50_both", "clean"),
    ("two_stocks_cut_second", "gone"),
    ("two_stocks_cut_second_fillet200_second", "gone"),
    ("two_stocks_intersect_second", "waits:Intersect 1"),
    ("two_stocks_fillet200_first_intersect_second", "waits:Intersect 1"),
];

fn hole_off(doc: &mut Document, b: ItemId) -> ItemId {
    let h = doc.hole(b, 4., Some(10.), FacePick { point: [0., 0., 15.], normal: [0., 0., 1.] }).unwrap();
    assert!(doc.set_hole_pick(h, FacePick { point: [300., 0., 15.], normal: [0., 0., 1.] }));
    h
}

fn cut_edge(doc: &mut Document, b: ItemId, x: f64) -> ItemId {
    let tool = boxed(doc, [10., 40., 40.], [x, 0., 0.]);
    doc.combine(CombineMode::Cut, &[b, tool]).unwrap()
}

fn intersect_far(doc: &mut Document, b: ItemId) -> ItemId {
    let far = boxed(doc, [10., 10., 10.], [500., 0., 0.]);
    doc.combine(CombineMode::Intersect, &[b, far]).unwrap()
}

/// mode: "free", "used" (an Extrude, a new part), "used_cut" (an Extrude cut from a third box,
/// so the sketch's feature lives in another part's history).
fn route2_doc(kind: &str, mode: &str) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let b = boxed(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let two = kind.starts_with("two_stocks");
    let b2 = two.then(|| boxed(&mut doc, [20., 20., 20.], [100., 0., 0.]));
    let stocks: Vec<(ItemId, f64)> = match b2 { Some(b2) => vec![(b, 20.), (b2, 110.)], None => vec![(b, 20.)] };
    let (sk, _) = follow(&mut doc, &stocks, 30., 0.);
    let mut ext = None;
    if mode != "free" {
        let e = doc.extrude(sk, 3.).unwrap();
        ext = Some(e);
        if mode == "used_cut" {
            let host = boxed(&mut doc, [60., 60., 60.], [15., 0., 0.]);
            doc.combine(CombineMode::Cut, &[host, e]).unwrap();
        }
    }
    match kind {
        "none" | "two_stocks_none" => {}
        "fillet200" => { doc.fillet(b, 200., vec![]).unwrap(); }
        "shell50" => { doc.shell(b, 50., None).unwrap(); }
        "hole_off" => { hole_off(&mut doc, b); }
        "fillet200_shell50" => { let f = doc.fillet(b, 200., vec![]).unwrap(); doc.shell(f, 50., None).unwrap(); }
        "shell50_fillet200" => { let s = doc.shell(b, 50., None).unwrap(); doc.fillet(s, 200., vec![]).unwrap(); }
        "cut_removes_edge" => { cut_edge(&mut doc, b, 20.); }
        "cut_removes_edge_shell50" => { let c = cut_edge(&mut doc, b, 20.); doc.shell(c, 50., None).unwrap(); }
        "cut_removes_edge_hole_off" => { let c = cut_edge(&mut doc, b, 20.); hole_off(&mut doc, c); }
        "cut_removes_edge_fillet200_chamfer200" => {
            let c = cut_edge(&mut doc, b, 20.);
            let f = doc.fillet(c, 200., vec![]).unwrap();
            doc.chamfer(f, 200., vec![]).unwrap();
        }
        "intersect_disjoint" => { intersect_far(&mut doc, b); }
        "fillet200_intersect_disjoint" => { let f = doc.fillet(b, 200., vec![]).unwrap(); intersect_far(&mut doc, f); }
        "shell50_intersect_disjoint" => { let s = doc.shell(b, 50., None).unwrap(); intersect_far(&mut doc, s); }
        "hole_off_intersect_disjoint" => { let h = hole_off(&mut doc, b); intersect_far(&mut doc, h); }
        "intersect_disjoint_fillet200" => { let i = intersect_far(&mut doc, b); doc.fillet(i, 200., vec![]).unwrap(); }
        "two_stocks_fillet200_second" => { doc.fillet(b2.unwrap(), 200., vec![]).unwrap(); }
        "two_stocks_shell50_both" => { doc.shell(b, 50., None).unwrap(); doc.shell(b2.unwrap(), 50., None).unwrap(); }
        "two_stocks_cut_second" => { cut_edge(&mut doc, b2.unwrap(), 110.); }
        "two_stocks_cut_second_fillet200_second" => {
            let c = cut_edge(&mut doc, b2.unwrap(), 110.);
            doc.fillet(c, 200., vec![]).unwrap();
        }
        "two_stocks_intersect_second" => { intersect_far(&mut doc, b2.unwrap()); }
        "two_stocks_fillet200_first_intersect_second" => {
            doc.fillet(b, 200., vec![]).unwrap();
            intersect_far(&mut doc, b2.unwrap());
        }
        _ => unreachable!("{kind}"),
    }
    (Document::from_json(&doc.to_json()).unwrap(), sk, ext)
}

/// The class a reading gives: gone, waits:<name>, failed (its own, not gone), checking, clean.
fn class(app: &App, sk: ItemId) -> String {
    let rows = app.s.tree_rows();
    let name = rows.iter().find(|r| !r.heading && r.id == sk).map(|r| r.name.clone()).unwrap_or_default();
    let fail = app.s.build_failure(sk).map(|e| e.message.clone()).unwrap_or_default();
    if fail.contains("is gone") { return "gone".into(); }
    if let Some(rest) = name.strip_prefix("Sketch 1 (waiting for ") { return format!("waits:{}", rest.trim_end_matches(')')); }
    if name.contains("(checking") { return "checking".into(); }
    if name.contains("(failed)") || !fail.is_empty() { return format!("failed:{fail}"); }
    "clean".into()
}

fn reading(app: &mut App, cx: &mut Cx, sk: ItemId, ext: Option<ItemId>) -> String {
    let rows = app.s.tree_rows();
    let name = |id: ItemId| rows.iter().find(|r| !r.heading && r.id == id).map(|r| r.name.clone()).unwrap_or("-".into());
    let sk_row = name(sk);
    let ext_row = ext.map(name).unwrap_or("-".into());
    let fail = app.s.build_failure(sk).map(|e| e.message.clone());
    let vol = ext.and_then(|e| app.s.bodies.get(&e).map(|b| format!("{:.3}", b.mesh.volume)));
    row(app, cx, sk, 1);
    let bar = app.status_text();
    format!("row={sk_row}\tfail={fail:?}\text_row={ext_row}\text_vol={vol:?}\tbar={bar}")
}

/// Edit Sketch from the toolbar, settled: the bar and the sketch's failure while editing.
fn edit_reading(app: &mut App, cx: &mut Cx, sk: ItemId, ext: Option<ItemId>) -> String {
    request(app, cx, Toolbar, sk, ext.unwrap_or(sk));
    settle(app, cx);
    let open = app.s.editor.as_ref().map(|e| e.id) == Some(sk);
    let gone = app.status_text().contains("is gone");
    format!("edit_open={open}\tedit_gone={gone}\tedit_bar={}", app.status_text())
}

#[test]
fn ch2_routes() {
    let mut lines = vec!["route\tmode\texpected\tclass\tmatch\tedit\treading".to_string()];
    let (mut cells, mut wrong, mut pairs_differ) = (0, 0, 0);
    for &(kind, expected) in ROUTES2 {
        let mut classes = Vec::new();
        for mode in ["free", "used", "used_cut"] {
            let (doc, sk, ext) = route2_doc(kind, mode);
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let c = class(&app, sk);
            let r = reading(&mut app, &mut cx, sk, ext);
            let e = edit_reading(&mut app, &mut cx, sk, ext);
            let ok = c == expected
                && (expected != "clean" || ext.is_none() || mode == "used_cut" || r.contains("ext_vol=Some(\"300.000\")"))
                && (expected == "gone") == e.contains("edit_gone=true");
            cells += 1;
            if !ok { wrong += 1; }
            classes.push(c.clone());
            lines.push(format!("{kind}\t{mode}\t{expected}\t{c}\t{}\t{e}\t{r}", if ok { "ok" } else { "WRONG" }));
        }
        if classes.iter().any(|c| *c != classes[0]) { pairs_differ += 1; }
    }
    lines.push(format!("SUMMARY\tcells={cells}\twrong={wrong}\troutes_where_free_used_differ={pairs_differ}"));
    out("routes2", &lines);
}

fn by_name(doc: &Document, name: &str) -> ItemId {
    doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("{name}")).id
}

/// A support that fails and is repaired, and the reverse, each answered in random orders. Each
/// reading at rest is compared with a cold open of the same document.
#[test]
fn ch2_pending_stale() {
    let seeds: u64 = std::env::var("REVIEW_CH_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut lines = Vec::new();
    let mut summary = Vec::new();
    // far: Intersect with a far box (fails, cannot pass); over: with a box over all of Box 1.
    let far = |d: &mut Document, t: ItemId| { d.set_shape(t, solid_model::Shape::Box { width: 10., height: 10., depth: 10. }); d.set_position(t, [500., 0., 0.]); };
    let over = |d: &mut Document, t: ItemId| { d.set_shape(t, solid_model::Shape::Box { width: 200., height: 200., depth: 200. }); d.set_position(t, [0., 0., 0.]); };
    for mode in ["free", "used"] {
        for (dir, first, second) in [("repair", "far", "over"), ("break", "over", "far")] {
            let (mut doc, sk, ext) = route2_doc("intersect_disjoint", mode);
            let tool = by_name(&doc, "Box 2");
            if first == "over" { over(&mut doc, tool); } else { far(&mut doc, tool); }
            let doc = Document::from_json(&doc.to_json()).unwrap();
            // The cold reading of the second state.
            let mut cold_doc = doc.build_snapshot();
            if second == "over" { over(&mut cold_doc, tool); } else { far(&mut cold_doc, tool); }
            let cold_doc = Document::from_json(&cold_doc.to_json()).unwrap();
            let (mut cx, mut app) = reentry::start(cold_doc);
            settle(&mut app, &mut cx);
            let cold = format!("{}\t{}", class(&app, sk), reading(&mut app, &mut cx, sk, ext));
            let cold_class = class(&app, sk);
            drop(app);
            let mut wrong = 0;
            for seed in 0..seeds {
                let mut rng = 0x51ed2701 ^ (seed * 104729 + 3);
                let (mut cx, mut app) = reentry::start(doc.build_snapshot());
                random_round(&mut app, &mut cx, &mut rng);
                let before = class(&app, sk);
                app.s.gate_hold_all();
                app.input_scope(&mut cx, |app, cx| {
                    if second == "over" { over(&mut app.s.doc, tool); } else { far(&mut app.s.doc, tool); }
                    app.document_changed(cx);
                });
                let taken = random_round(&mut app, &mut cx, &mut rng);
                let c = class(&app, sk);
                let r = reading(&mut app, &mut cx, sk, ext);
                let bad = c != cold_class || r.split('\t').take(2).collect::<Vec<_>>() != cold.split('\t').skip(1).take(2).collect::<Vec<_>>();
                if bad { wrong += 1; }
                let order: String = taken.iter().map(|k| match k { Mail::Display => 'D', Mail::Nested => 'N', Mail::History => 'H' }).collect();
                lines.push(format!("{mode}\t{dir}\tseed={seed}\t{}\tbefore={before}\tafter={c}\torder={order}\t{r}", if bad { "WRONG" } else { "same-as-cold" }));
            }
            summary.push(format!("SUMMARY\t{mode}\t{dir}\tcold={cold}\twrong={wrong}/{seeds}"));
        }
    }
    lines.extend(summary);
    out("pending", &lines);
}

/// A failure made and repaired, Undo and Redo; in each state the reading, and the reading of a
/// cold open of what Save writes.
#[test]
fn ch2_undo_save() {
    let mut lines = Vec::new();
    for (kind, make, repair) in [("fillet200", "fillet r 200", "fillet r 1"), ("intersect_disjoint", "far", "over")] {
        for mode in ["free", "used"] {
            let (doc, sk, ext) = route2_doc(if kind == "fillet200" { "fillet200" } else { "intersect_disjoint" }, mode);
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let state = |app: &mut App, cx: &mut Cx, what: &str, lines: &mut Vec<String>| {
                let c = class(app, sk);
                let r = reading(app, cx, sk, ext);
                let json = app.s.doc.save_snapshot().into_document().to_json();
                let (mut cx2, mut cold) = reentry::start(Document::from_json(&json).unwrap());
                settle(&mut cold, &mut cx2);
                let cc = class(&cold, sk);
                let cr = reading(&mut cold, &mut cx2, sk, ext);
                let same = c == cc && r.split('\t').take(4).collect::<Vec<_>>() == cr.split('\t').take(4).collect::<Vec<_>>();
                lines.push(format!("{kind}\t{mode}\t{what}\tclass={c}\tcold={cc}\t{}\t{r}\tCOLD {cr}", if same { "same" } else { "DIFFER" }));
            };
            state(&mut app, &mut cx, "opened (failure)", &mut lines);
            app.s.gate_hold_all();
            app.input_scope(&mut cx, |app, cx| {
                let d = &mut app.s.doc;
                if kind == "fillet200" { let f = by_name(d, "Fillet 1"); assert!(d.set_fillet(f, 1.)); }
                else { let t = by_name(d, "Box 2"); d.set_shape(t, solid_model::Shape::Box { width: 200., height: 200., depth: 200. }); d.set_position(t, [0., 0., 0.]); }
                app.document_changed(cx);
            });
            settle(&mut app, &mut cx);
            state(&mut app, &mut cx, &format!("repaired ({repair})"), &mut lines);
            button(&mut app, &mut cx, ids!(undo));
            settle(&mut app, &mut cx);
            state(&mut app, &mut cx, &format!("undo (back to {make})"), &mut lines);
            button(&mut app, &mut cx, ids!(redo));
            settle(&mut app, &mut cx);
            state(&mut app, &mut cx, "redo", &mut lines);
            button(&mut app, &mut cx, ids!(undo));
            settle(&mut app, &mut cx);
            state(&mut app, &mut cx, "undo again", &mut lines);
        }
    }
    out("undo", &lines);
}

/// The documents of the three findings and of the stale case, for the windows.
#[test]
fn ch2_write_docs() {
    let dir = std::path::PathBuf::from(std::env::var("REVIEW_CH_OUT").unwrap());
    for kind in ["cut_removes_edge_fillet200_chamfer200", "two_stocks_cut_second_fillet200_second", "two_stocks_fillet200_first_intersect_second", "shell50_intersect_disjoint"] {
        for mode in ["free", "used"] {
            let (doc, _, _) = route2_doc(kind, mode);
            std::fs::write(dir.join(format!("r2-{kind}-{mode}.solid.unchecked")), doc.to_json()).unwrap();
        }
    }
}

fn give(app: &mut App, cx: &mut Cx, kind: Mail) {
    wait(app, kind);
    app.s.gate_release(kind);
    app.handle_event(cx, &Event::Signal);
    app.s.gate_hold_all();
}

/// Before the history: every display and nested answer delivered, the history held. What the
/// sketch reads then, free and used, and at rest after.
#[test]
fn ch2_interim() {
    let mut lines = Vec::new();
    for kind in ["fillet200", "shell50", "cut_removes_edge", "cut_removes_edge_shell50", "cut_removes_edge_fillet200_chamfer200", "intersect_disjoint", "shell50_intersect_disjoint", "two_stocks_fillet200_second"] {
        for mode in ["free", "used"] {
            let (doc, sk, ext) = route2_doc(kind, mode);
            let (mut cx, mut app) = reentry::start(doc);
            give(&mut app, &mut cx, Mail::Display);
            give(&mut app, &mut cx, Mail::Nested);
            let held = app.s.history.receive.is_some();
            let c = class(&app, sk);
            let r = reading(&mut app, &mut cx, sk, ext);
            let flat = r.split('\t').take(2).collect::<Vec<_>>().join(" ");
            settle(&mut app, &mut cx);
            let f = class(&app, sk);
            lines.push(format!("{kind}\t{mode}\thistory_pending={held}\tinterim={c}\tfinal={f}\t{flat}"));
        }
    }
    out("interim", &lines);
}

/// A row below the failing Intersect selected (its repair preview runs), then the sketch: the
/// sentence the sketch reads, free and used.
#[test]
fn ch2_select_other() {
    let mut lines = Vec::new();
    for (kind, other) in [("fillet200_intersect_disjoint", "Fillet 1"), ("shell50_intersect_disjoint", "Shell 1"),
        ("hole_off_intersect_disjoint", "Hole 1"), ("two_stocks_fillet200_first_intersect_second", "Fillet 1"),
        ("intersect_disjoint", "Box 1"), ("intersect_disjoint_fillet200", "Fillet 1")] {
        for mode in ["free", "used"] {
            let (doc, sk, ext) = route2_doc(kind, mode);
            let other_id = by_name(&doc, other);
            let inter = by_name(&doc, "Intersect 1");
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let before = app.s.build_failure(sk).map(|e| e.message.clone());
            row(&mut app, &mut cx, other_id, 1);
            settle(&mut app, &mut cx);
            let after_other = app.s.build_failure(sk).map(|e| e.message.clone());
            row(&mut app, &mut cx, inter, 1);
            settle(&mut app, &mut cx);
            let after_inter = app.s.build_failure(sk).map(|e| e.message.clone());
            let r = reading(&mut app, &mut cx, sk, ext);
            let same = before == after_other && before == after_inter;
            lines.push(format!("{kind}	{mode}	{}	before={before:?}	after_{other}={after_other:?}	after_Intersect={after_inter:?}	{r}", if same { "same" } else { "CHANGED" }));
        }
    }
    out("select_other", &lines);
}
