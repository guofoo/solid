//! Every test takes its place in the temporary directory from `TempPlace`
//! (`crates/model/tests/support/temp_place.rs`), a folder that is new and its own. A test that
//! named its folder by process id alone failed now and then with "File exists": process ids
//! come round again and a run that ends early leaves its folder behind. This reads the Rust
//! sources and fails when code outside the helper names a place in the temporary directory
//! itself, outside the few product places listed here.
//!
//! Which files: every `.rs` file under the repository's root except in `vendor/` (the kernel's
//! own), `docs/` (notes and throw-away probes), `target/` and hidden folders (`.git`, the
//! worktrees). The list is not written out, so a new crate or a new folder of tests is read
//! without anyone adding it; and each member of the workspace must be among what was read.
//!
//! What it holds: `std::env::temp_dir` however it is spelt in code (called, imported, also in a
//! group spread over several lines, bound to a name, passed as a function, with spaces in the
//! path), a string that is a path under `/tmp`, `/var/tmp`, `/private/tmp` or `/var/folders`
//! (at its start or after `=`), and a read of `TMPDIR`; comments, and strings that are not such
//! a path, are skipped. What it cannot: a path put together from pieces (`concat!`, `format!`,
//! a join of `"tmp"`), the temporary directory reached through another library, a macro of our
//! own or a child program (`mktemp`, Python's `tempfile`); and a function of our own named
//! `temp_dir` is taken for the standard one.

use std::path::{Path, PathBuf};

use super::temp_place::TempPlace;

/// The product's own places in the temporary directory, with the reason. Each must still be found.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("app/src/disk/registry.rs", "std::env::temp_dir().join(\"solid-open-documents\")",
        "the registry of open documents is shared by every Solid on the machine on purpose (N-053); tests give SOLID_LOCK_DIR"),
];

/// The folders under which a string names the temporary directory.
const TEMPORARY_ROOTS: &[&str] = &["/tmp", "/var/tmp", "/private/tmp", "/private/var/tmp", "/var/folders", "/private/var/folders"];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A line of source split into its code (strings left as `""`) and its string literals, each
/// with the code before it on that line.
#[derive(Default)]
struct Line {
    code: String,
    strings: Vec<(String, String)>,
}

/// Splits `text` into lines of code and strings, leaving out comments (line, doc and block,
/// nested) and reading strings (also raw and over several lines) and character literals.
fn lex(text: &str) -> Vec<Line> {
    enum State { Code, Block(u32), Str, Raw(usize) }
    let mut state = State::Code;
    let mut lines: Vec<Line> = Vec::new();
    let mut string = String::new();
    let mut string_line = 0;
    let mut string_before = String::new();
    let mut continued = false;
    for raw in text.lines() {
        let mut line = Line::default();
        let chars: Vec<char> = raw.chars().collect();
        let mut i = 0;
        // A string continued with `\` at the end of a line goes on after the next one's spaces.
        if std::mem::take(&mut continued) { i = chars.iter().take_while(|c| c.is_whitespace()).count(); }
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            match state {
                State::Block(depth) => {
                    if c == '*' && next == Some('/') { state = if depth == 1 { State::Code } else { State::Block(depth - 1) }; i += 2; continue; }
                    if c == '/' && next == Some('*') { state = State::Block(depth + 1); i += 2; continue; }
                    i += 1;
                }
                State::Str => {
                    if c == '\\' {
                        // The string as it reads once its escapes are decoded (`\x2f` is `/`).
                        let (decoded, used) = escape(&chars[i + 1..]);
                        match decoded {
                            Some(decoded) => string.push(decoded),
                            None if i + 1 == chars.len() => continued = true,
                            None => {}
                        }
                        i += 1 + used;
                        continue;
                    }
                    if c == '"' {
                        state = State::Code;
                        let finished = (std::mem::take(&mut string), std::mem::take(&mut string_before));
                        if string_line == lines.len() { line.strings.push(finished); } else { lines[string_line].strings.push(finished); }
                        line.code.push_str("\"\"");
                    } else { string.push(c); }
                    i += 1;
                }
                State::Raw(hashes) => {
                    if c == '"' && chars[i + 1..].iter().take(hashes).filter(|&&h| h == '#').count() == hashes {
                        state = State::Code;
                        let finished = (std::mem::take(&mut string), std::mem::take(&mut string_before));
                        if string_line == lines.len() { line.strings.push(finished); } else { lines[string_line].strings.push(finished); }
                        line.code.push_str("\"\"");
                        i += 1 + hashes;
                        continue;
                    }
                    string.push(c);
                    i += 1;
                }
                State::Code => {
                    if c == '/' && next == Some('/') { break; }
                    if c == '/' && next == Some('*') { state = State::Block(1); i += 2; continue; }
                    let starts_word = i == 0 || !is_word(chars[i - 1]);
                    if c == 'r' && starts_word {
                        let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
                        if chars.get(i + 1 + hashes) == Some(&'"') {
                            state = State::Raw(hashes);
                            string_line = lines.len();
                            string_before = line.code.clone();
                            i += 2 + hashes;
                            continue;
                        }
                    }
                    if c == '"' {
                        state = State::Str;
                        string_line = lines.len();
                        string_before = line.code.clone();
                        i += 1;
                        continue;
                    }
                    if c == '\'' {
                        // A character literal ('x', '\n', '"'); a lifetime ('a) has no closing quote.
                        if next == Some('\\') {
                            let close = chars[i + 2..].iter().position(|&q| q == '\'').map_or(chars.len(), |p| i + 2 + p);
                            i = close + 1;
                            line.code.push_str("' '");
                            continue;
                        }
                        if chars.get(i + 2) == Some(&'\'') { i += 3; line.code.push_str("' '"); continue; }
                    }
                    line.code.push(c);
                    i += 1;
                }
            }
        }
        if matches!(state, State::Raw(_)) || (matches!(state, State::Str) && !continued) { string.push('\n'); }
        lines.push(line);
    }
    lines
}

/// The character an escape stands for, from the characters after its `\\`, and how many of
/// them it used; none for a `\\` at the end of a line (the string goes on on the next).
fn escape(after: &[char]) -> (Option<char>, usize) {
    let hex = |digits: &[char]| u32::from_str_radix(&digits.iter().collect::<String>(), 16).ok().and_then(char::from_u32);
    match after.first() {
        None => (None, 0),
        Some('x') => (hex(&after[1..after.len().min(3)]), after.len().min(3)),
        Some('u') if after.get(1) == Some(&'{') => match after.iter().position(|&c| c == '}') {
            Some(close) => (hex(&after[2..close]), close + 1),
            None => (None, after.len()),
        },
        Some('n') => (Some('\n'), 1),
        Some('t') => (Some('\t'), 1),
        Some('r') => (Some('\r'), 1),
        Some('0') => (Some('\0'), 1),
        Some(&other) => (Some(other), 1),
    }
}

/// Code with the spaces around `::` and before `(` taken out (`std :: env :: temp_dir ()`).
fn tight(code: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            let rest = chars[i..].iter().skip_while(|c| c.is_whitespace()).copied().collect::<String>();
            if rest.starts_with("::") || rest.starts_with('(') || out.ends_with("::") { i += 1; continue; }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// A string that is a path in the temporary directory, at its start or after `=` (`--out=/tmp/x`).
fn is_temporary_path(text: &str) -> bool {
    std::iter::once(text).chain(text.match_indices('=').map(|(at, _)| &text[at + 1..])).any(|text| {
        TEMPORARY_ROOTS.iter().any(|root| text.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
    })
}

/// The numbers (from 1) of the lines of `text` that name a place in the temporary directory.
fn lines_naming_the_temporary_directory(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut in_use = false;
    for (number, line) in lex(text).iter().enumerate() {
        let code = tight(&line.code);
        let trimmed = code.trim_start();
        let starts_use = ["use ", "pub use ", "pub(crate) use ", "pub(super) use "].iter().any(|u| trimmed.starts_with(u));
        in_use |= starts_use;
        // `temp_dir` as a path segment (`env::temp_dir`), called (`temp_dir()`) or imported,
        // also in a group over several lines; not a word that merely contains it, and not a
        // variable of that name.
        let temp_dir = code.match_indices("temp_dir").any(|(at, word)| {
            let before = code[..at].chars().next_back();
            let after = &code[at + word.len()..];
            if before.is_some_and(is_word) || after.starts_with(is_word) { return false; }
            code[..at].ends_with("::") || after.starts_with('(') || in_use
        });
        if in_use && code.contains(';') { in_use = false; }
        let path = line.strings.iter().any(|(text, _)| is_temporary_path(text));
        // Reading TMPDIR (`var`, `var_os`, `env!`, a constant holding the name); handing a
        // private folder to a child as its TMPDIR is allowed.
        let tmpdir = line.strings.iter().any(|(text, before)| {
            let before = tight(before);
            let before = before.trim_end();
            text == "TMPDIR" && !(before.ends_with(".env(") || before.ends_with(".env_remove("))
        });
        if temp_dir || path || tmpdir { found.push(number + 1); }
    }
    found
}

fn names_the_temporary_directory(line: &str) -> bool {
    !lines_naming_the_temporary_directory(line).is_empty()
}

fn sources(root: &Path, dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            let skipped = name.starts_with('.') || name == "target"
                || (dir == root && (name == "vendor" || name == "docs"));
            if !skipped { sources(root, &path, found); }
        } else if path.extension().is_some_and(|e| e == "rs") { found.push(path); }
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
        "pub(crate) use std::env::temp_dir as scratch;",
        "let path = temp_dir().join(\"part.solid\");",
        "let path = temp_dir ().join(\"part.solid\");",
        ".unwrap_or_else(std::env::temp_dir)",
        "let base = std :: env :: temp_dir();",
        "let base = std::env:: temp_dir ();",
        "let base = env ::temp_dir();",
        "let path = PathBuf::from(\"/tmp/part.solid\");",
        "let path = Path::new(\"/tmp\").join(name);",
        "let path = PathBuf::from(\"/private/tmp/part.solid\");",
        "let path = PathBuf::from(\"/var/tmp/part.solid\");",
        "let path = PathBuf::from(\"/private/var/tmp\");",
        "let path = PathBuf::from(\"/var/folders/jc/T/solid-x\");",
        "let path = Path::new(r\"/tmp/part.solid\");",
        "let path = Path::new(r#\"/tmp/part.solid\"#);",
        "cmd.arg(\"--out=/tmp/solid-x\");",
        "let base = std::env::var(\"TMPDIR\").unwrap();",
        "let base = std::env::var_os(\"TMPDIR\").unwrap();",
        "let base = env!(\"TMPDIR\");",
        "let base = option_env!(\"TMPDIR\");",
        "const TEMPORARY: &str = \"TMPDIR\";",
        "/* a note */ let base = std::env::temp_dir();",
        "let site = \"http://example\"; let base = std::env::temp_dir();",
        "let quote = '\"'; let base = std::env::temp_dir();",
        "let tab = '\\t'; let path = PathBuf::from(\"/tmp/x\");",
        "let path = Path::new(\"\\x2ftmp/canary\");",
        "let path = Path::new(\"\\u{2f}tmp/canary\");",
        "let path = Path::new(\"\\x2fvar\\x2ftmp\");",
        "let path = Path::new(b\"\\x2ftmp\");",
        "let base = std::env::var(\"TMP\\x44IR\");",
    ] {
        assert!(names_the_temporary_directory(line), "not found: {line}");
    }
    // An import spread over several lines, and the bare name used later: both lines are found.
    let spread = "use std::env::{\n    var,\n    temp_dir,\n};\nfn main() { let base = temp_dir(); let p = base.join(\"x\"); }";
    assert_eq!(lines_naming_the_temporary_directory(spread), [3, 5]);
    // A name bound first and joined on a later line: the binding is the line that is found.
    let bound = "let base = std::env::temp_dir();\nlet path = base.join(format!(\"solid-{}\", std::process::id()));";
    assert_eq!(lines_naming_the_temporary_directory(bound), [1]);
    // After a string that runs over several lines, code is read as code again.
    let long = "let words = \"one\n// two\";\nlet base = std::env::temp_dir();";
    assert_eq!(lines_naming_the_temporary_directory(long), [3]);
    for line in [
        "let place = TempPlace::new(\"export-guard\");",
        "let path = place.join(format!(\"solid-{}.stl\", std::process::id()));",
        "let temp_dir = TempPlace::new(\"x\");",
        "let path = temp_dir.join(\"part.solid\");",
        "fn my_temp_dir() -> PathBuf { place() }",
        "let shared = attempt_temp_dir_name;",
        "Command::new(exe).env(\"TMPDIR\", &dir).env(\"SOLID_LOCK_DIR\", &registry);",
        "Command::new(exe).env (\"TMPDIR\", &dir);",
        "Command::new(exe).env_remove(\"TMPDIR\");",
        "let path = PathBuf::from(\"parts/tmp/bracket.solid\");",
        "let path = PathBuf::from(\"/tmpl/x\");",
        "let path = PathBuf::from(\"/parts/var/tmp\");",
        "// let dir = std::env::temp_dir().join(\"solid\");",
        "/// A place under std::env::temp_dir() of its own.",
        "//! Never std::env::temp_dir().",
        "let place = TempPlace::new(\"x\"); // not std::env::temp_dir(), which every test shares",
        "let place = TempPlace::new(\"x\"); /* not std::env::temp_dir() */",
        "/* std::env::temp_dir() */ let x = 1;",
        "assert!(ok, \"std::env::temp_dir() is not used here\");",
        "assert!(ok, \"files went to /tmp in older versions\");",
        "let words = \"TMPDIR is read by the child\";",
        "let quote = '\"'; let place = TempPlace::new(\"x\"); // temp_dir()",
        "fn f<'a>(p: &'a Path) -> &'a Path { p }",
    ] {
        assert!(!names_the_temporary_directory(line), "found, but allowed: {line}");
    }
    // A string continued over two lines with `\\` reads as one: \"\\<newline>    /tmp/x\".
    let continued = "let path = Path::new(\"\\\n        /tmp/x\");";
    assert_eq!(lines_naming_the_temporary_directory(continued), [1]);
    for line in ["let words = \"a\\\\tmp\";", "let p = PathBuf::from(\"\\\\tmp\");"] {
        assert!(!names_the_temporary_directory(line), "found, but allowed: {line}");
    }
    let block = "/* A block comment\n   that mentions std::env::temp_dir()\n   and \"/tmp/x\" */\nlet x = 1;";
    assert!(lines_naming_the_temporary_directory(block).is_empty());
}

#[test]
fn a_name_left_by_an_earlier_run_is_passed_over_and_left_as_it_was() {
    let parent = TempPlace::new("stale-names");
    // An earlier run with the same process id left folders at the names the helper would take
    // next, with work in them.
    let first = TempPlace::next_number();
    let stale: Vec<PathBuf> = (first..first + 200)
        .map(|n| parent.join(format!("solid-probe-{}-{n}", std::process::id())))
        .collect();
    for path in &stale {
        std::fs::create_dir(path).unwrap();
        std::fs::write(path.join("left.solid"), "earlier").unwrap();
    }
    let fresh = TempPlace::inside(&parent, "probe");
    assert!(!stale.iter().any(|path| path == fresh.path()), "a stale folder was taken");
    assert!(fresh.is_dir() && std::fs::read_dir(&*fresh).unwrap().next().is_none(), "the new folder is not empty");
    let fresh_path = fresh.to_path_buf();
    drop(fresh);
    assert!(!fresh_path.exists());
    for path in &stale {
        assert_eq!(std::fs::read_to_string(path.join("left.solid")).unwrap(), "earlier", "the stale folder was touched");
    }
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

/// Review I, test 7 to keep: two owners one after the other, the first's folder removed early.
/// The second is not made at the first's path, and dropping the first leaves the second's work.
#[test]
fn an_old_place_never_removes_the_folder_of_a_later_one() {
    let parent = TempPlace::new("review-i-owners");
    let first = TempPlace::inside(&parent, "same");
    std::fs::remove_dir(first.path()).unwrap();
    let second = TempPlace::inside(&parent, "same");
    std::fs::write(second.join("result"), "second test").unwrap();
    assert_ne!(first.path(), second.path(), "a place was made at a path this process had handed out");
    drop(first);
    assert!(second.join("result").is_file(), "dropping the first removed the second test's live result");
}

/// A name alone is not ownership: a folder that another test or process made at the path after
/// this place's folder was removed is not this place's to remove.
#[test]
fn a_place_removes_only_the_folder_it_made() {
    let parent = TempPlace::new("owners");
    let place = TempPlace::inside(&parent, "mine");
    let path = place.to_path_buf();
    std::fs::remove_dir(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    std::fs::write(path.join("result"), "another test's").unwrap();
    assert!(!place.is_still_its_own());
    drop(place);
    assert_eq!(std::fs::read_to_string(path.join("result")).unwrap(), "another test's");
    // Nor a link put in its place.
    let place = TempPlace::inside(&parent, "linked");
    let linked = place.to_path_buf();
    let elsewhere = parent.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("result"), "kept").unwrap();
    std::fs::remove_dir(&linked).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &linked).unwrap();
    drop(place);
    assert_eq!(std::fs::read_to_string(elsewhere.join("result")).unwrap(), "kept");
}

/// Review I, second pass, finding 5: a child made by `fork` inherits a place and its open
/// folder; dropping it there must not remove the parent's live folder.
#[test]
fn a_child_process_never_removes_its_parents_folder() {
    unsafe extern "C" {
        fn fork() -> i32;
        fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
        fn _exit(status: i32) -> !;
    }
    let parent = TempPlace::new("forked");
    let place = TempPlace::inside(&parent, "parents");
    std::fs::write(place.join("result"), "the parent's").unwrap();
    let child = unsafe { fork() };
    assert!(child >= 0, "fork failed");
    if child == 0 {
        // The child drops what it inherited and ends at once, running nothing else.
        drop(place);
        drop(parent);
        unsafe { _exit(0) }
    }
    let mut status = -1;
    assert_eq!(unsafe { waitpid(child, &mut status, 0) }, child);
    assert_eq!(status, 0, "the child did not end cleanly");
    assert_eq!(std::fs::read_to_string(place.join("result")).unwrap(), "the parent's");
    // The parent still removes its own.
    let folder = place.to_path_buf();
    drop(place);
    assert!(!folder.exists());
}

#[test]
fn no_test_names_a_place_in_the_temporary_directory_itself() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    sources(root, root, &mut files);
    // Each member of the workspace is among what was read.
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let members = manifest.lines().find(|l| l.trim_start().starts_with("members")).expect("the workspace's members");
    for member in members.split('"').skip(1).step_by(2) {
        assert!(files.iter().any(|f| f.starts_with(root.join(member))), "the member {member} was not read");
    }
    // This file holds the forms as examples; the helper is the one place allowed.
    let exempt = [Path::new("app/src/tests/temp_places.rs"), Path::new("crates/model/tests/support/temp_place.rs")];
    let mut used = vec![false; ALLOWED.len()];
    let mut found = Vec::new();
    for file in files {
        let relative = file.strip_prefix(root).unwrap();
        if exempt.contains(&relative) { continue; }
        let text = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for number in lines_naming_the_temporary_directory(&text) {
            let line = lines[number - 1];
            match ALLOWED.iter().position(|(path, needle, _)| relative == Path::new(path) && line.contains(needle)) {
                Some(i) => used[i] = true,
                None => found.push(format!("{}:{}: {}", relative.display(), number, line.trim())),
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
