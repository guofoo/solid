//! A test waits for a fact, up to the seconds in `tools/gate/hang-seconds` (N-078). This reads
//! every Rust file the temporary-places guard reads (`sources::rust_files`), with comments out
//! and each statement's lines joined, and fails when a wait ends on a literal number of seconds
//! or milliseconds (a deadline, a timed receive or read, a comparison with the time elapsed, a
//! sleep that is the wait rather than the pace of a loop) outside the few places listed here.

use std::path::Path;

/// The places where a literal clock is right, with the reason. Each must still be found.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("app/src/disk.rs", "std::time::Duration::from_secs(2)",
        "Open and Save give up on the open-elsewhere check after two seconds and say so (N-053, N-078)"),
    ("app/src/disk.rs", "std::time::Instant::now() < deadline",
        "the same two seconds, where the wait reads the deadline set from them"),
    ("crates/engine/src/display_worker.rs", "Instant::now() + QUIET",
        "the display worker's quiet period before exact work: product timing, not a wait in a test"),
    ("app/src/sketch_timing.rs", "start.elapsed() > deadline",
        "the latency trace stops watching for a frame after the hang limit, or three seconds outside a test: product timing"),
    ("app/src/file_commands/tests.rs", "sleep(std::time::Duration::from_secs(4))",
        "a slow writer that is alive and working longer than any give-up time; a busy machine only makes it slower"),
    ("app/src/recent.rs", "sleep(std::time::Duration::from_millis(1500))",
        "holds the list's lock longer than any give-up time, to show the update does not give up; the same"),
    ("app/src/recovery.rs", "sleep(Duration::from_millis(1000))",
        "holds the owner file longer than any give-up time, to show the claim does not give up; the same"),
    ("app/src/working_files/tests.rs", "sleep(Duration::from_secs(4))",
        "holds the owner file while recovery is offered; the same"),
    ("crates/engine/src/mesh_engine.rs", "sleep(Duration::from_millis(30))",
        "keeps a retired build waiting a moment, to show the engine waits for it; a busy machine only lengthens it"),
    ("app/src/replacement.rs", "recv_timeout(std::time::Duration::from_millis(100)).is_err()",
        "shows that nothing more arrives; a busy machine can only make it pass, never fail"),
    ("crates/engine/tests/exact.rs", "recv_timeout(Duration::from_millis(300)).is_err()",
        "shows that the display worker starts no exact work while it may not; the same"),
    ("crates/engine/tests/exact.rs", "start.elapsed() >= Duration::from_millis(200)",
        "the display worker waits its quiet period before exact work; a lower bound a busy machine cannot break"),
];

/// The ways to make a duration from a number.
const DURATIONS: &[&str] = &[
    "Duration::from_secs(", "Duration::from_millis(", "Duration::from_micros(", "Duration::from_nanos(",
    "Duration::from_secs_f64(", "Duration::from_secs_f32(", "Duration::from_mins(", "Duration::new(",
];
/// What a wait on the clock reads: the time now, a timed receive or read, the time elapsed.
const WAITS: &[&str] = &["Instant::now()", "timeout(", "elapsed()"];

fn word_at(code: &str, at: usize, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    !code[..at].ends_with(ident) && !code[at + word.len()..].starts_with(ident)
}

fn mentions(code: &str, word: &str) -> bool {
    code.match_indices(word).any(|(at, _)| word_at(code, at, word))
}

/// The name a line binds with `let`, `const` or `static`, and the text it is bound to.
fn binding(code: &str) -> Option<(&str, &str)> {
    let code = code.trim_start().trim_start_matches("pub(crate) ").trim_start_matches("pub ");
    let rest = ["let mut ", "let ", "const ", "static "].iter().find_map(|k| code.strip_prefix(k))?;
    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_')?;
    let (name, after) = rest.split_at(end);
    let value = after.split_once('=').filter(|(ty, value)| !ty.contains(['<', '>', '!']) && !value.starts_with('='))?.1;
    (!name.is_empty()).then_some((name, value.trim()))
}

/// A duration made from a number written here, or from a name bound to one in this file.
fn literal_duration(code: &str, numbers: &[&str]) -> bool {
    DURATIONS.iter().any(|start| code.match_indices(start).any(|(at, _)| {
        let argument = code[at + start.len()..].trim_start();
        let name = &argument[..argument.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(argument.len())];
        argument.starts_with(|c: char| c.is_ascii_digit()) || numbers.contains(&name)
    }))
}

/// The time elapsed, as a number, compared with a number, either way round:
/// `start.elapsed().as_secs() > 15`, `3 < start.elapsed().as_secs()`.
fn elapsed_number_compared(code: &str) -> bool {
    let Some(at) = code.find("elapsed()") else { return false };
    let number_after = |text: &str| text.trim_start_matches('=').trim_start().starts_with(|c: char| c.is_ascii_digit());
    let number_before = |text: &str| {
        let text = text.trim_end();
        let digits = text.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '_');
        digits.len() < text.len() && !digits.ends_with(|c: char| c.is_alphanumeric())
    };
    code[at..].contains(".as_") && code.match_indices(['<', '>']).any(|(i, _)|
        i > at && number_after(&code[i + 1..]) || i < at && number_before(&code[..i]))
}

/// Whether the code at `at` runs inside a loop of the function or closure around it: a sleep
/// there paces a wait for a fact; a sleep anywhere else is the wait.
fn inside_a_loop(code: &str, at: usize) -> bool {
    let bytes = code.as_bytes();
    let mut depth = 0;
    let mut i = at;
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b'}' => depth += 1,
            b'{' if depth > 0 => depth -= 1,
            b'{' => {
                let start = code[..i].rfind([';', '{', '}']).map_or(0, |s| s + 1);
                let header = code[start..i].trim();
                let header = header.strip_prefix('\'').and_then(|h| h.split_once(':')).map_or(header, |(_, h)| h.trim());
                let first = header.split_whitespace().next().unwrap_or("");
                if first == "loop" || first == "while" || first == "for" || header.ends_with("loop") { return true; }
                if header.contains("fn ") || header.ends_with('|') { return false; }
            }
            _ => {}
        }
    }
    false
}

/// The lines of `text` that wait on a literal clock, read with comments out and each statement's
/// lines joined: a literal duration in a statement that takes the time now, waits with a timeout
/// or compares the time elapsed; such a duration bound to a name (`let limit =
/// Duration::from_secs(15);`) and that name waited on further down; a duration made from a
/// number bound to a name (`Duration::from_secs(SECONDS)`); the time elapsed compared as a number
/// either way round; a sleep of a literal duration that is not inside a loop (a sleep used as
/// the wait). Returns each with the number of the line it starts on, counting from 1, and its text.
fn literal_clock_waits(text: &str) -> Vec<(usize, String)> {
    let code = super::sources::code_alone(text);
    let statements = super::sources::statements(&code);
    let bound = || statements.iter().map(|(_, s)| s.as_str()).chain(code.lines()).filter_map(binding);
    let numbers: Vec<&str> = bound()
        .filter(|(_, value)| value.trim_end_matches(';').trim_end_matches(|c: char| c.is_alphabetic() || c == '_')
            .parse::<f64>().is_ok())
        .map(|(name, _)| name).collect();
    let durations: Vec<&str> = bound()
        .filter(|(_, value)| literal_duration(value, &numbers)).map(|(name, _)| name).collect();
    let waits = |line: &str| WAITS.iter().any(|wait| line.contains(wait));
    let mut found: Vec<(usize, String)> = statements.iter().filter(|(_, statement)| {
        waits(statement) && (literal_duration(statement, &numbers) || durations.iter().any(|name| mentions(statement, name)))
            || elapsed_number_compared(statement)
    }).cloned().collect();
    for (at, _) in code.match_indices("sleep(") {
        let call = &code[at..code[at..].find(';').map_or(code.len(), |end| at + end)];
        if (literal_duration(call, &numbers) || durations.iter().any(|name| mentions(call, name))) && !inside_a_loop(&code, at) {
            found.push((code[..at].matches('\n').count() + 1, call.split_whitespace().collect::<Vec<_>>().join(" ")));
        }
    }
    found.sort();
    found.dedup();
    found
}

#[test]
fn the_classifier_finds_each_kind_of_literal_clock_and_passes_a_wait_for_the_gate() {
    let caught = |text: &str| !literal_clock_waits(text).is_empty();
    for text in [
        "let end = Instant::now() + Duration::from_secs(15);",
        "    let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);",
        "wait.recv_timeout(std::time::Duration::from_secs(5)).unwrap();",
        "parent.set_read_timeout(Some(Duration::from_secs(10))).unwrap();",
        "assert!(start.elapsed() < Duration::from_secs(10));",
        "assert!(took >= std::time::Duration::from_secs(2) && saving.elapsed() > took);",
        // Review H, finding 4: the five the reviewer added to `app/src/picks.rs`, then neighbours.
        "let limit = std::time::Duration::from_secs(15);\n    rx.recv_timeout(limit).is_ok()",
        "rx.recv_timeout(std::time::Duration::new(15, 0)).is_ok()",
        "rx.recv_timeout(std::time::Duration::from_secs_f32(1.5)).is_ok()",
        "start.elapsed().as_secs() > 15",
        "rx.recv_timeout(std::time::Duration::from_secs(SECONDS)).is_ok()\nconst SECONDS: u64 = 15;",
        "const LIMIT: Duration = Duration::from_millis(1500);\nfn wait() { let end = Instant::now() + LIMIT; }",
        "let mut quiet = Duration::from_millis(300);\n\n    assert!(start.elapsed() >= quiet);",
        "assert!(start.elapsed().as_millis() <= 250);",
        "let seconds = 15;\n    let end = Instant::now() + Duration::from_secs(seconds);",
        "rx.recv_timeout(Duration::from_micros(500)).is_err()",
        // Review I2, finding 20: a literal over two lines, a sleep as the wait, the elapsed time
        // on the right of the comparison; and their neighbours.
        "fn gap1(rx: &Receiver<()>) { rx.recv_timeout( // NEW1\n    Duration::from_millis(35)).unwrap(); }",
        "fn gap2() { std::thread::sleep(Duration::from_millis(50)); }",
        "fn gap3(s: Instant) -> bool { s.elapsed() > Duration::from_secs(2) }",
        "fn gap4(rx: &Receiver<()>) { rx.recv_timeout(Duration::from_secs(1 + 1)).unwrap(); }",
        "fn gap5(s: Instant)->bool { 3 < s.elapsed().as_secs() }",
        "let end = Instant::now()\n    + Duration::from_secs(\n        15,\n    );",
        "thread::spawn(move || { std::thread::sleep(Duration::from_millis(20)); tx.send(()).unwrap(); });",
        "fn f() {\n    if slow {\n        std::thread::sleep(Duration::from_secs(1));\n    }\n}",
        "assert!(15 <= start.elapsed().as_millis());",
        "rx.recv_timeout(/* a while */ Duration::from_secs(3)).unwrap();",
    ] {
        assert!(caught(text), "not caught: {text}");
    }
    for text in [
        "let end = Instant::now() + crate::worker_failures::GATE_WAIT;",
        "rx.recv_timeout(crate::GATE_WAIT).unwrap();",
        "loop {\n        if done() { break; }\n        std::thread::sleep(Duration::from_millis(2));\n    }",
        "while worker.poll().is_none() { std::thread::sleep(std::time::Duration::from_millis(1)); }",
        "'outer: loop { for x in xs { if x.ready() { break 'outer; } std::thread::sleep(Duration::from_millis(5)); } }",
        "pub(crate) const FIRST_ALLOWANCE: Duration = Duration::from_secs(5);",
        "// let end = Instant::now() + Duration::from_secs(15);",
        "let limit = Duration::from_secs(15);\n    log!(\"{limit:?}\");",
        "let took = start.elapsed();\n    println!(\"{took:?}\");",
        "let budget = cpu_time().as_secs() > 15;",
        "let shown = format!(\"// recv_timeout(Duration::from_secs(3))\");",
        "assert!(sizes.len() > 3 && start.elapsed() < crate::GATE_WAIT);",
        "let seconds = read_hang_seconds();\n    let end = Instant::now() + Duration::from_secs(seconds);",
    ] {
        assert!(!caught(text), "a false alarm: {text}");
    }
}

#[test]
fn no_test_waits_on_a_literal_clock_outside_the_allowed_places() {
    // Every Rust file the temporary-places guard reads: the walk the three guards share.
    let root = super::sources::root();
    let files = super::sources::rust_files();
    // This file holds the patterns as examples.
    let this = Path::new("app/src/tests/clocks.rs");
    let mut used = vec![false; ALLOWED.len()];
    let mut found = Vec::new();
    for file in files {
        let relative = file.strip_prefix(root).unwrap();
        if relative == this { continue; }
        let text = std::fs::read_to_string(&file).unwrap();
        for (number, statement) in literal_clock_waits(&text) {
            match ALLOWED.iter().position(|(path, needle, _)| relative == Path::new(path) && statement.contains(needle)) {
                Some(i) => used[i] = true,
                None => found.push(format!("{}:{}: {}", relative.display(), number, statement.trim())),
            }
        }
    }
    assert!(found.is_empty(),
        "these wait on a literal clock; wait for a fact up to crate::worker_failures::GATE_WAIT:\n{}", found.join("\n"));
    for ((path, needle, _), used) in ALLOWED.iter().zip(used) {
        assert!(used, "the allowed place {path} ({needle}) is gone: take it off the list");
    }
}
