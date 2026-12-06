//! An edge called gone while it is on the screen (`refgone`, decision N-135). The tenth by-hand
//! session's three parts (the link, the cover, the plate, as tracked in the notes), each edited
//! the everyday ways a designer edits a sketch or a row, through the document's commands. For
//! every cell: which rows build, the sentence of each that does not, the part's volume; and
//! where an edit draws the same shape again, the volume of the part as saved. Then the cells
//! N-135 adds: a piece cut away with its end face, an end clipped, a telling end redrawn, two
//! picks that find one edge, a save and reopen in the middle of an edit.
#[path = "support/temp_place.rs"]
mod temp_place;

use solid_engine::{Constraint, Curve, MeshEngine, NamedEdge, Outline, PickName, Plane, Segment};
use solid_model::{CombineMode, DrawRelation, Document, HistoryBuild, ItemId, Kind, Shape, ShapeKind};
use std::collections::HashSet;
use std::path::PathBuf;

fn parts() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-06/by-hand-10/parts")
}
fn open(file: &str) -> Document {
    Document::open(&parts().join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}
fn by_name(d: &Document, name: &str) -> ItemId {
    d.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no {name}")).id
}

/// What a document builds: each failing or waiting row with its sentence (tree order), and
/// the volume of each part.
#[derive(Clone, Debug, PartialEq)]
struct Built { failing: Vec<(String, String)>, volumes: Vec<f64>, written: Vec<String> }

fn built(d: &Document) -> Built { built_with(d).0 }

fn built_with(d: &Document) -> (Built, Vec<HistoryBuild>) {
    let mut failing = vec![];
    let mut volumes = vec![];
    let mut written = vec![];
    let mut histories = vec![];
    for root in d.roots().into_iter().filter(|r| r.is_body()) {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        let mesh = history.rows.get(&root.id).and_then(|r| r.mesh.as_ref());
        volumes.push(mesh.map_or(f64::NAN, |m| m.volume));
        // The volume as the window writes it, to the digits the body can bear.
        written.push(mesh.map_or("none".into(), |m| {
            let v = m.shown_volume(d.sketch_miss(root.id));
            let places = (-solid_engine::shown_step(v.error).log10()).round().max(0.) as usize;
            format!("{:.*}", places, v.shown())
        }));
        for id in d.tree_order() {
            if let Some(why) = history.rows.get(&id).and_then(|r| r.reason()) {
                failing.push((d.item(id).unwrap().name.clone(), why.to_owned()));
            }
        }
        histories.push(history);
    }
    (Built { failing, volumes, written }, histories)
}

/// The diagnosis's three counts over the stored edge references (two faces) of every row:
/// found; called gone, split or changed while an edge between the same two faces stands on
/// the row's input (each listed); rightly gone (no such edge); and those of rows that wait
/// for a failed row, which are not asked.
#[derive(Default, Debug)]
struct Counts { found: usize, middle: Vec<String>, gone: usize, waiting: usize }

fn lost_while_there(d: &Document, b: &Built, histories: &[HistoryBuild], counts: &mut Counts) -> Vec<String> {
    let mut left = vec![];
    for item in d.items().iter().filter(|i| !i.suppressed) {
        let Some((_, words)) = b.failing.iter().find(|f| f.0 == item.name) else {
            counts.found += item.pick_names.iter().flatten().filter(|n| n.faces.len() == 2).count();
            continue
        };
        // The body the row reads: a feature's first input; a sketch's support, or else the
        // last body built before it in the tree (what a sketch on a plane projects).
        let order = d.tree_order();
        let before = order.iter().position(|&i| i == item.id).map_or(&order[..0], |at| &order[..at]);
        let input = histories.iter().find_map(|h| {
            if let Some(m) = h.sketch_supports.get(&item.id) { return Some(m.clone()); }
            if let Some(first) = d.inputs_of(item.id).first().map(|i| i.id).or_else(|| d.support_ids(item.id).first().copied()) {
                return h.rows.get(&first)?.mesh.clone();
            }
            before.iter().rev().filter(|&&i| d.item(i).is_some_and(|it| it.is_body()))
                .find_map(|i| h.rows.get(i)?.mesh.clone())
        });
        for name in item.pick_names.iter().flatten().filter(|n| n.faces.len() == 2) {
            let said = ["is gone", "has split", "has changed its ends"].iter()
                .any(|w| words.contains(&format!("{} {w}", name.description)));
            let there = input.as_ref().is_some_and(|m| m.edge_names.iter().flatten().any(|e| e.faces == name.faces));
            let waits = words.contains("waits for") || words.contains("because") || words.contains(" failed, so ");
            match (said, there) {
                (true, true) => left.push(format!("{}: {words}", item.name)),
                (true, false) => counts.gone += 1,
                (false, _) if waits => counts.waiting += 1,
                // The row fails for another reason (a kernel refusal, a size): its edge was found.
                (false, _) => counts.found += 1,
            }
        }
    }
    left
}

impl Built {
    /// One line of the table: the cell, the volume as the window writes it (and to 1e-4 mm3),
    /// each failing row and its words.
    fn line(&self, cell: &str) -> String {
        let volumes: Vec<_> = self.written.iter().zip(&self.volumes).map(|(w, v)| format!("{w} ({v:.4})")).collect();
        let rows: Vec<_> = self.failing.iter().map(|(n, w)| format!("{n}: {w}")).collect();
        format!("{cell} | {} | {}", volumes.join(" "), rows.join(" ; "))
    }
}

// ---------------------------------------------------------------- edits, by the document's commands

fn geometry(d: &Document, s: ItemId) -> solid_engine::SketchGeometry { d.sketch_geometry(s).unwrap() }
fn pt(g: &solid_engine::SketchGeometry, p: u32) -> [f64; 2] { g.points.iter().find(|r| r.0 == p).unwrap().1 }
fn crv(g: &solid_engine::SketchGeometry, c: u32) -> Curve { g.curves.iter().find(|r| r.0 == c).unwrap().1 }

/// Delete one curve (line, arc or circle), or Trim a line away, and draw it again on the same
/// ends with every relation that named it (or its centre) made again, as a designer does.
fn redraw(d: &mut Document, s: ItemId, curve: u32, by_trim: bool) -> Result<(), String> {
    let g = geometry(d, s);
    let old = crv(&g, curve);
    let centre = old.center();
    let keep: Vec<Constraint> = g.constraints.iter().map(|r| r.1).filter(|c| {
        let (p, l) = c.operands();
        l.contains(&curve) || centre.is_some_and(|x| p.contains(&x))
    }).collect();
    if by_trim {
        let Curve::Line { a, b } = old else { return Err("Trim is made here on a line".into()) };
        let (a, b) = (pt(&g, a), pt(&g, b));
        d.sketch_trim(s, curve, [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.])?;
    } else {
        d.sketch_remove_curve(s, curve)?;
    }
    let new = match old {
        Curve::Line { a, b } => d.sketch_add_path(s, pt(&g, a), &[Segment::Line { to: pt(&g, b) }],
            &[DrawRelation::Shared(0, a), DrawRelation::Shared(1, b)])?[0],
        Curve::Arc { center, start, end, clockwise } => {
            let (c, p, q) = (pt(&g, center), pt(&g, start), pt(&g, end));
            let r = (p[0] - c[0]).hypot(p[1] - c[1]);
            let (a0, a1) = ((p[1] - c[1]).atan2(p[0] - c[0]), (q[1] - c[1]).atan2(q[0] - c[0]));
            let mut sweep = a1 - a0;
            if clockwise { if sweep > 0. { sweep -= std::f64::consts::TAU } } else if sweep < 0. { sweep += std::f64::consts::TAU }
            let m = a0 + sweep / 2.;
            d.sketch_add_path(s, p, &[Segment::Arc { through: [c[0] + r * m.cos(), c[1] + r * m.sin()], to: q }],
                &[DrawRelation::Shared(0, start), DrawRelation::Shared(1, end)])?[0]
        }
        Curve::Circle { center, radius } => {
            d.sketch_add_with(s, Outline::Circle { center: pt(&g, center), radius }, &[])?;
            geometry(d, s).curves.iter().map(|r| r.0).max().unwrap()
        }
    };
    let new_centre = crv(&geometry(d, s), new).center();
    let c_ = |x: u32| if x == curve { new } else { x };
    let p_ = |x: u32| if Some(x) == centre { new_centre.unwrap_or(x) } else { x };
    for c in keep {
        use Constraint::*;
        let again = match c {
            Tangent(a, b) => Tangent(c_(a), c_(b)), TangentAt(a, b, p) => TangentAt(c_(a), c_(b), p_(p)),
            Horizontal(a) => Horizontal(c_(a)), Vertical(a) => Vertical(c_(a)),
            Length(a, v) => Length(c_(a), v), Diameter(a, v) => Diameter(c_(a), v), Radius(a, v) => Radius(c_(a), v),
            Parallel(a, b) => Parallel(c_(a), c_(b)), Perpendicular(a, b) => Perpendicular(c_(a), c_(b)), Equal(a, b) => Equal(c_(a), c_(b)),
            Coincident(a, b) => Coincident(p_(a), p_(b)), Distance(a, b, v) => Distance(p_(a), p_(b), v),
            PointOn(p, l) => PointOn(p_(p), c_(l)), Midpoint(p, l) => Midpoint(p_(p), c_(l)),
            DistanceToLine(p, l, v) => DistanceToLine(p_(p), c_(l), v), Fix(p) => Fix(p_(p)),
            other => return Err(format!("{other:?} is not made again here")),
        };
        // A relation the drawing already holds (a shared point) is said to be redundant.
        if let Err(e) = d.sketch_constrain(s, again) {
            if !e.contains("redundant") && !e.contains("Missing point") { return Err(format!("{again:?}: {e}")); }
        }
    }
    Ok(())
}

/// A notch: the line a->b becomes a->m->b, m 2 mm to one side; taken out: a->b drawn again.
fn notch(d: &mut Document, s: ItemId, line: u32, take_out: bool) -> Result<(), String> {
    let g = geometry(d, s);
    let Curve::Line { a, b } = crv(&g, line) else { return Err("not a line".into()) };
    let (p, q) = (pt(&g, a), pt(&g, b));
    let len = (q[0] - p[0]).hypot(q[1] - p[1]);
    let m = [(p[0] + q[0]) / 2. - (q[1] - p[1]) / len * 2., (p[1] + q[1]) / 2. + (q[0] - p[0]) / len * 2.];
    d.sketch_remove_curve(s, line)?;
    let two = d.sketch_add_path(s, p, &[Segment::Line { to: m }, Segment::Line { to: q }], &[DrawRelation::Shared(0, a), DrawRelation::Shared(2, b)])?;
    if take_out {
        for c in two { d.sketch_remove_curve(s, c)?; }
        d.sketch_add_path(s, p, &[Segment::Line { to: q }], &[DrawRelation::Shared(0, a), DrawRelation::Shared(1, b)])?;
    }
    Ok(())
}

fn extrude_end(d: &mut Document, name: &str) -> Result<(), String> {
    let id = by_name(d, name);
    let Kind::Extrude { height, both, .. } = d.item(id).unwrap().kind.clone() else { return Err("not an Extrude".into()) };
    d.set_extrude(id, height, !both).then_some(()).ok_or("set_extrude refused".into())
}
fn extrude_flip(d: &mut Document, name: &str) -> Result<(), String> {
    let id = by_name(d, name);
    let reversed = d.extrusion_reversed(id).ok_or("no direction")?;
    d.set_extrusion_reversed(id, !reversed).then_some(()).ok_or("refused".into())
}

/// One everyday edit of a sketch or of its feature.
#[derive(Clone, Copy, Debug)]
enum Edit {
    Redraw(u32),
    TrimRedraw(u32),
    Dimension(u32, f64),
    Notch(u32),
    NotchOut(u32),
    End(&'static str),
    Flip(&'static str),
    /// Both neighbours of an edge redrawn at once.
    RedrawTwo(u32, u32),
    /// A size changed and changed back (a boss flush, not flush, and flush again).
    DimensionThere(u32, f64, f64),
}

impl Edit {
    fn label(self) -> String {
        match self {
            Edit::Redraw(c) => format!("curve {c} redrawn"),
            Edit::TrimRedraw(c) => format!("line {c} trimmed away, drawn back"),
            Edit::Dimension(c, v) => format!("dimension {c} to {v}"),
            Edit::Notch(c) => format!("notch in line {c}"),
            Edit::NotchOut(c) => format!("notch in line {c}, taken out"),
            Edit::End(e) => format!("{e}'s end changed"),
            Edit::Flip(e) => format!("{e}'s direction"),
            Edit::RedrawTwo(a, b) => format!("curves {a} and {b} redrawn"),
            Edit::DimensionThere(c, v, back) => format!("dimension {c} to {v} and back to {back}"),
        }
    }
    /// The edit draws the same shape again: the part is the part as saved.
    fn same_shape(self) -> bool {
        matches!(self, Edit::Redraw(_) | Edit::TrimRedraw(_) | Edit::NotchOut(_) | Edit::RedrawTwo(..) | Edit::DimensionThere(..))
    }
    fn apply(self, d: &mut Document, sketch: &str) -> Result<(), String> {
        let s = by_name(d, sketch);
        match self {
            Edit::Redraw(c) => redraw(d, s, c, false),
            Edit::TrimRedraw(c) => redraw(d, s, c, true),
            Edit::Dimension(c, v) => d.sketch_set_dimension(s, c, v),
            Edit::Notch(c) => notch(d, s, c, false),
            Edit::NotchOut(c) => notch(d, s, c, true),
            Edit::End(e) => extrude_end(d, e),
            Edit::Flip(e) => extrude_flip(d, e),
            Edit::RedrawTwo(a, b) => redraw(d, s, a, false).and_then(|_| redraw(d, s, b, false)),
            Edit::DimensionThere(c, v, back) => d.sketch_set_dimension(s, c, v).and_then(|_| d.sketch_set_dimension(s, c, back)),
        }
    }
}

/// A row between a sketch and what refers to it, taken out or switched off.
#[derive(Clone, Copy, Debug)]
enum RowEdit { DeleteOnly, DeleteOnlyUndo, Suppressed, SuppressedOn }

impl RowEdit {
    const ALL: [RowEdit; 4] = [RowEdit::DeleteOnly, RowEdit::DeleteOnlyUndo, RowEdit::Suppressed, RowEdit::SuppressedOn];
    fn label(self) -> &'static str {
        match self {
            RowEdit::DeleteOnly => "Delete only",
            RowEdit::DeleteOnlyUndo => "Delete only, Undo",
            RowEdit::Suppressed => "suppressed",
            RowEdit::SuppressedOn => "suppressed, on again",
        }
    }
    fn same_shape(self) -> bool { matches!(self, RowEdit::DeleteOnlyUndo | RowEdit::SuppressedOn) }
    fn apply(self, d: &mut Document, row: &str) -> Result<(), String> {
        let id = by_name(d, row);
        match self {
            RowEdit::DeleteOnly => d.delete_rows(&[id], &HashSet::new()).map(|_| ()).map_err(|e| format!("{e:?}")),
            RowEdit::DeleteOnlyUndo => {
                d.delete_rows(&[id], &HashSet::new()).map_err(|e| format!("{e:?}"))?;
                d.undo().then_some(()).ok_or("Undo refused".into())
            }
            RowEdit::Suppressed => d.set_suppressed(id, true).then_some(()).ok_or("set_suppressed refused".into()),
            RowEdit::SuppressedOn => (d.set_suppressed(id, true) && d.set_suppressed(id, false)).then_some(()).ok_or("set_suppressed refused".into()),
        }
    }
}

struct Part {
    file: &'static str,
    sketches: &'static [(&'static str, &'static [Edit])],
    rows: &'static [&'static str],
}

/// The lists that define the class: each referenced sketch with its everyday edits, each Union,
/// Cut and Hole between a sketch and what refers to it.
const PARTS: [Part; 3] = [
    Part {
        file: "link.solid",
        sketches: &[
            // Dimension 4 is Diameter 2, the web's end at the small boss: made larger than the
            // boss (the designer's third case), and larger and back.
            ("Sketch 1", &[Edit::Redraw(4), Edit::Redraw(1), Edit::TrimRedraw(4), Edit::Dimension(16, 145.), Edit::Dimension(4, 26.),
                Edit::DimensionThere(4, 26., 24.), Edit::Notch(5),
                Edit::NotchOut(5), Edit::End("Extrude 1"), Edit::Flip("Extrude 1"), Edit::RedrawTwo(4, 5)]),
            ("Sketch 2", &[Edit::Redraw(2), Edit::Dimension(4, 48.), Edit::End("Extrude 2"), Edit::DimensionThere(4, 48., 50.)]),
            ("Sketch 3", &[Edit::Redraw(2), Edit::Dimension(2, 22.), Edit::End("Extrude 3")]),
        ],
        rows: &["Union 1", "Union 2", "Hole 1", "Hole 2", "Cut 1", "Hole 3"],
    },
    Part {
        file: "cover.solid",
        sketches: &[
            ("Sketch 1", &[Edit::Redraw(1), Edit::Dimension(3, 104.), Edit::End("Extrude 1"), Edit::Flip("Extrude 1")]),
            ("Sketch 2", &[Edit::Redraw(2), Edit::Dimension(4, 54.), Edit::End("Extrude 2")]),
            // Line 1 cannot be trimmed alone (its Distance to Line 4 refuses), so Line 2 is.
            ("Sketch 3", &[Edit::Redraw(1), Edit::TrimRedraw(2), Edit::Dimension(6, 40.), Edit::Notch(3), Edit::NotchOut(3)]),
        ],
        rows: &["Union 1", "Hole 1", "Hole 2", "Cut 1", "Hole 3"],
    },
    Part {
        file: "plate.solid",
        sketches: &[
            ("Sketch 1", &[Edit::Redraw(1), Edit::TrimRedraw(1), Edit::Dimension(5, 160.), Edit::Notch(3), Edit::NotchOut(3),
                Edit::End("Extrude 1"), Edit::Flip("Extrude 1")]),
        ],
        rows: &["Cut 1", "Cut 2", "Cut 3"],
    },
];

/// The cells, generated from the lists: (part file, cell name, the document after the edit or
/// the refusal, whether the edit draws the same shape again).
fn cells() -> Vec<(&'static str, String, Result<Document, String>, bool)> {
    let mut out = vec![];
    for part in &PARTS {
        out.push((part.file, format!("{} | as saved", part.file), Ok(open(part.file)), true));
        for (sketch, edits) in part.sketches {
            for edit in *edits {
                let mut d = open(part.file);
                let r = edit.apply(&mut d, sketch).map(|_| d);
                out.push((part.file, format!("{} | {sketch} | {}", part.file, edit.label()), r, edit.same_shape()));
            }
        }
        for row in part.rows {
            for edit in RowEdit::ALL {
                let mut d = open(part.file);
                let r = edit.apply(&mut d, row).map(|_| d);
                out.push((part.file, format!("{} | {row} | {}", part.file, edit.label()), r, edit.same_shape()));
            }
        }
    }
    out
}

/// The table, as built on this branch: `tests/refgone/cells.txt`.
const TABLE: &str = include_str!("refgone/cells.txt");

/// The cells whose edit draws the same shape again and whose part is not the part as saved,
/// each with what keeps it so. Every other such cell builds every row, at the saved volume.
const NOT_AS_SAVED: &[(&str, &str)] = &[
    // "split": N-135 (5), its own known case. Fillet 1 holds one half of the rim at Arc 1,
    // told from the other half (which it does not hold) only by its end at Line 2. Line 2
    // redrawn, that end names a face no feature makes, and the two halves are alike.
    // "renamed": outside N-135. The reference names a face made by the redrawn curve itself.
    // A face is named by its sketch curve; the curve drawn again is a new curve, so the face
    // has a new name, and no edge stands between the two faces the reference names (point 1).
    ("link.solid | Sketch 1 | curve 4 redrawn", "split"),
    ("link.solid | Sketch 1 | curve 1 redrawn", "renamed"),
    ("link.solid | Sketch 1 | line 4 trimmed away, drawn back", "split"),
    ("link.solid | Sketch 1 | curves 4 and 5 redrawn", "split"),
    ("link.solid | Sketch 2 | curve 2 redrawn", "renamed"),
    ("link.solid | Sketch 3 | curve 2 redrawn", "renamed"),
    ("cover.solid | Sketch 1 | curve 1 redrawn", "renamed"),
    ("cover.solid | Sketch 2 | curve 2 redrawn", "renamed"),
    ("plate.solid | Sketch 1 | curve 1 redrawn", "renamed"),
    ("plate.solid | Sketch 1 | line 1 trimmed away, drawn back", "renamed"),
    ("plate.solid | Sketch 1 | notch in line 3, taken out", "renamed"),
];

/// The middle count after N-135: each reference still called lost while an edge between its
/// two faces is there, with the point of N-135 that leaves it there.
const LEFT_BY_N135: &[(&str, &str, &str)] = &[
    ("link.solid | Sketch 1 | curve 4 redrawn", "Fillet 1", "(5) has split"),
    ("link.solid | Sketch 1 | line 4 trimmed away, drawn back", "Fillet 1", "(5) has split"),
    // The designer's third case: the web's end made larger than the small boss. The boss's
    // rim on the web's top is a whole circle; the web's two lines that ended it are still made
    // and stand at no end of it, so they speak against it (2), and nothing else is left (6).
    ("link.solid | Sketch 1 | dimension 4 to 26", "Sketch 4", "(2, 6) has changed its ends"),
    ("link.solid | Sketch 1 | curves 4 and 5 redrawn", "Fillet 1", "(5) has split"),
    ("link.solid | Sketch 3 | dimension 2 to 22", "Sketch 4", "(2, 6) has changed its ends"),
];

#[test]
fn the_designers_parts_edited_every_everyday_way_build_as_the_table_says() {
    let mut lines = vec![];
    let mut saved = std::collections::HashMap::new();
    let mut not_as_saved = vec![];
    let mut left = vec![];
    let mut counts = Counts::default();
    for (file, cell, r, same_shape) in cells() {
        let line = match &r {
            Ok(d) => {
                let (b, histories) = built_with(d);
                if cell.ends_with("| as saved") { saved.insert(file, b.clone()); }
                let base = &saved[file];
                if same_shape && !(b.failing.is_empty() && b.written == base.written) {
                    not_as_saved.push(cell.clone());
                }
                for l in lost_while_there(d, &b, &histories, &mut counts) { left.push(format!("{cell}: {l}")); }
                b.line(&cell)
            }
            Err(e) => format!("{cell} | not made: {e}"),
        };
        lines.push(line);
    }
    counts.middle = left.clone();
    eprintln!("edge references: {} found, {} called lost while an edge between their faces is there, {} rightly gone, {} in rows that wait",
        counts.found, counts.middle.len(), counts.gone, counts.waiting);
    let now = lines.join("\n");
    if let Ok(path) = std::env::var("REFGONE_TABLE") {
        std::fs::write(path, format!("{now}\n--- {counts:?}\n--- called lost while an edge between the faces is there:\n{}\n", left.join("\n"))).unwrap();
    }
    let expected: Vec<&str> = TABLE.lines().collect();
    let differ: Vec<_> = lines.iter().zip(&expected).filter(|(a, b)| a.as_str() != **b)
        .map(|(a, b)| format!("  built:    {a}\n  expected: {b}")).collect();
    assert_eq!(lines.len(), expected.len(), "the table has {} cells, the record {}", lines.len(), expected.len());
    assert!(differ.is_empty(), "{} of {} cells differ from the table:\n{}", differ.len(), lines.len(), differ.join("\n"));
    let listed: Vec<String> = NOT_AS_SAVED.iter().map(|c| c.0.to_owned()).collect();
    assert_eq!(not_as_saved, listed, "the cells that draw the same shape and do not build the part as saved");
    let named: Vec<String> = LEFT_BY_N135.iter().map(|(c, row, _)| format!("{c}: {row}")).collect();
    let left_rows: Vec<String> = left.iter().map(|l| l.split(": ").take(2).collect::<Vec<_>>().join(": ")).collect();
    assert_eq!(left_rows, named, "references called lost while an edge between their faces is there:\n{}", left.join("\n"));
}

// ---------------------------------------------------------------- the cells N-135 adds

/// A block 100 x 40 x 20 from a sketched rectangle (Line 1..4), a round groove across its top
/// front edge at x = 0 (Cut 1), so that edge stands in two pieces between the top and the
/// front, and a box (Cut 2) at the back that touches neither. `fillet` names the piece the
/// Fillet takes, by a point on it.
struct Block { d: Document, extrude: ItemId, sketch: ItemId, groove: ItemId, box2: ItemId, cut2: ItemId, fillet: ItemId }

fn block(points: &[[f64; 3]]) -> Block {
    let mut d = Document::new();
    let sketch = d.add_sketch(Plane::Xy);
    d.sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let extrude = d.extrude(sketch, 20.).unwrap();
    let groove = d.add(ShapeKind::Cylinder);
    d.set_shape(groove, Shape::Cylinder { radius: 5., height: 40. });
    d.set_position(groove, [0., -20., 20.]);
    let cut1 = d.combine(CombineMode::Cut, &[extrude, groove]).unwrap();
    let box2 = d.add(ShapeKind::Box);
    d.set_shape(box2, Shape::Box { width: 10., height: 10., depth: 10. });
    d.set_position(box2, [-45., 15., 20.]);
    let cut2 = d.combine(CombineMode::Cut, &[cut1, box2]).unwrap();
    let stock = stock_mesh(&d, cut2);
    let names = points.iter().map(|&p| {
        let edge = stock.edge_at(p).unwrap_or_else(|| panic!("no edge at {p:?}"));
        stock.edge_name(edge as usize)
    }).collect::<Vec<_>>();
    let fillet = d.fillet(cut2, 2., points.to_vec()).unwrap();
    d.set_pick_names(fillet, names);
    Block { d, extrude, sketch, groove, box2, cut2, fillet }
}

fn stock_mesh(d: &Document, id: ItemId) -> std::sync::Arc<solid_engine::Mesh> {
    let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap().rows[&id].mesh.clone().unwrap()
}

fn fillet_row(b: &Block) -> (Option<String>, Option<std::sync::Arc<solid_engine::Mesh>>) {
    let root = b.d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let h = b.d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let row = &h.rows[&b.fillet];
    (row.reason().map(str::to_owned), row.mesh.clone())
}

fn blends(m: &solid_engine::Mesh) -> usize {
    m.face_names.iter().flatten().filter(|n| n.faces.iter().any(|f| f.role == "blend")).count()
}

const LEFT: [f64; 3] = [-30., -20., 20.];
const RIGHT: [f64; 3] = [30., -20., 20.];

#[test]
fn the_block_has_two_pieces_and_each_named_piece_is_filleted_where_it_was_picked() {
    for p in [LEFT, RIGHT] {
        let b = block(&[p]);
        let name = b.d.item(b.fillet).unwrap().pick_names[0].clone().unwrap();
        assert_eq!(name.ends.len(), 2, "a piece of two keeps its ends: {name:?}");
        let (why, mesh) = fillet_row(&b);
        assert_eq!(why, None);
        assert_eq!(blends(&mesh.unwrap()), 1);
    }
}

#[test]
fn a_piece_cut_away_with_its_end_face_is_refused_and_the_fillet_does_not_move_to_the_other() {
    // The Fillet is on the left piece, whose far end is the block's left end (Line 4's side).
    let mut b = block(&[LEFT]);
    let stock_before = stock_mesh(&b.d, b.cut2).volume;
    // Cut 2, made before the Fillet, is widened: it takes everything left of x = -3, the left
    // piece and the left end face with it. The left end face is still made by Extrude 1.
    b.d.set_shape(b.box2, Shape::Box { width: 57., height: 60., depth: 30. });
    b.d.set_position(b.box2, [-31.5, 0., 15.]);
    let stock = stock_mesh(&b.d, b.cut2);
    assert!(stock.volume < stock_before);
    let (why, mesh) = fillet_row(&b);
    let name = &b.d.item(b.fillet).unwrap().pick_names[0].as_ref().unwrap().description;
    assert_eq!(why.as_deref(), Some(format!("Fillet 1: {name} has changed its ends. The saved pick needs a replacement.").as_str()));
    // Nothing is rounded: the row passes its stock on, and no blend stands on the right piece.
    let passed = mesh.expect("a failed finish passes its body on");
    assert_eq!(blends(&passed), 0);
    assert!((passed.volume - stock.volume).abs() < 1e-6, "{} for {}", passed.volume, stock.volume);
}

#[test]
fn an_end_clipped_by_a_cut_before_the_fillet_is_refused_in_the_new_words() {
    // The Fillet is on the right piece, from the groove to the block's right end.
    let mut b = block(&[RIGHT]);
    // Cut 2 moved to clip the right end of the front edge: the right end face still stands
    // (behind), made by Extrude 1, but no longer at the end of the piece.
    b.d.set_shape(b.box2, Shape::Box { width: 20., height: 20., depth: 30. });
    b.d.set_position(b.box2, [50., -20., 15.]);
    let (why, mesh) = fillet_row(&b);
    let name = &b.d.item(b.fillet).unwrap().pick_names[0].as_ref().unwrap().description;
    assert_eq!(why.as_deref(), Some(format!("Fillet 1: {name} has changed its ends. The saved pick needs a replacement.").as_str()));
    assert_eq!(blends(&mesh.unwrap()), 0);
}

#[test]
fn a_piece_told_only_by_an_end_that_was_redrawn_has_split() {
    let mut b = block(&[LEFT]);
    let g = geometry(&b.d, b.sketch);
    // The left side of the rectangle: the vertical line at x = -50.
    let left = g.curves.iter().find(|(_, c)| matches!(c, Curve::Line { a, b: e } if pt(&g, *a)[0] < -49. && pt(&g, *e)[0] < -49.)).unwrap().0;
    redraw(&mut b.d, b.sketch, left, false).unwrap();
    let (why, mesh) = fillet_row(&b);
    let name = &b.d.item(b.fillet).unwrap().pick_names[0].as_ref().unwrap().description;
    assert_eq!(why.as_deref(), Some(format!("{name} has split. The saved pick needs a replacement.").as_str()).map(|w| format!("Fillet 1: {w}")).as_deref());
    assert_eq!(blends(&mesh.unwrap()), 0);
    let _ = b.extrude;
}

#[test]
fn two_picks_that_now_find_one_edge_round_it_once() {
    // Both pieces picked; then the groove is switched off and the edge is whole again.
    let mut b = block(&[LEFT, RIGHT]);
    let cut1 = b.d.inputs_of(b.cut2)[0].id;
    assert!(b.d.set_suppressed(cut1, true));
    let stock = stock_mesh(&b.d, b.cut2);
    let names: Vec<PickName> = b.d.item(b.fillet).unwrap().pick_names.iter().flatten().cloned().collect();
    let found: Vec<_> = names.iter().map(|n| stock.named_edge(n, "Fillet 1")).collect();
    assert!(matches!(found[0], NamedEdge::Found(_)) && found[0] == found[1], "{found:?}");
    let (why, mesh) = fillet_row(&b);
    eprintln!("two picks on one edge: {why:?}");
    assert_eq!(why, None, "the Fillet rounds the whole edge once");
    assert_eq!(blends(&mesh.unwrap()), 1);
    let _ = b.groove;
}

/// Five cells through a save and a reopen in the middle: the edit, Save, Open, and the part
/// builds as it does from memory.
#[test]
fn a_reference_is_found_from_the_file_as_from_memory() {
    let place = temp_place::TempPlace::new("refgone");
    std::fs::create_dir_all(&place).unwrap();
    let five: [(&str, &str, Edit); 5] = [
        ("link.solid", "Sketch 1", Edit::Redraw(4)),
        ("link.solid", "Sketch 1", Edit::RedrawTwo(4, 5)),
        ("link.solid", "Sketch 2", Edit::Dimension(4, 48.)),
        ("link.solid", "Sketch 3", Edit::Dimension(2, 22.)),
        ("plate.solid", "Sketch 1", Edit::Redraw(1)),
    ];
    for (i, (file, sketch, edit)) in five.into_iter().enumerate() {
        let mut d = open(file);
        edit.apply(&mut d, sketch).unwrap();
        let memory = built(&d);
        let path = place.join(format!("{i}.solid"));
        d.save(&path).unwrap();
        let reopened = built(&Document::open(&path).unwrap());
        assert_eq!(reopened, memory, "{file} {sketch} {}", edit.label());
    }
    // The nearest piece is read from the stored sketch: two builds of one document agree.
    let mut d = open("link.solid");
    Edit::Redraw(4).apply(&mut d, "Sketch 1").unwrap();
    assert_eq!(built(&d), built(&d));
}

/// Delete's bar after N-135: what "Delete Union 1 only" names on the link, and what then fails.
#[test]
fn delete_union_1_only_on_the_link_fails_only_what_the_bar_names_or_what_cannot_be_built() {
    let d = open("link.solid");
    let u = by_name(&d, "Union 1");
    let plan = d.plan_deletion(&[u], &HashSet::new(), false).unwrap();
    assert_eq!(plan.question(), "Delete Union 1 and what is built on it: Hole 1 and Chamfer 1? Extrude 2 and Sketch 2 go with them");
    let mut d = open("link.solid");
    d.delete_rows(&[u], &HashSet::new()).unwrap();
    let b = built(&d);
    let names: Vec<_> = b.failing.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["Hole 1", "Fillet 1", "Chamfer 1"], "{b:?}");
    // Sketch 4, which stood on the seam, builds; Fillet 1 finds its four edges and the exact
    // kernel refuses the 3 mm rounds without the boss (as v0.34 did, "does not fit").
    assert!(b.failing[1].1.contains("exact kernel"), "{:?}", b.failing[1]);
}
