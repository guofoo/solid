mod sources {
use std::path::{Path, PathBuf};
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
}
