//! N-414. Cross the five ends with the window's reply channels and
//! every way a reply can write the bar, on both sides of the end.
use super::*;
use crate::tests::temp_place::TempPlace;

#[derive(Clone, Copy, Debug)]
enum Reply {
    File(&'static str),
    Model(Mail),
    Rebuild(&'static str),
    Writer(&'static str),
}

fn replies() -> Vec<Reply> {
    // Read the closed enums and the bar's actual entry points. A new
    // writer must get words and a delivery here. As in edit_gate, this
    // is a source tripwire, not a Rust parser.
    let state = include_str!("../../state.rs");
    let mut replies: Vec<_> = ANSWERS.into_iter().map(Reply::Model).collect();
    let files = state.split_once("enum FileOperation {").unwrap().1.split_once('}').unwrap().0;
    replies.extend(files.split(',').map(str::trim).filter(|s| !s.is_empty()).map(Reply::File));
    let commands = state.split_once("enum Command {").unwrap().1.split_once("\n}").unwrap().0;
    replies.extend(
        commands
            .lines()
            .map(str::trim)
            .filter(|s| s.starts_with("Rebuild"))
            .map(|s| Reply::Rebuild(s.split(['(', ',']).next().unwrap())),
    );
    let bar = include_str!("../../refresh.rs").split_once("impl App {").unwrap().1;
    for line in bar.split_once("    fn write_status_keeping").unwrap().0.lines() {
        let Some(decl) = line.trim().strip_prefix("pub(") else { continue };
        let Some((_, decl)) = decl.split_once(" fn ") else { continue };
        let name = decl.split_once('(').unwrap().0;
        if name != "end_sketch_answer" {
            replies.push(Reply::Writer(name));
        }
    }
    replies
}

fn joined(first: &str, last: &str) -> String {
    if first.is_empty() {
        last.into()
    } else if last.is_empty() {
        first.into()
    } else if first.ends_with('.') {
        format!("{first} {last}")
    } else {
        format!("{first}. {last}")
    }
}

fn ending(reason: End, face: bool) -> (&'static str, &'static str) {
    match reason {
        End::Document => ("New document", "Edit Sketch cancelled. The document changed"),
        End::Edited => ("Renamed to Base", "Edit Sketch cancelled. The part was edited"),
        End::Selection => {
            (if face { "Selected Box 1" } else { "Selected Sketch 1" }, "Edit Sketch cancelled. The selection changed")
        }
        End::Tool => (
            "Move: drag an arrow, or drag the body over the ground. Alt turns snapping off",
            "Edit Sketch cancelled. Another tool is active",
        ),
        End::Escape => ("", "Edit Sketch cancelled"),
    }
}

fn deliver(app: &mut App, cx: &mut Cx, reply: Reply, action: &str, live: bool, why: &str) -> String {
    let add = |message: &str| joined(action, message);
    match reply {
        Reply::File(kind) => {
            // The file worker runs, but only finish_file takes its reply.
            let place = TempPlace::new("entry-reply");
            let path = place.join("piece.solid");
            let (operation, busy) = match kind {
                "Save" => (FileOperation::Save, "Saving ..."),
                "Open" => (FileOperation::Open, "Opening ..."),
                "Import" => (FileOperation::Import, "Importing STEP ..."),
                _ => panic!("new file operation {kind}"),
            };
            if operation == FileOperation::Save {
                app.s.path = Some(path.clone());
                app.save_to(cx, path.clone());
            } else {
                app.start_file(cx, path.clone(), operation, |_| Err("The file could not be read".into()));
            }
            // A build report while the file owns the bar is substituted.
            app.show_status(cx, "A build answered");
            let during = app.status_text();
            crate::tests::wait_for_file(cx, app);
            let expected = if live { joined(WAIT, busy) } else { joined(busy, why) };
            assert_eq!(during, expected, "operation {kind}, live {live}");
            if operation == FileOperation::Save {
                assert!(path.exists());
                format!("Saved {}", path.display())
            } else {
                "The file could not be read".into()
            }
        }
        Reply::Writer(name) => {
            let words = match name {
                "status" => {
                    app.status(cx, "Recent could not be updated");
                    "Recent could not be updated"
                }
                "field_answer" => {
                    app.field_answer(cx, "The body changed. Pick a flat face again.");
                    "The body changed. Pick a flat face again."
                }
                "hidden_row_answer" => {
                    let (id, heading) = app.s.doc.roots().into_iter().find_map(|row| app.s.hidden_part(row.id)).unwrap();
                    app.hidden_row_answer(cx, id, &heading);
                    "Show Mount to select its rows"
                }
                "cue_status" => {
                    app.cue_status(cx, "Orbited view".into(), None);
                    "Orbited view"
                }
                "replace_receipt" => {
                    app.replace_receipt(cx, "Selected Box 1".into());
                    "Selected Box 1"
                }
                "hole_status_ready" => {
                    app.hole_status_ready(cx, "Hole 1 is ready".into());
                    "Hole 1 is ready"
                }
                "receipt" => {
                    app.receipt(cx, "Saved part.solid");
                    "Saved part.solid"
                }
                "build_status" => {
                    app.build_status(cx, "The display worker stopped".into());
                    return add("The display worker stopped");
                }
                "compose_status" => {
                    app.compose_status(cx);
                    return action.into();
                }
                "show_edit_status" => {
                    app.show_edit_status(cx);
                    return action.into();
                }
                "show_status" => {
                    app.show_status(cx, "The history worker stopped");
                    "The history worker stopped"
                }
                "show_status_keeping" => {
                    app.show_status_keeping(cx, "Picked a face", None);
                    "Picked a face"
                }
                _ => panic!("new bar writer {name}"),
            };
            words.into()
        }
        Reply::Rebuild(_) => {
            wait(app, Mail::Display);
            app.s.gate_release(Mail::Display);
            app.handle_event(cx, &Event::Signal);
            app.publish_build_notices(cx, vec!["The display worker stopped".into()]);
            add("The display worker stopped")
        }
        Reply::Model(kind) => {
            if kind == Mail::History {
                wait(app, Mail::Display);
                app.s.gate_release(Mail::Display);
                app.handle_event(cx, &Event::Signal);
            }
            wait(app, kind);
            app.s.gate_release(kind);
            app.handle_event(cx, &Event::Signal);
            match kind {
                Mail::History => {
                    assert!(app.s.history.omitted_items().contains(&3));
                    add(if action == "Renamed to Base" { RENAMED } else { FAILURE })
                }
                Mail::Display | Mail::Nested => {
                    let message =
                        if kind == Mail::Display { "The display worker stopped" } else { "The nested worker stopped" };
                    app.publish_build_notices(cx, vec![message.into()]);
                    add(message)
                }
            }
        }
    }
}

const FAILURE: &str = "Fillet 1 failed. The face of Box 1 is 10 mm wide beside this edge, Box 1 edge (front / top). A 20 mm fillet needs 20 mm. Showing Box 1";
const RENAMED: &str = "Fillet 1 failed. The face of Base is 10 mm wide beside this edge, Base edge (front / top). A 20 mm fillet needs 20 mm. Showing Base";

fn cell(reason: End, reply: Reply, before: bool, fit: Option<&mut Fit>) {
    let history = matches!(reply, Reply::Model(Mail::History));
    let face = matches!(reply, Reply::Model(_) | Reply::Rebuild(_));
    let (mut cx, mut app) = if face {
        let doc = if history { fixture(Toolbar, Waiting, Recovery).0 } else { Document::from_json(FACE).unwrap() };
        let (mut cx, mut app) = reentry::start(doc);
        reentry::hold(&mut app, &mut cx, true);
        request(&mut app, &mut cx, Toolbar, 2, 1);
        (cx, app)
    } else if matches!(reply, Reply::Writer("hidden_row_answer")) {
        let mut doc = Document::from_json(GUIDE).unwrap();
        let id = doc.add(ShapeKind::Box);
        assert!(doc.rename_part(id, "Mount"));
        doc.set_visible(id, false);
        pending_with(doc)
    } else {
        pending()
    };
    let (action, why) = ending(reason, face);
    let rebuilding = match reply {
        Reply::Rebuild("Rebuild") => {
            app.execute_command(&mut cx, Command::Rebuild(1));
            "Rebuilding Part 1"
        }
        Reply::Rebuild("RebuildSelected") => {
            app.execute_command(&mut cx, Command::RebuildSelected);
            "Rebuilding Sketch 1"
        }
        Reply::Rebuild(cmd) => panic!("new rebuild {cmd}"),
        _ => "",
    };
    if before {
        let words = deliver(&mut app, &mut cx, reply, rebuilding, true, why);
        let waiting = if face && !history { "Checking support edges for Sketch 1. Esc cancels" } else { WAIT };
        assert_eq!(app.status_text(), joined(waiting, &words), "before {reason:?} {reply:?}");
    }
    reentry::end(&mut app, &mut cx, reason);
    let text = if !before {
        deliver(&mut app, &mut cx, reply, action, false, why)
    } else if history && !matches!(reason, End::Document | End::Edited) {
        joined(action, FAILURE)
    } else {
        action.to_string()
    };
    let expected = joined(&text, why);
    let got = app.status_text();
    app.handle_event(&mut cx, &Event::Signal);
    let later = app.status_text();
    if let Some(fit) = fit {
        assert_eq!(later, expected);
        fit.check(&app, &mut cx, &text, why);
    }
    if face {
        reentry::hold(&mut app, &mut cx, false);
    }
    transition::key(&mut app, &mut cx, KeyCode::KeyJ);
    app.status(&mut cx, "Next answer");
    assert!(!app.status_text().contains("Edit Sketch cancelled"));
    assert_eq!(got, expected, "{reason:?} {reply:?} before {before}");
    assert_eq!(later, expected, "late {reason:?} {reply:?} before {before}");
}

#[test]
fn every_end_with_every_bar_reply() {
    let kinds = replies();
    eprintln!("reply kinds {kinds:?}");
    let mut faults = vec![];
    let mut count = 0;
    for &reason in End::ALL {
        for &reply in &kinds {
            for before in [true, false] {
                count += 1;
                if std::panic::catch_unwind(|| cell(reason, reply, before, None)).is_err() {
                    eprintln!("BAR RED {reason:?} {reply:?} before {before}");
                    faults.push((reason, reply, before));
                }
            }
        }
    }
    eprintln!("E replies {count}, {} red", faults.len());
    assert_eq!(kinds.len(), 20);
    assert_eq!(count, End::ALL.len() * kinds.len() * 2);
    assert!(faults.is_empty(), "{faults:?}");
}

// The receipt and health pieces are the ones just delivered. Substitute
// only the variable path/name, after testing the original words above.
#[derive(Default)]
struct Fit {
    count: usize,
    red: Vec<String>,
}

const WIDTHS: [u32; 5] = [483, 600, 760, 1000, 1320];
// Recorded status text for font layout only. The real file operation
// in deliver() uses its own TempPlace.
fn saved(n: usize) -> String {
    let base = "Saved /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/w/next0 Factory mezzanine east handrail assembly third flight drawing 2026 December revised after site measurement";
    let name = "/part.solid";
    let full = format!("{base}{}", " machined surface finish inspection".repeat(3));
    let result = format!("{}{name}", &full[.."Saved ".len() + n - name.len()]);
    assert_eq!(result.len(), "Saved ".len() + n);
    result
}

impl Fit {
    fn check(&mut self, app: &App, cx: &mut Cx, reply: &str, end: &str) {
        let file = reply.starts_with("Saved ");
        let row = ["Box 1", "Sketch 1", "Base", "Hole 1", "Fillet 1", "Mount"].into_iter().find(|name| reply.contains(name));
        let (old, variants) = if file {
            (reply, [60, 159, 181, 204, 260].map(saved).to_vec())
        } else if let Some(name) = row {
            (name, [20, 118].map(|n| format!("R{}Tail", "o".repeat(n - 5))).to_vec())
        } else {
            ("", vec![String::new()])
        };
        let parts = crate::refresh::tests::status_pieces(app);
        for variant in variants {
            let new = reply.replace(old, &variant);
            let mut pieces = parts.clone();
            if let Some(p) = &mut pieces {
                p.receipt = p.receipt.replace(old, &variant);
                for r in &mut p.rows {
                    r.words = r.words.replace(old, &variant);
                }
                for a in &mut p.after {
                    *a = a.replace(old, &variant);
                }
            }
            self.check_widths(app, cx, &new, end, pieces.as_ref());
        }
    }

    fn check_widths(&mut self, app: &App, cx: &mut Cx, reply: &str, end: &str, pieces: Option<&crate::refresh::StatusPieces>) {
        let said = joined(reply, end);
        if let Some(p) = pieces {
            assert_eq!(p.joined(p.rows.len()), said);
        }
        let file = reply.starts_with("Saved ");
        for window in WIDTHS {
            // The status label gets the shared line less both sides and margin.
            let width = f64::from(window - 22);
            let shown = app.bar_shows(cx, &said, pieces, width);
            let first = reply.split_whitespace().next().unwrap_or("");
            let whole = shown.matches(end).count() == 1;
            let begins = shown.starts_with(first);
            let filename = !file || shown.contains("/part.solid");
            let name = !shown.contains("Roooo") || shown.contains("Tail");
            let lines = app.bar_lines(cx, &shown, width);
            if !whole || !begins || !filename || !name || lines > 3 {
                self.red.push(format!("{window} {} {end:?} got {shown:?}", reply.len()));
            }
            self.count += 1;
        }
    }
}

// Use the actual picker reply, without substituting a path or a row name.
pub(super) fn check_tool_reply(app: &App, cx: &mut Cx, reply: &str) {
    let end = "Edit Sketch cancelled. Another tool is active";
    assert_eq!(app.status_text(), joined(reply, end));
    let mut fit = Fit::default();
    fit.check_widths(app, cx, reply, end, crate::refresh::tests::status_pieces(app).as_ref());
    assert_eq!(fit.count, WIDTHS.len());
    assert!(fit.red.is_empty(), "{reply}: {}", fit.red.join("\n"));
}

#[test]
fn every_end_as_shown() {
    let mut fit = Fit::default();
    let mut count = 0;
    for &reason in End::ALL {
        for reply in replies() {
            for before in [true, false] {
                cell(reason, reply, before, Some(&mut fit));
                count += 1;
            }
        }
    }
    eprintln!("E fit {} from {count}, {} red", fit.count, fit.red.len());
    assert_eq!(count, End::ALL.len() * replies().len() * 2);
    // Original fits plus seven variants before the end and two heading lengths after each end.
    assert_eq!(fit.count, 1495 + (7 + 2 * End::ALL.len()) * WIDTHS.len());
    assert!(fit.red.is_empty(), "{}", fit.red.join("\n"));
}

#[test]
fn reviewers_paths_as_shown() {
    let (mut cx, mut app) = pending();
    transition::key(&mut app, &mut cx, KeyCode::Escape);
    let mut red = 0;
    for length in [181, 204] {
        for fixture in ["step0", "next0"] {
            let receipt = saved(length).replace("next0", fixture);
            app.receipt(&mut cx, &receipt);
            let said = app.status_text();
            assert_eq!(said, format!("{receipt}. Edit Sketch cancelled"));
            for w in WIDTHS {
                let shown = app.bar_shows(
                    &mut cx,
                    &said,
                    crate::refresh::tests::status_pieces(&app).as_ref(),
                    f64::from(w - 22),
                );
                eprintln!("BS fit {fixture} {length} {w} {shown}");
                if !shown.starts_with("Saved ") || !shown.ends_with("/part.solid. Edit Sketch cancelled") {
                    red += 1;
                }
            }
        }
    }
    assert_eq!(red, 0, "clipped end or filename");
}
