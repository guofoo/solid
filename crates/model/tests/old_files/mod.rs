//! Old files (N-122): the notes' parts and the fixtures copied from them, as their designers and
//! reviewers wrote them. Their record (`old_files.txt`) was written by a build of `main` before
//! N-119 (at 977d1924): for each, its save with every sketch pose number masked, hashed; the pose
//! numbers that save wrote other than as stored; and each sketch's freedom and lists.
//! Shared by sketch_file_roundtrip.rs and lever_fillet/compatibility.rs.
#![allow(dead_code)]

use makepad_strict_json::Value;
use solid_model::Document;
use std::collections::BTreeMap;

pub fn is_old(path: &str) -> bool {
    path.starts_with("docs/notes/") || path.starts_with("crates/model/tests/fixtures/by-hand-5/")
        // fillet2's lever with a hair 1e-8 mm across, kept as main wrote it (recorded at f8f9954b).
        || path == "crates/model/tests/lever_fillet/hair-across-1e-8.solid"
        // trim2's record of how main opens its cells: the cells as main (v0.34.1) wrote them, held
        // to their own text, which is main's save (opens_as_main's corpus.txt: "same_bytes true").
        || path.starts_with("crates/model/tests/fixtures/opens-as-main/")
}

fn num(v: &Value) -> Option<f64> {
    match v { Value::Int(i) => Some(*i as f64), Value::F64(x) => Some(*x), _ => None }
}

/// A sketch's pose numbers: each point's two coordinates and each circle's radius, keyed by
/// item, kind, id and place.
pub type Pose = BTreeMap<(u64, char, u64, usize), f64>;

/// The document with its sketch pose numbers taken out, and those numbers.
pub fn split(text: &str) -> (String, Pose) { split_picks(text, false) }

/// As `split`, and with `picks` the points a feature stores to find its edges again
/// (`"edges": [[x, y, z], ...]`), which are measured on the built body, taken out too (kind 'e').
pub fn split_picks(text: &str, picks: bool) -> (String, Pose) {
    let mut v = makepad_strict_json::parse_depth(text.trim_start_matches('\u{feff}').as_bytes(), 64).unwrap();
    let mut pose = Pose::new();
    if let Value::Obj(top) = &mut v {
        for (k, items) in top.iter_mut() {
            let (true, Value::Arr(items)) = (k == "items", items) else { continue };
            for item in items.iter_mut() {
                let id = item.get("id").and_then(|i| i.as_u64()).unwrap_or(0);
                let Value::Obj(fields) = item else { continue };
                for (k, feature) in fields.iter_mut() {
                    let Value::Obj(feature) = feature else { continue };
                    if picks && k != "sketch" {
                        for (f, edges) in feature.iter_mut() {
                            let (true, Value::Arr(edges)) = (f == "edges", edges) else { continue };
                            for (i, e) in edges.iter_mut().enumerate() {
                                let Value::Arr(e) = e else { continue };
                                for (j, x) in e.iter_mut().enumerate() {
                                    pose.insert((id, 'e', i as u64, j), num(x).unwrap());
                                    *x = Value::Null;
                                }
                            }
                        }
                    }
                    let (true, sketch) = (k == "sketch", feature) else { continue };
                    for (k, list) in sketch.iter_mut() {
                        let Value::Arr(list) = list else { continue };
                        for entry in list.iter_mut() {
                            let n = entry.get("id").and_then(|i| i.as_u64()).unwrap_or(0);
                            let Value::Obj(e) = entry else { continue };
                            for (f, value) in e.iter_mut() {
                                match (k.as_str(), f.as_str(), &mut *value) {
                                    ("points", "at", Value::Arr(at)) => for (i, x) in at.iter_mut().enumerate() {
                                        pose.insert((id, 'p', n, i), num(x).unwrap());
                                        *x = Value::Null;
                                    },
                                    ("curves", "radius", r) => {
                                        pose.insert((id, 'r', n, 0), num(r).unwrap());
                                        *r = Value::Null;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut masked = String::new();
    v.write_into(&mut masked);
    (masked, pose)
}

/// FNV-1a, 64 bits.
pub fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// Each sketch's state, freedom, free points and radii and redundant relations, or the
/// relations a refusal names as failing.
pub fn lists(doc: &Document) -> String {
    let mut out = Vec::new();
    for item in doc.items() {
        if item.is_body() { continue; }
        let Some(g) = doc.sketch_geometry(item.id) else { continue };
        out.push(match g.inspect(None) {
            Ok(s) => format!("{}:{:?} {} {:?} {:?} {:?}", item.id, s.state, s.freedom, s.free_points, s.free_radii, s.redundant),
            Err(e) => format!("{}:refused {:?} {:?}", item.id, e.failing, e.collapsed_curve),
        });
    }
    out.join("; ")
}

/// A line of the record: path, hash of the masked save, the save's pose numbers that are
/// not the stored ones, the lists.
pub fn line(path: &str, text: &str) -> String {
    let doc = Document::from_json(text).unwrap();
    let saved = doc.save_snapshot().into_document().to_json();
    let (masked, pose) = split(&saved);
    let stored = split(text).1;
    let moved: Vec<String> = pose.iter().filter(|(k, v)| stored.get(k) != Some(v))
        .map(|(k, v)| format!("{}/{}/{}/{}={v:?}", k.0, k.1, k.2, k.3)).collect();
    format!("{path}\t{:016x}\t{}\t{}", hash(&masked), moved.join(","), lists(&doc))
}
