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
        // Of trim2's cells as main (v0.34.1) wrote them, the 12 whose save on this build moves a
        // pose number (by less than the tolerance, N-119); the other 276 save to their own bytes.
        // And the fixtures of MOVING_FIXTURES.
        || moving_cell(path).is_some()
}

/// trim2's opens-as-main cells that this build's save moves, each with the largest move of a
/// pose number (mm), as measured at 05:43 on 2026-12-06 (G6). Held to their own text, as old
/// files are; every other cell keeps the byte check of a product file.
pub const MOVING_CELLS: [(&str, f64); 12] = [
    ("ArcArc_Coincident_plain_fixed_Ordinary", 1.7763568394002505e-13),
    ("ArcArc_Coincident_plain_free_Ordinary", 5.398348434937361e-12),
    ("ArcArc_Coincident_tangent_fixed_Ordinary", 8.524736472281802e-12),
    ("ArcArc_Coincident_tangent_free_Ordinary", 8.524736472281802e-12),
    ("CircleArc_PointOn_plain_free_Ordinary", 5.632827537738194e-12),
    ("CircleArc_PointOn_tangent_fixed_Ordinary", 9.043059634450401e-10),
    ("CircleCircle_None_tangent_free_Ordinary", 3.419486915845482e-12),
    ("LineArc_Coincident_plain_fixed_Ordinary", 1.7763568394002505e-14),
    ("LineArc_Coincident_plain_free_Ordinary", 5.3290705182007514e-14),
    ("LineArc_Coincident_tangent_fixed_Ordinary", 1.1212364370294381e-11),
    ("LineArc_Coincident_tangent_free_Ordinary", 1.1212364370294381e-11),
    ("LineCircle_None_tangent_free_Ordinary", 6.95266066941258e-12),
];

/// Fixtures that other branches saved by a build without the settle, whose save on this build
/// moves pose numbers (N-119), each with the largest move (mm), measured on the merge 3d73bd62.
/// `lever-firstround` (step2): in Sketch 1 point 1 is Coincident with the fixed point 2 and was
/// stored 3.06e-11 mm off it, and in Sketch 2 point 1 is Coincident through point 4 with the
/// fixed point 5 and was stored 7.50e-11 mm off it; each is stored at the fixed place, and
/// Sketch 1's points 3, 6, 7, 8 and 9 (the 80 mm distance and the tangent arcs' ends) are solved
/// on to the floor from there: 14 numbers.
pub const MOVING_FIXTURES: [(&str, f64); 1] = [
    ("crates/model/tests/step_seams/lever-firstround.solid", 7.496225862269057e-11),
];

/// The largest move recorded for a moving cell or a moving fixture at `path`.
pub fn moving_cell(path: &str) -> Option<f64> {
    if let Some(&(_, largest)) = MOVING_FIXTURES.iter().find(|(fixture, _)| *fixture == path) { return Some(largest); }
    let name = path.strip_prefix("crates/model/tests/fixtures/opens-as-main/cells/")?.strip_suffix(".solid")?;
    MOVING_CELLS.iter().find(|(cell, _)| *cell == name).map(|&(_, largest)| largest)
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
