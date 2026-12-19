//! Review BW's private probes, in a private copy only (never committed).
use super::*;
use std::path::PathBuf;

fn guide_with(extra: &str) -> String {
    GUIDE.replace(r#""next_id": 8"#, r#""next_id": 10"#)
        .replace(r#"{"id": 6, "name": "Sketch 3""#, &format!(r#"{extra}, {{"id": 6, "name": "Sketch 3""#))
}

fn box_and_fillet(radius: f64) -> String {
    format!(r#"{{"id": 8, "name": "Box 1", "position": [150, 80, 0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true, "shape": {{"type": "box", "width": 5.0, "height": 5.0, "depth": 5.0}}}}, {{"id": 9, "name": "Fillet 1", "fillet":{{"source":8,"radius":{radius:.1},"edges":[]}},"suppressed":false,"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#)
}

choices!(Doc, UnrelatedFails, UnrelatedHolds, StairBox, ChainFails);
use Doc::*;

fn opening(doc_kind: Doc, way: Entry) -> String {
    let (doc, id, parent) = match doc_kind {
        UnrelatedFails => guide_fixture(way, Solved, After, &guide_with(&box_and_fillet(200.))),
        UnrelatedHolds => guide_fixture(way, Solved, After, &guide_with(&box_and_fillet(1.))),
        ChainFails => fixture(way, Solved, Recovery),
        StairBox => {
            let mut d = Document::from_json(include_str!("../../../../docs/notes/2026-12-06/by-hand-12/parts/stair.solid")).unwrap();
            jobs::add_box(&mut d);
            if way == Points { (d, 7, 8) } else { (d, 9, 10) }
        }
    };
    let (mut cx, mut app) = reentry::start(doc);
    for _ in 0..4 { settle(&mut app, &mut cx); }
    let omitted: Vec<_> = app.s.history.omitted_items().into_iter().collect();
    row(&mut app, &mut cx, id, 1);
    for _ in 0..2 { settle(&mut app, &mut cx); }
    let jobs = |app: &App| { let g = app.s.gate.as_ref().unwrap(); (g.root_jobs, g.nested_jobs) };
    app.s.gate_hold_all();
    let start = jobs(&app);
    request(&mut app, &mut cx, way, id, parent);
    let bar = app.status_text();
    let sent = jobs(&app);
    settle(&mut app, &mut cx);
    let later = jobs(&app);
    let open = app.s.editor.as_ref().map(|e| e.id) == Some(id);
    let mut edit = String::from("-");
    if open && doc_kind != StairBox {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reentry::guide_edit(&mut app, &mut cx, false, way == Points)));
        edit = if r.is_ok() { "guide_edit ok (22.5, 3600)".into() } else { "guide_edit FAILED".into() };
    }
    format!("BWJOBS {doc_kind:?} {way:?} omitted {omitted:?} at-request (root {}, nested {}) after-settle (root {}, nested {}) open {open} {edit} first: {}",
        sent.0 - start.0, sent.1 - start.1, later.0 - start.0, later.1 - start.1, bar.split(". ").next().unwrap())
}

#[test]
fn bw_jobs_at_opening_of_my_documents() {
    let mut lines = vec![];
    for &d in Doc::ALL {
        for &way in Entry::ALL {
            match std::panic::catch_unwind(|| opening(d, way)) {
                Ok(line) => lines.push(line),
                Err(_) => lines.push(format!("BWJOBS {d:?} {way:?} PANIC")),
            }
        }
    }
    for l in &lines { eprintln!("{l}"); }
}

const WIDTHS: [u32; 5] = [483, 600, 760, 1000, 1320];

fn through_fit(label: &str, path: Option<&str>, reply: &str, as_status: bool, end: End) -> Vec<String> {
    let (mut cx, mut app) = pending();
    reentry::end(&mut app, &mut cx, end);
    app.s.path = path.map(PathBuf::from);
    if as_status { app.status(&mut cx, reply); } else { app.receipt(&mut cx, reply); }
    let said = app.status_text();
    let pieces = crate::refresh::tests::status_pieces(&app);
    let mut out = vec![];
    for w in WIDTHS {
        let width = f64::from(w - 22);
        let shown = app.bar_shows(&mut cx, &said, pieces.as_ref(), width);
        let lines = app.bar_lines(&mut cx, &shown, width);
        out.push(format!("BWFIT {label} {w} lines {lines} said {} | {shown}", said.chars().count()));
    }
    out
}

#[test]
fn bw_replies_through_the_fit() {
    let deep = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw/w/step0 Factory mezzanine east handrail assembly third flight drawing 2026 December revised";
    let p = format!("{deep}/part.solid");
    let longname = "/private/tmp/w/Factory_mezzanine_east_handrail_assembly_third_flight_drawing_2026_December_revised_after_site_measurement_v2.solid";
    let multi = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw/w/Treppengeländer Ostseite Zwischengeschoss dritter Lauf überarbeitet 階段手すり東側中二階第三階段改訂版 Größe/Treppengeländer_überarbeitet_階段手すり東側中二階第三階段改訂版.solid";
    let cases: Vec<(&str, Option<String>, String, bool)> = vec![
        ("fail-perm", Some(p.clone()), format!("Could not save \"{p}\". Permission denied (os error 13)."), true),
        ("fail-long-reason", Some(p.clone()), format!("Could not save \"{p}\". The disk that holds the folder is read-only, or it is full, or another program holds the file open for writing: Read-only file system (os error 30)."), true),
        ("fail-other-path", Some(format!("{deep}/other.solid")), format!("Could not save \"{p}\". Permission denied (os error 13)."), true),
        ("fail-write", Some(p.clone()), format!("Could not write {p}: Permission denied (os error 13)"), true),
        ("saved-longname", Some(longname.into()), format!("Saved {longname}"), false),
        ("saved-multibyte", Some(multi.into()), format!("Saved {multi}"), false),
        ("saved-nopath", None, format!("Saved {p}"), false),
        ("saved-nopath-multibyte", None, format!("Saved {multi}"), false),
        ("opened-longname", Some(longname.into()), "Opened Factory_mezzanine_east_handrail_assembly_third_flight_drawing_2026_December_revised_after_site_measurement_v2.solid. Two rows are named Sketch 3: the second is Sketch 3 (2)".into(), true),
        ("two-names", None, "Renamed OooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooTail to PppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppppEnd".into(), false),
        ("multibyte-nospace", None, format!("Selected {}", "階段手すり東側中二階第三階段改訂版".repeat(20)), false),
        ("multibyte-nospace-only", None, "ÜÖÄ階段手すり東側中二階第三階段改訂版".repeat(30), false),
        ("emoji-name", None, format!("Renamed Sketch 3 to {}", "\u{1F9F1}\u{200D}\u{1F527}é\u{301}".repeat(40)), false),
    ];
    let mut faults = vec![];
    for end in [End::Escape, End::Selection, End::Tool] {
        for (label, path, reply, st) in &cases {
            let label = format!("{label}/{end:?}");
            match std::panic::catch_unwind(|| through_fit(&label, path.as_deref(), reply, *st, end)) {
                Ok(lines) => for l in lines {
                    eprintln!("{l}");
                    let shown = l.split(" | ").nth(1).unwrap_or("");
                    if !shown.contains("Edit Sketch cancelled") { faults.push(format!("NO END {l}")); }
                    if label.starts_with("fail") && !(shown.contains("Permission denied") || shown.contains("Read-only file system")) { faults.push(format!("NO REASON {l}")); }
                    if !l.contains("lines 1 ") && !l.contains("lines 2 ") && !l.contains("lines 3 ") { faults.push(format!("LINES {l}")); }
                },
                Err(_) => faults.push(format!("PANIC {label}")),
            }
        }
    }
    for f in &faults { eprintln!("BWFAULT {f}"); }
}
