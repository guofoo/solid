//! Source guards share one repository walk, comment handling and statement boundaries.

use std::path::{Path, PathBuf};

#[path = "selection_fields.rs"] mod selection_fields;
#[path = "copy_words.rs"] mod copy_words;

pub(crate) fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Every `.rs` file under the repository's root except in `vendor/` (the kernel's own), `docs/`
/// (notes and throw-away probes), `target/` and hidden folders (`.git`, the worktrees). The list
/// is not written out, so a new crate or folder of tests is read without anyone adding it; and
/// each member of the workspace must be among what was read.
pub(crate) fn rust_files() -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                let skipped = name.starts_with('.') || name == "target"
                    || (dir == root && (name == "vendor" || name == "docs"));
                if !skipped { walk(root, &path, found); }
            } else if path.extension().is_some_and(|e| e == "rs") { found.push(path); }
        }
    }
    let root = root();
    let mut files = Vec::new();
    walk(root, root, &mut files);
    files.sort();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let members = manifest.lines().find(|l| l.trim_start().starts_with("members")).expect("the workspace's members");
    for member in members.split('"').skip(1).step_by(2) {
        assert!(files.iter().any(|f| f.starts_with(root.join(member))), "the member {member} was not read");
    }
    files
}

/// `text` with its comments (line, doc and block, nested) turned to spaces, so that code on
/// either side of a comment reads as Rust reads it. Strings, raw strings and character
/// literals are kept as written; line breaks are kept, so line numbers stay.
pub(crate) fn without_comments(text: &str) -> String {
    read(text, true)
}

/// `text` with its comments out and the contents of its strings blanked too (the quotes stay):
/// for a guard that reads code alone.
pub(crate) fn code_alone(text: &str) -> String {
    read(text, false)
}

fn read(text: &str, keep_strings: bool) -> String {
    enum State { Code, Line, Block(u32), Str, Raw(usize) }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut state = State::Code;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
        match state {
            State::Line => {
                if c == '\n' { state = State::Code; }
                out.push(blank(c));
            }
            State::Block(depth) => {
                if c == '*' && next == Some('/') {
                    state = if depth == 1 { State::Code } else { State::Block(depth - 1) };
                    out.push_str("  ");
                    i += 2;
                    continue;
                }
                if c == '/' && next == Some('*') { state = State::Block(depth + 1); out.push_str("  "); i += 2; continue; }
                out.push(blank(c));
            }
            State::Str => {
                let shown = |c: char| if keep_strings || c == '"' { c } else { blank(c) };
                out.push(shown(c));
                if c == '\\' { if let Some(n) = next { out.push(shown(n)); } i += 2; continue; }
                if c == '"' { state = State::Code; }
            }
            State::Raw(hashes) => {
                out.push(if keep_strings || c == '"' { c } else { blank(c) });
                if c == '"' && chars[i + 1..].iter().take(hashes).filter(|&&h| h == '#').count() == hashes {
                    out.extend(&chars[i + 1..i + 1 + hashes]);
                    state = State::Code;
                    i += 1 + hashes;
                    continue;
                }
            }
            State::Code => {
                if c == '/' && next == Some('/') { state = State::Line; out.push_str("  "); i += 2; continue; }
                if c == '/' && next == Some('*') { state = State::Block(1); out.push_str("  "); i += 2; continue; }
                let starts_word = i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
                if c == 'r' && starts_word {
                    let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
                    if chars.get(i + 1 + hashes) == Some(&'"') {
                        out.extend(&chars[i..i + 2 + hashes]);
                        state = State::Raw(hashes);
                        i += 2 + hashes;
                        continue;
                    }
                }
                if c == '\'' {
                    // A character literal ('x', '\n', '"'); a lifetime ('a) has no closing quote.
                    let close = if next == Some('\\') {
                        chars[i + 2..].iter().position(|&q| q == '\'').map(|p| i + 2 + p)
                    } else { (chars.get(i + 2) == Some(&'\'')).then_some(i + 2) };
                    if let Some(close) = close { out.extend(&chars[i..=close]); i = close + 1; continue; }
                }
                if c == '"' { state = State::Str; }
                out.push(c);
            }
        }
        i += 1;
    }
    out
}

/// The statements of `code` (comments already out), each as one line with its lines joined by
/// a space, and the number (from 1) of the line it starts on. A statement ends at a line that
/// ends with `;`, `{` or `}`, or at a blank line.
pub(super) fn statements(code: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut current = String::new();
    let mut start = 0;
    for (index, line) in code.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() { found.push((start, std::mem::take(&mut current))); }
            continue;
        }
        if current.is_empty() { start = index + 1; current.push_str(line); }
        else { current.push(' '); current.push_str(trimmed); }
        if trimmed.ends_with([';', '{', '}']) { found.push((start, std::mem::take(&mut current))); }
    }
    if !current.is_empty() { found.push((start, current)); }
    found
}

#[test]
fn comments_go_and_strings_stay() {
    let text = "let a = m. // first gone\nface_names; /* second /* nested gone */ */ let s = \"// not a comment\";\nlet c = '\"'; let r = r#\"a \" // b\"#;";
    let code = without_comments(text);
    assert_eq!(code.lines().count(), 3);
    assert!(!code.contains("gone"));
    assert!(code.contains("\"// not a comment\"") && code.contains("r#\"a \" // b\"#"));
    let (line, first) = &statements(&code)[0];
    assert_eq!(*line, 1);
    let words: Vec<&str> = first.split_whitespace().collect();
    assert_eq!(&words[..4], ["let", "a", "=", "m."]);
    assert_eq!(words[4], "face_names;");
}

/// The walk reaches the folders of integration tests that an earlier list left out (review I2,
/// finding 20: a literal timeout in `app/tests` let the clocks guard pass).
#[test]
fn the_walk_reads_every_folder_of_tests() {
    let files = rust_files();
    selection_fields::check(root(), &files);
    for folder in ["app/src", "app/tests", "crates/model/tests", "crates/engine/tests", "tools/remote"] {
        assert!(files.iter().any(|f| f.starts_with(root().join(folder))), "{folder} was not read");
    }
    assert!(!files.iter().any(|f| f.starts_with(root().join("vendor")) || f.starts_with(root().join("docs"))));
}

/// Only the exhaustive obstacle match may write a refused support.
/// The tool's initial cue is shared with the picker and has no diagnosis.
#[test]
fn one_place_says_why_a_sketch_support_was_refused() {
    let directory = root().join("app/src");
    let maker = directory.join("finish/support.rs");
    let support = std::fs::read_to_string(&maker).unwrap();
    let start = support.find("pub(crate) fn words(").unwrap();
    let end = start + support[start..].find("\n    }").unwrap();
    let words = &support[start..end];
    assert!(words.contains("match self {") && !words.contains("_ =>"));
    // Every literal used by the match is also forbidden elsewhere, so
    // additions to the obstacle list automatically extend the guard.
    let phrases: Vec<_> = words.split('"').skip(1).step_by(2).filter(|s| s.len() > 10).collect();
    assert!(!phrases.is_empty());
    for file in rust_files().into_iter().filter(|p| p.starts_with(&directory)) {
        let relative = file.strip_prefix(&directory).unwrap();
        if relative.iter().any(|part| part == "tests" || part == "tests.rs")
            || relative.to_string_lossy().ends_with("_tests.rs") { continue; }
        let mut text = std::fs::read_to_string(&file).unwrap();
        if file == maker { text.replace_range(start..end, ""); }
        let code = without_comments(&text);
        if file == maker {
            assert!(!code.contains('"'), "a support diagnosis is written outside Obstacle::words");
        }
        if relative == Path::new("commands/picking.rs") {
            for function in ["fn needs_picks(", "fn accept_sketch_support(", "fn feature_pick_command("] {
                let body = code.split_once(function).unwrap().1.split_once("\n    }").unwrap().0;
                assert!(!body.contains('"'), "{function} must pass the obstacle to the shared writer");
            }
        }
        assert!(!code.contains(concat!("pick a flat face of ", "a part of its own")), "{}", file.display());
        for phrase in &phrases {
            assert!(!code.contains(phrase), "{} repeats {phrase:?}", file.display());
        }
    }
}

/// N-360, A: a typed field has one door, `App::commit_fields`, and every input that reaches it
/// stops when it answers `FieldCommit::Refused`. Every call is in this table, by its file and the
/// function it is in, with what the input does on Refused; a call whose answer is dropped (`let _`
/// or the call as a bare statement), or one not in the table, fails here. The table's rows for
/// these inputs are `edit_gate::tests::doors`.
#[test]
fn every_caller_of_commit_fields_stops_on_refused() {
    const CALLERS: [(&str, &str, &str); 24] = [
        ("app/src/actions.rs", "apply_action_batch", "the batch stops, whole"),
        ("app/src/actions.rs", "property_actions", "Use Points is not started"),
        ("app/src/close_prompt.rs", "request_window_close", "the window stays, no prompt"),
        ("app/src/file_commands.rs", "allow_close", "the close or quit is not allowed"),
        ("app/src/commands.rs", "execute_command", "the command is not run"),
        ("app/src/main.rs", "dismiss_dimension_inspector", "the inspector stays"),
        ("app/src/dimensions/ask.rs", "ask_take", "Tab in the ask's Value or Size field: the text stays in the ask's Value field with the focus and the gate's sentence, and nothing more is done"),
        ("app/src/field_choices.rs", "open_field_choice", "the choices do not open"),
        ("app/src/dimension_edit.rs", "commit", "a test: asserts Taken"),
        ("app/src/dimension_edit.rs", "a_queued_whole_field_replacement_follows_the_pick_and_uses_the_new_field_width", "a test: asserts Taken"),
        ("app/src/dimension_edit.rs", "committing_a_large_dimension_holds_the_old_sketch_and_publishes_one_edit", "a test: asserts Taken"),
        ("app/src/edit_gate/tests.rs", "drive", "a test: the row stops"),
        ("app/src/dimension_edit.rs", "large_outline_and_point_fields_use_the_sketch_worker", "a test: asserts Taken"),
        ("app/src/fields/tests/size.rs", "type_value", "a test: asserts Taken, a refusal of the grid's kind (\"stays ...\") included"),
        ("app/src/fields/tests/size.rs", "retyping_corners_preserves_slots_and_refuses_to_discard_a_held_edge", "a test: asserts Taken"),
        ("app/src/fields/tests/size.rs", "a_miss_smaller_than_a_micron_still_matters_at_the_fields_precision", "a test: asserts Taken"),
        ("app/src/fields/tests/size/tools.rs", "enter", "a test: asserts Taken for each Return in the tool grid"),
        ("app/src/fields/tests/size.rs", "enter", "a test: the row fails on Refused after the answer"),
        ("app/src/finish/tests.rs", "hole_fields_move_the_stored_pick_on_its_face_and_refuse_a_point_outside", "a test: asserts not Refused"),
        ("app/src/finish/tests.rs", "a_hole_command_retires_the_previous_panel_before_another_keystroke", "a test: asserts not Refused"),
        ("app/src/finish/tests.rs", "hole_offsets_have_no_editable_field_until_the_source_face_is_available", "a test: asserts not Refused"),
        ("app/src/finish/tests.rs", "use_pick_after_hole_coordinates_arrive_reports_the_chosen_face_in_one_undo", "a test: asserts Nothing"),
        ("app/src/finish/tests.rs", "reading_a_moved_sketch_plane_and_flushing_fields_never_commits_the_workers_placement", "a test: asserts not Refused"),
        ("app/src/finish/tests.rs", "typing_both_hole_coordinates_can_cross_a_void_in_either_order_with_one_undo", "a test: asserts not Refused"),
    ];
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    for path in rust_files() {
        let file = path.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/");
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        if !code.contains("commit_fields(") { continue; }
        let lines: Vec<&str> = code.lines().collect();
        for (line, statement) in statements(&code) {
            if !statement.contains("commit_fields(") || statement.contains("fn commit_fields(") { continue; }
            let within = lines[..line].iter().rev().find_map(|l| {
                let at = l.find("fn ")?;
                let before = &l[..at];
                (before.trim().is_empty() || before.trim_end().ends_with(')') || before.trim().starts_with("pub")).then_some(())?;
                Some(l[at + 3..].split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap().to_string())
            }).unwrap_or_default();
            let call = statement.trim_start();
            let dropped = call.starts_with("let _") || call.starts_with("self.commit_fields(") || call.starts_with("app.commit_fields(");
            let answered = statement.contains("FieldCommit::") || statement.contains("match ");
            if dropped || !answered { wrong.push(format!("{file}:{line} in {within}: the answer is dropped: {}", call.trim())); }
            if !CALLERS.iter().any(|(f, w, _)| *f == file && *w == within) { wrong.push(format!("{file}:{line}: {within} calls commit_fields and is not in the table")); }
            found.push((file.clone(), within));
        }
    }
    for (file, within, _) in CALLERS {
        if !found.iter().any(|(f, w)| f == file && w == within) { wrong.push(format!("{file}: {within} is in the table and calls no commit_fields")); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// N-366: one door, by the guard. Every place outside the tests that applies a field's exit (a
/// call of `start_field_edit`, `enter_field`, `finish_displayed` or `hold_field_exits`) is in this
/// table, by its file and function, as one of three: the door itself (`commit_fields`); reached
/// only behind the door (the caller that asked it is named); or a route of its own, which asks the
/// door's verdict (`refuse_field_in_hand`, `refuse_typed_exit`, `refuse_field_entry`) before its
/// first such call. An applier not in the table, or an own route that does not ask first, fails
/// here. The own routes' rows are `edit_gate::tests::doors` (Save, Save with a tool in hand, a
/// dialog's answer, a feature's reply, a held exit).
#[test]
fn every_place_that_applies_a_fields_exit_is_the_door_behind_it_or_asks_it_first() {
    #[derive(PartialEq)]
    enum Kind { Door, Behind, Own }
    const APPLIES: [&str; 4] = ["start_field_edit(", "enter_field(", "finish_displayed(", "hold_field_exits("];
    const ASKS: [&str; 3] = ["refuse_field_in_hand(", "refuse_typed_exit(", "refuse_field_entry("];
    let table: [(&str, &str, Kind, &str); 7] = [
        ("app/src/commands.rs", "commit_fields", Kind::Door, "the door: each typed exit asked at `refuse_field`; held exits at `hold_field_exits`"),
        ("app/src/panel_text.rs", "start_field_edit", Kind::Behind, "its every caller is a row of this table, each asked before it"),
        ("app/src/save_hand.rs", "enter_save_field", Kind::Behind, "`dispatch_command`'s Save (a key, a menu, the button) asks `refuse_field_in_hand` before `save_in_hand`, its one caller"),
        ("app/src/field_choices.rs", "choose_field_value", Kind::Behind, "`open_field_choice` asks `commit_fields` about a draft already typed before the choices open. A sketch's Measure as (`AxisMeasure`) and Measure to (`RoundMeasure`) have choices: the choice made is a new Return, which `finish_displayed`'s own check (N-323) holds while the edges are checked, writing nothing and saying the check"),
        ("app/src/replies.rs", "commit_reply_field", Kind::Own, "Save (`write_document`), a file dialog's answer, a feature's reply (`ready_for_reply`)"),
        ("app/src/deferred_input.rs", "apply_deferred_field", Kind::Own, "a held exit replayed: refused, its text goes back into the field"),
        ("app/src/deferred_input.rs", "defer_action_batch", Kind::Own, "a batch held while input is held: refused whole, as `apply_action_batch` refuses it"),
    ];
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    let mut holds = false;
    for path in rust_files() {
        let file = path.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/");
        let name = path.file_name().unwrap().to_string_lossy();
        if file.contains("/tests/") || name == "tests.rs" || name.ends_with("_tests.rs") { continue; }
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        if !APPLIES.iter().any(|a| code.contains(a)) { continue; }
        let lines: Vec<&str> = code.lines().collect();
        for (line, statement) in statements(&code) {
            let Some(call) = APPLIES.iter().find(|a| statement.contains(**a)) else { continue };
            if statement.contains(&format!("fn {call}")) { continue; }
            let (start, within) = lines[..line].iter().enumerate().rev().find_map(|(at_line, l)| {
                let at = l.find("fn ")?;
                let before = &l[..at];
                (before.trim().is_empty() || before.trim_end().ends_with(')') || before.trim().starts_with("pub")).then_some(())?;
                Some((at_line, l[at + 3..].split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap().to_string()))
            }).unwrap_or_default();
            let Some((_, _, kind, _)) = table.iter().find(|(f, w, ..)| *f == file && *w == within) else {
                wrong.push(format!("{file}:{line}: {within} applies a field's exit ({call}) and is not in the table"));
                continue;
            };
            let before = lines[start..line - 1].join(" ");
            if *kind == Kind::Own && !ASKS.iter().any(|a| before.contains(a)) {
                wrong.push(format!("{file}:{line}: {within} is its own route and applies a field's exit ({call}) before it asks the door's verdict"));
            }
            if *kind == Kind::Door && *call != "hold_field_exits(" && !before.contains("refuse_field(") {
                wrong.push(format!("{file}:{line}: the door applies an exit ({call}) before the gate"));
            }
            if *call == "hold_field_exits(" { holds = true; }
            found.push((file.clone(), within));
        }
    }
    // The door's held branch and the held routes go through `hold_field_exits`, which asks the
    // gate for each typed exit before it holds one.
    let deferred = code_alone(&std::fs::read_to_string(root().join("app/src/deferred_input.rs")).unwrap());
    let body = deferred.split("fn hold_field_exits(").nth(1).and_then(|b| b.split("
    }
").next()).unwrap_or_default();
    if holds && !(body.contains("refuse_typed_exit(") && body.find("refuse_typed_exit(") < body.find("hold_input(")) {
        wrong.push("hold_field_exits holds an exit before it asks the gate".into());
    }
    for (file, within, ..) in table {
        if !found.iter().any(|(f, w)| f == file && w == within) { wrong.push(format!("{file}: {within} is in the table and applies no field's exit")); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_window_leaves_finger_state_to_makepad() {
    let mut bad = Vec::new();
    for path in rust_files().into_iter().filter(|p| p.starts_with(root().join("app"))) {
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let compact: String = code.split_whitespace().collect();
        // Build replies may ask whether Makepad has a capture. Leave
        // the state itself and the end of each touch to Makepad.
        let rest = compact.replace("cx.fingers.any_areas_captured()", "");
        if [".fingers", "CxFingers", "process_touch_update_end"].iter().any(|name| rest.contains(name)) {
            bad.push(path);
        }
    }
    assert!(bad.is_empty(), "only cx.fingers.any_areas_captured() is allowed in the app, check {bad:?}");
}

#[test]
fn the_ask_filter_precedes_the_solve_queue_and_never_enqueues_input() {
    let source = |file: &str| {
        code_alone(&std::fs::read_to_string(root().join("app/src").join(file)).unwrap())
            .split_whitespace().collect::<String>()
    };
    let window = source("main.rs");
    let filter = source("ask_input.rs");
    let queue = source("deferred_input.rs");
    assert!(window.find("self.filter_ask_input(").unwrap() < window.find("self.hold_window_event(").unwrap());
    assert!(!filter.contains("hold_input(") && !filter.contains("deferred_input"));
    // A new route into the ordinary solve queue needs an explicit
    // decision at the ask boundary. Close and focus notifications stay live.
    let body = queue.split_once("fnhold_window_event(").unwrap().1
        .split_once("fnhold_for_field_keys(").unwrap().0;
    for event in body.split("Event::").skip(1) {
        let kind = event.split('(').next().unwrap();
        if matches!(kind, "WindowCloseRequested" | "QuitRequested" | "KeyFocus") { continue; }
        assert!(filter.contains(&format!("Event::{kind}(")), "unclassified solve input {kind}");
    }
}

/// N-633: a text field is given the keys in one place (`field_keys.rs`), which gives them where
/// the field is drawn and holds the keys until it is. No other code of the app's sets a field's
/// key focus: the focus goes elsewhere only to the view, to the two bars' buttons that take it as
/// they are shown, or back to an area the window held for its turn (`deferred_input.rs`).
#[test]
fn a_field_takes_the_keys_in_one_place() {
    // An item under `#[cfg(test)]` (a test module, a test) is a test's, not the window's.
    fn without_tests(code: &str) -> String {
        let mut out = String::new();
        let mut rest = code;
        while let Some(at) = rest.find("#[cfg(test)]") {
            out.push_str(&rest[..at]);
            let item = &rest[at..];
            let brace = item.find('{');
            let semi = item.find(';');
            let end = match (brace, semi) {
                (Some(b), Some(s)) if s < b => s + 1,
                (Some(b), _) => {
                    let mut depth = 0;
                    let mut end = item.len();
                    for (i, c) in item[b..].char_indices() {
                        if c == '{' { depth += 1; }
                        if c == '}' { depth -= 1; if depth == 0 { end = b + i + 1; break; } }
                    }
                    end
                }
                (None, Some(s)) => s + 1,
                (None, None) => item.len(),
            };
            rest = &item[end..];
        }
        out.push_str(rest);
        out
    }
    let allowed = [
        "widget(cx,ids!(viewport)).set_key_focus(cx)",
        "button(cx,ids!(close_cancel)).set_key_focus(cx)",
        "button(cx,ids!(cancel_open)).set_key_focus(cx)",
    ];
    let app = root().join("app/src");
    let mut wrong = Vec::new();
    for path in rust_files().into_iter().filter(|p| p.starts_with(&app)) {
        let local = path.strip_prefix(&app).unwrap().to_string_lossy().into_owned();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if local.starts_with("tests") || local.contains("/tests/") || name == "tests.rs"
            || name.ends_with("_tests.rs") || name.ends_with("_table.rs") || local == "field_keys.rs" {
            continue;
        }
        let compact: String = without_tests(&code_alone(&std::fs::read_to_string(&path).unwrap()))
            .split_whitespace().collect();
        let mut rest = compact.clone();
        for form in allowed { rest = rest.replace(form, ""); }
        if local == "deferred_input.rs" { rest = rest.replace("cx.set_key_focus(area)", ""); }
        for call in ["set_key_focus(", "set_key_focus_from_user(", "take_key_focus", "restore_key_focus("] {
            if rest.contains(call) { wrong.push(format!("{local}: {call} (give_field_keys gives a field the keys)")); }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

pub(crate) mod senders;

#[test]
fn one_place_hands_events_to_the_widgets() {
    let mut sites = Vec::new();
    for path in rust_files().into_iter().filter(|p| p.starts_with(root().join("app/src"))) {
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let compact = code.split_whitespace().collect::<String>();
        for (at, _) in compact.match_indices("ui.handle_event(") {
            let function = compact[..at].rsplit_once("fn").unwrap().1.split('(').next().unwrap();
            sites.push((path.strip_prefix(root()).unwrap().to_owned(), function.to_owned()));
        }
    }
    assert_eq!(sites, [(PathBuf::from("app/src/panel_text.rs"), "dispatch_panel_event".to_owned())]);
}

/// Law U (fieldundo1, N-457): a field enters the panel's texts in one place,
/// `publish_panel_text`, where a field given to another binding starts with an empty history;
/// the door opens the visits of those fields alone. A second place that put a field there
/// would hold a field whose history nobody emptied.
#[test]
fn one_place_puts_a_field_in_the_panels_texts() {
    let mut sites = Vec::new();
    for path in rust_files().into_iter().filter(|p| p.starts_with(root().join("app/src"))) {
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let compact = code.split_whitespace().collect::<String>();
        for call in ["texts.insert(", "texts.entry(", "texts.extend("] {
            for (at, _) in compact.match_indices(call) {
                let function = compact[..at].rsplit_once("fn").unwrap().1.split('(').next().unwrap();
                sites.push((path.strip_prefix(root()).unwrap().to_owned(), function.to_owned()));
            }
        }
    }
    assert_eq!(sites, [(PathBuf::from("app/src/panel_text.rs"), "publish_panel_text".to_owned())]);
}

/// Law U (g), N-468: every text field the window declares is under the door's law, either
/// published with a binding (so the texts hold it, `show_field` or `publish_panel_text` with a
/// binding other than `None`) or named in `panel_text::UNHELD`. The list of declared fields is
/// made again from the sources: a template `let T = TextInput`, and every `name := TextInput`
/// or `name := T` in the app's code, tests left out. A field is published when its id is
/// written in a function of the app's code (or in a constant that function names) that calls
/// `show_field` or gives `publish_panel_text` a binding. A name in the list that the window
/// does not declare is a stale entry and fails as well.
#[test]
fn every_text_field_is_published_or_in_the_door_list() {
    fn word(text: &str) -> &str {
        let end = text.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(text.len());
        &text[..end]
    }
    // Each file of the app's code with its comments and strings out and its spaces closed up
    // except between two words ("pub fn show_field(", "let Field=TextInput{").
    let mut sources = Vec::new();
    for path in rust_files().into_iter().filter(|p| p.starts_with(root().join("app/src"))) {
        let relative = path.strip_prefix(root()).unwrap().to_string_lossy().into_owned();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if relative.contains("/tests/") || name == "tests.rs" || name.ends_with("_tests.rs") { continue; }
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let mut closed = String::new();
        for piece in code.split_whitespace() {
            let joins = closed.ends_with(|c: char| c.is_alphanumeric() || c == '_')
                && piece.starts_with(|c: char| c.is_alphanumeric() || c == '_');
            if joins { closed.push(' '); }
            closed.push_str(piece);
        }
        // A test module written in the file (`#[cfg(test)] mod tests { .. }`) is left out.
        while let Some(at) = closed.find("#[cfg(test)]mod ") {
            let Some(open) = closed[at..].find(['{', ';']).map(|i| at + i) else { break };
            let mut end = open + 1;
            if closed[open..].starts_with('{') {
                let mut depth = 0;
                for (i, c) in closed[open..].char_indices() {
                    if c == '{' { depth += 1; }
                    if c == '}' { depth -= 1; if depth == 0 { end = open + i + 1; break; } }
                }
            }
            closed.replace_range(at..end, "");
        }
        sources.push((relative, closed));
    }
    let at_word = |code: &str, at: usize| at == 0 || !code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
    // The templates, then the declarations.
    let mut kinds = vec!["TextInput".to_owned()];
    for (_, code) in &sources {
        for (at, _) in code.match_indices("let ") {
            let name = word(&code[at + 4..]);
            if at_word(code, at) && !name.is_empty() && code[at + 4 + name.len()..].starts_with("=TextInput") {
                kinds.push(name.to_owned());
            }
        }
    }
    let mut declared = Vec::new();
    for (file, code) in &sources {
        for (at, _) in code.match_indices(":=") {
            let kind = word(&code[at + 2..]);
            if !kinds.iter().any(|k| k == kind) || !code[at + 2 + kind.len()..].starts_with('{') { continue; }
            let before = &code[..at];
            let start = before.rfind(|c: char| !(c.is_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
            declared.push((before[start..].to_owned(), file.clone()));
        }
    }
    assert!(declared.len() > 20, "the declared text fields were not found: {declared:?}");
    // The functions and the constants of the app's code, by name, with their bodies.
    let mut bodies: Vec<(String, String)> = Vec::new();
    for (_, code) in &sources {
        for opener in ["fn ", "const "] {
            for (at, _) in code.match_indices(opener) {
                let name = word(&code[at + opener.len()..]);
                if !at_word(code, at) || name.is_empty() { continue; }
                let rest = &code[at..];
                let Some(open) = rest.find(if opener == "fn " { '{' } else { '=' }) else { continue };
                let (mut depth, mut end) = (0i32, rest.len());
                for (i, c) in rest[open..].char_indices() {
                    match c {
                        '{' | '[' | '(' => depth += 1,
                        '}' | ']' | ')' => depth -= 1,
                        ';' if opener == "const " && depth == 0 => { end = open + i; break; }
                        _ => {}
                    }
                    if opener == "fn " && depth == 0 && c == '}' { end = open + i + 1; break; }
                }
                bodies.push((name.to_owned(), rest[..end].to_owned()));
            }
        }
    }
    let publishes = |body: &str| -> bool {
        body.contains(".show_field(") || body.match_indices("publish_panel_text(").any(|(at, _)| {
            let args = &body[at + "publish_panel_text(".len()..];
            let (mut depth, mut commas) = (0, 0);
            for (i, c) in args.char_indices() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' if depth == 0 => return false,
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        commas += 1;
                        if commas == 2 { return !args[i + 1..].starts_with("None,") && !args[i + 1..].starts_with("None)"); }
                    }
                    _ => {}
                }
            }
            false
        })
    };
    let publishing: Vec<&String> = bodies.iter()
        .filter(|(name, body)| name != "show_field" && name != "publish_panel_text" && body.starts_with("fn ") && publishes(body))
        .map(|(_, body)| body).collect();
    let names = |body: &str, field: &str| ["ids!(", "id!(", "live_id!("].iter().any(|m| body.contains(&format!("{m}{field})")));
    let unheld = crate::panel_text::UNHELD;
    let id = makepad_widgets::LiveId::from_str;
    let mut wrong = Vec::new();
    for (field, file) in &declared {
        let direct = publishing.iter().any(|body| names(body, field));
        let by_constant = bodies.iter().filter(|(_, b)| b.starts_with("const ") && names(b, field))
            .any(|(constant, _)| publishing.iter().any(|body| body.contains(constant.as_str())));
        if !(direct || by_constant || unheld.contains(&id(field))) {
            wrong.push(format!("{file}: {field} is neither published with a binding nor in panel_text::UNHELD"));
        }
    }
    for (i, key) in unheld.iter().enumerate() {
        if !declared.iter().any(|(field, _)| id(field) == *key) {
            wrong.push(format!("panel_text::UNHELD's entry {i} names a field the window does not declare"));
        }
    }
    eprintln!("LAW-U-G guard: {} declared text fields, {} in the door's list", declared.len(), unheld.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Follow external module declarations, including paths back into a
/// test directory. Neither a directory nor a filename proves test use.
/// Unknown configurations count as possible production declarations.
#[derive(Default)]
struct ModuleUses(std::collections::HashMap<PathBuf, Vec<(PathBuf, bool)>>);

impl ModuleUses {
    fn read(&mut self, path: &Path, source: &str) {
        let parent = path.parent().unwrap();
        let mut dir = match path.file_stem().and_then(|s| s.to_str()) {
            Some("main" | "lib" | "mod") => parent.to_owned(),
            _ => path.with_extension(""),
        };
        // The two views have the same character positions. Find declarations
        // outside literals, then read just the path attribute with strings.
        let code = code_alone(source);
        let raw = without_comments(source);
        let mut offset = 0;
        let mut depth = 0usize;
        let mut inline = Vec::new();
        for part in code.split_inclusive([';', '{', '}']) {
            let start = offset;
            offset += part.chars().count();
            if part.ends_with('}') {
                if inline.last().is_some_and(|&(level, _)| level == depth) {
                    inline.pop();
                    dir.pop();
                }
                depth = depth.saturating_sub(1);
                continue;
            }
            if part.ends_with('{') { depth += 1; }
            if !part.contains("mod") { continue; }
            let mut words = part.split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|word| !word.is_empty()).rev();
            let Some(name) = words.next() else { continue };
            if words.next() != Some("mod") { continue; }
            let attributes: String = part.split_whitespace().collect();
            let test = attributes.contains("#[cfg(test)]") || inline.last().is_some_and(|&(_, test)| test);
            if part.ends_with('{') {
                inline.push((depth, test));
                dir.push(name);
                continue;
            }
            let mut record = |target: PathBuf| {
                let mut file = PathBuf::new();
                for segment in target.components() {
                    if segment == std::path::Component::ParentDir { file.pop(); }
                    else { file.push(segment); }
                }
                self.0.entry(file).or_default().push((path.to_owned(), test));
            };
            if attributes.contains("#[path=") {
                let declaration: String = raw.chars().skip(start).take(offset - start).collect();
                let target = declaration.split_once("path").unwrap().1.split('"').nth(1).unwrap();
                record(if inline.is_empty() { parent } else { &dir }.join(target));
            } else {
                record(dir.join(name).with_extension("rs"));
                record(dir.join(name).join("mod.rs"));
            }
        }
    }

    fn tests(&self) -> std::collections::HashSet<PathBuf> {
        let mut tests = std::collections::HashSet::new();
        loop {
            let before = tests.len();
            for (file, uses) in &self.0 {
                if uses.iter().all(|(parent, test)| *test || tests.contains(parent)) {
                    tests.insert(file.clone());
                }
            }
            if tests.len() == before { return tests; }
        }
    }
}

/// Files under `files` that are declared only behind `#[cfg(test)]`.
pub(crate) fn test_only_modules(files: &[PathBuf]) -> std::collections::HashSet<PathBuf> {
    let mut modules = ModuleUses::default();
    for path in files {
        if let Ok(source) = std::fs::read_to_string(path) {
            modules.read(path, &source);
        }
    }
    modules.tests()
}

#[test]
fn production_declarations_override_test_modules() {
    let mut uses = ModuleUses::default();
    uses.read(Path::new("main.rs"), r#"
        #[cfg(test)] mod both;
        #[cfg(not(test))]mod both;
        #[cfg(test)] mod tests;
        #[path = "tests/child.rs"]mod shipped;
    "#);
    uses.read(Path::new("tests.rs"), "mod child; mod private;");
    let tests = uses.tests();
    assert!(tests.contains(Path::new("tests/private.rs")));
    assert!(!tests.contains(Path::new("both.rs")));
    assert!(!tests.contains(Path::new("tests/child.rs")));
}

const FIELD_READERS: &[(&str, &str, &str)] = &[
    ("app/src/commands/picking.rs", "feature_pick_actions", "routes Return and the buttons to apply_feature_pick_with_axis, which answers"),
    ("app/src/commands/picking.rs", "feature_pick_answer", "returns the outcome for apply_feature_pick_with_axis, or defers before reading"),
    ("app/src/sketch_copies/panel.rs", "second_direction", "a reading for pattern_fields_answer, whose caller apply_pattern_fields answers"),
    ("app/src/sketch_copies/panel.rs", "pattern_fields_answer", "returns the answer that apply_pattern_fields gives"),
    ("app/src/sketch_copies/panel.rs", "sketch_pattern_actions", "routes Apply and Return to apply_pattern_fields; the gate answers its own refusal"),
    ("app/src/sketch_copies/panel.rs", "open_sketch_copy", "called by sketch_command_result or while opening a pattern. sketch_command answers for Size"),
    ("app/src/sketch_copies/panel.rs", "sync_pattern_fields", "gives the row's fields the pattern's settings"),
    ("app/src/edit_gate.rs", "key_input", "the gate asks whether a size is typed; refuse_unchecked_edit answers"),
    ("app/src/sketch_ui.rs", "sketch_key", "Return from anywhere hands the size to size_returned, which answers"),
    ("app/src/sketch_ui.rs", "size_action", "routes Return to size_returned, pick_exit or sketch_command. The gate answers before dispatch"),
    ("app/src/sketch_ui.rs", "drawing_cue", "the cue shows what the size makes next; it applies nothing"),
    ("app/src/sketch_ui.rs", "sketch_command_result", "returns the Size outcome for sketch_command, including when the command is waiting for a pick"),
    ("app/src/field_choices.rs", "open_copy_directions", "the Direction menu reads the field to mark the shown choice"),
    ("app/src/save_hand.rs", "sketch_omission", "Save asks whether the bar holds a size"),
    ("app/src/commands.rs", "commit_fields", "the panel's door: Size's Return is the open ask's exit, taken as its Value field's (law B); the ask's end empties Size (end_ask)"),
    ("app/src/dimensions/ask.rs", "open_ask", "the ask takes a standing Size as its draft (law B); its end empties Size, and set_text empties Size's history"),
    ("app/src/dimensions/ask.rs", "ask_exit", "law B's one text: Size mirrors Value and Value mirrors Size by set_text, which empties the mirror's history; the exit is the panel door's"),
    ("app/src/dimensions/ask.rs", "clear_size", "clears a nonempty Size at the end of the ask"),
];

fn named_reader(file: &str, function: &str) -> bool {
    FIELD_READERS.iter().any(|&(path, name, _)| path == file && name == function)
}

#[test]
fn a_reader_exemption_is_local_to_its_file() {
    assert!(named_reader("app/src/dimensions/ask.rs", "clear_size"));
    assert!(!named_reader("app/src/another.rs", "clear_size"));
}

/// Law U (e) and (b) in the fields of `panel_text::UNHELD` (N-457, fieldundo1 round 4): a form's exit
/// answers for its fields' text through `answer_fields` (took, refused, nothing to change), so
/// that a refused draft keeps its visit wherever the focus went. A new refusing exit must not be
/// forgettable: every function of the app's code that reads the text of one of these fields
/// (`.text()` or `.returned(` beside the field's id) answers in its body, or is named below with
/// what it does instead. This text check cannot follow an alias of a field id
/// or prove every return path. For exits returning Answer, the compiler also
/// requires an outcome at every early return, even for an aliased field.
#[test]
fn every_exit_of_a_field_outside_the_panel_answers_for_its_text() {
    let unheld = ["sketch_size", "feature_pick_value", "feature_pick_count", "conflict_name", "copy_count",
        "copy_spacing", "copy_direction", "copy_second_count", "copy_second_spacing"];
    // The door's list is these and the placement of an attached sketch, which no form applies
    // (disabled): a field added to the list is added here too.
    let placement = ["pos_x", "pos_y", "pos_z", "rot_x", "rot_y", "rot_z"];
    let mut listed: Vec<_> = unheld.iter().chain(&placement).map(|f| makepad_widgets::LiveId::from_str(f)).collect();
    let mut door: Vec<_> = crate::panel_text::UNHELD.to_vec();
    listed.sort();
    door.sort();
    assert_eq!(listed, door, "the fields read here are the door's list but the placement");
    let mut readers = Vec::new();
    let files: Vec<_> = rust_files().into_iter().filter(|p| p.starts_with(root().join("app/src"))).collect();
    let mut modules = ModuleUses::default();
    for path in &files {
        modules.read(path, &std::fs::read_to_string(path).unwrap());
    }
    let test_only = modules.tests();
    for path in files {
        if test_only.contains(&path) { continue; }
        let relative = path.strip_prefix(root()).unwrap().to_string_lossy().into_owned();
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let mut compact = code.split_whitespace().collect::<Vec<_>>().join(" ");
        // A test module written in the file is left out.
        while let Some(at) = compact.find("#[cfg(test)] mod ") {
            let Some(open) = compact[at..].find(['{', ';']).map(|i| at + i) else { break };
            let mut end = open + 1;
            if compact[open..].starts_with('{') {
                let mut depth = 0;
                for (i, c) in compact[open..].char_indices() {
                    if c == '{' { depth += 1; }
                    if c == '}' { depth -= 1; if depth == 0 { end = open + i + 1; break; } }
                }
            }
            compact.replace_range(at..end, "");
        }
        // Each function's body, from its `fn` to the brace that closes it.
        for (at, _) in compact.match_indices("fn ") {
            if at > 0 && compact[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') { continue; }
            let rest = &compact[at + 3..];
            let fname: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let Some(open) = rest.find('{') else { continue };
            if rest[..open].contains(';') { continue; }
            let mut depth = 0;
            let mut end = rest.len();
            for (i, c) in rest[open..].char_indices() {
                if c == '{' { depth += 1; }
                if c == '}' { depth -= 1; if depth == 0 { end = open + i + 1; break; } }
            }
            let body = &rest[open..end];
            let names_field = unheld.iter().any(|f| body.contains(&format!("ids!({f})")) || body.contains(&format!("live_id!({f})")));
            let reads = body.contains(".text()") || body.contains(".returned(");
            // A function within another is read with it; the outer one is judged.
            if names_field && reads && !body.contains("answer_fields(") {
                readers.push((relative.clone(), fname));
            }
        }
    }
    let unknown: Vec<_> = readers.iter().filter(|(file, f)| !named_reader(file, f)).collect();
    assert!(unknown.is_empty(), "these read the text of a field outside the panel and neither answer through answer_fields nor are named: {unknown:?}");
    let stale: Vec<_> = FIELD_READERS.iter().filter(|(p, n, _)| !readers.iter().any(|(file, f)| file == p && f == n)).collect();
    assert!(stale.is_empty(), "named here but no longer a reader that does not answer: {stale:?}");
}

/// N-382. One private maker, called on creation, by the checked transition
/// and by the single fixture constructor. A second literal anywhere fails.
#[test]
fn only_checked_entry_makes_an_editor() {
    let mut makers = Vec::new();
    let mut calls = Vec::new();
    for path in rust_files().into_iter().filter(|p| p.starts_with(root().join("app/src"))) {
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        for (at, _) in code.match_indices("Editor{") {
            if !code[..at].ends_with("struct") && !code[..at].ends_with("impl") && !code[..at].ends_with("->crate::features::") {
                makers.push(path.clone());
            }
        }
        calls.extend(code.match_indices(".make_editor(").map(|_| path.clone()));
    }
    let file = root().join("app/src/editor_entry.rs");
    assert_eq!(makers, [file.clone()]);
    assert_eq!(calls, vec![file.clone(); 3]);
    let source = std::fs::read_to_string(file).unwrap();
    let compact: String = code_alone(&source).chars().filter(|c| !c.is_whitespace()).collect();
    assert!(compact.contains("#[cfg(test)]pub(super)fnenter_editor("));
    assert!(compact.contains("}fnmake_editor(&mutself,checked:Checked,"));
    assert!(!compact.contains("pub(super)fnmake_editor("));
}

/// N-403 tripwire, not a Rust parser. The tree reads Makepad's two counts
/// only here and passes both through second_on. The other occurrences
/// supply synthetic counts, or count and consume presses in the view.
#[test]
fn every_reader_of_a_tap_count_is_known() {
    let mut readers = Vec::new();
    let src = root().join("app/src");
    let viewport = root().join("crates/viewport/src");
    for path in rust_files().into_iter().filter(|p| p.starts_with(&src) || p.starts_with(&viewport)) {
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        let hits = code
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|word| {
                matches!(*word, "tap_count" | "taps" | "last_press_second" | "second_on" | "name_press_count"
                    | "last_press" | "double_press" | "count_press")
            })
            .count();
        if hits > 0 {
            readers.push((path.strip_prefix(root()).unwrap().to_owned(), hits));
        }
    }
    assert_eq!(
        readers,
        [
            ("app/src/actions.rs", 5),
            ("app/src/dimensions/ask_table.rs", 1), // Win::click asks the viewport test helper.
            ("app/src/edit_gate/tests/entries.rs", 3),
            ("app/src/editor_entry/tests/transition.rs", 1),
            ("app/src/editor_entry/tests.rs", 6),
            ("app/src/editor_entry.rs", 1),
            ("app/src/object_list/rows.rs", 1),
            ("app/src/object_list.rs", 1),
            ("app/src/refresh/tests/bar_answers/finish.rs", 1),
            ("app/src/refresh/tests/bar_answers.rs", 3),
            ("crates/viewport/src/view/drag.rs", 31),
            ("crates/viewport/src/view/events.rs", 2),
            ("crates/viewport/src/view/parts/tests.rs", 3),
            ("crates/viewport/src/view/reference.rs", 5),
            ("crates/viewport/src/view/sketch/tests.rs", 1),
            ("crates/viewport/src/view/sketch.rs", 4),
            ("crates/viewport/src/view/state.rs", 3),
        ]
        .map(|(name, count)| (PathBuf::from(name), count))
    );
}

/// N-446 (`shellexact1`): `set_promote_loft_planes` flips a process-wide switch in the facade, so
/// it may only be called from its own integration test file, behind a lock that restores it on
/// drop (panic included). Never from production code or any other test.
#[test]
fn set_promote_loft_planes_stays_inside_its_locked_test_guard() {
    const ALLOWED: &str = "crates/engine/tests/shellexact1.rs";
    const SELF: &str = "app/src/tests/sources.rs";
    let mut wrong = Vec::new();
    let mut saw_allowed = false;
    for path in rust_files() {
        let file = path.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/");
        if file == SELF { continue; }
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        if !code.contains("set_promote_loft_planes") { continue; }
        if file != ALLOWED {
            wrong.push(format!("{file}: calls or mentions set_promote_loft_planes outside {ALLOWED}"));
            continue;
        }
        saw_allowed = true;
        // Every call in ALLOWED must live inside PromoteGuard::set (which locks PROMOTE_LOCK) or
        // PromoteGuard's Drop impl (which restores the previous value).
        let lines: Vec<&str> = code.lines().collect();
        let mut in_set = false;
        let mut in_drop = false;
        for (line, statement) in statements(&code) {
            if !statement.contains("set_promote_loft_planes(") { continue; }
            let within = lines[..line].iter().rev().find_map(|l| {
                let at = l.find("fn ")?;
                Some(l[at + 3..].split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap().to_string())
            }).unwrap_or_default();
            match within.as_str() {
                "set" => in_set = true,
                "drop" => in_drop = true,
                other => wrong.push(format!("{file}:{line}: set_promote_loft_planes called directly in {other}, outside PromoteGuard")),
            }
        }
        if !in_set || !in_drop || !code.contains("PROMOTE_LOCK") || !code.contains("impl Drop for PromoteGuard") {
            wrong.push(format!("{file}: PromoteGuard must hold PROMOTE_LOCK and restore set_promote_loft_planes in Drop"));
        }
    }
    if !saw_allowed {
        wrong.push(format!("{ALLOWED}: expected PromoteGuard calling set_promote_loft_planes"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// N-656, law D: a refusal keeps the keys in the field it refuses. The forms answer for their
/// fields' text through `answer_fields` (`every_exit_of_a_field_outside_the_panel_answers_for_its_text`
/// holds that every exit of such a field does), and a refusal there gives the field the keys back;
/// the edit gate's refusal of a field gives them back itself (`refuse_field`). Every function of
/// the window that says `Answer::Refused` answers through `answer_fields` or hands its answer to a
/// caller that does (its signature returns an `Answer`), and only the door marks a text refused.
#[test]
fn a_refusal_keeps_the_keys_in_its_field() {
    let app = root().join("app/src");
    let bodies = |file: &str| -> Vec<(String, String, String)> {
        let code: String = code_alone(&std::fs::read_to_string(app.join(file)).unwrap()).split_whitespace().collect::<Vec<_>>().join(" ");
        let mut out = vec![];
        for (at, _) in code.match_indices("fn ") {
            if at > 0 && code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') { continue; }
            let rest = &code[at + 3..];
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let Some(open) = rest.find('{') else { continue };
            if rest[..open].contains(';') { continue; }
            let mut depth = 0;
            let mut end = rest.len();
            for (i, c) in rest[open..].char_indices() {
                if c == '{' { depth += 1; }
                if c == '}' { depth -= 1; if depth == 0 { end = open + i + 1; break; } }
            }
            out.push((name, rest[..open].to_owned(), rest[open..end].to_owned()));
        }
        out
    };
    let body_of = |file: &str, name: &str| bodies(file).into_iter().find(|(n, _, _)| n == name).map(|(_, _, b)| b)
        .unwrap_or_else(|| panic!("{file} has no fn {name}"));
    assert!(body_of("panel_text.rs", "answer_fields").contains("give_field_keys("), "answer_fields gives a refused field the keys back");
    assert!(body_of("edit_gate.rs", "refuse_field").contains("give_field_keys("), "the gate's refusal of a field gives it the keys back");
    let mut wrong = vec![];
    for path in rust_files().into_iter().filter(|p| p.starts_with(&app)) {
        let local = path.strip_prefix(&app).unwrap().to_string_lossy().into_owned();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if local.starts_with("tests") || local.contains("/tests/") || name == "tests.rs"
            || name.ends_with("_tests.rs") || name.ends_with("_table.rs") {
            continue;
        }
        let code = code_alone(&std::fs::read_to_string(&path).unwrap());
        if local != "panel_text.rs" && code.split_whitespace().collect::<String>().contains("refused.borrow_mut().insert(") {
            wrong.push(format!("{local}: marks a text refused outside the door"));
        }
        // `Answer::Refused` itself, not another type's `Refused` (the edges' `ClickAnswer`).
        let refuses = |text: &str| text.match_indices("Answer::Refused").any(|(at, _)| !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
        if !refuses(&code) { continue; }
        for (f, signature, body) in bodies(&local) {
            if refuses(&body) && !body.contains("answer_fields(") && !signature.contains("Answer") {
                wrong.push(format!("{local}: fn {f} refuses a field's text and neither answers through answer_fields nor returns the answer"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
