//! Source guards share one repository walk, comment handling and statement boundaries.

use std::path::{Path, PathBuf};

#[path = "selection_fields.rs"] mod selection_fields;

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
pub(super) fn without_comments(text: &str) -> String {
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
