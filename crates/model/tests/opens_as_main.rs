//! A file that main opens, this branch opens the same (trim2's second round, ruling A).
//!
//! Two records made once with a build of main and committed as fixtures under
//! `tests/fixtures/opens-as-main/`:
//!
//! - `corpus.txt`: every `.solid` under the folders in `FOLDERS`, opened, with whether it
//!   opened, its notes, whether a save with no edit gives the same bytes (and where it does
//!   not, a hash and the length of the bytes it gives), and per sketch its
//!   freedom count, its redundant list, its solved points and its radii.
//! - `cells.txt` and `cells/*.solid`: a table of sketches authored through the model's
//!   commands, generated from lists (pair of kinds, how tied, Tangent or not, points free or
//!   fixed, ordinary or degenerate), with what each command answered and the same values.
//!   The cells' files are under the fixtures folder, so the corpus opens main's bytes of
//!   every cell as well.
//!
//! How the records were made: `git archive main` into a scratch folder with its own target,
//! this file copied in, and `SOLID_RECORD_MAIN=<that folder's fixtures/opens-as-main>
//! cargo test --release --offline -p solid-model --test opens_as_main` run there; the folder
//! was then copied here. Numbers compare to 1e-9 mm; everything else is the same text.
//!
//! Since exact2 (one pose, N-119) the records mean "as v0.34.1, plus exact2's listed movements":
//! opening settles a stored sketch onto the floor and so moves stored numbers by design, by less
//! than the document's tolerance. Every line that differs from main's record is listed in
//! `exact2-corpus.tsv` and `exact2-cells.tsv` beside it (block, main's line, this build's line);
//! a line differs only in its numbers, each by at most 1e-6 mm, or in the save's bytes (a file
//! whose numbers moved no longer saves to its own bytes); nothing that is not listed may differ,
//! and nothing listed may stop differing. `SOLID_RECORD_EXACT2=1` writes the two lists anew.
use solid_engine::{Constraint, Constraint::*, Curve, Outline, Plane, Segment, P2};
use solid_model::{Document, DrawRelation, ItemId, Kind};
use std::path::{Path, PathBuf};

const FOLDERS: [&str; 6] = [
    "crates/model/tests/fixtures",
    "tools/gate/parts",
    "samples",
    "docs/notes/2026-12-03/by-hand-8/parts",
    "docs/notes/2026-12-04/by-hand-9/parts",
    "docs/notes/2026-12-05/review-t-work",
];

/// The cells that the review's findings 1 to 4 were made of (review T of trim2).
const FINDINGS: [(&str, &str); 4] = [
    ("LineCircle PointOn tangent fixed Ordinary", "finding 1: a saved part with a line end on a circle, Tangent and Fix opens as damaged"),
    ("ArcArc Shared tangent free SameCircle", "finding 2: two arcs of one circle with Tangent open as damaged"),
    ("LineCircle PointOn tangent free Ordinary", "finding 3: a line end on a circle with Tangent moves on open"),
    ("ArcArc Shared tangent free SameCircle", "finding 4: two tangent arcs of one circle count 11 freedoms, not 7"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn record_dir() -> PathBuf {
    match std::env::var("SOLID_RECORD_MAIN") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/opens-as-main"),
    }
}
fn recording() -> bool {
    std::env::var("SOLID_RECORD_MAIN").is_ok()
}

fn sketch_lines(d: &Document, id: ItemId, out: &mut Vec<String>) {
    match d.sketch_state(id) {
        None => out.push(format!("sketch {id} not solved")),
        Some(st) => {
            out.push(format!("sketch {id} freedom {} redundant {:?}", st.freedom, st.redundant));
            for (p, xy) in &st.points {
                out.push(format!("point {id} {p} {:?} {:?}", xy[0], xy[1]));
            }
            for (c, r) in &st.radii {
                out.push(format!("radius {id} {c} {r:?}"));
            }
        }
    }
}

/// The FNV-1a hash of some bytes: fixed for all time, with no crate.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
}

/// What opening the text gives, line by line.
fn describe(text: &str) -> Vec<String> {
    match Document::from_json(text) {
        Err(e) => vec![format!("refused {}", e.replace('\n', " "))],
        Ok(d) => {
            let mut out = vec![
                // The save itself: "same_bytes true" where it is the input, else its hash, so
                // that two different saves of one file cannot both pass.
                match d.to_json() {
                    saved if saved == text => "same_bytes true".to_owned(),
                    // Written as a word, not a number, so that it is compared as text.
                    saved => format!("saved_bytes fnv{:016x} length{}", fnv(saved.as_bytes()), saved.len()),
                },
                format!("notes {}", d.open_notes().join(" | ").replace('\n', " ")),
            ];
            for item in d.items() {
                if let Kind::Sketch(_) = item.kind {
                    sketch_lines(&d, item.id, &mut out);
                }
            }
            out
        }
    }
}

/// Lines equal, or every word equal but numbers, which are within 1e-9.
fn same(main: &str, here: &str) -> bool {
    let (a, b): (Vec<_>, Vec<_>) = (main.split(' ').collect(), here.split(' ').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(x, y)| {
            x == y || matches!((x.parse::<f64>(), y.parse::<f64>()), (Ok(x), Ok(y)) if (x - y).abs() <= 1e-9)
        })
}

/// Compare blocks headed by `head` lines; return the names of the blocks that differ, with
/// their first difference.
fn compare(main: &str, here: &str, head: &str) -> Vec<String> {
    let blocks = |text: &str| {
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        for line in text.lines() {
            if let Some(name) = line.strip_prefix(head) {
                out.push((name.to_owned(), Vec::new()));
            } else if let Some(last) = out.last_mut() {
                last.1.push(line.to_owned());
            }
        }
        out
    };
    let (main, here) = (blocks(main), blocks(here));
    let mut differ = Vec::new();
    for (name, lines) in &main {
        let Some((_, mine)) = here.iter().find(|(n, _)| n == name) else {
            differ.push(format!("{name}: missing here"));
            continue;
        };
        let first = (0..lines.len().max(mine.len()))
            .find(|&i| !matches!((lines.get(i), mine.get(i)), (Some(a), Some(b)) if same(a, b)));
        if let Some(i) = first {
            differ.push(format!(
                "{name}: main `{}`, here `{}`",
                lines.get(i).map_or("", String::as_str),
                mine.get(i).map_or("", String::as_str)
            ));
        }
    }
    assert_eq!(main.len(), here.len(), "the same number of {head}blocks");
    differ
}

/// Every line of a block that differs from main's (beyond 1e-9), as `block\tmain\there`.
fn differences(main: &str, here: &str, head: &str) -> Vec<String> {
    let blocks = |text: &str| {
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        for line in text.lines() {
            if let Some(name) = line.strip_prefix(head) {
                out.push((name.to_owned(), Vec::new()));
            } else if let Some(last) = out.last_mut() {
                last.1.push(line.to_owned());
            }
        }
        out
    };
    let here = blocks(here);
    let mut out = Vec::new();
    for (name, lines) in blocks(main) {
        let Some((_, mine)) = here.iter().find(|(n, _)| *n == name) else { continue };
        if lines.len() != mine.len() { continue; }
        for (a, b) in lines.iter().zip(mine) {
            if !same(a, b) { out.push(format!("{name}\t{a}\t{b}")); }
        }
    }
    out
}

/// A movement exact2 may make: the same words, and numbers within 1e-6; or a save whose bytes
/// are no longer the input's.
fn allowed_movement(main: &str, here: &str) -> bool {
    if main == "same_bytes true" && here.starts_with("saved_bytes fnv") { return true; }
    if main.starts_with("saved_bytes fnv") && here.starts_with("saved_bytes fnv") { return true; }
    let (a, b): (Vec<_>, Vec<_>) = (main.split(' ').collect(), here.split(' ').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(x, y)| {
            x == y || matches!((x.parse::<f64>(), y.parse::<f64>()), (Ok(x), Ok(y)) if (x - y).abs() <= 1e-6)
        })
}

/// The lines that differ from main's record are exactly exact2's listed movements, and each of
/// them is a movement exact2 may make. Returns what breaks that.
fn against_listed(main: &str, here: &str, head: &str, list: &str) -> Vec<String> {
    let found = differences(main, here, head);
    let path = record_dir().join(list);
    if std::env::var_os("SOLID_RECORD_EXACT2").is_some() {
        std::fs::write(&path, found.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    }
    let listed = std::fs::read_to_string(&path).unwrap();
    let listed: Vec<&str> = listed.lines().collect();
    let mut bad: Vec<String> = found.iter().filter(|l| !listed.contains(&l.as_str())).map(|l| format!("not listed: {l}")).collect();
    bad.extend(listed.iter().filter(|l| !found.iter().any(|f| f == *l)).map(|l| format!("listed, no longer differs: {l}")));
    for line in &listed {
        let [_, a, b] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        if !allowed_movement(a, b) { bad.push(format!("not a movement exact2 may make: {line}")); }
    }
    bad
}

fn corpus_files() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "solid") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    for folder in FOLDERS {
        walk(&root().join(folder), &mut files);
    }
    let mut names: Vec<String> =
        files.iter().map(|p| p.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/")).collect();
    names.sort();
    names
}

fn corpus_record() -> String {
    let mut out = String::new();
    for name in corpus_files() {
        let text = std::fs::read_to_string(root().join(&name)).unwrap();
        out.push_str(&format!("file {name}\n"));
        for line in describe(&text) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

// The generated table.

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pair {
    LineCircle,
    LineArc,
    ArcArc,
    CircleArc,
    CircleCircle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tie {
    Shared,
    PointOn,
    Coincident,
    None,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Ordinary,
    Triple(i32, i32, i32),
    /// Two curves of one circle: equal radii and coincident centres, at integer points.
    SameCircle,
    /// Centres 0.00001 mm apart, the second circle inside, touching the first.
    NearConcentric,
    /// The line is drawn, then its ends are made Coincident: a line of no length.
    ZeroLine,
}
const TRIPLES: [(i32, i32, i32); 3] = [(3, 4, 5), (5, 12, 13), (7, 24, 25)];

struct Cell {
    pair: Pair,
    tie: Tie,
    tangent: bool,
    fixed: bool,
    shape: Shape,
}
impl Cell {
    fn name(&self) -> String {
        let shape = match self.shape {
            Shape::Triple(a, b, c) => format!("Triple{a}-{b}-{c}"),
            s => format!("{s:?}"),
        };
        format!(
            "{:?} {:?} {} {} {shape}",
            self.pair,
            self.tie,
            if self.tangent { "tangent" } else { "plain" },
            if self.fixed { "fixed" } else { "free" }
        )
    }
    fn file(&self) -> String {
        self.name().replace(' ', "_") + ".solid"
    }
}

fn cells() -> Vec<Cell> {
    let mut out = Vec::new();
    for pair in [Pair::LineCircle, Pair::LineArc, Pair::ArcArc, Pair::CircleArc, Pair::CircleCircle] {
        let (round_ref, round_other) = match pair {
            Pair::LineCircle => (false, false),
            Pair::LineArc => (true, false),
            Pair::ArcArc => (true, true),
            Pair::CircleArc => (false, true),
            Pair::CircleCircle => (false, false),
        };
        let line = matches!(pair, Pair::LineCircle | Pair::LineArc);
        let other_ends = !matches!(pair, Pair::CircleCircle);
        let ref_ends = matches!(pair, Pair::LineArc | Pair::ArcArc);
        let _ = (round_ref, round_other);
        let mut shapes = vec![Shape::Ordinary];
        shapes.extend(TRIPLES.map(|(a, b, c)| Shape::Triple(a, b, c)));
        if line {
            shapes.push(Shape::ZeroLine);
        } else {
            shapes.extend([Shape::SameCircle, Shape::NearConcentric]);
        }
        for tie in [Tie::Shared, Tie::PointOn, Tie::Coincident, Tie::None] {
            let possible = match tie {
                Tie::Shared | Tie::Coincident => other_ends && ref_ends,
                Tie::PointOn => other_ends || ref_ends,
                Tie::None => true,
            };
            if !possible {
                continue;
            }
            for tangent in [false, true] {
                for fixed in [false, true] {
                    for &shape in &shapes {
                        out.push(Cell { pair, tie, tangent, fixed, shape });
                    }
                }
            }
        }
    }
    out
}

fn at(c: P2, r: f64, angle: f64) -> P2 {
    [c[0] + r * angle.cos(), c[1] + r * angle.sin()]
}
fn curve_of(d: &Document, s: ItemId, k: u32) -> Curve {
    d.sketch_geometry(s).unwrap().curves.into_iter().find(|c| c.0 == k).unwrap().1
}
fn point_at(d: &Document, s: ItemId, k: u32, xy: P2) -> u32 {
    let g = d.sketch_geometry(s).unwrap();
    let (a, b) = curve_of(d, s, k).ends().unwrap();
    let dist = |p: u32| {
        let q = g.points.iter().find(|x| x.0 == p).unwrap().1;
        (q[0] - xy[0]).hypot(q[1] - xy[1])
    };
    if dist(a) <= dist(b) { a } else { b }
}
fn circle(d: &mut Document, s: ItemId, center: P2, radius: f64) -> Result<u32, String> {
    let id = d.try_sketch_add(s, Outline::Circle { center, radius })?;
    let Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
    Ok(sk.outlines.iter().find(|(k, _)| *k == id).unwrap().1[0])
}

/// Author the cell through the model's commands. Returns the document, the sketch, what each
/// command answered, and the freedom after each relation that was accepted.
fn author(cell: &Cell) -> (Document, ItemId, Vec<String>, Vec<usize>) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    let mut log = Vec::new();
    let mut freedoms = Vec::new();
    let (r1, t) = match cell.shape {
        Shape::Triple(a, b, c) => (c as f64, [a as f64, b as f64]),
        Shape::SameCircle => (5., [0., 5.]),
        _ => (10., at([0., 0.], 10., 60f64.to_radians())),
    };
    let theta = t[1].atan2(t[0]);
    let n = [theta.cos(), theta.sin()];
    let dir = [-n[1], n[0]];
    let exact = matches!(cell.tie, Tie::Shared) || !matches!(cell.shape, Shape::Ordinary);
    let delta = if exact { [0., 0.] } else { [0.03, -0.02] };
    let moved = |p: P2| [p[0] + delta[0], p[1] + delta[1]];
    // The reference round, centred at the origin, an arc ending at the touch point t.
    let reference = match cell.pair {
        Pair::LineArc | Pair::ArcArc => {
            let path = if cell.shape == Shape::SameCircle {
                d.sketch_add_path(s, [5., 0.], &[Segment::Arc { through: [3., 4.], to: t }], &[])
            } else {
                let from = at([0., 0.], r1, theta - 90f64.to_radians());
                let through = at([0., 0.], r1, theta - 45f64.to_radians());
                d.sketch_add_path(s, from, &[Segment::Arc { through, to: t }], &[])
            };
            path.map(|ids| ids[0])
        }
        _ => circle(&mut d, s, [0., 0.], r1),
    };
    let reference = match reference {
        Ok(k) => k,
        Err(e) => {
            log.push(format!("reference Err {e}"));
            return (d, s, log, freedoms);
        }
    };
    let ref_end = curve_of(&d, s, reference).ends().map(|_| point_at(&d, s, reference, t));
    let shared: Vec<DrawRelation> = match (cell.tie, ref_end) {
        (Tie::Shared, Some(p)) => vec![DrawRelation::Shared(0, p)],
        _ => Vec::new(),
    };
    // The other curve, from the touch point.
    let other = match cell.pair {
        Pair::LineCircle | Pair::LineArc => {
            let end = [t[0] + 20. * dir[0], t[1] + 20. * dir[1]];
            d.sketch_add_path(s, moved(t), &[Segment::Line { to: moved(end) }], &shared).map(|ids| ids[0])
        }
        Pair::ArcArc | Pair::CircleArc => {
            let (c2, r2, sweep) = match cell.shape {
                Shape::SameCircle => ([0., 0.], 5., 1.),
                Shape::NearConcentric => ([1e-5 * n[0], 1e-5 * n[1]], r1 - 1e-5, 1.),
                Shape::Triple(..) => ([2. * t[0], 2. * t[1]], r1, -1.),
                _ => ([t[0] + 6. * n[0], t[1] + 6. * n[1]], 6., -1.),
            };
            let start = (t[1] - c2[1]).atan2(t[0] - c2[0]);
            let quarter = sweep * 90f64.to_radians();
            let (through, to) = if cell.shape == Shape::SameCircle {
                ([-3., 4.], [-5., 0.])
            } else {
                (at(c2, r2, start + quarter / 2.), at(c2, r2, start + quarter))
            };
            d.sketch_add_path(s, moved(t), &[Segment::Arc { through: moved(through), to: moved(to) }], &shared)
                .map(|ids| ids[0])
        }
        Pair::CircleCircle => {
            let (c2, r2) = match cell.shape {
                Shape::SameCircle => ([0., 0.], 5.),
                Shape::NearConcentric => ([1e-5 * n[0], 1e-5 * n[1]], r1 - 1e-5),
                Shape::Triple(..) => ([2. * t[0], 2. * t[1]], r1),
                _ => ([t[0] + 6. * n[0], t[1] + 6. * n[1]], 6.),
            };
            circle(&mut d, s, moved(c2), r2)
        }
    };
    let other = match other {
        Ok(k) => k,
        Err(e) => {
            log.push(format!("other Err {e}"));
            return (d, s, log, freedoms);
        }
    };
    let mut relate = |d: &mut Document, what: &str, rs: &[Constraint], log: &mut Vec<String>| {
        match d.sketch_constrain_many(s, rs) {
            Ok(_) => {
                log.push(format!("{what} Ok"));
                if let Some(st) = d.sketch_state(s) {
                    freedoms.push(st.freedom);
                }
            }
            Err(e) => log.push(format!("{what} Err {}", e.replace('\n', " "))),
        }
    };
    let other_start = curve_of(&d, s, other).ends().map(|_| point_at(&d, s, other, t));
    match cell.tie {
        Tie::PointOn => match (other_start, ref_end) {
            (Some(p), _) => relate(&mut d, "point_on", &[PointOn(p, reference)], &mut log),
            (None, Some(p)) => relate(&mut d, "point_on", &[PointOn(p, other)], &mut log),
            _ => unreachable!(),
        },
        Tie::Coincident => {
            relate(&mut d, "coincident", &[Coincident(other_start.unwrap(), ref_end.unwrap())], &mut log)
        }
        Tie::Shared | Tie::None => {}
    }
    if cell.tangent {
        relate(&mut d, "tangent", &[Tangent(other, reference)], &mut log);
    }
    if cell.shape == Shape::ZeroLine {
        let (a, b) = curve_of(&d, s, other).ends().unwrap();
        relate(&mut d, "zero_line", &[Coincident(a, b)], &mut log);
    }
    if cell.fixed {
        let mut points = Vec::new();
        for k in [reference, other] {
            let c = curve_of(&d, s, k);
            points.extend(c.ends().map(|(a, b)| [a, b]).into_iter().flatten());
            if let Curve::Circle { center, .. } | Curve::Arc { center, .. } = c {
                points.push(center);
            }
        }
        points.sort();
        points.dedup();
        for p in points {
            relate(&mut d, &format!("fix {p}"), &[Fix(p)], &mut log);
        }
    }
    (d, s, log, freedoms)
}

fn cell_record(cell: &Cell) -> (String, String) {
    let (d, s, log, _) = author(cell);
    let mut out = format!("cell {}\n", cell.name());
    for line in log {
        out.push_str(&format!("command {line}\n"));
    }
    let mut lines = Vec::new();
    sketch_lines(&d, s, &mut lines);
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    (out, d.to_json())
}

#[test]
fn every_saved_file_main_opens_opens_the_same_here() {
    if recording() {
        // The cells first, so that their files are in the corpus.
        let dir = record_dir();
        std::fs::create_dir_all(dir.join("cells")).unwrap();
        let mut record = String::new();
        for cell in cells() {
            let (text, json) = cell_record(&cell);
            record.push_str(&text);
            std::fs::write(dir.join("cells").join(cell.file()), json).unwrap();
        }
        std::fs::write(dir.join("cells.txt"), record).unwrap();
        std::fs::write(dir.join("corpus.txt"), corpus_record()).unwrap();
        return;
    }
    let main = std::fs::read_to_string(record_dir().join("corpus.txt")).unwrap();
    let here = corpus_record();
    let files = here.lines().filter(|l| l.starts_with("file ")).count();
    assert!(files > 0, "the corpus reaches no file");
    // compare's blocks must still match one to one (the same files, the same lines in each).
    compare(&main, &here, "file ");
    let differ = against_listed(&main, &here, "file ", "exact2-corpus.tsv");
    assert!(differ.is_empty(), "{} lines of {files} files open differently from main and exact2's list:\n{}", differ.len(), differ.join("\n"));
}

#[test]
fn sketches_authored_through_the_commands_answer_and_solve_as_on_main() {
    if recording() {
        return;
    }
    let main = std::fs::read_to_string(record_dir().join("cells.txt")).unwrap();
    let all = cells();
    let here: String = all.iter().map(|c| cell_record(c).0).collect();
    compare(&main, &here, "cell ");
    let differ = against_listed(&main, &here, "cell ", "exact2-cells.tsv");
    let named: Vec<String> = differ
        .iter()
        .map(|line| {
            let findings: Vec<&str> =
                FINDINGS.iter().filter(|(cell, _)| line.starts_with(&format!("{cell}:"))).map(|f| f.1).collect();
            if findings.is_empty() { line.clone() } else { format!("{} ({line})", findings.join("; ")) }
        })
        .collect();
    assert!(named.is_empty(), "{} of {} cells differ from main:\n{}", named.len(), all.len(), named.join("\n"));
}

/// Over every sketch the table builds: freedoms never exceed the coordinates; adding a
/// relation never raises them; removing one never lowers them.
#[test]
fn freedoms_are_bounded_and_move_the_right_way_as_relations_come_and_go() {
    if recording() {
        return;
    }
    let mut bad = Vec::new();
    for cell in cells() {
        let (d, s, _, freedoms) = author(&cell);
        let Some(st) = d.sketch_state(s) else { continue };
        let coordinates = 2 * st.points.len() + st.radii.len();
        if st.freedom > coordinates {
            bad.push(format!("{}: {} freedoms over {coordinates} coordinates", cell.name(), st.freedom));
        }
        if freedoms.windows(2).any(|w| w[1] > w[0]) {
            bad.push(format!("{}: adding a relation raised the freedoms {freedoms:?}", cell.name()));
        }
        let text = d.to_json();
        for (k, _) in d.sketch_geometry(s).unwrap().constraints {
            let mut less = Document::from_json(&text).unwrap();
            if less.sketch_unconstrain(s, k) {
                let after = less.sketch_state(s).map(|x| x.freedom);
                if after.is_some_and(|f| f < st.freedom) {
                    bad.push(format!("{}: removing relation {k} lowered the freedoms {} to {after:?}", cell.name(), st.freedom));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
