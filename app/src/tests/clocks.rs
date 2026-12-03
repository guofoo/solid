//! A test waits for a fact, up to the seconds in `tools/gate/hang-seconds` (N-078). This reads
//! the sources of the app and the crates and fails when a wait ends on a literal number of
//! seconds or milliseconds (a deadline, a timed receive or read, a comparison with the time
//! elapsed) outside the few places listed here.

use std::path::{Path, PathBuf};

/// The places where a literal clock is right, with the reason. Each must still be found.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("app/src/disk.rs", "std::time::Duration::from_secs(2)",
        "Open and Save give up on the open-elsewhere check after two seconds and say so (N-053, N-078)"),
    ("app/src/disk.rs", "std::time::Instant::now() < deadline",
        "the same two seconds, where the wait reads the deadline set from them"),
    ("crates/engine/src/display_worker.rs", "Instant::now() + QUIET",
        "the display worker's quiet period before exact work: product timing, not a wait in a test"),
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
        let argument = &code[at + start.len()..];
        let name = &argument[..argument.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(argument.len())];
        argument.starts_with(|c: char| c.is_ascii_digit()) || numbers.contains(&name)
    }))
}

/// The time elapsed, as a number, compared with a number: `start.elapsed().as_secs() > 15`.
fn elapsed_number_compared(code: &str) -> bool {
    let Some(at) = code.find("elapsed()") else { return false };
    let rest = &code[at..];
    rest.contains(".as_") && ["<", ">"].iter().any(|op| rest.match_indices(op).any(|(i, _)|
        rest[i + 1..].trim_start_matches('=').trim_start().starts_with(|c: char| c.is_ascii_digit())))
}

/// The lines of `text` that wait on a literal clock: a literal duration on a line that takes the
/// time now, waits with a timeout or compares the time elapsed; such a duration bound to a name
/// (`let limit = Duration::from_secs(15);`) and that name waited on further down; a duration made
/// from a number bound to a name (`Duration::from_secs(SECONDS)`); the time elapsed compared as
/// a number. Returns the numbers of the lines, counting from 1.
fn literal_clock_waits(text: &str) -> Vec<usize> {
    let code: Vec<&str> = text.lines().map(|line| if line.trim_start().starts_with("//") { "" } else { line }).collect();
    let numbers: Vec<&str> = code.iter().filter_map(|line| binding(line))
        .filter(|(_, value)| value.trim_end_matches(';').trim_end_matches(|c: char| c.is_alphabetic() || c == '_')
            .parse::<f64>().is_ok())
        .map(|(name, _)| name).collect();
    let durations: Vec<&str> = code.iter().filter_map(|line| binding(line))
        .filter(|(_, value)| literal_duration(value, &numbers)).map(|(name, _)| name).collect();
    let waits = |line: &str| WAITS.iter().any(|wait| line.contains(wait));
    (0..code.len()).filter(|&i| {
        let line = code[i];
        waits(line) && (literal_duration(line, &numbers) || durations.iter().any(|name| mentions(line, name)))
            || elapsed_number_compared(line)
    }).map(|i| i + 1).collect()
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() { sources(&path, found); }
        else if path.extension().is_some_and(|e| e == "rs") { found.push(path); }
    }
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
    ] {
        assert!(caught(text), "not caught: {text}");
    }
    for text in [
        "let end = Instant::now() + crate::worker_failures::GATE_WAIT;",
        "rx.recv_timeout(crate::GATE_WAIT).unwrap();",
        "std::thread::sleep(Duration::from_millis(2));",
        "pub(crate) const FIRST_ALLOWANCE: Duration = Duration::from_secs(5);",
        "// let end = Instant::now() + Duration::from_secs(15);",
        "let limit = Duration::from_secs(15);\n    log!(\"{limit:?}\");",
        "let took = start.elapsed();\n    println!(\"{took:?}\");",
        "let budget = cpu_time().as_secs() > 15;",
        "let seconds = read_hang_seconds();\n    let end = Instant::now() + Duration::from_secs(seconds);",
    ] {
        assert!(!caught(text), "a false alarm: {text}");
    }
}

#[test]
fn no_test_waits_on_a_literal_clock_outside_the_allowed_places() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    sources(&root.join("app/src"), &mut files);
    for krate in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        for part in ["src", "tests"] {
            let dir = krate.path().join(part);
            if dir.is_dir() { sources(&dir, &mut files); }
        }
    }
    // This file holds the patterns as examples.
    let this = Path::new("app/src/tests/clocks.rs");
    let mut used = vec![false; ALLOWED.len()];
    let mut found = Vec::new();
    for file in files {
        let relative = file.strip_prefix(root).unwrap();
        if relative == this { continue; }
        let text = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for number in literal_clock_waits(&text) {
            let line = lines[number - 1];
            match ALLOWED.iter().position(|(path, needle, _)| relative == Path::new(path) && line.contains(needle)) {
                Some(i) => used[i] = true,
                None => found.push(format!("{}:{}: {}", relative.display(), number, line.trim())),
            }
        }
    }
    assert!(found.is_empty(),
        "these wait on a literal clock; wait for a fact up to crate::worker_failures::GATE_WAIT:\n{}", found.join("\n"));
    for ((path, needle, _), used) in ALLOWED.iter().zip(used) {
        assert!(used, "the allowed place {path} ({needle}) is gone: take it off the list");
    }
}
