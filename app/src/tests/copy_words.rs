//! The words for an instance are made in one place (decisions N-367, and copysay1 for every
//! sentence): the one match over the closed list of kinds of repeat, `RepeatKind::place` in
//! `crates/engine/src/pick_words.rs`, and the forms made from it there (a pick's words, a
//! sentence's subject, inside a sentence). Three reads in a row found a number in the words for a
//! pick that is nowhere on the part, each by a route that made its own words from an instance's
//! number. This guard is a tripwire, and no more (N-397): no reading of source text closes that
//! class; the law is held by the tables, which compare whole sentences by kind. It reads the
//! sources for the word, not for one spelling: outside tests, a string that could put a number
//! after "copy", "row" or "column" (anywhere), or "point" or "hole" in the engine (where
//! instances are), by a placeholder after it or as a fragment to be joined ([`guarded`]), is one
//! of those listed below with its reason, and a grid's slot is read into a row and a column
//! (`grid_place`) only in the listed places. Each listed string must still be where the list
//! says, so the list cannot rot.
//!
//! What it does not see (review BP passed it with each): a word and a number joined in pieces
//! (a constant "the copy" pushed onto a string and a number after it, `push_str` or `write!`),
//! a constant or a helper that returns the word, an ordinal ("the {n}th copy"), a plural
//! ("copies {n}"), a number in brackets or parentheses after the word ("copy ({n})"), and
//! another noun for a copy ("instance", "item", "position", "entry").
use std::path::{Path, PathBuf};

/// Where a number is put after one of the guarded words, and why it may be.
const ALLOWED: &[(&str, &str, &str)] = &[
    // The one maker (copysay1): where an instance stands, in the form each sentence needs.
    ("crates/engine/src/pick_words.rs", "Copy {n}", "an instance as a sentence's subject: a copy counted along its row or around its circle"),
    ("crates/engine/src/pick_words.rs", "The copy in row {row}, column {column},", "an instance as a sentence's subject: a grid's row and column"),
    ("crates/engine/src/pick_words.rs", "The hole at Point {p}", "an instance as a sentence's subject: a bore by its point's id"),
    ("crates/engine/src/pick_words.rs", "copy {n}", "an instance inside a sentence"),
    ("crates/engine/src/pick_words.rs", "the copy in row {row}, column {column}", "an instance inside a sentence"),
    ("crates/engine/src/pick_words.rs", "the hole at Point {p}", "an instance inside a sentence"),
    ("crates/engine/src/pick_words.rs", "copy {n} of {label}", "an instance with its repeat's name: in a pick's words and in a nested entry"),
    ("crates/engine/src/pick_words.rs", "the copy in row {row}, column {column} of {label}", "an instance with its repeat's name"),
    ("crates/engine/src/pick_words.rs", "the hole of {label} at Point {p}", "an instance with its repeat's name: another feature's bore by its point's id"),
    ("crates/engine/src/pick_words.rs", " at Point {p}", "an instance in a pick's words: a Hole's bore by its point's id"),
    // Not an instance's number.
    ("app/src/file_commands.rs", "{saving} Could not write the recovery copy: {e}. {ending} now loses {lost}. \\\n                 {again} again to close without waiting", "an error's text after a colon (N-397: the colon joins again, and this is the one string it finds)"),
    ("app/src/recovery.rs", "Could not inspect recovery copy {}. {e}", "a folder's path"),
    ("crates/engine/src/bindings.rs", "Hole", "a Hole's label where no tag gives one"),
    ("crates/engine/src/mesh_engine.rs", "The {} mm diameter hole {} could not be drilled in this body.", "a depth: \"through the body\" or \"6 mm deep\""),
    ("crates/engine/src/part_reference/solve.rs", "Point {p} cannot stay on {edge} within its ends.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver.rs", "Point {id} needs finite coordinates.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver/comparison.rs", "Point {p} {x:?} versus reference {q} {y:?}", "a sketch's point by its id"),
    ("crates/engine/src/sketch/geometry.rs", "Missing point {id}.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver.rs", "Missing point {id}.", "a sketch's point by its id"),
    ("crates/engine/src/sketch/solver.rs", "Duplicate point {id}.", "a sketch's point by its id"),
    ("crates/model/src/file/sketch.rs", "row", "the file's name for a Sketch Row"),
    ("crates/model/src/document/delete_plan.rs", "row", "the noun of Delete's message (\"Deleted 1 row: …\")"),
    ("crates/model/src/document/sketch/trim.rs", "row", "the noun of a Sketch Row's message"),
    ("app/src/sketch_copies/panel.rs", "row", "the noun of a Sketch Row's message"),
    ("app/src/dimensions/display.rs", "Row", "the mark of a Sketch Row's relation"),
    ("app/src/finish/reach_table.rs", "no body drawn for row {on}", "a test table's message (a module of tests in a file of its own), a tree row"),
    ("app/src/finish/reach_table.rs", "row {on} is not drawn as it is", "a test table's message, a tree row"),
    ("app/src/finish/reach_table.rs", "no edge of row {on} at {at:?}", "a test table's message, a tree row"),
];

/// Where a grid's slot may be read into a row and a column.
const GRID_PLACE: &[&str] = &["crates/engine/src/lib.rs", "crates/engine/src/pick_words.rs"];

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

/// The words that name a copy or where it stands: everywhere "copy", "row" and "column"; in the
/// engine, where instances are, "point" and "hole" too.
fn words(path: &str) -> &'static [&'static str] {
    if path.starts_with("crates/engine/src/") { &["copy", "row", "column", "point", "hole"] } else { &["copy", "row", "column"] }
}

/// Whether a literal could name a copy by a number (copysay1: it reads for the word, not for one
/// spelling): it holds one of the guarded words, as a word and not as a placeholder's name, and
/// either a placeholder follows it, past spaces and signs that join a number to a word ("#",
/// "-", "№", ":") and a word that says one ("number", "no", "nr"): "copy {}", "copy #{}", "copy
/// number {n}", "copy: {n}", "row {r}"; or the word ends a fragment to be joined: nothing but signs after it,
/// and nothing before it ("copy", which `format!("{word} {number}")` completes) or a space or a
/// joining sign after it ("copy ", "Hole copy #", which `+ &n.to_string()` completes).
fn guarded(path: &str, literal: &str) -> bool {
    let lower: Vec<char> = literal.to_lowercase().chars().collect();
    let n = lower.len();
    let joining = |c: char| c.is_whitespace() || matches!(c, '#' | '-' | ':' | '\u{2116}');
    let skip = |mut k: usize| { while k < n && joining(lower[k]) { k += 1; } k };
    let starts = |k: usize, w: &str| {
        let w: Vec<char> = w.chars().collect();
        k + w.len() <= n && lower[k..k + w.len()] == w[..] && lower.get(k + w.len()).is_none_or(|c| !c.is_alphanumeric())
    };
    words(path).iter().any(|word| {
        let len = word.chars().count();
        (0..n).any(|at| {
            if !starts(at, word) || (at > 0 && lower[at - 1].is_alphanumeric()) { return false; }
            // A placeholder's own name ("{copy}") is a value formatted, not the word.
            if lower[..at].iter().rposition(|&c| c == '{') > lower[..at].iter().rposition(|&c| c == '}') { return false; }
            let end = at + len;
            let mut k = skip(end);
            if let Some(said) = ["number", "no.", "no", "nr.", "nr"].iter().find(|w| starts(k, w.trim_end_matches('.'))) {
                k = skip(k + said.len().min(n - k));
            }
            if k < n && lower[k] == '{' && lower.get(k + 1) != Some(&'{') { return true; }
            let content = |c: &char| c.is_alphanumeric() || *c == '{';
            let after = &lower[end..];
            !after.iter().any(content) && (!lower[..at].iter().any(content) || (!after.is_empty() && after.iter().all(|&c| joining(c))))
        })
    })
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
                None => faults.push(format!("{path}:{line} makes words from a number: \"{literal}\"; the words for an instance are made from `RepeatKind::place` alone (N-367, copysay1)")),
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
    // copysay1: the word, not the spelling.
    for caught in ["copy #{}", "copy", "copy ", "Copy number {n}", "copy no. {}", "Hole copy #", "row - {}", "copy: {n}", "row: {n}", "the recovery copy: {e}"] {
        assert!(guarded("app/src/x.rs", caught), "{caught}");
    }
    for passed in ["Sketch Row", "{} copy", "Could not write the recovery copy. {e}", "the copy of Mirror 1", "At the mirrored copy, {drill} lands"] {
        assert!(!guarded("app/src/x.rs", passed), "{passed}");
    }
}

/// Review BE's sixth read (N-380): three spellings that put a number after "copy" and that the
/// first guard missed, each added to a copy of a real source file of each crate (the engine's
/// `names.rs`, the model's `document.rs`, the app's `patterns.rs`): nine cases, each caught where
/// it is, and the file as it stands caught nowhere (the control: the guard read it).
#[test]
fn the_guard_catches_the_nine_spellings_of_review_be_in_each_crate() {
    const SPELLINGS: [(&str, &str); 3] = [
        ("format!(\"copy #{}\", slot + 1)", "copy #{}"),
        ("{ let word = \"copy\"; let number = (slot + 1).to_string(); format!(\"{word} {number}\") }", "copy"),
        ("\"copy \".to_owned() + &slot.to_string()", "copy "),
    ];
    const FILES: [&str; 3] = ["crates/engine/src/names.rs", "crates/model/src/document.rs", "app/src/patterns.rs"];
    let place = crate::tests::temp_place::TempPlace::new("copy-words-guard");
    let mut caught = 0;
    for file in FILES {
        let source = std::fs::read_to_string(super::root().join(file)).unwrap();
        let path = place.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let ours = |faults: Vec<String>| -> Vec<String> { faults.into_iter().filter(|f| f.starts_with(&format!("{file}:"))).collect() };
        std::fs::write(&path, &source).unwrap();
        assert_eq!(ours(check(&place, std::slice::from_ref(&path))), Vec::<String>::new(), "{file} as it stands");
        for (expression, literal) in SPELLINGS {
            std::fs::write(&path, format!("{source}\nfn review_be_probe(slot: u32) -> String {{ {expression} }}\n")).unwrap();
            let line = source.lines().count() + 2;
            let faults = ours(check(&place, std::slice::from_ref(&path)));
            let want = format!("{file}:{line} makes words from a number: \"{literal}\"");
            assert!(faults.iter().any(|f| f.starts_with(&want)), "{file}, {expression}: {faults:?}");
            caught += 1;
        }
    }
    assert_eq!(caught, 9);
}
