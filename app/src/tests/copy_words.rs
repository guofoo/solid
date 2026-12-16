//! The words for an instance in a name are made in one place (decision N-367): the one match over
//! the closed list of kinds of repeat, `instance_words` in `crates/engine/src/pick_words.rs`.
//! Three reads in a row found a number in the words for a pick that is nowhere on the part, each
//! by a route that made its own words from an instance's number. This guard reads the sources:
//! outside tests, a string that puts a number after "copy", "row" or "column" (anywhere), or
//! after "point" in the engine (where instances are), is one of those listed below with its
//! reason, and a grid's slot is read into a row and a column (`grid_place`) only in the same
//! places. Each listed string must still be where the list says, so the list cannot rot.
use std::path::{Path, PathBuf};

/// Where a number is put after one of the guarded words, and why it may be.
const ALLOWED: &[(&str, &str, &str)] = &[
    // The one match.
    ("crates/engine/src/pick_words.rs", ", copy {} of {label}", "the words for an instance: a Linear Pattern's copy along its row, a Circular Pattern's turn"),
    ("crates/engine/src/pick_words.rs", ", the copy in row {}, column {} of {label}", "the words for an instance: a grid's row and column"),
    ("crates/engine/src/pick_words.rs", " at Point {slot}", "the words for an instance: a Hole's bore by its point's id"),
    ("crates/engine/src/pick_words.rs", ", the hole of {label} at Point {slot}", "the words for an instance: another feature's bore by its point's id"),
    // Known exceptions, the Hole's own sentences about its row (N-359, N-367): listed for the
    // next piece of work, `copysay1`, and not repaired here. They count entries, not picks.
    ("crates/engine/src/bindings.rs", "Hole copy {}", "copysay1: the Hole's own sentence, an entry of its row by its index"),
    ("crates/engine/src/bindings.rs", "point {position}", "copysay1: the Hole's own sentence, a sketch's point by its id plus one"),
    ("crates/engine/src/bindings.rs", "point {p} of copy {position}", "copysay1: the Hole's own sentence, a copy by its slot plus one"),
    ("crates/engine/src/bindings.rs", "copy {position}", "copysay1: the Hole's own sentence, a copy by its slot plus one"),
    ("crates/engine/src/finish.rs", "Hole copy {} does not land on the part. Move the seed hole, change the mirror plane or the pattern, or delete the repeat.", "copysay1: the Hole's own sentence, an entry of an explicit row by its index"),
    ("crates/engine/src/hole_copies.rs", "the hole at point {} of its seed row", "copysay1: the Hole's own sentence, an entry of the seed row by its index"),
    ("crates/engine/src/hole_copies.rs", "the hole at point {point}", "copysay1: the Hole's own sentence, a left-out entry's point"),
    ("crates/engine/src/hole_copies.rs", " (sketch point {point})", "copysay1: the Hole's own sentence, a left-out entry's point"),
    ("app/src/patterns.rs", "Copy {}", "copysay1: the lead-in of the Hole row's notice, an entry by its slot"),
    ("app/src/patterns.rs", "The copy in row {}, column {},", "copysay1: the lead-in of the Hole row's notice, a grid's entry"),
    // Not an instance's number.
    ("app/src/recovery.rs", "Could not inspect recovery copy {}. {e}", "a folder's path"),
    ("crates/engine/src/part_reference/solve.rs", "Point {p} cannot stay on {edge} within its ends.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver.rs", "Point {id} needs finite coordinates.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver/comparison.rs", "Point {p} {x:?} versus reference {q} {y:?}", "a sketch's point by its id"),
    ("crates/engine/src/sketch/geometry.rs", "Missing point {id}.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver.rs", "Missing point {id}.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver.rs", "Duplicate point {id}.", "a sketch's point by its id"),
    ("app/src/finish/reach_table.rs", "no body drawn for row {on}", "a test table's message (a module of tests in a file of its own), a tree row"),
    ("app/src/finish/reach_table.rs", "row {on} is not drawn as it is", "a test table's message, a tree row"),
    ("app/src/finish/reach_table.rs", "no edge of row {on} at {at:?}", "a test table's message, a tree row"),
];

/// Where a grid's slot may be read into a row and a column.
const GRID_PLACE: &[&str] = &["crates/engine/src/lib.rs", "crates/engine/src/pick_words.rs", "app/src/patterns.rs"];

/// Every string literal of `code` (comments already out), as written between its quotes, with
/// the number (from 1) of its line.
fn literals(code: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = code.chars().collect();
    let mut found = Vec::new();
    let mut line = 1;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' { line += 1; }
        let starts_word = i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if c == '\'' {
            // A character literal ('"', '\''); a lifetime has no closing quote.
            let close = if chars.get(i + 1) == Some(&'\\') {
                chars[i + 2..].iter().position(|&q| q == '\'').map(|p| i + 2 + p)
            } else { (chars.get(i + 2) == Some(&'\'')).then_some(i + 2) };
            if let Some(close) = close { i = close + 1; continue; }
        }
        let raw = c == 'r' && starts_word && {
            let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
            chars.get(i + 1 + hashes) == Some(&'"')
        };
        if raw {
            let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
            let start = i + 2 + hashes;
            let mut j = start;
            while j < chars.len() && !(chars[j] == '"' && chars[j + 1..].iter().take(hashes).filter(|&&h| h == '#').count() == hashes) { j += 1; }
            let text: String = chars[start..j.min(chars.len())].iter().collect();
            found.push((line, text.clone()));
            line += text.matches('\n').count();
            i = j + 1 + hashes;
            continue;
        }
        if c == '"' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '"' { if chars[j] == '\\' { j += 1; } j += 1; }
            let text: String = chars[i + 1..j.min(chars.len())].iter().collect();
            found.push((line, text.clone()));
            line += text.matches('\n').count();
            i = j + 1;
            continue;
        }
        i += 1;
    }
    found
}

/// The code a guard reads in `path`: none for a test file, and a source file's code with its
/// inline test modules (`#[cfg(test)] mod x { … }`, which type expected words) blanked.
fn product_code(root: &Path, file: &Path) -> Option<String> {
    let path = file.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
    let test = path.contains("/tests/") || path.starts_with("tools/") || path.ends_with("tests.rs") || path.ends_with("_tests.rs");
    if test { return None; }
    let source = std::fs::read_to_string(file).unwrap();
    let mut text: Vec<char> = super::without_comments(&source).chars().collect();
    let code: Vec<char> = super::code_alone(&source).chars().collect();
    let marker: Vec<char> = "#[cfg(test)]".chars().collect();
    let mut at = 0;
    while at + marker.len() <= code.len() {
        if code[at..at + marker.len()] != marker[..] { at += 1; continue; }
        let start = at;
        at += marker.len();
        // An inline module: `mod name {`, and not `mod name;`.
        let mut k = at;
        while k < code.len() && code[k].is_whitespace() { k += 1; }
        if code[k..].iter().take(4).collect::<String>() != "mod " { continue; }
        let Some(open) = code[k..].iter().position(|&c| c == '{' || c == ';').map(|p| k + p).filter(|&p| code[p] == '{') else { continue };
        let mut depth = 0;
        let mut end = code.len() - 1;
        for (j, c) in code.iter().enumerate().skip(open) {
            if *c == '{' { depth += 1; }
            if *c == '}' { depth -= 1; if depth == 0 { end = j; break; } }
        }
        for c in &mut text[start..=end] { if *c != '\n' { *c = ' '; } }
        at = end + 1;
    }
    Some(text.into_iter().collect())
}

/// The guarded words that a literal puts a number after, if any.
fn guarded(path: &str, literal: &str) -> bool {
    let lower = literal.to_lowercase();
    let mut words = vec!["copy {", "row {", "column {"];
    if path.starts_with("crates/engine/src/") { words.push("point {"); }
    words.iter().any(|w| lower.contains(w))
}

fn check(root: &Path, files: &[PathBuf]) -> Vec<String> {
    let mut faults = Vec::new();
    let mut seen = vec![false; ALLOWED.len()];
    for file in files {
        let Some(code) = product_code(root, file) else { continue };
        let path = file.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        for (line, literal) in literals(&code) {
            if !guarded(&path, &literal) { continue; }
            match ALLOWED.iter().position(|(p, l, _)| *p == path && *l == literal) {
                Some(k) => seen[k] = true,
                None => faults.push(format!("{path}:{line} makes words from a number: \"{literal}\"; the words for an instance are made by `instance_words` alone (N-367)")),
            }
        }
        if !GRID_PLACE.contains(&path.as_str()) {
            let code = super::code_alone(&code);
            for (offset, _) in code.match_indices("grid_place(") {
                faults.push(format!("{path}:{} reads a grid's slot into a row and a column", code[..offset].lines().count()));
            }
        }
    }
    for (k, (path, literal, why)) in ALLOWED.iter().enumerate() {
        if !seen[k] { faults.push(format!("the list says {path} holds \"{literal}\" ({why}); it does not: change the list")); }
    }
    faults
}

#[test]
fn only_the_one_match_makes_words_from_an_instance_number() {
    let faults = check(super::root(), &super::rust_files());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The guard's own cases, both ways: it reads a literal through escapes, raw strings and
/// character literals, and finds a number put after the guarded words where it is not listed.
#[test]
fn the_guard_finds_a_number_after_copy_where_it_is_not_listed() {
    let code = "let a = format!(\"copy {} of {}\", n, l); let q = '\"'; let r = r#\"row {r}\"#; let s = \"a \\\" copy {x}\";";
    let found: Vec<String> = literals(code).into_iter().map(|(_, l)| l).collect();
    assert_eq!(found, ["copy {} of {}", "row {r}", "a \\\" copy {x}"]);
    assert!(guarded("app/src/x.rs", "copy {} of {}") && guarded("app/src/x.rs", "the copy in row {}, column {}"));
    assert!(guarded("crates/engine/src/x.rs", "point {p}") && !guarded("app/src/x.rs", "Point {p}"));
    assert!(!guarded("app/src/x.rs", "copy 2 of Linear Pattern 1") && !guarded("app/src/x.rs", "{copy}"));
}
