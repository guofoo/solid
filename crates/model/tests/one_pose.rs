//! One pose (decisions N-117, N-119): what a sketch's relations make one is stored as one
//! number, the pose is solved on to the floor, and that pose is what is stored, drawn and handed
//! on. Held by every tracked sketch, from the list the build before N-119 wrote
//! (`one_pose-lists.txt`: file, item, state, freedom, free points, free radii, redundant).
use solid_engine::{Constraint, Curve, SettleOutcome, SketchGeometry, P2};
use solid_model::{Document, ItemId, Kind};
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

/// The equalities stored as two numbers in one sketch, by kind: those ruling 1 makes one
/// (coincident points, equal circles, typed circle sizes), and those it leaves (ruling 6 (ii), not
/// done: a coordinate a horizontal or vertical relation shares, and sizes computed from points:
/// equal lines, equal arcs, a typed arc size).
fn two_numbers(g: &SketchGeometry, out: &mut BTreeMap<&'static str, (usize, usize)>) {
    let mut count = |kind: &'static str, same: bool| { let e = out.entry(kind).or_default(); e.0 += 1; e.1 += usize::from(!same); };
    let ends = |l: u32| g.curves.iter().find_map(|&(k, c)| match c { Curve::Line { a, b } if k == l => Some((at(g, a), at(g, b))), _ => None });
    let arc = |k: u32| g.curves.iter().find_map(|&(id, c)| match c {
        Curve::Arc { center, start, end, .. } if id == k => {
            let (c, s, e) = (at(g, center), at(g, start), at(g, end));
            Some(((s[0] - c[0]).hypot(s[1] - c[1]), (e[0] - c[0]).hypot(e[1] - c[1])))
        }
        _ => None,
    });
    let length = |(a, b): (P2, P2)| (b[0] - a[0]).hypot(b[1] - a[1]);
    for &(_, c) in &g.constraints {
        match c {
            Constraint::Coincident(a, b) | Constraint::Distance(a, b, 0.) => count("coincident", at(g, a) == at(g, b)),
            Constraint::Equal(a, b) => {
                if let (Some(r), Some(s)) = (circle(g, a), circle(g, b)) { count("equal circles", r == s) }
                if let (Some(r), Some(s)) = (ends(a), ends(b)) { count("left: equal lines", length(r) == length(s)) }
                if let (Some(r), Some(s)) = (arc(a), arc(b)) { count("left: equal arcs", r.0 == s.0) }
            }
            Constraint::Radius(c, v) => {
                if let Some(r) = circle(g, c) { count("typed circle radius", r == v) }
                if let Some(r) = arc(c) { count("left: typed arc size", r.0 == v && r.1 == v) }
            }
            Constraint::Diameter(c, v) => {
                if let Some(r) = circle(g, c) { count("typed circle diameter", r == v * 0.5) }
                if let Some(r) = arc(c) { count("left: typed arc size", r.0 == v * 0.5 && r.1 == v * 0.5) }
            }
            Constraint::Horizontal(l) => if let Some((a, b)) = ends(l) { count("left: horizontal", a[1] == b[1]) },
            Constraint::Vertical(l) => if let Some((a, b)) = ends(l) { count("left: vertical", a[0] == b[0]) },
            Constraint::HorizontalPoints(a, b) => count("left: horizontal", at(g, a)[1] == at(g, b)[1]),
            Constraint::VerticalPoints(a, b) => count("left: vertical", at(g, a)[0] == at(g, b)[0]),
            _ => {}
        }
    }
}

/// The same equalities as the files store them, before opening.
fn stored_geometry(text: &str, item: u64, opened: &SketchGeometry) -> SketchGeometry {
    let stored = serde_free::Stored::read(text);
    let mut g = opened.clone();
    for (p, xy) in &mut g.points { if let Some(old) = stored.point(item, *p) { *xy = old; } }
    for (id, c) in &mut g.curves {
        if let (Curve::Circle { radius, .. }, Some(r)) = (c, stored.radius(item, *id)) { *radius = r; }
    }
    g
}

/// What a settle of the pose as it stands answers (N-119), with the part's references held as
/// the window holds them. A solve that stores nothing settles nothing (G1), so the outcome is
/// asked of the stored pose itself.
fn settle_outcome(doc: &Document, item: ItemId) -> Option<solid_engine::SettleOutcome> {
    let Kind::Sketch(s) = &doc.item(item)?.kind else { return None };
    let mut g = s.geometry();
    s.hold_part(&mut g);
    Some(g.settle_to_store(&[]))
}

#[test]
fn what_the_relations_make_one_is_stored_as_one_and_moved_less_than_the_tolerance() {
    let (mut kinds, mut before) = (BTreeMap::new(), BTreeMap::new());
    let mut outcomes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut largest = (0f64, String::new());
    for (file, sketches) in table() {
        let text = std::fs::read_to_string(root().join(&file)).unwrap();
        let doc = open(&text, &file);
        let stored: serde_free::Stored = serde_free::Stored::read(&text);
        for (item, _) in sketches {
            let g = doc.sketch_geometry(item).unwrap();
            two_numbers(&g, &mut kinds);
            two_numbers(&stored_geometry(&text, item, &g), &mut before);
            let outcome = match doc.sketch_state(item) {
                None => "refused".into(),
                Some(_) => format!("{:?}", settle_outcome(&doc, item).unwrap()),
            };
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
        println!("equalities as stored (kind: count, stored as two numbers): {before:?}");
        println!("equalities opened (kind: count, stored as two numbers): {kinds:?}");
        for (o, list) in &outcomes { println!("settled {o}: {} {:?}", list.len(), if list.len() < 20 { list.clone() } else { vec![] }); }
        println!("largest move of a stored point: {:e} at {}", largest.0, largest.1);
    }
    let kept: Vec<_> = outcomes.iter().filter(|(o, _)| !o.starts_with("Floor")).flat_map(|(o, l)| l.iter().map(move |s| format!("{o}: {s}"))).collect();
    assert_eq!(kept, KEPT_FIRST_POSE.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "the sketches that keep the first pose");
    // Ruling 1's kinds: none is two numbers once opened (as stored, the counts in BEFORE).
    for (kind, (all, two)) in kinds.iter().filter(|k| !k.0.starts_with("left")) { assert_eq!(*two, 0, "{kind}: {two} of {all} stored as two numbers"); }
    assert_eq!(format!("{before:?}"), BEFORE, "the equalities as the files store them");
    // What ruling 1 leaves, by kind, and why: ruling 6 (ii) was not done.
    let left: BTreeMap<_, _> = kinds.iter().filter(|k| k.0.starts_with("left")).map(|(k, v)| (*k, *v)).collect();
    assert_eq!(format!("{left:?}"), LEFT, "the equalities still stored as two numbers");
    assert!(largest.0 < 1e-6, "a stored number moved by {:e} ({})", largest.0, largest.1);
    let _ = SettleOutcome::Floor(0);
}

/// The equalities as the tracked files store them: (count, stored as two numbers), by kind.
const BEFORE: &str = "{\"coincident\": (85, 13), \"equal circles\": (169, 0), \"left: equal arcs\": (48, 10), \"left: equal lines\": (24, 3), \"left: horizontal\": (388, 23), \"left: typed arc size\": (62, 14), \"left: vertical\": (312, 30), \"typed circle diameter\": (58, 5), \"typed circle radius\": (2, 0)}";
/// The equalities ruling 1 leaves as two numbers once opened: a coordinate a horizontal or vertical
/// relation shares (the platform's points cannot share one coordinate), and sizes computed from
/// points (ruling 6 (ii), not done).
const LEFT: &str = "{\"left: equal arcs\": (48, 10), \"left: equal lines\": (24, 3), \"left: horizontal\": (388, 17), \"left: typed arc size\": (62, 10), \"left: vertical\": (312, 21)}";

/// Sketches whose pose is kept as the adapter's stop left it, merged, and why.
/// `lever-trim-refused` Sketch 1: solving on from its stop does not reach the floor (its two
/// tangents settle at 3e-10 after 100 steps, and a solve at 1e-16 jumps 4.1e-4 away).
const KEPT_FIRST_POSE: &[&str] = &["NotConverged: docs/notes/2026-12-04/by-hand-9/parts/lever-trim-refused.solid item 1"];

/// The stored points of a file, read without the model (so a test sees what was on disk).
mod serde_free {
    pub struct Stored(Vec<(u64, u32, [f64; 2])>, Vec<(u64, u32, f64)>);
    fn num(v: &makepad_strict_json::Value) -> f64 {
        match v { makepad_strict_json::Value::F64(x) => *x, makepad_strict_json::Value::Int(i) => *i as f64, _ => panic!("a number") }
    }
    impl Stored {
        pub fn read(text: &str) -> Self {
            let v = makepad_strict_json::parse_depth(text.as_bytes(), 64).unwrap();
            let (mut out, mut radii) = (Vec::new(), Vec::new());
            for item in v.get("items").and_then(|i| i.as_arr()).into_iter().flatten() {
                let (Some(id), Some(s)) = (item.get("id").and_then(|i| i.as_u64()), item.get("sketch")) else { continue };
                for p in s.get("points").and_then(|p| p.as_arr()).into_iter().flatten() {
                    let pid = p.get("id").and_then(|i| i.as_u64()).unwrap() as u32;
                    let at = p.get("at").and_then(|a| a.as_arr()).unwrap();
                    out.push((id, pid, [num(&at[0]), num(&at[1])]));
                }
                for c in s.get("curves").and_then(|p| p.as_arr()).into_iter().flatten() {
                    if let (Some(cid), Some(r)) = (c.get("id").and_then(|i| i.as_u64()), c.get("radius")) {
                        radii.push((id, cid as u32, num(r)));
                    }
                }
            }
            Stored(out, radii)
        }
        pub fn radius(&self, item: u64, curve: u32) -> Option<f64> {
            self.1.iter().find(|r| r.0 == item && r.1 == curve).map(|r| r.2)
        }
        pub fn point(&self, item: u64, p: u32) -> Option<[f64; 2]> {
            self.0.iter().find(|r| r.0 == item && r.1 == p).map(|r| r.2)
        }
    }
}
