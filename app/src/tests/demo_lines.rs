//! A demo passes only when it ends with status 0 and its last line is "PASS <name>" (decision
//! N-095), and only `demo_passed` (demos/lib/gate.sh) prints that line, as a demo's last act.
//! An older line that looked like it ("PASS", "PASS v0.16") let a demo whose next step failed
//! read as passed (review I, second pass, finding 19). This reads every demo script and every
//! helper under `demos/lib/` and fails when any other line prints text that begins with PASS,
//! or when a demo does not end with `demo_passed`.
//!
//! The one exception is `demos/manual/`: the check of the macOS file panels, run by hand only. It
//! raises real Open, Save As and Import panels on the screen it runs on, so no script or agent
//! runs it, the release check does not read it, and its "PASS ..." lines are for the person who
//! watches it. It is not read here.

use std::path::Path;

/// The two places that print the agreed line: `demo_passed`, and the wrapper of a bare run
/// that says it again after it has removed the demo's folder.
const ALLOWED: &[(&str, &str)] = &[("demos/lib/gate.sh", "echo \"PASS $demo_name\"")];

/// The folder of the check that is run by hand only (see above), not read here.
const BY_HAND: &str = "demos/manual";

/// A line that prints text beginning with PASS (shell or Python).
fn prints_a_pass(line: &str) -> bool {
    let code = line.trim_start();
    if code.starts_with('#') { return false; }
    ["echo", "printf", "print(", "write("].iter().any(|call| {
        code.match_indices(call).any(|(at, _)| {
            let before = code[..at].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') { return false; }
            let rest = code[at + call.len()..].trim_start();
            let rest = rest.strip_prefix(['f', 'r', 'b']).filter(|r| r.starts_with(['"', '\''])).unwrap_or(rest);
            let rest = rest.trim_start_matches(['"', '\'']);
            rest.starts_with("PASS")
        })
    })
}

#[test]
fn the_classifier_finds_each_way_of_printing_a_pass() {
    for line in [
        "print('PASS')",
        "print('PASS v0.16',flush=True)",
        "    print(f'PASS {stem}: {len(bodies)} solid(s)', flush=True)",
        "print(\"PASS\")",
        "sys.stdout.write('PASS v0.12\\n')",
        "echo PASS",
        "echo \"PASS\"",
        "echo 'PASS v0.12'",
        "printf 'PASS %s\\n' \"$name\"",
        "stop_app; echo PASS",
    ] {
        assert!(prints_a_pass(line), "not found: {line}");
    }
    for line in [
        "demo_passed",
        "print('ok   v0.18: four samples')",
        "echo \"FAIL $demo_name: it did not say PASS\"",
        "# echo PASS",
        "assert 'PASS' not in text",
        "reprint('PASS')",
    ] {
        assert!(!prints_a_pass(line), "found, but allowed: {line}");
    }
}

#[test]
fn only_demo_passed_prints_the_agreed_line_and_every_demo_ends_with_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for dir in ["demos", "demos/lib"] {
        for entry in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
            let path = entry.path();
            if path.is_file() { files.push(path); }
        }
    }
    files.sort();
    let mut found = Vec::new();
    let mut used = vec![false; ALLOWED.len()];
    let mut demos = 0;
    for file in &files {
        let relative = file.strip_prefix(root).unwrap();
        let Ok(text) = std::fs::read_to_string(file) else { continue };
        for (number, line) in text.lines().enumerate() {
            if !prints_a_pass(line) { continue; }
            match ALLOWED.iter().position(|(path, needle)| relative == Path::new(path) && line.contains(needle)) {
                Some(i) => used[i] = true,
                None => found.push(format!("{}:{}: {}", relative.display(), number + 1, line.trim())),
            }
        }
        if relative.parent() == Some(Path::new("demos")) && file.extension().is_some_and(|e| e == "sh") {
            demos += 1;
            let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("");
            if last.trim() != "demo_passed" {
                found.push(format!("{}: ends with \"{}\", not demo_passed", relative.display(), last.trim()));
            }
        }
    }
    assert!(demos > 30, "the demos were not read ({demos})");
    // The exception stays a folder of its own, out of the release check's demos/*.sh.
    assert!(root.join(BY_HAND).is_dir() && !files.iter().any(|f| f.starts_with(root.join(BY_HAND))));
    assert!(found.is_empty(),
        "only demo_passed (demos/lib/gate.sh) prints the line a demo passes with, as its last act; say \"ok ...\" for a step:\n{}",
        found.join("\n"));
    assert!(used.iter().all(|u| *u), "the allowed place in demos/lib/gate.sh is gone: take it off the list");
}
