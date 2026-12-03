//! Display code may address triangles and segments by their view-local membership.
//! Modelling commands ask the engine or document what a picked surface means.

use std::path::{Path, PathBuf};

const DRAWING_MEMBERSHIP: &[(&str, &str)] = &[
    ("app/src/replies.rs", "copies the draw buffers into the viewport"),
    ("crates/viewport/src/view/picking.rs", "builds the pick index and reverse draw membership"),
    ("crates/viewport/src/view/parts.rs", "maps a hit triangle to its view-local face"),
    ("crates/viewport/src/view/parts/edges.rs", "maps a hit segment to its view-local edge"),
];

const OTHER_FIELDS: &[(&str, &str, &str)] = &[
    ("app/src/part_sketch.rs", "e.faces.contains(&triangle.face)", "matches projected sketch edges to projected fill"),
    ("crates/viewport/src/view.rs", "shown.render.faces", "draws uploaded face buffers"),
    ("crates/viewport/src/view.rs", "node.role = a11y_tree::Role::Canvas", "sets the accessibility role"),
    ("crates/viewport/src/view/replacement.rs", "self.faces", "uploads a face draw buffer"),
];

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { sources(&path, found); }
        else if path.extension().is_some_and(|e| e == "rs") { found.push(path); }
    }
}

fn test_source(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == "tests")
        || path.file_name().and_then(|name| name.to_str())
            .is_some_and(|name| name == "tests.rs" || name.ends_with("_tests.rs"))
}

/// Blank out inline tests and full-line comments while keeping line numbers.
fn production_lines(source: &str) -> String {
    let mut lines = source.lines().peekable();
    let mut test_indent = None;
    let mut code = String::new();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if trimmed == "#[cfg(test)]" && lines.peek().is_some_and(|next| {
            let next = next.trim_start();
            next == "#[test]" || next.starts_with("mod ")
        }) {
            test_indent = Some(indent);
        } else if let Some(test) = test_indent {
            if indent == test && (trimmed.starts_with('}') || trimmed.starts_with("mod ") && trimmed.ends_with(';')) {
                test_indent = None;
            }
        } else if !trimmed.starts_with("//") {
            code.push_str(line);
        }
        code.push('\n');
    }
    code
}

fn identifier(code: &str) -> (&str, &str) {
    let code = code.trim_start();
    let end = code.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(code.len());
    (&code[..end], code[end..].trim_start())
}

fn forbidden(path: &str, field: &str, next: &str, line: &str) -> bool {
    if OTHER_FIELDS.iter().any(|&(file, needle, _)| path == file && line.contains(needle)) {
        return false;
    }
    match field {
        "face_of" | "edge_of" => !DRAWING_MEMBERSHIP.iter().any(|&(file, _)| path == file),
        "face_info" | "edge_info" | "face_names" | "edge_names" | "captured" | "named_root"
        | "role" | "parents" | "curve_labels" | "removed_owners" => true,
        "faces" | "ends" => !next.starts_with('('),
        "description" => {
            let method = next.strip_prefix('.').map(|suffix| identifier(suffix).0);
            next.starts_with('[') || matches!(method,
                Some("as_bytes" | "contains" | "ends_with" | "find" | "matches" | "parse" |
                     "split" | "split_at" | "split_once" | "split_whitespace" | "starts_with" |
                     "strip_prefix" | "strip_suffix" | "trim_start_matches" | "trim_end_matches"))
        }
        _ => false,
    }
}

fn violations(path: &str, source: &str) -> Vec<String> {
    let code = production_lines(source);
    let mut violations = Vec::new();
    for (offset, _) in code.match_indices('.') {
        let (field, next) = identifier(&code[offset + 1..]);
        let line = code[..offset].rsplit('\n').next().unwrap();
        let after = code[offset..].split('\n').next().unwrap();
        let line = format!("{line}{after}");
        if forbidden(path, field, next, &line) {
            let number = code[..offset].bytes().filter(|b| *b == b'\n').count() + 1;
            violations.push(format!("{path}:{number}: .{field}"));
        }
    }
    violations
}

#[test]
fn the_guard_distinguishes_lookup_and_parsing_from_drawing_and_display_text() {
    let path = "app/src/picks.rs";
    for code in [
        "mesh.face_info[face]", "mesh . edge_names .get(edge)", "body.mesh\n    .named_root",
        "name.faces[0].parents", "surface.role.strip_prefix(\"instance \")",
        "name.description\n    .split_once(\" of \")", "mesh.captured.clone()",
    ] {
        assert!(!violations(path, code).is_empty(), "{code}");
    }
    for code in ["mesh.flat_face_normal(part)", "plane.support.faces()", "name.description.clone()"] {
        assert!(violations(path, code).is_empty(), "{code}");
    }
    assert!(violations("app/src/replies.rs", "mesh.face_of.clone()").is_empty());
    assert!(!violations(path, "mesh.face_of[3]").is_empty());
    assert!(!violations(path, "#[cfg(test)]\nmod tests;\nfn model() { mesh.face_info[3]; }").is_empty());
    assert!(violations(path, "#[cfg(test)]\nmod tests {\n    fn fixture() { mesh.face_info[3]; }\n}").is_empty());
}

#[test]
fn the_window_asks_the_engine_for_pick_meaning() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    sources(&root.join("app/src"), &mut files);
    sources(&root.join("crates/viewport/src"), &mut files);
    files.sort();
    let mut found = Vec::new();
    for file in files {
        let path = file.strip_prefix(root).unwrap();
        // Fixtures can assemble or inspect synthetic meshes and saved identities.
        if test_source(path) { continue; }
        let code = std::fs::read_to_string(&file).unwrap();
        found.extend(violations(path.to_str().unwrap(), &code));
    }
    assert!(found.is_empty(), "use an engine or document pick query:\n{}", found.join("\n"));
}

/// Replace Reference and Use Pick ask the document whether a sketch may move onto a face
/// (`check_sketch_move`, which knows the part a face belongs to and the part a sketch's
/// feature is joined to) and never work out a part, a stock or a parent themselves.
#[test]
fn replace_reference_asks_the_document_which_part_a_face_belongs_to() {
    let code = production_lines(include_str!("../finish/face_sketch.rs"));
    assert!(code.contains("check_sketch_move("), "the window must ask the document");
    for worked_out in ["parent_of(", "root_of(", "sketch_stock(", "part_of(", "inputs_of(", "check_sketch_support("] {
        assert!(!code.contains(worked_out), "app/src/finish/face_sketch.rs works out {worked_out}: ask check_sketch_move");
    }
}
