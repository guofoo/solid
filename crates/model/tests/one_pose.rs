//! One pose (decisions N-117, N-119): what a sketch's relations make one is stored as one
//! number, the pose is solved on to the floor, and that pose is what is stored, drawn and handed
//! on. Held by every tracked sketch, from the list the build before N-119 wrote
//! (`one_pose-lists.txt`: file, item, state, freedom, free points, free radii, redundant).
use solid_engine::{Constraint, Curve, SettleOutcome, SketchGeometry, P2};
use solid_model::Document;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

/// The tracked sketches and what the build before N-119 said of each.
fn table() -> BTreeMap<String, Vec<(u64, String)>> {
    let mut out: BTreeMap<String, Vec<(u64, String)>> = BTreeMap::new();
    for line in include_str!("one_pose-lists.txt").lines() {
        let mut f = line.splitn(3, '\t');
        let (file, item, rest) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        out.entry(file.to_owned()).or_default().push((item.parse().unwrap(), rest.to_owned()));
    }
    out
}

fn open(text: &str, file: &str) -> Document {
    Document::from_json(text).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn lists(doc: &Document, item: u64) -> String {
    match doc.sketch_state(item) {
        Some(s) => format!("{:?}\t{}\t{:?}\t{:?}\t{:?}", s.state, s.freedom, s.free_points, s.free_radii, s.redundant),
        None => "refused".into(),
    }
}

fn sketch_ids(doc: &Document) -> Vec<u64> {
    doc.items().iter().filter(|i| !i.is_body() && doc.sketch_geometry(i.id).is_some()).map(|i| i.id).collect()
}

#[test]
fn every_tracked_sketch_keeps_its_freedom_and_redundant_relations() {
    let mut failures = Vec::new();
    let mut count = 0;
    for (file, sketches) in table() {
        let text = std::fs::read_to_string(root().join(&file)).unwrap();
        let first = open(&text, &file);
        let again = open(&first.to_json(), &file);
        for (item, old) in &sketches {
            count += 1;
            for (when, doc) in [("opened", &first), ("saved and opened", &again)] {
                let now = lists(doc, *item);
                if &now != old { failures.push(format!("{file} item {item} {when}: {now} (was {old})")); }
            }
        }
        assert_eq!(sketch_ids(&first), sketches.iter().map(|s| s.0).collect::<Vec<_>>(), "{file}");
    }
    assert_eq!(count, 285);
    assert!(failures.is_empty(), "{} of {count} sketches changed:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn a_saved_pose_opens_and_saves_to_the_same_bytes_twice_over() {
    let mut failures = Vec::new();
    let mut modified = Vec::new();
    for file in table().keys() {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        let first = open(&text, file).to_json();
        let second = open(&first, file).to_json();
        let third = open(&second, file).to_json();
        if second != first || third != second { failures.push(file.clone()); }
        if open(&text, file).is_modified() { modified.push(file.clone()); }
    }
    assert!(failures.is_empty(), "saving again changed the bytes: {failures:?}");
    // The two the build before N-119 marked changed on opening too: their sketches miss their
    // dimensions as stored and are repaired, with the open note saying so.
    assert_eq!(modified, ["docs/notes/2026-12-04/by-hand-9/parts/plate-repaired.solid", "docs/notes/2026-12-04/by-hand-9/parts/plate.solid"]);
}

fn at(g: &SketchGeometry, id: u32) -> P2 { g.points.iter().find(|r| r.0 == id).unwrap().1 }
fn circle(g: &SketchGeometry, id: u32) -> Option<f64> {
    g.curves.iter().find_map(|&(k, c)| match c { Curve::Circle { radius, .. } if k == id => Some(radius), _ => None })
}

/// The equalities stored as two numbers in one sketch, by kind.
fn two_numbers(g: &SketchGeometry, out: &mut BTreeMap<&'static str, (usize, usize)>) {
    let mut count = |kind: &'static str, same: bool| { let e = out.entry(kind).or_default(); e.0 += 1; e.1 += usize::from(!same); };
    for &(_, c) in &g.constraints {
        match c {
            Constraint::Coincident(a, b) | Constraint::Distance(a, b, 0.) => count("coincident", at(g, a) == at(g, b)),
            Constraint::Equal(a, b) => if let (Some(r), Some(s)) = (circle(g, a), circle(g, b)) { count("equal circles", r == s) },
            Constraint::Radius(c, v) => if let Some(r) = circle(g, c) { count("typed circle radius", r == v) },
            Constraint::Diameter(c, v) => if let Some(r) = circle(g, c) { count("typed circle diameter", r == v * 0.5) },
            _ => {}
        }
    }
}

#[test]
fn what_the_relations_make_one_is_stored_as_one_and_moved_less_than_the_tolerance() {
    let mut kinds = BTreeMap::new();
    let mut outcomes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut largest = (0f64, String::new());
    for (file, sketches) in table() {
        let text = std::fs::read_to_string(root().join(&file)).unwrap();
        let doc = open(&text, &file);
        let stored: serde_free::Stored = serde_free::Stored::read(&text);
        for (item, _) in sketches {
            let g = doc.sketch_geometry(item).unwrap();
            two_numbers(&g, &mut kinds);
            let outcome = doc.sketch_state(item).map_or("refused".into(), |s| format!("{:?}", s.settled));
            outcomes.entry(outcome).or_default().push(format!("{file} item {item}"));
            for &(p, xy) in &g.points {
                if let Some(old) = stored.point(item, p) {
                    let moved = (old[0] - xy[0]).abs().max((old[1] - xy[1]).abs());
                    if moved > largest.0 { largest = (moved, format!("{file} item {item} point {p}")); }
                }
            }
        }
    }
    if std::env::var_os("ONE_POSE_REPORT").is_some() {
        println!("equalities (kind: count, stored as two numbers): {kinds:?}");
        for (o, list) in &outcomes { println!("settled {o}: {} {:?}", list.len(), if list.len() < 20 { list.clone() } else { vec![] }); }
        println!("largest move of a stored point: {:e} at {}", largest.0, largest.1);
    }
    let kept: Vec<_> = outcomes.iter().filter(|(o, _)| !o.starts_with("Floor")).flat_map(|(o, l)| l.iter().map(move |s| format!("{o}: {s}"))).collect();
    assert_eq!(kept, KEPT_FIRST_POSE.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "the sketches that keep the first pose");
    for (kind, (all, two)) in &kinds { assert_eq!(*two, 0, "{kind}: {two} of {all} stored as two numbers"); }
    assert!(largest.0 < 1e-6, "a stored number moved by {:e} ({})", largest.0, largest.1);
    let _ = SettleOutcome::Floor(0);
}

/// Sketches whose pose is kept as the adapter's stop left it, merged, and why.
/// `lever-trim-refused` Sketch 1: solving on from its stop does not reach the floor (its two
/// tangents settle at 3e-10 after 100 steps, and a solve at 1e-16 jumps 4.1e-4 away).
const KEPT_FIRST_POSE: &[&str] = &["NotConverged: docs/notes/2026-12-04/by-hand-9/parts/lever-trim-refused.solid item 1"];

/// The stored points of a file, read without the model (so a test sees what was on disk).
mod serde_free {
    pub struct Stored(Vec<(u64, u32, [f64; 2])>);
    fn num(v: &makepad_strict_json::Value) -> f64 {
        match v { makepad_strict_json::Value::F64(x) => *x, makepad_strict_json::Value::Int(i) => *i as f64, _ => panic!("a number") }
    }
    impl Stored {
        pub fn read(text: &str) -> Self {
            let v = makepad_strict_json::parse_depth(text.as_bytes(), 64).unwrap();
            let mut out = Vec::new();
            for item in v.get("items").and_then(|i| i.as_arr()).into_iter().flatten() {
                let (Some(id), Some(s)) = (item.get("id").and_then(|i| i.as_u64()), item.get("sketch")) else { continue };
                for p in s.get("points").and_then(|p| p.as_arr()).into_iter().flatten() {
                    let pid = p.get("id").and_then(|i| i.as_u64()).unwrap() as u32;
                    let at = p.get("at").and_then(|a| a.as_arr()).unwrap();
                    out.push((id, pid, [num(&at[0]), num(&at[1])]));
                }
            }
            Stored(out)
        }
        pub fn point(&self, item: u64, p: u32) -> Option<[f64; 2]> {
            self.0.iter().find(|r| r.0 == item && r.1 == p).map(|r| r.2)
        }
    }
}
