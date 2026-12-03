//! A test waits for a fact, up to the seconds in `tools/gate/hang-seconds` (N-078). This reads
//! the sources of the app and the crates and fails when a wait ends on a literal number of
//! seconds or milliseconds (a deadline, a timed receive or read, a comparison with the time
//! elapsed) outside the few places listed here.

use std::path::{Path, PathBuf};

/// The places where a literal clock is right, with the reason. Each must still be found.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("app/src/disk.rs", "std::time::Duration::from_secs(2)",
        "Open and Save give up on the open-elsewhere check after two seconds and say so (N-053, N-078)"),
    ("app/src/replacement.rs", "recv_timeout(std::time::Duration::from_millis(100)).is_err()",
        "shows that nothing more arrives; a busy machine can only make it pass, never fail"),
    ("crates/engine/tests/exact.rs", "recv_timeout(Duration::from_millis(300)).is_err()",
        "shows that the display worker starts no exact work while it may not; the same"),
    ("crates/engine/tests/exact.rs", "start.elapsed() >= Duration::from_millis(200)",
        "the display worker waits its quiet period before exact work; a lower bound a busy machine cannot break"),
];

/// A wait that ends on a literal clock: a literal duration on a line that takes the time now,
/// waits with a timeout or compares the time elapsed.
fn waits_on_a_literal_clock(line: &str) -> bool {
    let code = line.trim_start();
    if code.starts_with("//") { return false; }
    let literal = ["Duration::from_secs(", "Duration::from_millis(", "Duration::from_secs_f64("].iter().any(|start| {
        code.match_indices(start).any(|(at, _)| code[at + start.len()..].starts_with(|c: char| c.is_ascii_digit()))
    });
    literal && ["Instant::now()", "timeout(", "elapsed()"].iter().any(|wait| code.contains(wait))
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
    for line in [
        "let end = Instant::now() + Duration::from_secs(15);",
        "    let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);",
        "wait.recv_timeout(std::time::Duration::from_secs(5)).unwrap();",
        "parent.set_read_timeout(Some(Duration::from_secs(10))).unwrap();",
        "assert!(start.elapsed() < Duration::from_secs(10));",
        "assert!(took >= std::time::Duration::from_secs(2) && saving.elapsed() > took);",
    ] {
        assert!(waits_on_a_literal_clock(line), "{line}");
    }
    for line in [
        "let end = Instant::now() + crate::worker_failures::GATE_WAIT;",
        "rx.recv_timeout(crate::GATE_WAIT).unwrap();",
        "std::thread::sleep(Duration::from_millis(2));",
        "pub(crate) const FIRST_ALLOWANCE: Duration = Duration::from_secs(5);",
        "// let end = Instant::now() + Duration::from_secs(15);",
    ] {
        assert!(!waits_on_a_literal_clock(line), "{line}");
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
        for (number, line) in text.lines().enumerate() {
            if !waits_on_a_literal_clock(line) { continue; }
            match ALLOWED.iter().position(|(path, needle, _)| relative == Path::new(path) && line.contains(needle)) {
                Some(i) => used[i] = true,
                None => found.push(format!("{}:{}: {}", relative.display(), number + 1, line.trim())),
            }
        }
    }
    assert!(found.is_empty(),
        "these wait on a literal clock; wait for a fact up to crate::worker_failures::GATE_WAIT:\n{}", found.join("\n"));
    for ((path, needle, _), used) in ALLOWED.iter().zip(used) {
        assert!(used, "the allowed place {path} ({needle}) is gone: take it off the list");
    }
}
