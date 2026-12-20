//! Display code may address triangles and segments by their view-local membership.
//! Modelling commands ask the engine or document what a picked surface means.

use std::path::Path;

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

/// The second dot of a range or struct update cannot start a field access.
fn field_dot(code: &str, offset: usize) -> bool {
    !code[..offset].ends_with('.')
}

fn violations(path: &str, source: &str) -> Vec<String> {
    // Comments out first: `m. // why` then `face_names` on the next line is the field to Rust.
    let code = production_lines(&super::sources::without_comments(source));
    let mut violations = Vec::new();
    for (offset, _) in code.match_indices('.') {
        if !field_dot(&code, offset) { continue; }
        let (field, next) = identifier(&code[offset + 1..]);
        let line = code[..offset].rsplit('\n').next().unwrap();
        let after = code[offset..].split('\n').next().unwrap();
        let line = format!("{line}{after}");
        if forbidden(path, field, next, &line) {
            let number = code[..offset].bytes().filter(|b| *b == b'\n').count() + 1;
            violations.push(format!("{path}:{number}: .{field}"));
        }
    }
    // Each statement with its lines joined, and the statements after it for a local.
    let statements = super::sources::statements(&code);
    let texts: Vec<&str> = statements.iter().map(|(_, text)| text.as_str()).collect();
    for (index, (number, statement)) in statements.iter().enumerate() {
        if let Some(form) = reads_name_text(statement, &texts[index + 1..(index + 1 + BINDING_REACH).min(texts.len())]) {
            violations.push(format!("{path}:{number}: {form}"));
        }
    }
    violations
}

/// How many statements after a `let` that holds a name's text the guard follows that local.
const BINDING_REACH: usize = 30;

/// Methods that search, compare or take apart text.
const SEARCHES: &[&str] = &[
    "as_bytes", "bytes", "char_indices", "chars", "cmp", "contains", "ends_with", "eq", "eq_ignore_ascii_case",
    "find", "match_indices", "matches", "ne", "parse", "partial_cmp", "replace", "rfind", "rmatches", "rsplit",
    "rsplit_once", "split", "split_at", "split_once", "split_terminator", "split_whitespace", "splitn",
    "starts_with", "strip_prefix", "strip_suffix", "trim_end_matches", "trim_matches", "trim_start_matches",
];
/// Methods that hand the same text on, to be searched by what follows.
const PASSES: &[&str] = &[
    "as_deref", "as_ref", "as_str", "borrow", "clone", "deref", "to_ascii_lowercase", "to_ascii_uppercase",
    "to_lowercase", "to_owned", "to_string", "to_uppercase", "trim", "trim_end", "trim_start", "unwrap",
    "unwrap_or_default", "expect",
];

/// After the closing parenthesis that matches the `(` at the start of `code`.
fn after_call(code: &str) -> Option<&str> {
    let mut depth = 0;
    for (at, c) in code.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => { depth -= 1; if depth == 0 { return Some(&code[at + 1..]); } }
            _ => {}
        }
    }
    None
}

/// The text after a name's text is searched or compared: `== "Top"`, `[..4]`, `.contains(..)`,
/// also through `.as_str()`, `.to_lowercase()` and the like.
fn searched(mut rest: &str) -> bool {
    loop {
        rest = rest.trim_start();
        if rest.starts_with("==") || rest.starts_with("!=") || rest.starts_with('[') { return true; }
        let Some(method) = rest.strip_prefix('.') else { return false };
        let (name, after) = identifier(method);
        if SEARCHES.contains(&name) { return true; }
        if !PASSES.contains(&name) { return false; }
        rest = if after.starts_with('(') { after_call(after).unwrap_or("") } else { after };
    }
}

/// The text before a name's text compares it, matches on it or binds it: `"Top" ==`, `matches!(`,
/// `match`, `let d =`. Returns the bound local for a `let`.
enum Before { Compared, Matched, Bound(String), Neither }

/// A match on a name's text has a string among its patterns: on the rest of the line or at the
/// start of an arm in the lines after it. A match on whether there is a name (`Some(name) =>`)
/// has none.
fn string_patterns(rest: &str, following: &[&str]) -> bool {
    rest.contains('"') || following.iter().take(8).any(|line| {
        let arm = line.trim_start();
        arm.starts_with('"') || arm.starts_with("Some(\"")
    })
}

fn before(text: &str) -> Before {
    let receiver = text.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '.' || c == '&' || c == '*');
    let ahead = receiver.trim_end().trim_end_matches(['&', '*', '(']).trim_end();
    if ahead.ends_with("==") || ahead.ends_with("!=") { return Before::Compared; }
    if ahead.ends_with("matches!") || ahead.ends_with("match") || receiver.trim_end().ends_with("matches!(") {
        return Before::Matched;
    }
    let Some(binding) = ahead.strip_suffix('=').map(str::trim_end).filter(|b| !b.ends_with(['=', '!', '<', '>'])) else { return Before::Neither };
    let words: Vec<&str> = binding.split_whitespace().collect();
    match words.as_slice() {
        [.., "let", name] | [.., "let", "mut", name] => Before::Bound(name.trim_end_matches(|c: char| c == ':').to_owned()),
        [.., "let", name, _ty] if name.ends_with(':') => Before::Bound(name.trim_end_matches(':').to_owned()),
        _ => Before::Neither,
    }
}

/// A local that holds a name's text, then searched or compared in the lines that follow.
fn local_searched(name: &str, lines: &[&str]) -> bool {
    lines.iter().any(|line| line.match_indices(name).any(|(at, _)| {
        let before_ok = !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.');
        let rest = &line[at + name.len()..];
        before_ok && !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
            && (searched(rest) || match before(&line[..at]) {
                Before::Compared => true,
                Before::Matched => string_patterns(rest, &[]),
                _ => false,
            })
    }))
}

/// A line that reads what a name says: the text of `.description` or of the engine's
/// `face_description`/`edge_description`, compared, matched, searched or held in a local that
/// is; the `Debug` text of anything searched; a mesh or name taken apart by a pattern.
fn reads_name_text(line: &str, following: &[&str]) -> Option<&'static str> {
    for (at, _) in line.match_indices(".description") {
        if !field_dot(line, at) { continue; }
        let rest = &line[at + ".description".len()..];
        if rest.starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '(') { continue; }
        if searched(rest) { return Some("a name's text searched or compared"); }
        match before(&line[..at]) {
            Before::Compared => return Some("a name's text compared"),
            Before::Matched if string_patterns(rest, following) => return Some("a name's text matched"),
            Before::Bound(local) if local_searched(&local, &[&[rest][..], following].concat()) =>
                return Some("a name's text held in a local that is searched"),
            _ => {}
        }
    }
    for accessor in ["face_description(", "edge_description("] {
        for (at, _) in line.match_indices(accessor) {
            let Some(rest) = after_call(&line[at + accessor.len() - 1..]) else { continue };
            let closure = rest.find('|').and_then(|open| {
                let name = identifier(&rest[open + 1..]).0;
                let body = rest[open + 1..].split_once('|')?.1;
                (!name.is_empty()).then(|| local_searched(name, &[body]))
            });
            if searched(rest) || rest.trim_start().starts_with("== Some") || rest.trim_start().starts_with("!= Some")
                || closure == Some(true) || match before(&line[..at]) {
                    Before::Compared => true,
                    Before::Matched => string_patterns(rest, following),
                    _ => false,
                } {
                return Some("a name's text from the engine searched or compared");
            }
            if let Before::Bound(local) = before(&line[..at]) {
                if local_searched(&local, &[&[rest][..], following].concat()) { return Some("a name's text held in a local that is searched"); }
            }
        }
    }
    for (at, _) in line.match_indices("format!(") {
        let call = &line[at + "format!".len()..];
        let Some(text) = call.strip_prefix("(\"").and_then(|t| t.split('"').next()) else { continue };
        if text.contains(":?") && after_call(call).is_some_and(searched) {
            return Some("the Debug text of a value searched");
        }
    }
    for name in ["Mesh", "PickName", "SurfaceName", "EdgeInfo", "FaceInfo"] {
        if line.match_indices(name).any(|(at, _)| {
            !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
                && line[at + name.len()..].trim_start().starts_with('{')
        }) {
            return Some("an engine mesh or name taken apart by a pattern");
        }
    }
    None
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

/// Review H, finding 3: the seven lines the reviewer added to `app/src/picks.rs`, each caught,
/// with their neighbours; and the ways the window shows a name, which pass.
#[test]
fn the_guard_catches_a_name_read_in_each_way_code_would_write_it() {
    let path = "app/src/picks.rs";
    for code in [
        // The reviewer's seven.
        "fn a(m: &Mesh) -> bool { m.face_names[0].is_some() }",
        "fn b(m: &Mesh, i: usize) -> bool { m.face_description(i).is_some_and(|d| d.starts_with(\"Hole\")) }",
        "fn c(m: &Mesh) -> bool { let solid_engine::Mesh { face_names, .. } = m; face_names[0].is_some() }",
        "fn d(n: &PickName) -> bool { matches!(n.description.as_str(), \"Top\") }",
        "fn e(n: &PickName) -> bool { n.description == \"Top\" }",
        "fn f(n: &PickName) -> bool { let d = &n.description; d.contains(\"Hole\") }",
        "fn g(m: &Mesh, i: usize) -> bool { m.edge_name(i).is_some_and(|n| format!(\"{n:?}\").contains(\"Hole\")) }",
        // Review I2: the five of its second pass; the last, a comment after the dot, was missed.
        "fn branch(n: &PickName)->bool { n.description == String::from(\"Top\") }",
        "fn branch2(n: &PickName)->bool { \"Top\" == n.description }",
        "fn branch3(n: &PickName)->bool { n.description.eq(\"Top\") }",
        "fn branch4(n: &PickName)->bool { matches!(&*n.description, \"Top\") }",
        "fn branch5(m: &Mesh)->bool { let table = &m. // NEW5\nface_names; table[0].is_some() }",
        // And theirs: a block comment, a doc comment, a statement over three lines.
        "let table = &m. /* the names */ face_names;",
        "let table = &m\n    /// why\n    .edge_names;",
        "let found = name\n    .description\n    == \"Top\";",
        "if mesh\n    .face_description(i)\n    .is_some_and(|d| d.contains(\"Hole\")) { }",
        // Their neighbours.
        "if \"Top\" == name.description { }",
        "if name.description != \"Top\" { }",
        "match name.description.as_str() { \"Top\" => 1, _ => 2 }",
        "let found = name.description.to_lowercase().contains(\"hole\");",
        "match name.description.as_str() {\n        \"Top\" => 1,\n        _ => 2,\n    }",
        "let words = name.description.as_str().split(' ');",
        "if mesh.edge_description(e) == Some(\"the rim\") { }",
        "let text = mesh.face_description(i).unwrap();\n    if text.ends_with(\"wall\") { }",
        "let label = name.description.clone();\n    let x = 1;\n    if label == \"Top\" { }",
        "let d: &str = &name.description;\n    match d { \"Top\" => {} _ => {} }",
        "mesh.face_description(i).map(|text| text.contains(\"Hole\"))",
        "name.ends[0]",
        "&list[..name.ends.len()]",
        "0..name.ends.len()",
        "&name.faces[..2]",
        "&list[..name.description.find('x').unwrap()]",
        "let PickName { faces, .. } = name;",
        "if format!(\"{:?}\", name).starts_with(\"PickName\") { }",
    ] {
        assert!(!violations(path, code).is_empty(), "not caught: {code}");
    }
    for code in [
        "label.set_text(cx, &name.description);",
        "format!(\"Selected {}\", name.description)",
        "let text = name.description.clone();\n    self.status(cx, &text);",
        "let name = mesh.face_description(i).unwrap().to_owned();",
        "Some(name) => name.to_owned(),",
        "log!(\"{name:?}\");",
        "let shown = format!(\"{:?}\", tool);",
        "if status.contains(\"Hole\") { }",
        "point.name = description.map_or_else(|| format!(\"Face {origin}\"), str::to_owned);",
        "let description = surface.details.description;",
        "fn source_description(&self) -> String { self.name.clone() }",
        "let mesh = Mesh::default();",
        "Ok(match pick.details.description {\n        Some(name) => name.to_owned(),\n        None => format!(\"{kind} {}\", pick.origin),\n    })",
    ] {
        assert!(violations(path, code).is_empty(), "a false alarm: {code}: {:?}", violations(path, code));
    }
}

#[test]
fn the_guard_allows_locals_after_a_range_or_struct_update() {
    let alarms = [
        "let first = &text[..ends.first().copied().unwrap_or(text.len())];",
        "for i in 0..ends.len() { }",
        "&list[.. ends.len()]",
        "let n = faces.len(); &all[..faces.len()]",
        "&list[..description.find('x').unwrap()]",
        "Record { id: 1, ..ends }",
    ].into_iter().filter(|code| !violations("app/src/picks.rs", code).is_empty()).collect::<Vec<_>>();
    assert!(alarms.is_empty(), "false alarms: {alarms:#?}");
}

#[test]
fn the_window_asks_the_engine_for_pick_meaning() {
    // The walk the three source guards share, kept to the window's crates: the engine and the
    // document are where names are read, by design.
    let root = super::sources::root();
    let mut found = Vec::new();
    for file in super::sources::rust_files() {
        let path = file.strip_prefix(root).unwrap();
        if !(path.starts_with("app") || path.starts_with("crates/viewport")) { continue; }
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

/// N-425. Each call has a row in mass_properties::about::digits. The side
/// and centre writers run once per axis. Also catch direct low-level
/// rounding, or handing an unrounded measure to the plain number writer.
#[test]
fn every_bounded_writer_has_a_digit_table() {
    use super::sources::{rust_files, root, code_alone};
    let mut sites = Vec::new();
    for path in rust_files() {
        let file = path.strip_prefix(root()).unwrap();
        if !file.starts_with("app/src") || test_source(file) { continue; }
        let text = std::fs::read_to_string(&path).unwrap();
        let code = code_alone(&production_lines(&text));
        let mut function = "";
        for line in code.lines() {
            if let Some((_,name)) = line.split_once("fn ") {
                function = name.split('(').next().unwrap();
            }
            let compact = line.split_whitespace().collect::<String>();
            for token in ["measure_text(", "fields::edge_length(", ".readable(", "rounded_within(", ".shown(", "show_within("] {
                if compact.contains(&format!("fn{token}")) { continue; }
                for _ in compact.match_indices(token) {
                    sites.push(format!("{} {function} {token}",file.display()));
                }
            }
            for tail in compact.split("show_number(").skip(1) {
                let arg = tail.split(')').next().unwrap();
                if arg.contains(".value") || arg.contains("face.area") || arg.contains("edge.length") || (function == "picked_note" && arg == "total") {
                    sites.push(format!("{} {function} raw {arg}",file.display()));
                }
            }
        }
    }
    let mut expected = vec![
        "app/src/fields.rs measure_text .readable(",
        "app/src/mass_properties.rs has_volume .readable(",
        "app/src/mass_properties.rs has_area .readable(",
        "app/src/mass_properties.rs size_and_volume measure_text(", // XYZ
        "app/src/mass_properties.rs size_and_volume measure_text(", // volume
        "app/src/mass_properties.rs area_and_centre measure_text(", // area
        "app/src/mass_properties.rs area_and_centre measure_text(", // centre
        "app/src/mass_properties.rs body_mass measure_text(",
        "app/src/fields.rs edge_length measure_text(",
        "app/src/parts.rs part_caption fields::edge_length(",
        "app/src/measurement.rs measurement_point fields::edge_length(",
        "app/src/parts.rs part_caption measure_text(", // face
        "app/src/parts.rs picked_note measure_text(", // both totals
    ];
    expected.sort();
    sites.sort();
    assert_eq!(sites, expected, "Check none, one and all digits at each writer");
}
