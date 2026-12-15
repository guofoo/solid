//! A copy is called by where it stands (decision N-349, review BE's third read of `loftnames1`):
//! a pattern in one direction and a circular one number their copies ("copy 3 of Linear
//! Pattern 1"), a Mirror's is "the copy of Mirror 1", and a pattern in two directions says the
//! copy's row and column in its panel's words ("the copy in row 2, column 2 of Linear Pattern
//! 1"), never the slot it keeps in the name (row times 200 plus column).
//!
//! The table: the kinds of repeat (one direction; grids of 2 by 2, 2 by 3 and 3 by 2, columns by
//! rows; circular; mirror; a pattern of a pattern; a mirror of a grid) by every copy each makes
//! by the picks (the top of an Extrude's copy; a Loft's cap; its side along Line 2; the edge
//! between them; the edge between its sides along Lines 2 and 3) by where the words are read
//! (the selection's words, as the window takes them from `picked_surface`; a finish's
//! Properties, `finish_edges` for an edge and the pick's words for a face; the description
//! stored with the pick, after Save and reopen). Each against words typed here from where the
//! copy stands: its row and column, or its number, from the cell's own place in the pattern,
//! never from a slot.
//!
//! A second table (N-359) holds the words of a copy after the pattern that owns it is edited:
//! the arrangements and picks by the edits of the pattern after the pick (second direction off;
//! off and on again; on, for a pattern of one direction; a count lowered below the copy's place;
//! each count raised; a rename) by the readings (the build's notice, the words Properties is fed,
//! both after the document is written and read back). It states its own size.
use solid_engine::{Engine, FacePick, Mesh, MeshEngine, MeshHit, MeshPart, Outline, PickName, Plane, Plane3};
use solid_model::{Axis, Document, ItemId, PatternDirection, PatternKind};
use std::sync::Arc;

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }
fn rect(c: [f64; 2], w: f64, h: f64) -> Outline { Outline::Rect { center: c, size: [w, h] } }

fn sketch(d: &mut Document, z: f64, o: Outline) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, o).unwrap();
    s
}

const REPEATS: [&str; 8] = ["one direction", "a grid of 2 by 2", "a grid of 2 by 3", "a grid of 3 by 2", "circular", "mirror",
    "a pattern of a pattern", "a mirror of a grid"];

type Map = Box<dyn Fn([f64; 3]) -> [f64; 3]>;

/// A copy: where a point of the seed as drawn is in it, how a direction turns, and the words
/// that follow its owner's name, typed from where it stands.
struct Copy { at: Map, dir: Map, words: String }

fn shift(dx: f64, dy: f64) -> Map { Box::new(move |p| [p[0] + dx, p[1] + dy, p[2]]) }
fn same() -> Map { Box::new(|n| n) }

/// The repeat `kind` of `seed`, and every copy it makes, the original first.
fn repeat(d: &mut Document, seed: ItemId, kind: &str) -> (ItemId, Vec<Copy>) {
    let grid = |d: &mut Document, columns: u32, rows: u32| d.pattern(seed, PatternKind::LinearGrid {
        axis: Some(Axis::X), spacing: 30., count: columns, second: PatternDirection { axis: Axis::Y, spacing: 24., count: rows } }).unwrap();
    // A grid's copy in column c and row r (from 0) stands 30 c along x and 24 r along y.
    let place = |c: u32, r: u32| if (c, r) == (0, 0) { String::new() } else { format!(", the copy in row {}, column {} of Linear Pattern 1", r + 1, c + 1) };
    let cells = |columns: u32, rows: u32| -> Vec<Copy> {
        (0..rows).flat_map(|r| (0..columns).map(move |c| (c, r))).map(|(c, r)| Copy { at: shift(30. * f64::from(c), 24. * f64::from(r)), dir: same(), words: place(c, r) }).collect()
    };
    match kind {
        "one direction" => {
            let p = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 }).unwrap();
            (p, (0..3).map(|k| Copy { at: shift(30. * f64::from(k), 0.), dir: same(), words: if k == 0 { String::new() } else { format!(", copy {} of Linear Pattern 1", k + 1) } }).collect())
        }
        "a grid of 2 by 2" => (grid(d, 2, 2), cells(2, 2)),
        "a grid of 2 by 3" => (grid(d, 2, 3), cells(2, 3)),
        "a grid of 3 by 2" => (grid(d, 3, 2), cells(3, 2)),
        "circular" => {
            // Four copies a quarter turn apart about the z axis through [40, 0].
            let p = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [40., 0., 0.], angle: 360., count: 4 }).unwrap();
            (p, (0..4).map(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::FRAC_PI_2).sin_cos();
                let turn = move |v: [f64; 3]| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
                Copy { at: Box::new(move |p| { let q = turn([p[0] - 40., p[1], p[2]]); [q[0] + 40., q[1], q[2]] }), dir: Box::new(turn),
                    words: if k == 0 { String::new() } else { format!(", copy {} of Circular Pattern 1", k + 1) } }
            }).collect())
        }
        "mirror" => {
            let m = d.mirror(seed, Plane3::Yz, 15., true).unwrap();
            (m, vec![Copy { at: shift(0., 0.), dir: same(), words: String::new() },
                Copy { at: Box::new(|p| [30. - p[0], p[1], p[2]]), dir: Box::new(|n| [-n[0], n[1], n[2]]), words: ", the copy of Mirror 1".into() }])
        }
        "a pattern of a pattern" => {
            let first = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
            let second = d.pattern(first, PatternKind::Linear { axis: Axis::Y, spacing: 24., count: 2 }).unwrap();
            (second, (0..2).flat_map(|j| (0..2).map(move |i| (i, j))).map(|(i, j)| {
                let mut words = String::new();
                if i == 1 { words.push_str(", copy 2 of Linear Pattern 1"); }
                if j == 1 { words.push_str(", copy 2 of Linear Pattern 2"); }
                Copy { at: shift(30. * f64::from(i), 24. * f64::from(j)), dir: same(), words }
            }).collect())
        }
        "a mirror of a grid" => {
            let g = grid(d, 2, 2);
            let m = d.mirror(g, Plane3::Yz, 50., true).unwrap();
            let mut copies = cells(2, 2);
            copies.extend((0..2).flat_map(|r| (0..2).map(move |c| (c, r))).map(|(c, r)| {
                let (dx, dy) = (30. * f64::from(c), 24. * f64::from(r));
                Copy { at: Box::new(move |p| [100. - (p[0] + dx), p[1] + dy, p[2]]), dir: Box::new(|n| [-n[0], n[1], n[2]]),
                    words: format!("{}, the copy of Mirror 1", place(c, r)) }
            }));
            (m, copies)
        }
        _ => unreachable!(),
    }
}

/// The picks, each with where it is on the seed as drawn (a point, and the outward normal of a
/// face) and its words typed with `{}` where the copy's words go.
const PICKS: [(&str, [f64; 3], Option<[f64; 3]>, &str); 5] = [
    // The block's face at z 20: its end (the document's up is y, so a sketch on the XY plane
    // extruded along z ends there).
    ("the top of an Extrude's copy", [0., 0., 20.], Some([0., 0., 1.]), "the end of Extrude 1{}"),
    ("a Loft's cap", [0., 0., 20.], Some([0., 0., 1.]), "the section cap of Loft 1{}"),
    ("a Loft's side", [4., 0., 10.], Some([20., 0., 2.]), "the side of Loft 1{} along Line 2"),
    ("the edge between a Loft's cap and side", [3., 0., 20.], None, "Loft 1{} edge (section cap / Line 2)"),
    ("the edge between two of a Loft's sides", [4., 4., 10.], None, "Loft 1{} edge (Line 2 / Line 3)"),
];

/// N-349: every copy of every kind of repeat, by every pick, by where its words are read.
#[test]
fn a_copy_is_called_by_where_it_stands_in_every_kind_of_repeat() {
    let unit = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|c| c / l) };
    let (mut cells, mut faults) = (0, vec![]);
    for kind in REPEATS {
        for extrude in [true, false] {
            let mut d = Document::new();
            // A 10 x 10 block 20 high, "Extrude 1"; or a Loft from a 10 x 10 square to a 6 x 6
            // one, 20 high, "Loft 1": its sides along Lines 1 to 4 (-y, +x, +y, -x).
            let seed = if extrude {
                let s = sketch(&mut d, 0., rect([0.; 2], 10., 10.));
                d.extrude(s, 20.).unwrap()
            } else {
                let a = sketch(&mut d, 0., rect([0.; 2], 10., 10.));
                let b = sketch(&mut d, 20., rect([0.; 2], 6., 6.));
                d.loft(&[a, b]).unwrap()
            };
            let (body, copies) = repeat(&mut d, seed, kind);
            let m = build(&d, body);
            assert!(m.exact, "{kind}: an exact body");
            let picks: Vec<_> = PICKS.iter().filter(|p| (p.0 == "the top of an Extrude's copy") == extrude).collect();
            // Each cell's pick: the copy, the pick, the part of the body and the words typed.
            let mut faces: Vec<(String, usize, PickName, String)> = vec![];
            let mut edges: Vec<(String, usize, [f64; 3], PickName, String)> = vec![];
            for copy in &copies {
                for &&(pick, at, normal, typed) in &picks {
                    let cell = format!("{kind}, {pick}, at {:?}", (copy.at)(at).map(|c| (c * 1000.).round() / 1000.));
                    let want = typed.replace("{}", &copy.words);
                    let point = (copy.at)(at);
                    let (part, name) = match normal {
                        Some(n) => {
                            let Some(i) = m.face_at(point, (copy.dir)(unit(n))) else { faults.push(format!("{cell}: no face there")); continue };
                            (MeshPart::Face(i), m.face_name(i as usize).cloned())
                        }
                        None => {
                            let Some(i) = m.edge_at(point) else { faults.push(format!("{cell}: no edge there")); continue };
                            (MeshPart::Edge(i), m.edge_name(i as usize))
                        }
                    };
                    let Some(name) = name else { faults.push(format!("{cell}: no name")); continue };
                    // Read 1: the selection's words.
                    let item = d.item(body).unwrap();
                    let hit = MeshHit { part, point, normal: normal.map(|n| (copy.dir)(unit(n))).unwrap_or([0., 0., 1.]) };
                    let picked = d.picked_surface(item, &m, hit).unwrap();
                    let selected = picked.details.description.map(str::to_owned).unwrap_or_else(|| picked.origin.clone());
                    if selected != want { faults.push(format!("{cell}, selected: {selected:?}, typed {want:?}")); }
                    cells += 1;
                    match part {
                        MeshPart::Face(i) => faces.push((cell, i as usize, name, want)),
                        MeshPart::Edge(_) => edges.push((cell, 0, point, name, want)),
                    }
                }
            }
            // A Chamfer on every edge picked and a Shell open on every face picked, their picks
            // saved with their names.
            let mut last = body;
            if !edges.is_empty() {
                let c = d.chamfer(body, 0.5, edges.iter().map(|e| e.2).collect()).unwrap();
                d.set_pick_names(c, edges.iter().map(|e| Some(e.3.clone())).collect());
                last = c;
            }
            let shell = (!faces.is_empty()).then(|| {
                let open = faces.iter().map(|f| FacePick { point: m.face_info[f.1].middle, normal: m.face_info[f.1].normal.unwrap_or([0., 0., 1.]) }).collect();
                let s = d.shell_faces(last, 0.5, open).unwrap();
                d.set_pick_names(s, faces.iter().map(|f| Some(f.2.clone())).collect());
                s
            });
            // Read 2: the finish's Properties.
            if last != body {
                let shown = d.finish_edges(last).unwrap();
                for (k, e) in edges.iter().enumerate() {
                    let words = shown.names.get(k).and_then(|n| n.as_ref()).map(|n| n.description.clone());
                    if words.as_deref() != Some(e.4.as_str()) { faults.push(format!("{}, Properties: {words:?}, typed {:?}", e.0, e.4)); }
                    cells += 1;
                }
            }
            if let Some(s) = shell {
                for (k, f) in faces.iter().enumerate() {
                    let words = d.item(s).unwrap().pick_names[k].as_ref().map(|n| d.pick_description(n));
                    if words.as_deref() != Some(f.3.as_str()) { faults.push(format!("{}, Properties: {words:?}, typed {:?}", f.0, f.3)); }
                    cells += 1;
                }
            }
            // Read 3: the description stored with each pick, saved and reopened.
            let back = Document::from_json(&d.to_json()).unwrap();
            let stored = |id: ItemId, k: usize| back.item(id).unwrap().pick_names.get(k).cloned().flatten().map(|n| n.description);
            for (k, e) in edges.iter().enumerate() {
                let words = stored(last, k);
                if words.as_deref() != Some(e.4.as_str()) { faults.push(format!("{}, stored: {words:?}, typed {:?}", e.0, e.4)); }
                cells += 1;
            }
            if let Some(s) = shell {
                for (k, f) in faces.iter().enumerate() {
                    let words = stored(s, k);
                    if words.as_deref() != Some(f.3.as_str()) { faults.push(format!("{}, stored: {words:?}, typed {:?}", f.0, f.3)); }
                    cells += 1;
                }
            }
        }
    }
    eprintln!("a copy's words: {} repeats, {cells} cells, {} faults", REPEATS.len(), faults.len());
    assert!(faults.is_empty(), "{} of {cells} cells say otherwise:\n{}", faults.len(), faults.join("\n"));
}

/// Review BE's third read (`grid_words.rs`), as written: a two-by-two pattern of a Loft, no
/// copy beyond the fourth.
#[test]
fn third_read_grid_copy_number(){
    fn square(w: f64) -> Outline { rect([0.; 2], w, w) }
    fn loft(d: &mut Document, outlines: &[Outline]) -> ItemId {
        let ids: Vec<ItemId> = outlines.iter().enumerate().map(|(i, o)| sketch(d, 20. * i as f64, o.clone())).collect();
        d.loft(&ids).unwrap()
    }
    let mut d=Document::new();
    let l=loft(&mut d,&[square(10.),square(10.)]);
    let p=d.pattern(l,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:30.,count:2,
        second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2}}).unwrap();
    let m=build(&d,p);
    assert!(m.exact && (m.volume-8000.).abs()<1e-6);
    let mut bad=vec![];
    for x in [0.,30.] { for y in [0.,24.] {
        let side=m.face_at([x+5.,y,10.],[1.,0.,0.]).unwrap() as usize;
        let edge=m.edge_at([x+5.,y,20.]).unwrap() as usize;
        let vertical=m.edge_at([x+5.,y+5.,10.]).unwrap() as usize;
        for pick in [m.face_name(side).unwrap().clone(),m.edge_name(edge).unwrap(),m.edge_name(vertical).unwrap()] {
            let words=d.pick_description(&pick);
            println!("GRID {x} {y} {words}");
            if words.contains("copy 201 ") || words.contains("copy 202 "){bad.push(words);}
        }
    }}
    assert!(bad.is_empty(),"a two-by-two pattern only contains four copies, got {bad:?}");
}

/// An edit of the pattern that owns a copy, made after the copy was picked (N-359).
#[derive(Clone, Copy, Debug)]
enum Edit {
    /// Second direction turned off: the grid becomes a pattern of one direction along x.
    Off,
    /// Second direction turned off, then on again as it was.
    OffOn,
    /// Second direction turned on in a pattern of one direction: `count` copies along `axis`.
    On(Axis, u32),
    /// The columns (the first direction's count, or a pattern of one direction's count).
    Columns(u32),
    /// The rows (the second direction's count).
    Rows(u32),
    /// The pattern renamed "Holes along x".
    Rename,
}

/// The repeat whose edits the table makes, as it stands: its columns and rows (rows 0 for a
/// pattern of one direction), and whether it is a Linear Pattern or a Circular Pattern; the
/// second direction's axis and pitch when it has one.
#[derive(Clone, Copy)]
struct Owner { linear: bool, columns: u32, rows: u32, second: Option<(Axis, f64)> }

impl Owner {
    fn kind(self) -> PatternKind {
        match (self.linear, self.second) {
            (true, Some((axis, spacing))) if self.rows > 0 => PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 30., count: self.columns,
                second: PatternDirection { axis, spacing, count: self.rows } },
            (true, _) => PatternKind::Linear { axis: Axis::X, spacing: 30., count: self.columns },
            // A quarter turn between copies, whatever the count, so that a copy stays where it
            // was when the count changes (a partial sweep includes both ends).
            (false, _) => PatternKind::Circular { axis: Axis::Z, center: [40., 0., 0.], angle: 90. * f64::from(self.columns - 1), count: self.columns },
        }
    }
}

/// An arrangement for the edits: how it is built, the repeat the edits are made to, and its
/// copies, each with where it stands in that repeat (its column and row, from 0) and the words
/// of the other repeats it lies in, typed: those named before it and after it.
struct Edited { body: ItemId, owner: ItemId, start: Owner, label: &'static str, copies: Vec<(Map, Map, u32, u32, String, String)> }

const EDITED: [&str; 8] = ["one direction", "a grid of 2 by 2", "a grid of 2 by 3", "a grid of 3 by 2", "circular", "mirror",
    "a pattern of a pattern", "a mirror of a grid"];

fn edited(d: &mut Document, seed: ItemId, kind: &str) -> Edited {
    let line = |columns, rows| Owner { linear: true, columns, rows, second: (rows > 0).then_some((Axis::Y, 24.)) };
    let grid_cells = |columns: u32, rows: u32, dx: f64| -> Vec<(Map, Map, u32, u32, String, String)> {
        (0..rows.max(1)).flat_map(|r| (0..columns).map(move |c| (c, r)))
            .map(|(c, r)| (shift(dx + 30. * f64::from(c), 24. * f64::from(r)), same(), c, r, String::new(), String::new())).collect()
    };
    let make = |d: &mut Document, body: ItemId, o: Owner| d.pattern(body, o.kind()).unwrap();
    let with = |body, owner, start, label, copies| Edited { body, owner, start, label, copies };
    match kind {
        "one direction" => { let o = line(3, 0); let p = make(d, seed, o); with(p, p, o, "Linear Pattern 1", grid_cells(3, 0, 0.)) }
        "a grid of 2 by 2" => { let o = line(2, 2); let p = make(d, seed, o); with(p, p, o, "Linear Pattern 1", grid_cells(2, 2, 0.)) }
        "a grid of 2 by 3" => { let o = line(2, 3); let p = make(d, seed, o); with(p, p, o, "Linear Pattern 1", grid_cells(2, 3, 0.)) }
        "a grid of 3 by 2" => { let o = line(3, 2); let p = make(d, seed, o); with(p, p, o, "Linear Pattern 1", grid_cells(3, 2, 0.)) }
        "circular" => {
            let o = Owner { linear: false, columns: 3, rows: 0, second: None };
            let p = make(d, seed, o);
            let copies = (0..3).map(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::FRAC_PI_2).sin_cos();
                let turn = move |v: [f64; 3]| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
                let at: Map = Box::new(move |p| { let q = turn([p[0] - 40., p[1], p[2]]); [q[0] + 40., q[1], q[2]] });
                (at, Box::new(turn) as Map, k, 0, String::new(), String::new())
            }).collect();
            with(p, p, o, "Circular Pattern 1", copies)
        }
        "mirror" => {
            let m = d.mirror(seed, Plane3::Yz, 15., true).unwrap();
            // Only renamed: a Mirror has no count. Its copy is "the copy of Mirror 1".
            let o = Owner { linear: false, columns: 0, rows: 0, second: None };
            with(m, m, o, "Mirror 1", vec![(shift(0., 0.), same(), 0, 0, String::new(), String::new()),
                (Box::new(|p: [f64; 3]| [30. - p[0], p[1], p[2]]) as Map, Box::new(|n: [f64; 3]| [-n[0], n[1], n[2]]) as Map, 1, 0, String::new(), String::new())])
        }
        "a pattern of a pattern" => {
            // The edits are made to the first pattern (along x); the second (along y, 24) copies
            // it whole. Turned on, the first's second direction is along z, 30 apart.
            let o = Owner { linear: true, columns: 2, rows: 0, second: Some((Axis::Z, 30.)) };
            let first = make(d, seed, o);
            let second = d.pattern(first, PatternKind::Linear { axis: Axis::Y, spacing: 24., count: 2 }).unwrap();
            let copies = (0..2).flat_map(|j| (0..2).map(move |i| (i, j))).map(|(i, j)| {
                (shift(30. * f64::from(i), 24. * f64::from(j)), same(), i, 0, String::new(), if j == 1 { ", copy 2 of Linear Pattern 2".to_owned() } else { String::new() })
            }).collect();
            with(second, first, o, "Linear Pattern 1", copies)
        }
        "a mirror of a grid" => {
            let o = line(2, 2);
            let g = make(d, seed, o);
            let m = d.mirror(g, Plane3::Yz, 80., true).unwrap();
            let mut copies = grid_cells(2, 2, 0.);
            copies.extend((0..2).flat_map(|r| (0..2).map(move |c| (c, r))).map(|(c, r)| {
                let (dx, dy) = (30. * f64::from(c), 24. * f64::from(r));
                (Box::new(move |p: [f64; 3]| [160. - (p[0] + dx), p[1] + dy, p[2]]) as Map, Box::new(|n: [f64; 3]| [-n[0], n[1], n[2]]) as Map,
                    c, r, String::new(), ", the copy of Mirror 1".to_owned())
            }));
            with(m, g, o, "Linear Pattern 1", copies)
        }
        _ => unreachable!(),
    }
}

/// The edits made to each arrangement's repeat. A count is never below 2 (the panel and the file
/// take 2 to 200), so a count of 2 is not lowered: a 2 by 2 grid loses no column or row but by
/// its second direction, and a pattern of one direction of 2 none at all.
fn edits(kind: &str) -> Vec<Edit> {
    use Edit::*;
    match kind {
        "one direction" => vec![On(Axis::Y, 2), Columns(2), Columns(4), Rename],
        "a grid of 2 by 2" => vec![Off, OffOn, Columns(3), Rows(3), Rename],
        "a grid of 2 by 3" => vec![Off, OffOn, Rows(2), Columns(3), Rows(4), Rename],
        "a grid of 3 by 2" => vec![Off, OffOn, Columns(2), Columns(4), Rows(3), Rename],
        "circular" => vec![Columns(2), Columns(4), Rename],
        "mirror" => vec![Rename],
        "a pattern of a pattern" => vec![On(Axis::Z, 2), Columns(3), Rename],
        "a mirror of a grid" => vec![Off, OffOn, Columns(3), Rows(3), Rename],
        _ => unreachable!(),
    }
}

/// The repeat as the edit leaves it, and its name.
fn after(start: Owner, label: &str, edit: Edit) -> (Owner, String) {
    let mut o = start;
    let mut name = label.to_owned();
    match edit {
        Edit::Off => o.rows = 0,
        Edit::OffOn => {}
        Edit::On(axis, rows) => { o.rows = rows; o.second = Some((axis, if axis == Axis::Z { 30. } else { 24. })); }
        Edit::Columns(n) => o.columns = n,
        Edit::Rows(n) => o.rows = n,
        Edit::Rename => name = "Holes along x".to_owned(),
    }
    (o, name)
}

/// N-359: the words of a copy after the pattern that owns it is edited. Each arrangement, each
/// copy, each pick, each edit of the repeat after the pick (a finish made on the pick: a Chamfer
/// for an edge, a Hole for a face), read three ways: the build's notice (a pick that is gone is
/// said gone in the copy's words; one still there builds, with nothing said), the words
/// Properties is fed (`finish_edges` for an edge, the pick's words for a face), and both again
/// after the document is written and read back. The words are typed from the copy's column and
/// row and the edit: a copy in the second row or beyond is "the copy in row R, column C" whatever
/// the pattern is now; one in the first row is "copy N" in a pattern of one direction and "the
/// copy in row 1, column N" in one of two; a Circular Pattern's is "copy N" and a Mirror's "the
/// copy of Mirror 1".
#[test]
fn a_copy_is_called_by_its_own_place_after_its_pattern_is_edited() {
    let unit = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|c| c / l) };
    let (mut cells, mut faults) = (0usize, vec![]);
    for kind in EDITED {
        for extrude in [true, false] {
            let picks: Vec<_> = PICKS.iter().filter(|p| (p.0 == "the top of an Extrude's copy") == extrude).collect();
            let fresh = || {
                let mut d = Document::new();
                let seed = if extrude {
                    let s = sketch(&mut d, 0., rect([0.; 2], 10., 10.));
                    d.extrude(s, 20.).unwrap()
                } else {
                    let a = sketch(&mut d, 0., rect([0.; 2], 10., 10.));
                    let b = sketch(&mut d, 20., rect([0.; 2], 6., 6.));
                    d.loft(&[a, b]).unwrap()
                };
                let e = edited(&mut d, seed, kind);
                (d, e)
            };
            let (d0, e0) = fresh();
            let m = build(&d0, e0.body);
            for (k, (at, dir, column, row, before, behind)) in e0.copies.iter().enumerate() {
                for &&(pick, on, normal, typed) in &picks {
                    let point = at(on);
                    let name = match normal {
                        Some(n) => m.face_at(point, dir(unit(n))).and_then(|i| m.face_name(i as usize).cloned()),
                        None => m.edge_at(point).and_then(|i| m.edge_name(i as usize)),
                    };
                    let Some(name) = name else { faults.push(format!("{kind}, copy {k}, {pick}: no name")); continue };
                    for edit in edits(kind) {
                        let cell = format!("{kind}, column {} row {}, {pick}, {edit:?}", column + 1, row + 1);
                        let (now, label) = after(e0.start, e0.label, edit);
                        // Is the copy still there, and its words, typed.
                        let here = match (e0.label.starts_with("Mirror"), now.linear) {
                            (true, _) => true,
                            (false, true) => *column < now.columns && if now.rows > 0 { *row < now.rows } else { *row == 0 },
                            (false, false) => *column < now.columns,
                        };
                        let place = match (e0.label.starts_with("Mirror"), now.linear) {
                            (true, _) if *column == 1 => format!(", the copy of {label}"),
                            (_, _) if (*column, *row) == (0, 0) => String::new(),
                            (false, true) if *row > 0 || now.rows > 0 => format!(", the copy in row {}, column {} of {label}", row + 1, column + 1),
                            (false, _) => format!(", copy {} of {label}", column + 1),
                            _ => unreachable!(),
                        };
                        let want = typed.replace("{}", &format!("{before}{place}{behind}"));
                        let (mut d, e) = fresh();
                        let f = match normal {
                            Some(n) => d.hole(e.body, 2., Some(3.), FacePick { point, normal: dir(unit(n)) }).unwrap(),
                            None => d.chamfer(e.body, 1., vec![point]).unwrap(),
                        };
                        d.set_pick_names(f, vec![Some(name.clone())]);
                        match edit {
                            Edit::Rename => d.rename(e.owner, &label),
                            Edit::OffOn => {
                                assert!(d.set_pattern(e.owner, PatternKind::Linear { axis: Axis::X, spacing: 30., count: e.start.columns }), "{cell}: off");
                                assert!(d.set_pattern(e.owner, e.start.kind()), "{cell}: on again");
                            }
                            _ => assert!(d.set_pattern(e.owner, now.kind()), "{cell}: the edit is taken"),
                        }
                        for (reading, doc) in [("", &d), (", read back", &Document::from_json(&d.to_json()).unwrap())] {
                            let (volume, _, why, _) = state(doc, f);
                            let notice = why.join(" | ");
                            if here {
                                if volume.is_none() || !why.is_empty() { faults.push(format!("{cell}{reading}: the copy is there and the finish does not build: {notice:?}")); }
                            } else if !why.iter().any(|w| w.contains(&format!("{want} is gone"))) {
                                faults.push(format!("{cell}{reading}, notice: {notice:?}, typed {want:?} is gone"));
                            }
                            cells += 1;
                            let shown = match normal {
                                Some(_) => doc.item(f).unwrap().pick_names[0].as_ref().map(|n| doc.pick_description(n)),
                                None => doc.finish_edges(f).unwrap().names[0].as_ref().map(|n| n.description.clone()),
                            };
                            if shown.as_deref() != Some(want.as_str()) { faults.push(format!("{cell}{reading}, Properties: {shown:?}, typed {want:?}")); }
                            cells += 1;
                        }
                    }
                }
            }
        }
    }
    eprintln!("a copy's words after its pattern is edited: {cells} cells, {} faults", faults.len());
    assert_eq!(cells, EDITED_CELLS, "the table's size");
    assert!(faults.is_empty(), "{} of {cells} cells say otherwise:\n{}", faults.len(), faults.join("\n"));
}

/// The size of the table of edits: the arrangements' copies (3, 4, 6, 6, 3, 2, 4, 8) by their
/// edits (4, 5, 6, 6, 3, 1, 3, 5) is 167, by 5 picks, by 2 readings (the notice and
/// Properties), by 2 (as edited and read back).
const EDITED_CELLS: usize = 167 * 5 * 2 * 2;

/// The history of `root`: its volume, the middles of its faces, the rows that failed and why,
/// and how many stored ends are said to be elsewhere.
fn state(d: &Document, root: ItemId) -> (Option<f64>, Vec<String>, Vec<String>, usize) {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let mut why: Vec<String> = h.rows.iter().filter_map(|(id, r)| r.reason().map(|s| format!("{}: {s}", d.item(*id).unwrap().name))).collect();
    why.sort();
    let Some(m) = h.rows[&root].mesh.as_ref() else { return (None, vec![], why, 0) };
    let mut at: Vec<String> = m.face_info.iter().map(|f| format!("{:.3} {:.3} {:.3}", f.middle[0] + 0., f.middle[1] + 0., f.middle[2] + 0.)).collect();
    at.sort();
    let unheld = h.rows.values().flat_map(|r| r.mesh.iter().map(|m| m.unheld_ends.len())).sum();
    (Some(m.volume), at, why, unheld)
}

/// Review BE's fourth read (`toggle.rs`), as written: a 2 by 2 grid's second direction turned
/// off; the copies of the second row are gone and are not "copy 201" or "copy 202".
#[test]
fn a_removed_grid_row_is_not_copy_202() {
    fn square(w: f64) -> Outline { rect([0.; 2], w, w) }
    fn loft(d: &mut Document, outlines: &[Outline]) -> ItemId {
        let ids: Vec<ItemId> = outlines.iter().enumerate().map(|(i, o)| sketch(d, 20. * i as f64, o.clone())).collect();
        d.loft(&ids).unwrap()
    }
    let mut wrong=Vec::new();
    for row in 1..=2 {
        for col in 1..=2 {
            let mut d=Document::new();
            let l=loft(&mut d,&[square(10.),square(10.)]);
            let p=d.pattern(l,PatternKind::LinearGrid{
                axis:Some(Axis::X),spacing:30.,count:2,
                second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2},
            }).unwrap();
            let at=[30.*(col-1) as f64 + 5.,24.*(row-1) as f64,20.];
            let m=build(&d,p);
            let name=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
            let f=d.chamfer(p,1.,vec![at]).unwrap();
            d.set_pick_names(f,vec![Some(name)]);
            assert!(state(&d,f).2.is_empty());
            assert!(d.set_pattern(p,PatternKind::Linear{axis:Axis::X,spacing:30.,count:2}));
            let before=state(&d,f);
            let back=Document::from_json(&d.to_json()).unwrap();
            assert_eq!(before,state(&back,f));
            let words=back.pick_description(back.item(f).unwrap().pick_names[0].as_ref().unwrap());
            println!("TOGGLE row {row} column {col} -> {words}, issues {:?}",before.2);
            if row==1 {assert!(before.2.is_empty());}
            else {
                assert!(before.2.iter().any(|s|s.contains("is gone")));
                if before.2.iter().any(|s|s.contains("copy 201 ") || s.contains("copy 202 ")) {wrong.push((row,col));}
            }
        }
    }
    assert!(wrong.is_empty(),"bad ordinals after turning off Second direction {wrong:?}");
}
