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

fn cell(reason: End, reply: Reply, before: bool) {
    let history = matches!(reply, Reply::Model(Mail::History));
    let face = matches!(reply, Reply::Model(_) | Reply::Rebuild(_));
    let (mut cx, mut app) = if face {
        let doc = if history { fixture(Toolbar, Waiting, Recovery).0 } else { Document::from_json(FACE).unwrap() };
        let (mut cx, mut app) = reentry::start(doc);
        reentry::hold(&mut app, &mut cx, true);
        request(&mut app, &mut cx, Toolbar, 2, 1);
        (cx, app)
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
                if std::panic::catch_unwind(|| cell(reason, reply, before)).is_err() {
                    eprintln!("BAR RED {reason:?} {reply:?} before {before}");
                    faults.push((reason, reply, before));
                }
            }
        }
    }
    eprintln!("E replies {count}, {} red", faults.len());
    assert_eq!(count, 190);
    assert!(faults.is_empty(), "{faults:?}");
}
