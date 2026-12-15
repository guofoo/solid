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
