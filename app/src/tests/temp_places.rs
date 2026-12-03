//! Every test takes its place in the temporary directory from `TempPlace`
//! (`crates/model/tests/support/temp_place.rs`), a folder that is new and its own. A test that
//! named its folder by process id alone failed now and then with "File exists": process ids
//! come round again and a run that ends early leaves its folder behind. This reads the sources
//! of the app and the crates and fails when code outside the helper names a place in the
//! temporary directory itself, outside the few product places listed here.
//!
//! What it holds and what it cannot: it finds, line by line, every mention of
//! `std::env::temp_dir` (called, imported, bound to a name or passed as a function), a literal
//! `/tmp` or `/private/tmp` path and a read of `TMPDIR`, outside comments; it cannot see a path
//! put together from pieces (`"/" + "tmp"`), the temporary directory reached through another
//! library or a child program (`mktemp`), or a bare `temp_dir` passed as a value after an
//! import spread over several lines.

use std::path::{Path, PathBuf};

use super::temp_place::TempPlace;

/// The product's own places in the temporary directory, with the reason. Each must still be found.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("app/src/disk/registry.rs", "std::env::temp_dir().join(\"solid-open-documents\")",
        "the registry of open documents is shared by every Solid on the machine on purpose (N-053); tests give SOLID_LOCK_DIR"),
];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A line that names a place in the temporary directory by itself.
fn names_the_temporary_directory(line: &str) -> bool {
    let code = line.trim_start();
    if code.starts_with("//") { return false; }
    // `temp_dir` as a path segment (`env::temp_dir`, `use std::env::temp_dir`), called
    // (`temp_dir()`), or imported in a group (`{temp_dir, var}`); not an identifier that merely
    // contains it, and not a variable of that name.
    let temp_dir = code.match_indices("temp_dir").any(|(at, word)| {
        let before = code[..at].chars().next_back();
        let after = code[at + word.len()..].trim_start();
        if before.is_some_and(is_word) || after.starts_with(is_word) { return false; }
        code[..at].ends_with("::") || after.starts_with('(')
            || (code.starts_with("use ") && (code[..at].trim_end().ends_with(['{', ',']) || after.starts_with([',', '}'])))
    });
    let literal = ["\"/tmp/", "\"/tmp\"", "/private/tmp"].iter().any(|needle| code.contains(needle));
    // Reading TMPDIR (`var`, `var_os`, `env!`, a constant holding the name); handing a private
    // folder to a child as its TMPDIR is allowed.
    let tmpdir = code.match_indices("\"TMPDIR\"").any(|(at, _)| {
        let before = code[..at].trim_end();
        !(before.ends_with(".env(") || before.ends_with(".env_remove("))
    });
    temp_dir || literal || tmpdir
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() { sources(&path, found); }
        else if path.extension().is_some_and(|e| e == "rs") { found.push(path); }
    }
}

#[test]
fn the_classifier_finds_each_form_of_a_temporary_place_and_passes_the_look_alikes() {
    for line in [
        "let dir = std::env::temp_dir().join(format!(\"solid-x-{}\", std::process::id()));",
        "    let base = std::env::temp_dir();",
        "let base = env::temp_dir();",
        "use std::env::temp_dir;",
        "use std::env::{temp_dir, var};",
        "use std::env::{var, temp_dir};",
        "let path = temp_dir().join(\"part.solid\");",
        "let path = temp_dir ().join(\"part.solid\");",
        ".unwrap_or_else(std::env::temp_dir)",
        "let path = PathBuf::from(\"/tmp/part.solid\");",
        "let path = Path::new(\"/tmp\").join(name);",
        "let path = PathBuf::from(\"/private/tmp/part.solid\");",
        "let base = std::env::var(\"TMPDIR\").unwrap();",
        "let base = std::env::var_os(\"TMPDIR\").unwrap();",
        "let base = env!(\"TMPDIR\");",
        "const TEMPORARY: &str = \"TMPDIR\";",
    ] {
        assert!(names_the_temporary_directory(line), "{line}");
    }
    // A name bound first and joined on a later line: the binding is the line that is found.
    assert!(!names_the_temporary_directory("let path = base.join(format!(\"solid-{}\", std::process::id()));"));
    for line in [
        "let place = TempPlace::new(\"export-guard\");",
        "let path = place.join(format!(\"solid-{}.stl\", std::process::id()));",
        "let temp_dir = TempPlace::new(\"x\");",
        "let path = temp_dir.join(\"part.solid\");",
        "fn my_temp_dir() -> PathBuf { place() }",
        "let shared = attempt_temp_dir_name;",
        "Command::new(exe).env(\"TMPDIR\", &dir).env(\"SOLID_LOCK_DIR\", &registry);",
        "Command::new(exe).env_remove(\"TMPDIR\");",
        "let path = PathBuf::from(\"parts/tmp/bracket.solid\");",
        "let path = PathBuf::from(\"/tmpl/x\");",
        "// let dir = std::env::temp_dir().join(\"solid\");",
        "/// A place under std::env::temp_dir() of its own.",
    ] {
        assert!(!names_the_temporary_directory(line), "{line}");
    }
}

#[test]
fn a_name_left_by_an_earlier_run_is_passed_over_and_left_as_it_was() {
    let parent = TempPlace::new("stale-names");
    // The name the helper takes first in an empty folder.
    let first = TempPlace::inside(&parent, "probe");
    let taken = first.to_path_buf();
    drop(first);
    assert!(!taken.exists(), "the helper's folder outlived it");
    // An earlier run with the same process id left that folder, with work in it.
    std::fs::create_dir(&taken).unwrap();
    std::fs::write(taken.join("left.solid"), "earlier").unwrap();
    let fresh = TempPlace::inside(&parent, "probe");
    assert_ne!(fresh.path(), taken);
    assert!(fresh.is_dir() && std::fs::read_dir(&*fresh).unwrap().next().is_none(), "the new folder is not empty");
    assert_eq!(std::fs::read_to_string(taken.join("left.solid")).unwrap(), "earlier");
    let fresh_path = fresh.to_path_buf();
    drop(fresh);
    assert!(!fresh_path.exists());
    assert_eq!(std::fs::read_to_string(taken.join("left.solid")).unwrap(), "earlier", "the stale folder was touched");
}

#[test]
fn a_failing_test_still_removes_its_folder() {
    let parent = TempPlace::new("failing-test");
    let made = std::sync::Mutex::new(None);
    let failed = std::panic::catch_unwind(|| {
        let place = TempPlace::inside(&parent, "fails");
        std::fs::write(place.join("part.solid"), "work").unwrap();
        *made.lock().unwrap() = Some(place.to_path_buf());
        panic!("the test fails");
    });
    assert!(failed.is_err());
    let made = made.into_inner().unwrap().unwrap();
    assert!(!made.exists(), "{} was left behind", made.display());
}

#[test]
fn no_test_names_a_place_in_the_temporary_directory_itself() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for dir in ["app/src", "app/tests", "tools/remote/src"] {
        sources(&root.join(dir), &mut files);
    }
    for krate in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        for part in ["src", "tests", "benches", "examples"] {
            let dir = krate.path().join(part);
            if dir.is_dir() { sources(&dir, &mut files); }
        }
    }
    // This file holds the forms as examples; the helper is the one place allowed.
    let exempt = [Path::new("app/src/tests/temp_places.rs"), Path::new("crates/model/tests/support/temp_place.rs")];
    let mut used = vec![false; ALLOWED.len()];
    let mut found = Vec::new();
    for file in files {
        let relative = file.strip_prefix(root).unwrap();
        if exempt.contains(&relative) { continue; }
        let text = std::fs::read_to_string(&file).unwrap();
        for (number, line) in text.lines().enumerate() {
            if !names_the_temporary_directory(line) { continue; }
            match ALLOWED.iter().position(|(path, needle, _)| relative == Path::new(path) && line.contains(needle)) {
                Some(i) => used[i] = true,
                None => found.push(format!("{}:{}: {}", relative.display(), number + 1, line.trim())),
            }
        }
    }
    assert!(found.is_empty(),
        "these name a place in the temporary directory; take one from TempPlace::new (crates/model/tests/support/temp_place.rs):\n{}",
        found.join("\n"));
    for ((path, needle, _), used) in ALLOWED.iter().zip(used) {
        assert!(used, "the allowed place {path} ({needle}) is gone: take it off the list");
    }
}
