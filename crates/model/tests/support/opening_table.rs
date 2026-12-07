//! The table of how a stored sketch opens (N-119, review Z's finding 1): every sketch version the
//! reader branches on, by how far the stored pose is from its relations, by one relation of each
//! family the legacy paths treat apart. Shared with the build of `main` that wrote
//! `opening_quietly-main.tsv`.
#![allow(dead_code)]
use solid_model::Document;
use std::collections::BTreeSet;

/// The versions on either side of every threshold the reader branches on, read from the reader's
/// own source: the `*_SINCE` constants and the literal versions in the sketch reader.
pub fn versions() -> Vec<u64> {
    let consts = include_str!("../../src/file.rs");
    let sketch = include_str!("../../src/file/sketch.rs");
    let value = |name: &str| -> Option<u64> {
        let at = consts.find(&format!("const {name}: u64 = "))
            .map(|i| (consts, i)).or_else(|| sketch.find(&format!("const {name}: u64 = ")).map(|i| (sketch, i)))?;
        let rest = &at.0[at.1..];
        let rest = &rest[rest.find("= ").unwrap() + 2..];
        let token: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        token.parse().ok()
    };
    let mut thresholds = BTreeSet::new();
    for op in ["version >= ", "version < ", "version > ", "version <= "] {
        for (i, _) in sketch.match_indices(op) {
            let token: String = sketch[i + op.len()..].chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':').collect();
            let token = token.trim_start_matches("super::");
            if let Some(n) = token.parse::<u64>().ok().or_else(|| value(token)) { thresholds.insert(n); }
        }
    }
    let current = value("SPLIT_JUNCTION_SINCE").expect("the current version");
    let mut out = BTreeSet::from([1, current]);
    for n in thresholds { out.insert(n.saturating_sub(1).max(1)); out.insert(n); }
    out.into_iter().filter(|&v| v <= current).collect()
}

/// How far the stored pose is from its relations.
pub const STATES: [(&str, f64); 3] = [("floor", 0.), ("inside", 1e-9), ("outside", 1e-3)];
/// One relation of each family: a coincident pair, an angle (for 8 and later with the corner flag
/// and without it), a typed length.
pub const FAMILIES: [&str; 4] = ["coincident", "angle", "angle-unflagged", "length"];

/// The file of one cell, or None where the family does not apply to the version.
pub fn file(version: u64, family: &str, off: f64) -> Option<String> {
    if family == "angle-unflagged" && version < 8 { return None; }
    let (points, curves, relations) = match family {
        "coincident" => (
            format!("{{\"id\":1,\"at\":[0,0]}},{{\"id\":2,\"at\":[10,0]}},{{\"id\":3,\"at\":[{:?},{:?}]}},{{\"id\":4,\"at\":[7,6]}}", 10. + off, off),
            "{\"id\":1,\"type\":\"line\",\"a\":1,\"b\":2},{\"id\":2,\"type\":\"line\",\"a\":3,\"b\":4}",
            "{\"id\":1,\"type\":\"fix\",\"point\":1},{\"id\":2,\"type\":\"coincident\",\"a\":2,\"b\":3}".to_string(),
        ),
        "angle" | "angle-unflagged" => {
            let a = 60f64.to_radians() + off / 10.;
            (
                format!("{{\"id\":1,\"at\":[0,0]}},{{\"id\":2,\"at\":[10,0]}},{{\"id\":3,\"at\":[{:?},{:?}]}}", 10. * a.cos(), 10. * a.sin()),
                "{\"id\":1,\"type\":\"line\",\"a\":1,\"b\":2},{\"id\":2,\"type\":\"line\",\"a\":1,\"b\":3}",
                "{\"id\":1,\"type\":\"fix\",\"point\":1},{\"id\":2,\"type\":\"horizontal\",\"curve\":1},{\"id\":3,\"type\":\"angle\",\"a\":1,\"b\":2,\"value\":60.0}".to_string(),
            )
        }
        _ => (
            format!("{{\"id\":1,\"at\":[0,0]}},{{\"id\":2,\"at\":[{:?},0]}}", 10. + off),
            "{\"id\":1,\"type\":\"line\",\"a\":1,\"b\":2}",
            "{\"id\":1,\"type\":\"fix\",\"point\":1},{\"id\":2,\"type\":\"horizontal\",\"curve\":1},{\"id\":3,\"type\":\"length\",\"curve\":1,\"value\":10.0}".to_string(),
        ),
    };
    let flag = if family == "angle" && version >= 8 { ",\"coincident_corner_angles\":true" } else { "" };
    Some(format!(
        "{{\"format\":\"solid-document\",\"version\":{version},\"items\":[{{\"id\":1,\"name\":\"Profile\",\"position\":[0,0,0],\"rotation\":[0,0,0],\
         \"visible\":true,\"color\":[1,2,3],\"sketch\":{{\"plane\":\"xy\"{flag},\"points\":[{points}],\"curves\":[{curves}],\"constraints\":[{relations}],\"outlines\":[]}}}}]}}"
    ))
}

/// What opening a cell's file does: refused, or whether the document is marked changed and what
/// is said.
pub fn opened(text: &str) -> (String, Option<Document>) {
    match Document::from_json(text) {
        Ok(doc) => (format!("modified {} notes {:?}", doc.is_modified(), doc.open_notes()), Some(doc)),
        Err(e) => (format!("refused {e}"), None),
    }
}

/// Every cell: key, file.
pub fn cells() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for v in versions() {
        for (state, off) in STATES {
            for family in FAMILIES {
                if let Some(text) = file(v, family, off) { out.push((format!("v{v} {state} {family}"), text)); }
            }
        }
    }
    out
}
