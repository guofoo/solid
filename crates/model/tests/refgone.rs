//! An edge called gone while it is on the screen (`refgone`, decision N-135). The tenth by-hand
//! session's three parts (the link, the cover, the plate, as tracked in the notes), each edited
//! the everyday ways a designer edits a sketch or a row, through the document's commands. For
//! every cell: which rows build, the sentence of each that does not, the part's volume; and
//! where an edit draws the same shape again, the volume of the part as saved. Then the cells
//! N-135 adds: a piece cut away with its end face, an end clipped, a telling end redrawn, two
//! picks that find one edge, a save and reopen in the middle of an edit.
#[path = "support/temp_place.rs"]
mod temp_place;
#[path = "support/said_once.rs"]
mod said_once;
use said_once::said_once;

// ---- reading (N-259): begin
// The failures, refusals and notices this file reads by the spellings in `READS` (a row's
// reason, a build's message, a sketch's error, a sketch's refusal of a relation, the notice's
// words, Edges' status, a lost edge's sentence) are read by these, each under the guard that no
// sentence stands twice (N-254); `the_failures_and_notices_this_file_reads_are_read_here`
// checks the source that those spellings stand nowhere else. It is a check of spellings, not
// of every text: the refusals of a Delete or a Suppress that the table's rows record ("not
// made: ..." in `RowEdit::apply` and the table's lines) are held by the table's exact
// comparison with its recorded lines, not by this guard.

/// A row's failure in a history build.
fn reason_of<'a>(place: &str, row: &'a solid_model::HistoryRow) -> Option<&'a str> { row.reason().map(|why| said_once(place, why)) }

/// A build's refusal.
fn message_of(place: &str, e: &solid_engine::BuildError) -> String { said_once(place, &e.message).to_owned() }

/// A sketch's failure in its own build.
fn sketch_failure(m: &solid_engine::Mesh) -> Option<String> { m.sketch_error.as_ref().map(|e| said_once("a sketch's failure", &e.message).to_owned()) }

/// A row's notice of its stored edges found with an end elsewhere, as built.
fn notice_of(place: &str, d: &Document, records: &[solid_engine::UnheldEnd]) -> solid_model::UnheldWords {
    let words = d.unheld_words(records, true);
    said_once(place, &words.text());
    words
}

/// Edges' status with lost edges no click answers (none has split into pieces), as the
/// window asks it: Take Away Lost takes them out while another edge is left.
fn status_of(place: &str, edges: &solid_model::FinishEdges, count: usize, lost: &[String]) -> String {
    let picks: Vec<_> = lost.iter().map(|sentence| solid_model::LostPick { sentence: sentence.clone(), ..Default::default() }).collect();
    said_once(place, &edges.status_lost(count, &picks, lost.len().min(count.saturating_sub(1)))).to_owned()
}

/// A sketch's refusal of a relation the table makes again while it redraws (N-267: review AL's
/// seventh read, finding 5).
fn constrained(d: &mut Document, s: ItemId, c: Constraint) -> Result<(), String> {
    d.sketch_constrain(s, c).map(|_| ()).map_err(|e| said_once("a sketch's refusal", &e).to_owned())
}

/// A lost edge's sentence in Edges' status, as the window makes it.
fn lost_sentence(d: &Document, name: Option<&solid_engine::PickName>, point: solid_engine::P3, why: &str) -> String {
    said_once("a lost edge", &d.lost_words(name, point, why)).to_owned()
}

/// The words this file reads failures and notices by, outside this block.
const READS: [&str; 7] = [concat!(".rea", "son()"), concat!(".mess", "age"), concat!("unheld_", "words("), concat!("status_", "lost("),
    concat!("lost_", "words("), concat!("sketch_", "error"), concat!("sketch_", "constrain(")];

#[test]
fn the_failures_and_notices_this_file_reads_are_read_here() {
    let (begin, end) = (concat!("// ---- reading (N-259): ", "begin"), concat!("// ---- reading: ", "end"));
    let mut inside = false;
    let mut outside = vec![];
    for (n, line) in include_str!("refgone.rs").lines().enumerate() {
        if line.contains(begin) { inside = true; }
        if line.contains(end) { inside = false; }
        if !inside && READS.iter().any(|w| line.contains(w)) { outside.push(format!("{}: {}", n + 1, line.trim())); }
    }
    assert!(outside.is_empty(), "read outside the reading block:\n{}", outside.join("\n"));
}
// ---- reading: end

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
struct Built { failing: Vec<(String, String)>, volumes: Vec<f64>, written: Vec<String>, says: Vec<String> }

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
            let name = d.item(id).unwrap().name.clone();
            if let Some(why) = history.rows.get(&id).and_then(|r| reason_of(&format!("refgone, {name}'s failure"), r)) {
                failing.push((name, why.to_owned()));
            }
        }
        histories.push(history);
    }
    let says = histories.iter().flat_map(|h| unheld_in(d, h)).collect::<Vec<_>>();
    (Built { failing, volumes, written, says }, histories)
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
        let line = format!("{cell} | {} | {}", volumes.join(" "), rows.join(" ; "));
        // What the rows say of an edge found with an end it was picked at no longer at it (N-162).
        if self.says.is_empty() { line } else { format!("{line} | says: {}", self.says.join(" ; ")) }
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
        if let Err(e) = constrained(d, s, again) {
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

/// The middle count after N-135 and N-142: each reference still called lost while an edge
/// between its two faces is there, with the point of N-135 that leaves it there.
const LEFT_BY_N135: &[(&str, &str, &str)] = &[
    // N-151 (2b): the half rim's two ends are both silent (the flush boss's seam names no face;
    // the line at the other end was drawn again), so the window's sketch and Fillet 1 refuse it.
    ("link.solid | Sketch 1 | curve 4 redrawn", "Sketch 4", "N-151 (2b) has changed its ends"),
    ("link.solid | Sketch 1 | curve 4 redrawn", "Fillet 1", "N-151 (2b) has changed its ends"),
    ("link.solid | Sketch 1 | line 4 trimmed away, drawn back", "Sketch 4", "N-151 (2b) has changed its ends"),
    ("link.solid | Sketch 1 | line 4 trimmed away, drawn back", "Fillet 1", "N-151 (2b) has changed its ends"),
    ("link.solid | Sketch 1 | curves 4 and 5 redrawn", "Sketch 4", "N-151 (2b) has changed its ends"),
    ("link.solid | Sketch 1 | curves 4 and 5 redrawn", "Fillet 1", "N-151 (2b) has changed its ends"),
    // N-142 took two off this list: the designer's third case (the web's end made larger than
    // the small boss) and the small boss made smaller than the web's end. The boss's rim on
    // the web's top became a whole circle, between a plane and a cylinder, and Sketch 4 finds
    // it though the web's two lines that ended it stand at no end of it.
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
    (reason_of("refgone, the Fillet's failure", row).map(str::to_owned), row.mesh.clone())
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
fn a_piece_told_only_by_an_end_that_was_redrawn_has_changed_its_ends() {
    // Before N-151 this said "has split" (both pieces stood). The redrawn end is silent, and the
    // other end is the groove's wall, another feature's face, which never excuses it (N-151).
    let mut b = block(&[LEFT]);
    let g = geometry(&b.d, b.sketch);
    // The left side of the rectangle: the vertical line at x = -50.
    let left = g.curves.iter().find(|(_, c)| matches!(c, Curve::Line { a, b: e } if pt(&g, *a)[0] < -49. && pt(&g, *e)[0] < -49.)).unwrap().0;
    redraw(&mut b.d, b.sketch, left, false).unwrap();
    let (why, mesh) = fillet_row(&b);
    let name = &b.d.item(b.fillet).unwrap().pick_names[0].as_ref().unwrap().description;
    assert_eq!(why.as_deref(), Some(format!("Fillet 1: {name} has changed its ends. The saved pick needs a replacement.").as_str()));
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

// ---------------------------------------------------------------- the designer's case 1 (N-146)

const CHANGED: &str = "Extrude 1 edge (Arc 1 / top) has changed its ends.";

/// The four rows of case 1 under N-151 (decision N-154), each with its words.
fn case_1_rows() -> Vec<(String, String)> {
    [("Cut 1", format!("Cut 1 waits for Sketch 4, which failed: Sketch 4: {CHANGED}")),
     ("Extrude 4", format!("Extrude 4 waits for Sketch 4, which failed: Sketch 4: {CHANGED}")),
     ("Sketch 4", format!("Sketch 4: {CHANGED}")),
     ("Fillet 1", format!("Fillet 1: {CHANGED} The saved pick needs a replacement."))]
        .into_iter().map(|(r, w)| (r.to_owned(), w)).collect()
}

/// Case 1 by the designer's steps (Edit Sketch 1, Line 2 deleted and drawn again on its ends,
/// its two Tangents made again), as N-151 leaves it (decision N-154; `redraw1` is to win it back):
/// the half of the boss's rim at Arc 1 that Sketch 4 and Fillet 1 hold ends at the flush boss's
/// seam (an end that names no face) and at Line 2, which was drawn again (a face no longer
/// made): both ends silent, so neither half is taken. The window's sketch and Fillet 1 say so,
/// the window's Cut waits, every other row builds, and the part is the part without the window
/// and without Fillet 1. The Edges panel says of Fillet 1's lost edge what its row says (F3).
#[test]
fn case_1_line_2_redrawn_fails_the_window_and_fillet_1_in_true_words() {
    let mut d = open("link.solid");
    Edit::Redraw(4).apply(&mut d, "Sketch 1").unwrap();
    let b = built(&d);
    assert_eq!(b.failing, case_1_rows());
    assert!((b.volumes[0] - 60041.867).abs() < 5e-4, "{}", b.volumes[0]);
    // The Edges panel: Fillet 1's stored edges on the body it rounds, each lost one in its row's words.
    let fillet = by_name(&d, "Fillet 1");
    let edges = d.finish_edges(fillet).unwrap();
    let h = history(&d);
    let input = h.rows[&edges.input].mesh.clone().unwrap();
    let found = input.stored_edges(&edges.points, &edges.names, edges.input_pose);
    let lost: Vec<String> = found.iter().zip(&edges.names).filter_map(|(f, n)| match f {
        solid_engine::StoredEdge::Lost(why) => Some(format!("{} {}", n.as_ref().unwrap().description, why.words())),
        _ => None,
    }).collect();
    assert!(lost.contains(&CHANGED.trim_end_matches('.').to_owned()), "{lost:?}");
    assert!(lost.iter().all(|l| !l.ends_with("is gone")), "{lost:?}");
    let sentences: Vec<String> = found.iter().zip(edges.names.iter().zip(&edges.points)).filter_map(|(f, (n, p))| match f {
        solid_engine::StoredEdge::Lost(why) => Some(lost_sentence(&d, n.as_ref(), *p, &why.words())),
        _ => None,
    }).collect();
    let status = status_of("case 1: Edges", &edges, edges.points.len(), &sentences);
    assert!(status.contains("Extrude 1 edge (Arc 1 / top) has changed its ends") && !status.contains("is gone"), "{status}");
    // The part without the window (Cut 1) and without Fillet 1, from the same document.
    let cut = by_name(&d, "Cut 1");
    assert!(d.set_suppressed(fillet, true) && d.set_suppressed(cut, true));
    let without = built(&d);
    assert!(without.failing.is_empty(), "{without:?}");
    assert!((b.volumes[0] - without.volumes[0]).abs() < 1e-6 * without.volumes[0], "{b:?} {without:?}");
}

/// Curves 4 and 5 of the link's web both drawn again (N-158's one flip among the 96 cells): the
/// bosses' sketches hold the top edges of Arc 1 and Arc 2, each now between two lines drawn
/// again, so both its ends are silent. Under N-151 alone they were refused and 13 rows failed
/// (38230.837); each is the one edge between a side and the top of Extrude 1, from a
/// neighbouring side to a neighbouring side, the whole edge of one feature, and is found. The
/// part is then case 1's: the same four rows, at the volume of the same document with the
/// window and Fillet 1 switched off.
#[test]
fn curves_4_and_5_redrawn_fail_the_window_and_fillet_1_as_case_1() {
    let mut d = open("link.solid");
    Edit::RedrawTwo(4, 5).apply(&mut d, "Sketch 1").unwrap();
    let b = built(&d);
    assert_eq!(b.failing, case_1_rows());
    assert!((b.volumes[0] - 60041.867).abs() < 5e-4, "{}", b.volumes[0]);
    let (fillet, cut) = (by_name(&d, "Fillet 1"), by_name(&d, "Cut 1"));
    assert!(d.set_suppressed(fillet, true) && d.set_suppressed(cut, true));
    let without = built(&d);
    assert!(without.failing.is_empty(), "{without:?}");
    assert!((b.volumes[0] - without.volumes[0]).abs() < 1e-6 * without.volumes[0], "{b:?} {without:?}");
}

/// The file the designer saved in the middle of case 1: on main 13 rows failed; under N-151 the
/// same four rows as case 1, with the same words.
#[test]
fn link_redraw_broken_fails_the_window_and_fillet_1() {
    let d = open("link-redraw-broken.solid");
    let b = built(&d);
    assert_eq!(b.failing, case_1_rows());
    assert!((b.volumes[0] - 60272.774).abs() < 5e-4, "{}", b.volumes[0]);
}

// ---------------------------------------------------------------- a rim that became whole (N-142, 1)

fn history(d: &Document) -> HistoryBuild {
    let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap()
}

/// Sketch 4's projected arc on the boss's rim (curve 2: centre 4, ends 5 and 6), as built.
fn solved(d: &Document, h: &HistoryBuild, s: ItemId) -> std::sync::Arc<solid_engine::SketchGeometry> {
    use solid_engine::Engine;
    let q = d.drawing_plane_in_history(s, &h.omitted).expect("Sketch 4 has its query");
    let m = MeshEngine::new().build(&q).expect("Sketch 4 builds");
    if let Some(why) = sketch_failure(&m) { panic!("Sketch 4 fails: {why}"); }
    m.sketch_geometry.clone().expect("a solved sketch")
}

fn rim_arc(d: &Document, h: &HistoryBuild) -> ([f64; 2], [f64; 2], [f64; 2]) {
    let g = solved(d, h, by_name(d, "Sketch 4"));
    let Curve::Arc { center, start, end, .. } = crv(&g, 2) else { panic!("curve 2 is not an arc") };
    (pt(&g, center), pt(&g, start), pt(&g, end))
}

fn angle(c: [f64; 2], p: [f64; 2]) -> f64 { (p[1] - c[1]).atan2(p[0] - c[0]) }

/// The rim that became whole, then moved by an edit of the part under it (Distance 1, the
/// web's length, 140 to 150): the arc follows it whole, centre, radius and both ends (one
/// reading, refreshed together, N-119), and the slot at the middle of the line to its centre
/// moves 5 mm with it; Cut 1 takes the same hand figure.
#[test]
fn case_3_then_the_rim_moved_the_arc_and_the_slot_follow_it() {
    let saved = open("link.solid");
    let held = geometry(&saved, by_name(&saved, "Sketch 4"));
    let (hc, hs, he) = (pt(&held, 4), pt(&held, 5), pt(&held, 6));
    let mut d = open("link.solid");
    Edit::Dimension(4, 26.).apply(&mut d, "Sketch 1").unwrap();
    let place = temp_place::TempPlace::new("refgone-rim-moved");
    std::fs::create_dir_all(&place).unwrap();
    let path = place.join("case3.solid");
    d.save(&path).unwrap();
    let mut d = Document::open(&path).unwrap();
    Edit::Dimension(16, 150.).apply(&mut d, "Sketch 1").unwrap();
    let h = history(&d);
    let b = built(&d);
    assert_eq!(b.failing.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["Fillet 1"], "{b:?}");
    let (c, s, e) = rim_arc(&d, &h);
    assert!((c[0] - 150.).abs() < 1e-6 && c[1].abs() < 1e-6, "{c:?}");
    for (p, p0) in [(s, hs), (e, he)] {
        assert!(((p[0] - c[0]).hypot(p[1] - c[1]) - 12.).abs() < 1e-6, "{p:?}");
        assert!((angle(c, p) - angle(hc, p0)).abs() < 1e-6, "{p:?} from {p0:?}");
    }
    let g = solved(&d, &h, by_name(&d, "Sketch 4"));
    for (curve, x) in [(4, 60.), (5, 90.)] {
        let Curve::Arc { center, .. } = crv(&g, curve) else { panic!() };
        let p = pt(&g, center);
        assert!((p[0] - x).abs() < 1e-6 && p[1].abs() < 1e-6, "slot end {curve} at {p:?}");
    }
    let slot = 30. * 10. + std::f64::consts::PI * 25.;
    let (r, dist) = (3.5_f64, 3.0_f64);
    let segment = r * r * (dist / r).acos() - dist * (r * r - dist * dist).sqrt();
    let by_hand = 6. * (slot - segment);
    let cut = h.rows[&by_name(&d, "Cut 1")].mesh.as_ref().unwrap().volume;
    let stock = h.rows[&by_name(&d, "Hole 2")].mesh.as_ref().unwrap().volume;
    assert!((stock - cut - by_hand).abs() < 1e-6 * stock, "Cut 1 took {}, by hand {by_hand}", stock - cut);
}

/// The designer's third case: Diameter 2, the web's end at the small boss, from 24 to 26. The
/// boss's rim on the web's top, an arc between the web's two side lines, becomes a whole
/// circle. Sketch 4's reference to it is found; its construction arc keeps its extent on the
/// circle; the slot of Sketch 4 is cut where it was, by a hand figure.
#[test]
fn case_3_the_rim_that_became_whole_is_found_and_the_slot_is_cut_by_the_hand_figure() {
    let saved = open("link.solid");
    let (c0, s0, e0) = rim_arc(&saved, &history(&saved));
    // Where the sketch last held the arc: its stored points (written when Sketch 4 was last
    // edited, before the boss was moved to the web's end; a build does not write them).
    let held = geometry(&saved, by_name(&saved, "Sketch 4"));
    let (hc, hs, he) = (pt(&held, 4), pt(&held, 5), pt(&held, 6));
    let mut d = open("link.solid");
    Edit::Dimension(4, 26.).apply(&mut d, "Sketch 1").unwrap();
    let h = history(&d);
    let b = built(&d);
    // Fillet 1's 3 mm rounds do not fit the 1 mm of web left beside the boss: the kernel's
    // own refusal, by name. Nothing else fails.
    assert_eq!(b.failing.len(), 1, "{b:?}");
    assert_eq!(b.failing[0].0, "Fillet 1");
    assert!(b.failing[0].1.contains("is 1 mm wide beside this edge"), "{b:?}");
    // The arc: the rim's centre (the web's end, 140 mm along) and radius (the boss, 24 mm);
    // its ends where the sketch last held them about its own centre, put onto the rim.
    let (c, s, e) = rim_arc(&d, &h);
    assert!((c[0] - 140.).abs() < 1e-6 && c[1].abs() < 1e-6, "{c:?}");
    for (p, p0) in [(s, hs), (e, he)] {
        assert!(((p[0] - c[0]).hypot(p[1] - c[1]) - 12.).abs() < 1e-6, "{p:?}");
        assert!((angle(c, p) - angle(hc, p0)).abs() < 1e-6, "{p:?} from {p0:?}");
    }
    // A second build and a save and reopen put them in the same place: nothing creeps.
    assert_eq!(rim_arc(&d, &history(&d)), (c, s, e));
    let place = temp_place::TempPlace::new("refgone-rim");
    std::fs::create_dir_all(&place).unwrap();
    let path = place.join("case3.solid");
    d.save(&path).unwrap();
    let reopened = Document::open(&path).unwrap();
    assert_eq!(rim_arc(&reopened, &history(&reopened)), (c, s, e));
    let reopened_twice = { let p2 = place.join("again.solid"); let mut r = Document::open(&path).unwrap(); r.save(&p2).unwrap(); Document::open(&p2).unwrap() };
    assert_eq!(rim_arc(&reopened_twice, &history(&reopened_twice)), (c, s, e));
    // Sketch 4's outline, the slot: two half circles of 5 mm about the points 15 mm either side
    // of the middle of the line from the origin to the rim's centre, 70 mm along.
    let s4 = by_name(&d, "Sketch 4");
    let g = solved(&d, &h, s4);
    for (curve, x) in [(4, 55.), (5, 85.)] {
        let Curve::Arc { center, .. } = crv(&g, curve) else { panic!() };
        let p = pt(&g, center);
        assert!((p[0] - x).abs() < 1e-6 && p[1].abs() < 1e-6, "slot end {curve} at {p:?}");
    }
    // Cut 1 against its stock (Hole 2): the slot through the web, 6 mm thick, less what Hole 3
    // (7 mm, through the web at 70 mm along and 8 mm aside) took already, which is the segment
    // of Hole 3 over the slot's straight side 5 mm aside.
    let slot = 30. * 10. + std::f64::consts::PI * 25.;
    let (r, dist) = (3.5_f64, 3.0_f64);
    let segment = r * r * (dist / r).acos() - dist * (r * r - dist * dist).sqrt();
    let by_hand = 6. * (slot - segment);
    let cut = h.rows[&by_name(&d, "Cut 1")].mesh.as_ref().unwrap().volume;
    let stock = h.rows[&by_name(&d, "Hole 2")].mesh.as_ref().unwrap().volume;
    assert!((stock - cut - by_hand).abs() < 1e-6 * stock, "Cut 1 took {}, by hand {by_hand}", stock - cut);
    // There and back: the web's end made 24 again, the rim is cut again by the web's sides,
    // and the arc's ends are at its corners again, as saved.
    let mut back = open("link.solid");
    Edit::DimensionThere(4, 26., 24.).apply(&mut back, "Sketch 1").unwrap();
    assert!(built(&back).failing.is_empty());
    let (cb, sb, eb) = rim_arc(&back, &history(&back));
    for (p, q) in [(cb, c0), (sb, s0), (eb, e0)] {
        assert!((p[0] - q[0]).hypot(p[1] - q[1]) < 1e-6, "{p:?} as saved {q:?}");
    }
}

/// A Fillet whose pick on the boss's rim stores the web's two sides as its ends (a Fillet's own
/// pick of a rim in one piece stores none; this one is named as Sketch 4 names the rim): with
/// the web's end made larger, the rim is whole and the Fillet rounds all of it, the same as
/// the rim picked on the changed part.
#[test]
fn case_3_a_fillet_on_the_rim_rounds_the_whole_rim() {
    // Fillet 1 at 0.5 mm, which fits the 1 mm of web beside the boss, with each of its picks
    // named as the stock names them now (the rim's pick then stores its two ends).
    fn repicked(mut d: Document) -> Document {
        let f = by_name(&d, "Fillet 1");
        assert!(d.set_fillet(f, 0.5));
        let stock = stock_mesh(&d, d.inputs_of(f)[0].id);
        let names = d.item(f).unwrap().pick_names.iter().map(|n| {
            let n = n.as_ref()?;
            let NamedEdge::Found(i) = stock.named_edge(n, "Fillet 1") else { panic!("{} not found", n.description) };
            stock.edge_name(i)
        }).collect();
        d.set_pick_names(f, names);
        d
    }
    let mut picked = repicked(open("link.solid"));
    let f = by_name(&picked, "Fillet 1");
    let rim = picked.item(by_name(&picked, "Sketch 4")).unwrap().pick_names[2].clone().unwrap();
    let mut names = picked.item(f).unwrap().pick_names.clone();
    names[1] = Some(rim.clone());
    picked.set_pick_names(f, names);
    assert!(built(&picked).failing.is_empty(), "{:?}", built(&picked));
    assert_eq!(rim.description, "edge at Extrude 1 top / Extrude 3 Circle 1");
    assert_eq!(rim.ends.len(), 2, "the rim's pick stores the web's two sides: {rim:?}");
    let mut d = picked;
    Edit::Dimension(4, 26.).apply(&mut d, "Sketch 1").unwrap();
    let b = built(&d);
    assert!(b.failing.is_empty(), "{b:?}");
    let f = by_name(&d, "Fillet 1");
    let stock = stock_mesh(&d, d.inputs_of(f)[0].id);
    let NamedEdge::Found(i) = stock.named_edge(&rim, "Fillet 1") else { panic!("the rim is not found") };
    assert!(stock.is_whole_rim(i));
    // The oracle: the same part with the rim picked on it as it is now (a whole circle).
    let mut today = open("link.solid");
    Edit::Dimension(4, 26.).apply(&mut today, "Sketch 1").unwrap();
    let today = repicked(today);
    let oracle = built(&today);
    assert!(oracle.failing.is_empty(), "{oracle:?}");
    assert!((b.volumes[0] - oracle.volumes[0]).abs() < 1e-6 * oracle.volumes[0], "{b:?} {oracle:?}");
}

fn edge_where(mesh: &solid_engine::Mesh, pred: impl Fn(&PickName) -> bool) -> Option<([f64; 3], PickName, usize)> {
    (0..mesh.edge_info.len()).filter_map(|i| { let n = mesh.edge_name(i)?; pred(&n).then_some((mesh.edge_info[i].middle, n, i)) }).next()
}

/// A closed rim between a plane and a torus: a cylinder whose top rim is filleted, its top
/// cut down through the fillet (the cut's flat face meets the fillet's torus in a circle, at
/// an angle), then a slot across that cuts the circle into two arcs; a Chamfer on one of them.
/// The slot moved off the part: the circle is whole, between a plane and a torus, and the
/// Chamfer is refused; nothing is chamfered.
#[test]
fn a_closed_rim_between_a_plane_and_a_torus_is_refused() {
    let mut d = Document::new();
    let cyl = d.add(ShapeKind::Cylinder);
    d.set_shape(cyl, Shape::Cylinder { radius: 20., height: 20. });
    d.set_position(cyl, [0.; 3]);
    let m = stock_mesh(&d, cyl);
    let (at, name, _) = edge_where(&m, |n| n.description.contains("top")).expect("the top rim");
    let fillet = d.fillet(cyl, 3., vec![at]).unwrap();
    d.set_pick_names(fillet, vec![Some(name)]);
    let lid = d.add(ShapeKind::Box);
    d.set_shape(lid, Shape::Box { width: 60., height: 10., depth: 60. });
    d.set_position(lid, [0., 14., 0.]);
    let lowered = d.combine(CombineMode::Cut, &[fillet, lid]).unwrap();
    let slot = d.add(ShapeKind::Box);
    d.set_shape(slot, Shape::Box { width: 60., height: 4., depth: 4. });
    d.set_position(slot, [0., 9., 0.]);
    let cut = d.combine(CombineMode::Cut, &[lowered, slot]).unwrap();
    let m = stock_mesh(&d, cut);
    let torus_rim = |n: &PickName| n.faces.len() == 2 && n.faces.iter().any(|f| f.role == "blend") && n.faces.iter().any(|f| f.item == lid) && n.ends.len() == 2;
    let (at, name, i) = edge_where(&m, torus_rim).unwrap_or_else(|| panic!("no arc between the cut's face and the blend: {:?}",
        (0..m.edge_info.len()).filter_map(|i| m.edge_name(i).map(|n| (n.description, n.ends.len(), m.edge_info[i].middle))).collect::<Vec<_>>()));
    assert!(!m.is_whole_rim(i));
    let chamfer = d.chamfer(cut, 0.5, vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name.clone())]);
    assert!(built(&d).failing.is_empty(), "{:?}", built(&d));
    d.set_position(slot, [0., 9., 100.]);
    let h = history(&d);
    let stock = h.rows[&cut].mesh.clone().unwrap();
    let whole = (0..stock.edge_info.len()).find(|&i| stock.edge_name(i).is_some_and(|n| n.faces == name.faces)).expect("the circle");
    assert!(!stock.is_whole_rim(whole), "a plane and a torus");
    let row = &h.rows[&chamfer];
    // The words name the edge as the build describes it today.
    let why = reason_of("the torus: Chamfer 1's failure", row).unwrap_or("");
    assert!(why.starts_with("Chamfer 1: edge at Fillet 1 blend / ") && why.ends_with(" has changed its ends. The saved pick needs a replacement."), "{why}");
    let passed = row.mesh.as_ref().unwrap();
    assert!((passed.volume - stock.volume).abs() < 1e-9 * stock.volume);
}

/// The two rims of a cross hole through a round shaft: closed curves between two cylinders,
/// never the whole of a curve where a plane meets a round face, so N-142 never finds one in
/// place of a piece. (A pick cannot store a name for either: the two rims are alike, so the
/// body offers none, and a keyway's walls are not kept as the ends of the upper rim's pieces;
/// the refusal with a keyway could not be built as a stored reference.)
#[test]
fn a_cross_hole_rim_is_not_a_whole_rim() {
    let mut d = Document::new();
    let shaft = d.add(ShapeKind::Cylinder);
    d.set_shape(shaft, Shape::Cylinder { radius: 10., height: 100. });
    d.set_rotation(shaft, [0., 0., 90.]);
    d.set_position(shaft, [0.; 3]);
    let hole = d.add(ShapeKind::Cylinder);
    d.set_shape(hole, Shape::Cylinder { radius: 3., height: 40. });
    d.set_position(hole, [0.; 3]);
    let drilled = d.combine(CombineMode::Cut, &[shaft, hole]).unwrap();
    let m = stock_mesh(&d, drilled);
    let rim = |n: &PickName| n.faces.iter().any(|f| f.item == hole) && n.faces.iter().any(|f| f.item == shaft);
    let rims: Vec<_> = (0..m.edge_info.len()).filter(|&i| m.edge_names[i].as_ref().is_some_and(rim)).collect();
    assert_eq!(rims.len(), 3, "the lower rim, and the upper in two pieces at the seam");
    assert!(rims.iter().all(|&i| !m.is_whole_rim(i) && m.edge_name(i).is_none()));
    // The shaft's own end rims, between a plane and a cylinder, are.
    let ends: Vec<_> = (0..m.edge_info.len()).filter(|&i| m.edge_name(i).is_some_and(|n| n.faces.iter().all(|f| f.item == shaft))).collect();
    assert_eq!(ends.len(), 2);
    assert!(ends.iter().all(|&i| m.is_whole_rim(i)));
}

// ---------------------------------------------------------------- a length changed (by-hand 12, N-158)

fn open_at(path: &str) -> Document {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-06").join(path);
    Document::open(&file).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The bracket's slot (Sketch 4: an 11 mm line between two 9 mm arcs) cut through the 8 mm
/// upright, and Fillet 1's 3 mm round on an inside corner of the given length, by hand.
fn bracket_slot() -> f64 { 8. * (11. * 9. + std::f64::consts::PI * 4.5 * 4.5) }
fn bracket_round(length: f64) -> f64 { 9. * (1. - std::f64::consts::PI / 4.) * length }

/// The bracket's volume without its slot and its round (Cut 1 and Fillet 1 switched off).
fn bracket_bare(d: &mut Document) -> f64 {
    let (fillet, cut) = (by_name(d, "Fillet 1"), by_name(d, "Cut 1"));
    assert!(d.set_suppressed(fillet, true) && d.set_suppressed(cut, true));
    let bare = built(d);
    assert!(bare.failing.is_empty(), "{bare:?}");
    assert!(d.set_suppressed(fillet, false) && d.set_suppressed(cut, false));
    bare.volumes[0]
}

/// The slot's six points (Sketch 4's points 1 to 6) as a sketch holds them.
fn slot_points(g: &solid_engine::SketchGeometry) -> Vec<[f64; 2]> { (1..=6).map(|p| pt(g, p)).collect() }

/// By-hand session 12's bracket (the morning's, by-hand 11): Sketch 1, Length 1 from 50 to 60.
/// The upright moves 10 mm out; the two gussets (Sketch 2, its first point fixed, mirrored)
/// stay, and stand on the base 10 mm short of it. The inside corner between base and upright
/// is one edge now, from Extrude 1's one cap to the other. Sketch 4 (on the upright, its slot
/// 22 mm above that corner) and Fillet 1 hold the middle piece of the corner, named by its two
/// faces (the sides along Line 4 and Line 5, neighbours in Extrude 1's profile) and by the
/// gussets' faces at its ends, still made and at no end of it. On main and under N-151 the ends
/// spoke against it ("is gone"; "has changed its ends"). By N-158 the one edge between two
/// neighbouring faces of one feature, from that feature's boundary to its boundary, is all
/// they have in common: every row builds, the slot is where it was, and Fillet 1 rounds the
/// whole corner, 100 mm (by hand). Back to 50, as saved.
#[test]
fn bracket_length_1_to_60_rounds_the_whole_corner_the_gussets_left() {
    let mut d = open_at("by-hand-11/parts/bracket.solid");
    let (sketch1, sketch4) = (by_name(&d, "Sketch 1"), by_name(&d, "Sketch 4"));
    let saved = slot_points(&d.sketch_geometry(sketch4).unwrap());
    // As made: every row builds; the round is on the 68 mm between the gussets (by hand).
    let made = built(&d);
    assert!(made.failing.is_empty(), "{made:?}");
    assert!((made.volumes[0] - 96115.921).abs() < 5e-4, "{}", made.volumes[0]);
    let bare_50 = bracket_bare(&mut d);
    let by_hand = bare_50 - bracket_slot() + bracket_round(68.);
    assert!((made.volumes[0] - by_hand).abs() < 0.01, "{} by hand {by_hand}", made.volumes[0]);
    let g = solved(&d, &history(&d), sketch4);
    let (line_50, slot_50) = ([pt(&g, 9), pt(&g, 10)], slot_points(&g));
    // Length 1 to 60.
    d.sketch_set_dimension(sketch1, 7, 60.).unwrap();
    let b = built(&d);
    assert!(b.failing.is_empty(), "{b:?}");
    // The base 10 mm longer under the same section: 10 x 10 x 100 more, by hand.
    let bare_60 = bracket_bare(&mut d);
    assert!((bare_60 - (bare_50 + 10. * 10. * 100.)).abs() < 0.01, "{bare_60} from {bare_50}");
    let by_hand = bare_60 - bracket_slot() + bracket_round(100.);
    assert!((b.volumes[0] - by_hand).abs() < 0.01, "{} by hand {by_hand} (106177.726)", b.volumes[0]);
    assert!((b.volumes[0] - 106177.726).abs() < 0.01, "{}", b.volumes[0]);
    // The slot where it was: the solved sketch's numbers at 50 and at 60 are the same, 22 mm
    // above the corner as projected, which now runs the whole 100 mm. (The file's stored numbers
    // are 2 mm lower, at 50 as at 60: its projected corner was stored at y 8 and x 24, where the
    // build finds it at y 10 and x 34; not this rule, reported.)
    let g = solved(&d, &history(&d), sketch4);
    let (line_60, slot_60) = ([pt(&g, 9), pt(&g, 10)], slot_points(&g));
    eprintln!("bracket: the corner as Sketch 4 projects it, at 50 {line_50:?}, at 60 {line_60:?}; slot {slot_60:?}, saved {saved:?}");
    assert_eq!(line_50, [[34., 10.], [-34., 10.]]);
    assert_eq!(line_60, [[50., 10.], [-50., 10.]]);
    for (a, (b, c)) in slot_50.iter().zip(slot_60.iter().zip(&saved)) {
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9, "{slot_50:?} {slot_60:?}");
        assert!((b[0] - c[0]).abs() < 1e-9 && (b[1] - c[1] - 2.).abs() < 1e-9, "{slot_60:?} {saved:?}");
    }
    // The file the designer saved after the edit builds the same.
    let after = built(&open_at("by-hand-12/parts/o-bracket-60-gone.solid"));
    assert!(after.failing.is_empty(), "{after:?}");
    assert!((after.volumes[0] - b.volumes[0]).abs() < 1e-6, "{after:?}");
    // Back to 50: every row builds, as saved.
    d.sketch_set_dimension(sketch1, 7, 50.).unwrap();
    let back = built(&d);
    assert!(back.failing.is_empty(), "{back:?}");
    assert!((back.volumes[0] - 96115.921).abs() < 5e-4, "{}", back.volumes[0]);
}

/// One step to the side (N-158, 4a): a point of Sketch 4 Coincident with the end of the
/// projected corner (point 10, at a gusset), then Length 1 to 60. The corner is found whole,
/// its end is now at Extrude 1's cap, and the point goes with it. Reported as it is.
#[test]
fn bracket_a_point_on_the_end_of_the_projected_corner_goes_with_the_end() {
    let mut d = open_at("by-hand-11/parts/bracket.solid");
    let (sketch1, sketch4) = (by_name(&d, "Sketch 1"), by_name(&d, "Sketch 4"));
    let at = pt(&d.sketch_geometry(sketch4).unwrap(), 10);
    let p = d.sketch_add_point(sketch4, at, &[DrawRelation::Coincident(0, 10)]).unwrap();
    let made = built(&d);
    assert!(made.failing.is_empty(), "{made:?}");
    let g = solved(&d, &history(&d), sketch4);
    let (end_50, p_50) = (pt(&g, 10), pt(&g, p));
    d.sketch_set_dimension(sketch1, 7, 60.).unwrap();
    let b = built(&d);
    let h = history(&d);
    let g = solved(&d, &h, sketch4);
    let (end_60, p_60) = (pt(&g, 10), pt(&g, p));
    eprintln!("bracket 4a: end at 50 {end_50:?}, point {p_50:?}; at 60 end {end_60:?}, point {p_60:?}; failing {:?}; stored point {:?}",
        b.failing, pt(&d.sketch_geometry(sketch4).unwrap(), p));
    assert!(b.failing.is_empty(), "{b:?}");
    assert!((p_60[0] - end_60[0]).hypot(p_60[1] - end_60[1]) < 1e-6, "the point keeps to the end");
}

// ---------------------------------------------------------------- the row says it (N-162)

/// What the rows of one part's history say of their stored edges found with an end they were
/// picked at no longer at them (N-162), from every row's body the build made: a later row's
/// body carries the records of the rows before it, so each record once (as the build gathers
/// them, by its row and its stored name); then each row's said by the model's one function
/// (N-223), each edge's words after the row's name, as the status says them; sorted.
fn unheld_in(d: &Document, h: &HistoryBuild) -> Vec<String> {
    let mut records: Vec<solid_engine::UnheldEnd> = vec![];
    for row in h.rows.values() {
        for end in row.mesh.iter().flat_map(|m| &m.unheld_ends) {
            if !records.iter().any(|r| r.owner == end.owner && r.name == end.name) { records.push(end.clone()); }
        }
    }
    let mut owners: Vec<u64> = records.iter().map(|r| r.owner).collect();
    owners.sort();
    owners.dedup();
    let mut words: Vec<String> = vec![];
    for owner in owners {
        let mine: Vec<_> = records.iter().filter(|r| r.owner == owner).cloned().collect();
        let name = &d.item(owner).unwrap().name;
        let said = notice_of(&format!("refgone, {name}'s notice"), d, &mine);
        words.extend(said.sentences.into_iter().map(|w| format!("{name}: {w}")));
    }
    words.sort();
    words
}

fn open_07(file: &str) -> Document { open_at(&format!("../2026-12-07/review-ag-2-parts/{file}")) }

/// The round of a 2 mm Fillet on a square edge, per mm of its length, by hand.
const ROUND_2: f64 = 4. - std::f64::consts::PI;

const BRACKET_FILLET: &str = "Fillet 1: The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; it is rounded from end to end, 100 mm";
const BRACKET_SKETCH: &str = "Sketch 4: The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; the edge is 100 mm now";

/// N-162, by cell: a stored edge found with an end it was picked at no longer at it says so
/// on its row (the end named, the length now), for as long as it is so and until it is picked
/// again; a piece still between its stored ends and an edge picked whole say nothing. Each
/// cell: the document, what its rows say, its volume against the hand figure.
#[test]
fn an_edge_found_past_where_it_was_picked_says_so_on_its_row() {
    let bracket_at = |length: f64| {
        let mut d = open_at("by-hand-11/parts/bracket.solid");
        d.sketch_set_dimension(by_name(&d, "Sketch 1"), 7, length).unwrap();
        d
    };
    let hole_deleted = || {
        let mut b = block(&[LEFT]);
        let cut1 = b.d.inputs_of(b.cut2)[0].id;
        b.d.delete_unasked(&[cut1], &Default::default()).unwrap();
        b
    };
    let (g1, g1_box) = ("Fillet 1: The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to end, 44 mm",
        "Fillet 1: The edge Box 1 edge (front / top) no longer ends at the wall of Cylinder 1 where it was picked; it is rounded from end to end, 44 mm");
    // N-180 (2): a face no longer made is said in the second kind's words, which claim only that.
    let gone = "Fillet 1: The edge Extrude 1 edge (Line 1 / end) ended at Cylinder 1 (removed) where it was picked, and that face is gone; it is rounded from end to end, 100 mm now";
    let h1 = "Sketch 4: The edge at Extrude 1 top / Extrude 3 Circle 1 ended at the side of Extrude 1 along a curve no longer in its sketch where it was picked, and that face is gone; the edge is 39.931 mm now";
    // N-294: the link's Sketch 2 and Sketch 3 stand on free planes, and since `refsay1`'s stage
    // 2 they say what Sketch 4, on a face, says of the same curve drawn again.
    let (h1_s2, h1_s3) = ("Sketch 2: The edge Extrude 1 edge (Arc 1 / top) ended at the side of Extrude 1 along a curve no longer in its sketch where it was picked, and that face is gone; the edge is 83.189 mm now",
        "Sketch 3: The edge Extrude 1 edge (Arc 2 / top) ended at the side of Extrude 1 along a curve no longer in its sketch where it was picked, and that face is gone; the edge is 35.467 mm now");
    // (cell, document, what its rows say, its volume, by hand)
    let cells: Vec<(&str, Document, Vec<&str>, f64)> = vec![
        ("the bracket as made (Length 1 50)", bracket_at(50.), vec![], 96115.921),
        ("the bracket, Length 1 60", bracket_at(60.), vec![BRACKET_FILLET, BRACKET_SKETCH], 106177.726),
        ("G2: the bracket's hole from the corner's end, at 50", open_07("b0-bracket-circle-50.solid"), vec![], 96115.921 - std::f64::consts::PI * 9. * 8.),
        ("G2: the same at 60", open_07("b1-bracket-circle-60.solid"), vec![BRACKET_FILLET, BRACKET_SKETCH], 106177.726 - std::f64::consts::PI * 9. * 8.),
        ("G1: the block's left line dragged to x 6", open_07("s1-h0-left-line-dragged-to-6.solid"), vec![g1], 44. * 40. * 20. - 500. - 44. * ROUND_2),
        ("G1: the Box form", open_07("p1-1-block-left-end-past-hole.solid"), vec![g1_box], 35200. - 44. * ROUND_2),
        ("the hole deleted", hole_deleted().d, vec![gone], 80000. - 500. - 100. * ROUND_2),
        ("a piece still a piece", block(&[LEFT]).d, vec![], f64::NAN),
        // H1 (N-180): the link's Sketch 1, curve 5 (the line at the end of the rim Sketch 4
        // holds) deleted and drawn again on its own ends: the part as saved, to the last digit.
        // The curve drawn again is a new curve to the part until `redraw1`, so the end's face
        // is no longer made, and that is all the row says; the length as before.
        ("H1: the link, Sketch 1's curve 5 drawn again", link_curve_5_redrawn(), vec![h1_s2, h1_s3, h1], 58163.4913),
        ("an edge picked whole", block(&[[0., -20., 0.]]).d, vec![], 80000. - 500. - std::f64::consts::PI * 25. * 20. / 2. - 100. * ROUND_2),
    ];
    let mut differ = vec![];
    for (cell, d, says, by_hand) in &cells {
        let b = built(d);
        assert!(b.failing.is_empty(), "{cell}: {b:?}");
        if b.says != *says { differ.push(format!("{cell}:\n  says     {:?}\n  expected {says:?}", b.says)); }
        assert!(by_hand.is_nan() || (b.volumes[0] - by_hand).abs() < 1e-3, "{cell}: {} by hand {by_hand}", b.volumes[0]);
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

/// The link (by-hand 10) with Sketch 1's curve 5 deleted and drawn again, as the table's
/// "curve 5 redrawn" would (review AG's H1).
fn link_curve_5_redrawn() -> Document {
    let mut d = open("link.solid");
    let s = by_name(&d, "Sketch 1");
    redraw(&mut d, s, 5, false).unwrap();
    d
}

/// Until the edge is picked again (N-162): the hole deleted, the edge picked again on the body
/// before the Fillet. It says nothing, and the volume is the same.
#[test]
fn an_edge_picked_again_says_nothing() {
    let mut b = block(&[LEFT]);
    let cut1 = b.d.inputs_of(b.cut2)[0].id;
    b.d.delete_unasked(&[cut1], &Default::default()).unwrap();
    let before = built(&b.d);
    assert_eq!(before.says.len(), 1, "{before:?}");
    let input = b.d.inputs_of(b.fillet)[0].id;
    let stock = stock_mesh(&b.d, input);
    let name = stock.edge_name(stock.edge_at(LEFT).unwrap() as usize);
    b.d.set_pick_names(b.fillet, vec![name]);
    let after = built(&b.d);
    assert_eq!(after.says, Vec::<String>::new());
    assert!((after.volumes[0] - before.volumes[0]).abs() < 1e-6, "{after:?} {before:?}");
}

// Review AG's fourth read (N-176): its probes, as tests.

/// The name of the edge at `p` on `body`'s built mesh, as a pick stores it.
fn name_at(d: &Document, body: ItemId, p: [f64; 3]) -> PickName {
    let m = history(d).rows[&body].mesh.clone().unwrap();
    let e = m.edge_at(p).unwrap_or_else(|| panic!("no edge at {p:?}"));
    m.edge_name(e as usize).unwrap_or_else(|| panic!("no name at {p:?}"))
}

/// F2 (N-176, 1): a web 100 x 20 x 10 and a boss r15, 20 high, made one; a 1 mm Fillet on the
/// left arc of the boss's rim on the web's top, its ends on the web's two sides. The web made
/// 40 wide: the rim is the whole circle and the Fillet rounds all of it, 21.892 mm to 94.248
/// mm. The ends' faces are still made and no longer at the edge, so it is said, though the web
/// is the feature of one of the edge's own two faces.
#[test]
fn ag4_rim_of_a_boss_on_a_web() {
    use std::f64::consts::PI;
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 20.] }).unwrap();
    let e1 = d.extrude(s1, 10.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    d.sketch_add(s2, Outline::Circle { center: [0., 0.], radius: 15. }).unwrap();
    let e2 = d.extrude(s2, 20.).unwrap();
    let u = d.combine(CombineMode::Union, &[e1, e2]).unwrap();
    let at = [-15., 0., 10.];
    let n = name_at(&d, u, at);
    assert_eq!(n.ends.iter().map(|e| e.iter().map(|f| (f.item == e1, f.curve)).collect::<Vec<_>>()).collect::<Vec<_>>(),
        [[(true, Some(1))], [(true, Some(3))]], "its ends on the web's two sides: {n:?}");
    let f = d.fillet(u, 1., vec![at]).unwrap();
    d.set_pick_names(f, vec![Some(n)]);
    // By hand: the round's section (1 - pi/4) r^2, its centroid (10 - 3 pi) / (12 - 3 pi) r off
    // the wall, swept about the boss's axis (Pappus); on the arc, swept where |y| < 10, by
    // Simpson's rule in r = 16 - sin t.
    let section = 1. - PI / 4.;
    let off = (10. - 3. * PI) / (12. - 3. * PI);
    let arc_round = {
        let g = |t: f64| { let r = 16. - t.sin(); (1. - t.cos()) * 2. * (10. / r).asin() * r * t.cos() };
        let (n, h) = (2000, PI / 2. / 2000.);
        (0..=n).map(|k| g(k as f64 * h) * if k == 0 || k == n { 1. } else if k % 2 == 1 { 4. } else { 2. }).sum::<f64>() * h / 3.
    };
    let web_20 = 20000. + PI * 225. * 20. - 10. * 2. * (10. * 125f64.sqrt() + 225. * (2f64 / 3.).asin());
    let w0 = built(&d);
    assert_eq!(w0.says, Vec::<String>::new());
    assert!((w0.volumes[0] - (web_20 + arc_round)).abs() < 1e-3, "{} by hand {}", w0.volumes[0], web_20 + arc_round);
    let g = d.sketch_geometry(s1).unwrap();
    for (id, at) in g.points.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>() {
        d.sketch_move_point(s1, id, [at[0], if at[1] > 0. { 20. } else { -20. }]).unwrap();
    }
    let w1 = built(&d);
    assert_eq!(w1.says, ["Fillet 1: The edge at Extrude 1 end / Extrude 2 Circle 1 no longer ends at the side of Extrude 1 along Line 1 and the side of Extrude 1 along Line 3 where it was picked; it is rounded from end to end, 94.248 mm"]);
    let by_hand = 40000. + PI * 225. * 10. + section * 2. * PI * (15. + off);
    assert!((w1.volumes[0] - by_hand).abs() < 1e-3, "{} by hand {by_hand}", w1.volumes[0]);
}

/// F3, a known limit (N-176, 4), recorded: a boss's rim cut by a pattern's copy of the same
/// boss is stored with no ends, since a copy's faces carry its source's item; the copy moved
/// off, the rim is whole and the Fillet rounds all of it without a word.
#[test]
fn ag4_rim_cut_by_a_pattern_copy_of_its_own_boss() {
    use solid_model::{Axis, PatternKind};
    use std::f64::consts::PI;
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 5.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    d.sketch_add(s2, Outline::Circle { center: [-20., 0.], radius: 5. }).unwrap();
    let e2 = d.extrude(s2, 15.).unwrap();
    let p = d.pattern(e2, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let u = d.combine(CombineMode::Union, &[e1, p]).unwrap();
    let at = [-25., 0., 5.];
    let n = name_at(&d, u, at);
    assert!(n.ends.is_empty(), "stored with no ends: {n:?}");
    let f = d.fillet(u, 0.5, vec![at]).unwrap();
    d.set_pick_names(f, vec![Some(n)]);
    let cut = built(&d);
    assert_eq!(cut.says, Vec::<String>::new());
    // The two bosses' lens: 2 r^2 acos(d / 2r) - (d / 2) sqrt(4 r^2 - d^2).
    let lens = 50. * 0.8f64.acos() - 4. * 36f64.sqrt();
    let bare = 20000. + 10. * (2. * PI * 25. - lens);
    assert!(cut.volumes[0] > bare && cut.volumes[0] - bare < 1.7, "the arc rounded: {} over {bare}", cut.volumes[0]);
    assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 2 }));
    let whole = built(&d);
    assert_eq!(whole.says, Vec::<String>::new(), "the known limit: nothing is said");
    let by_hand = 20000. + 2. * PI * 25. * 10. + (1. - PI / 4.) * 0.25 * 2. * PI * (5. + 0.5 * (10. - 3. * PI) / (12. - 3. * PI));
    assert!((whole.volumes[0] - by_hand).abs() < 1e-3, "the whole rim rounded: {} by hand {by_hand}", whole.volumes[0]);
}

/// Review AG's fourth read, item 2 (i): an edge whose end is on a Fillet's or a Chamfer's face
/// is stored with no ends (a blend's face is not an end), so with that row deleted the edge
/// runs its whole length, by "an edge picked whole says nothing".
#[test]
fn ag4_end_on_a_fillet_face_then_the_fillet_deleted() {
    for chamfer in [false, true] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
        let e = d.extrude(s, 20.).unwrap();
        let v = [-50., -20., 10.];
        let nv = name_at(&d, e, v);
        let f1 = if chamfer { d.chamfer(e, 5., vec![v]).unwrap() } else { d.fillet(e, 5., vec![v]).unwrap() };
        d.set_pick_names(f1, vec![Some(nv)]);
        let at = [0., -20., 20.];
        let n = name_at(&d, f1, at);
        assert!(n.ends.is_empty(), "{n:?}");
        let f2 = d.fillet(f1, 1., vec![at]).unwrap();
        d.set_pick_names(f2, vec![Some(n)]);
        assert_eq!(built(&d).says, Vec::<String>::new());
        d.delete_rows(&[f1], &HashSet::new()).unwrap();
        let b = built(&d);
        assert_eq!(b.says, Vec::<String>::new());
        let by_hand = 80000. - 100. * (1. - std::f64::consts::PI / 4.);
        assert!((b.volumes[0] - by_hand).abs() < 1e-3, "chamfer {chamfer}: {} by hand {by_hand}", b.volumes[0]);
    }
}

// Review AG's fifth read (N-180): its probe, as a test.

/// A block 100 x 40 x 20 (Sketch 1, Extrude 1), a Cut of r5 circles on its front line
/// (Sketch 2 at `circles`, Extrude 2 40 high), and a 1 mm Fillet on the piece of the top front
/// edge through `at`. The document, Sketch 2 and the Fillet.
fn two_circles(circles: &[[f64; 2]], at: [f64; 3]) -> (Document, ItemId, ItemId) {
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    for c in circles { d.sketch_add(s2, Outline::Circle { center: *c, radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    let n = name_at(&d, cut, at);
    let f = d.fillet(cut, 1., vec![at]).unwrap();
    d.set_pick_names(f, vec![Some(n)]);
    (d, s2, f)
}

/// The circle of `sketch` whose centre is at `x`.
fn circle_at(d: &Document, sketch: ItemId, x: f64) -> u32 {
    let g = geometry(d, sketch);
    g.curves.iter().find(|r| matches!(r.1, Curve::Circle { center, .. } if (pt(&g, center)[0] - x).abs() < 1e-9))
        .unwrap_or_else(|| panic!("no circle at x {x}")).0
}

/// F1 of review AG's fifth read (N-180, 1 and 2): two circles at x -20 and 20 cut the top front
/// edge into three pieces; the Fillet is on the left piece (25 mm, ending at circle A's wall).
/// Circle A deleted: the piece runs to circle B's wall, 65 mm, and the Fillet rounds all of it.
/// Circle A's wall is no longer made, so the row says the end face is gone, and the length
/// now. The mirror of it (the right piece, circle B deleted) says the same. The middle piece,
/// both its ends on circles, is refused as before (N-151). Each by the saved document.
#[test]
fn ag5_two_circles_one_deleted() {
    use std::f64::consts::PI;
    let place = temp_place::TempPlace::new("refgone-two-circles");
    std::fs::create_dir_all(&place).unwrap();
    let said = "Fillet 1: The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 65 mm now";
    // By hand: the block, half of the one hole left, and the round on 65 mm, swept square to
    // its end. The round's end meets the circle's wall, a curved face, which the square sweep
    // does not follow: that end differs from the figure by about 0.002 mm3, before and after.
    let by_hand = 80000. - PI * 25. / 2. * 20. - 65. * (1. - PI / 4.);
    const END: f64 = 0.005;
    for (cell, at, deleted) in [("the left piece, circle A deleted", [-40., -20., 20.], -20.), ("the right piece, circle B deleted", [40., -20., 20.], 20.)] {
        let (mut d, s2, _) = two_circles(&[[-20., -20.], [20., -20.]], at);
        let before = built(&d);
        assert!(before.failing.is_empty() && before.says.is_empty(), "{cell}, before: {before:?}");
        let round_25 = 80000. - 2. * PI * 25. / 2. * 20. - 25. * (1. - PI / 4.);
        assert!((before.volumes[0] - round_25).abs() < END, "{cell}, before: {} by hand {round_25}", before.volumes[0]);
        d.sketch_remove_curve(s2, circle_at(&d, s2, deleted)).unwrap();
        let path = place.join(format!("{deleted}.solid"));
        d.save(&path).unwrap();
        let b = built(&Document::open(&path).unwrap());
        assert!(b.failing.is_empty(), "{cell}: {b:?}");
        assert_eq!(b.says, [said], "{cell}");
        assert!((b.volumes[0] - by_hand).abs() < END, "{cell}: {} by hand {by_hand}", b.volumes[0]);
        assert!((b.volumes[0] - 79200.651).abs() < 1e-3, "{cell}: {} as review AG built it, 79200.651", b.volumes[0]);
        assert_eq!(built(&d), b, "{cell}: from memory as from the file");
    }
    let (mut d, s2, _) = two_circles(&[[-20., -20.], [20., -20.]], [0., -20., 20.]);
    d.sketch_remove_curve(s2, circle_at(&d, s2, -20.)).unwrap();
    let path = place.join("middle.solid");
    d.save(&path).unwrap();
    let b = built(&Document::open(&path).unwrap());
    assert_eq!(b.failing, [("Fillet 1".to_owned(), "Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.".to_owned())], "the middle piece");
    assert_eq!(b.says, Vec::<String>::new());
    let bare = 80000. - PI * 25. / 2. * 20.;
    assert!((b.volumes[0] - bare).abs() < 1e-3, "the middle piece: {} by hand {bare}", b.volumes[0]);
}

/// N-180 (5), H1 through the sketch's door: the link with Sketch 1's curve 5 drawn again,
/// Sketch 4 says its end face is gone. Replace Reference on its line with the same edge, as the
/// window does it (the sketch's own projected edges, the line's reference replaced inside the
/// sketch's edit): the reference is stored by the edge's own name as it is now, the rows say
/// nothing of it (Sketch 2 and Sketch 3, on free planes, still say theirs: N-294), and the part is the part as saved.
#[test]
fn h1_the_sketchs_door_keeps_the_rim_as_it_is_now() {
    let mut d = link_curve_5_redrawn();
    let before = built(&d);
    assert!(before.failing.is_empty(), "{before:?}");
    // N-294: Sketch 2 and Sketch 3, on free planes, say the same of their own edges; Sketch 4's
    // door leaves theirs as they are.
    assert_eq!(before.says.len(), 3, "{before:?}");
    let others: Vec<String> = before.says.iter().filter(|w| !w.starts_with("Sketch 4: ")).cloned().collect();
    assert!(others.iter().all(|w| w.starts_with("Sketch 2: ") || w.starts_with("Sketch 3: ")), "{before:?}");
    assert!(before.says[2].starts_with("Sketch 4: ") && before.says[2].contains("and that face is gone; the edge is 39.931 mm now"), "{before:?}");
    let s4 = by_name(&d, "Sketch 4");
    let e3 = by_name(&d, "Extrude 3");
    // The sketch's projection as the window asks for it on Edit Sketch.
    let sketch = {
        use solid_engine::Engine;
        let h = history(&d);
        MeshEngine::new().build(&d.drawing_plane_in_history(s4, &h.omitted).expect("Sketch 4's query")).expect("Sketch 4 builds")
    };
    assert!(sketch.exact, "the sketch's projection is exact");
    let catalogue = sketch.sketch_edges.as_ref().clone();
    let item = d.item(s4).unwrap();
    let solid_model::Kind::Sketch(sk) = &item.kind else { panic!("Sketch 4 is a sketch") };
    let (k, rim) = item.pick_names.iter().enumerate().skip(1).find_map(|(k, n)| n.as_ref()
        .filter(|n| n.faces.len() == 2 && n.faces.iter().any(|f| f.item == e3 && f.role == "side")).map(|n| (k, n.clone())))
        .expect("Sketch 4 holds the rim");
    assert!(!rim.ends.is_empty(), "the rim was stored with its ends: {rim:?}");
    let curve = sk.part_curves[k - 1].0;
    let edge = catalogue.iter().find(|e| e.unique && e.name.faces == rim.faces).expect("the rim among the sketch's edges");
    let pose = sketch.sketch_geometry.clone();
    let said = d.edit_on_part(s4, pose.as_deref(), |doc| doc.replace_part_edge(s4, curve, &[], edge, None, &catalogue)).unwrap();
    assert_eq!(said, "edge at Extrude 1 top / Extrude 3 Circle 1", "the window says \"Reference updated to\" it");
    let kept = d.item(s4).unwrap().pick_names[k].clone().unwrap();
    assert_eq!(kept.faces, rim.faces);
    assert_ne!(kept.ends, rim.ends, "stored as it is now");
    let after = built(&d);
    assert!(after.failing.is_empty(), "{after:?}");
    assert_eq!(after.says, others);
    assert!((after.volumes[0] - 58163.4913).abs() < 1e-4, "{}", after.volumes[0]);
}

/// Review AL, finding 2: a sentence about an edge starts with a fixed word, and a row's name in
/// it is the name as the person wrote it (the architect's ruling). F1's left piece, circle A
/// deleted, with the block's row named "stock" and the circles' row "Stock": two rows whose
/// names differ only in the case of the first letter. The notice names the edge's own row,
/// "stock", and the row it no longer ends at, "Stock"; before, the first letter was made a
/// capital and the edge was said to be the other row's. Then the block's row named "étau",
/// whose first letter is outside ASCII: it is kept as written. The status of Edges for a lost
/// edge, the other sentence that started with an edge's words, keeps the name the same way (the
/// middle piece, refused under N-151). Each asserts the whole sentence.
#[test]
fn a_rows_name_starts_no_sentence_and_is_said_as_written() {
    let gone = |owner: &str, cutter: &str| format!("Fillet 1: The edge {owner} edge (Line 1 / end) ended at the side of {cutter} along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 65 mm now");
    let mut faults = vec![];
    for (cell, block, circles) in [("stock and Stock", "stock", "Stock"), ("étau", "étau", "Extrude 2")] {
        let (mut d, s2, f) = two_circles(&[[-20., -20.], [20., -20.]], [-40., -20., 20.]);
        d.rename_row(by_name(&d, "Extrude 1"), block).unwrap();
        if circles != "Extrude 2" { d.rename_row(by_name(&d, "Extrude 2"), circles).unwrap(); }
        d.sketch_remove_curve(s2, circle_at(&d, s2, -20.)).unwrap();
        let name = d.finish_edges(f).unwrap().names[0].clone().unwrap();
        assert!(name.faces.iter().all(|face| face.item == by_name(&d, block)), "{cell}: the edge is the block's: {name:?}");
        let b = built(&d);
        assert!(b.failing.is_empty(), "{cell}: {b:?}");
        if b.says != [gone(block, circles)] { faults.push(format!("{cell}: says {:?}", b.says)); }
        assert!((b.volumes[0] - 79200.651).abs() < 1e-3, "{cell}: {}", b.volumes[0]);
    }
    // The lost edge's sentence in Edges: the middle piece, both its ends on circles, circle A
    // deleted, with the block named "stock" and the circles "Stock".
    let (mut d, s2, f) = two_circles(&[[-20., -20.], [20., -20.]], [0., -20., 20.]);
    d.rename_row(by_name(&d, "Extrude 1"), "stock").unwrap();
    d.rename_row(by_name(&d, "Extrude 2"), "Stock").unwrap();
    d.sketch_remove_curve(s2, circle_at(&d, s2, -20.)).unwrap();
    let edges = d.finish_edges(f).unwrap();
    let input = history(&d).rows[&edges.input].mesh.clone().unwrap();
    let found = input.stored_edges(&edges.points, &edges.names, edges.input_pose);
    let lost: Vec<String> = found.iter().zip(&edges.names).filter_map(|(f, n)| match f {
        solid_engine::StoredEdge::Lost(why) => Some(format!("{} {}", n.as_ref().unwrap().description, why.words())),
        _ => None,
    }).collect();
    assert_eq!(lost, ["stock edge (Line 1 / end) has changed its ends"]);
    let sentences: Vec<String> = found.iter().zip(edges.names.iter().zip(&edges.points)).filter_map(|(f, (n, p))| match f {
        solid_engine::StoredEdge::Lost(why) => Some(lost_sentence(&d, n.as_ref(), *p, &why.words())),
        _ => None,
    }).collect();
    let status = status_of("the stock: Edges", &edges, 1, &sentences);
    if status != "Fillet 1: 1 edge, 1 lost. The edge stock edge (Line 1 / end) has changed its ends; it stays as saved until another edge is added and Take Away Lost takes it out. Click an edge to add it, a lit edge to take it away; Return applies" {
        faults.push(format!("the lost edge in Edges: {status:?}"));
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Review AL's second read, finding 3, and the architect's ruling (N-214): no form of a
/// sentence is decided by reading the text of a description, which holds names a designer
/// chose. F1's left piece, circle A deleted, with the block's row and the circles' row named
/// "the edge" and "The edge", the other way round, "the edge beam" and "The edge beam", and
/// "edge at home" and "Edge at home": the notice names the block's row as written, and the
/// circles' row; Edges' status for a lost edge (the middle piece, refused under N-151) names
/// the block's row the same way. Before, a description that began "the edge " or "edge at "
/// was read as a point's or two rows' words, and the block "the edge" was said as the circles'
/// "The edge". Each asserts the whole sentence.
#[test]
fn a_row_named_the_edge_is_said_as_written_in_the_notice_and_in_edges() {
    let mut faults = vec![];
    for (block, circles) in [("the edge", "The edge"), ("The edge", "the edge"), ("the edge beam", "The edge beam"), ("edge at home", "Edge at home")] {
        // The notice: the left piece.
        let (mut d, s2, _) = two_circles(&[[-20., -20.], [20., -20.]], [-40., -20., 20.]);
        d.rename_row(by_name(&d, "Extrude 1"), block).unwrap();
        d.rename_row(by_name(&d, "Extrude 2"), circles).unwrap();
        d.sketch_remove_curve(s2, circle_at(&d, s2, -20.)).unwrap();
        let b = built(&d);
        let said = format!("Fillet 1: The edge {block} edge (Line 1 / end) ended at the side of {circles} along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 65 mm now");
        if b.says != [said.clone()] { faults.push(format!("{block:?}: the notice says {:?}, not {said:?}", b.says)); }
        if !b.failing.is_empty() || (b.volumes[0] - 79200.651).abs() > 1e-3 { faults.push(format!("{block:?}: {b:?}")); }
        // Edges' status for a lost edge: the middle piece.
        let (mut d, s2, f) = two_circles(&[[-20., -20.], [20., -20.]], [0., -20., 20.]);
        d.rename_row(by_name(&d, "Extrude 1"), block).unwrap();
        d.rename_row(by_name(&d, "Extrude 2"), circles).unwrap();
        d.sketch_remove_curve(s2, circle_at(&d, s2, -20.)).unwrap();
        let edges = d.finish_edges(f).unwrap();
        let input = history(&d).rows[&edges.input].mesh.clone().unwrap();
        let found = input.stored_edges(&edges.points, &edges.names, edges.input_pose);
        let lost: Vec<String> = found.iter().zip(edges.names.iter().zip(&edges.points)).filter_map(|(f, (n, p))| match f {
            solid_engine::StoredEdge::Lost(why) => Some(lost_sentence(&d, n.as_ref(), *p, &why.words())),
            _ => None,
        }).collect();
        let status = status_of("Edges", &edges, 1, &lost);
        let expected = format!("Fillet 1: 1 edge, 1 lost. The edge {block} edge (Line 1 / end) has changed its ends; it stays as saved until another edge is added and Take Away Lost takes it out. Click an edge to add it, a lit edge to take it away; Return applies");
        if status != expected { faults.push(format!("{block:?}: Edges says {status:?}, not {expected:?}")); }
        eprintln!("{block:?} and {circles:?}: {:?}; {status:?}", b.says);
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}


/// Review AL's seventh point: an end that two faces made, one of them no longer made and the
/// other still made. A block 100 x 40 x 20; a square tool turned to a diamond (its sides from
/// (-5, 0) to (0, 5), (5, 0), (0, -5) and back, Lines 1 to 4), extruded 80, turned 45 degrees
/// on X and set at (0, 10, -10): a groove across the top whose two faces along Lines 1 and 4
/// meet at the front edge's left piece's right end. A 1 mm Chamfer on that piece, named from
/// the build. Line 1 drawn again on its ends: its face is a new curve's, Line 4's still stands
/// at the end, and nothing is said. The tool then moved to (0, 16, -4): Line 4's face is still
/// made but stands elsewhere, so the end is of the first kind, though one of its two faces is
/// no longer made; with "gone" read when any face of the end is no longer made (the
/// reviewer's narrow change) it said "those faces are gone". Each cell the whole sentence and
/// the volume against the reviewer's hand figures (`hand.py`): before, the groove and the
/// Chamfer on the piece; moved, 80000 - 50 x 20 sqrt 2 - 50 (the groove's 50 mm2 section
/// along 20 sqrt 2, the Chamfer on all 100 mm).
#[test]
fn an_end_two_faces_made_with_one_still_made_is_of_the_first_kind() {
    let s2 = 2f64.sqrt();
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let stock = d.extrude(s, 20.).unwrap();
    let t = d.add_sketch(Plane::Xy);
    let sides = [[0., 5.], [5., 0.], [0., -5.], [-5., 0.]].map(|to| Segment::Line { to });
    let lines = d.sketch_add_path(t, [-5., 0.], &sides, &[]).unwrap();
    let tool = d.extrude(t, 80.).unwrap();
    d.set_rotation(tool, [45., 0., 0.]);
    d.set_position(tool, [0., 10., -10.]);
    let cut = d.combine(CombineMode::Cut, &[stock, tool]).unwrap();
    let name = name_at(&d, cut, LEFT);
    assert!(name.ends.iter().any(|end| end.iter().filter(|face| face.item == tool).count() == 2), "an end two faces made: {name:?}");
    let f = d.chamfer(cut, 1., vec![LEFT]).unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    let before = 80000. - (50. * s2 * 20. - 10f64.powi(3) / 12.) - 22.5 - 1. / (6. * s2);
    let mut faults = vec![];
    let mut cell = |label: &str, d: &Document, says: &[&str], by_hand: f64| {
        let b = built(d);
        if !b.failing.is_empty() || b.says != says { faults.push(format!("{label}: {b:?}")); }
        if (b.volumes[0] - by_hand).abs() > 1e-3 { faults.push(format!("{label}: {}, by hand {by_hand}", b.volumes[0])); }
    };
    cell("as made", &d, &[], before);
    redraw(&mut d, t, lines[0], false).unwrap();
    cell("Line 1 drawn again", &d, &[], before);
    d.set_position(tool, [0., 16., -4.]);
    cell("the tool moved", &d, &["Chamfer 1: The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along a curve no longer in its sketch and the side of Extrude 2 along Line 4 where it was picked; it is bevelled from end to end, 100 mm"],
        80000. - 50. * 20. * s2 - 50.);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Review AL's third read, finding 2, and the ruling (N-223), the model's one function: the
/// records of a row's stored picks found as one edge are one record, the faces the edge no
/// longer ends at and the gone faces each once, said once, and counted as one edge. The block
/// of F1 with circles at x -20 and 20 on the front line; the top front edge's pieces picked
/// (the reviewer's overlap: left, middle and right; or the two outer ones), in either order;
/// the right circle moved to (20, 0), inside the block, and the left deleted. Each pick has its
/// record, all on the one whole edge; together they say the edge no longer ends at the moved
/// circle's wall, then that the deleted circle's wall is gone, once each. `opposite`: a third
/// circle at (0, 20) on the back line, the outer pieces of the top front and back edges, both
/// front circles deleted and the back one moved to (0, 0): two edges, one of each kind. The
/// volume by hand: 80000 - 500 pi, less the 1 mm round, 1 - pi / 4 a mm, along each 100 mm.
#[test]
fn the_records_of_picks_found_as_one_edge_are_one_record_said_once() {
    use std::f64::consts::PI;
    let (l, m, r) = ([-40., -20., 20.], [0., -20., 20.], [40., -20., 20.]);
    let (bl, br) = ([-40., 20., 20.], [40., 20., 20.]);
    let front = "The edge Extrude 1 edge (Line 1 / end)";
    let elsewhere = |subject: &str, circle: u32| format!("{subject} no longer ends at the side of Extrude 2 along Circle {circle} where it was picked; it is rounded from end to end, 100 mm");
    let gone = format!("{front} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is rounded from end to end, 100 mm now");
    let mut faults = vec![];
    for (cell, picks, opposite) in [
        ("the overlap", vec![l, m, r], false), ("the overlap, reversed", vec![r, m, l], false),
        ("the outer two", vec![l, r], false), ("the outer two, reversed", vec![r, l], false),
        ("opposite", vec![br, bl, r, l], true),
    ] {
        let circles: &[[f64; 2]] = if opposite { &[[-20., -20.], [20., -20.], [0., 20.]] } else { &[[-20., -20.], [20., -20.]] };
        let (mut d, s2, _) = two_circles(circles, l);
        let cut = by_name(&d, "Cut 1");
        d.delete_rows(&[by_name(&d, "Fillet 1")], &HashSet::new()).unwrap();
        let names = picks.iter().map(|&p| Some(name_at(&d, cut, p))).collect();
        let f = d.fillet(cut, 1., picks.clone()).unwrap();
        d.set_pick_names(f, names);
        let centre = |d: &Document, at: [f64; 2]| {
            let g = geometry(d, s2);
            g.curves.iter().find_map(|r| match r.1 { Curve::Circle { center, .. } if pt(&g, center) == at => Some(center), _ => None }).unwrap()
        };
        if opposite {
            let back = centre(&d, [0., 20.]);
            for x in [-20., 20.] { d.sketch_remove_curve(s2, circle_at(&d, s2, x)).unwrap(); }
            d.sketch_move_point(s2, back, [0., 0.]).unwrap();
        } else {
            let right = centre(&d, [20., -20.]);
            d.sketch_move_point(s2, right, [20., 0.]).unwrap();
            d.sketch_remove_curve(s2, circle_at(&d, s2, -20.)).unwrap();
        }
        let h = history(&d);
        let mesh = h.rows[&f].mesh.clone().unwrap();
        let by_hand = 80000. - 500. * PI - if opposite { 200. } else { 100. } * (1. - PI / 4.);
        if (mesh.volume - by_hand).abs() > 1e-3 { faults.push(format!("{cell}: {}, by hand {by_hand}", mesh.volume)); }
        let records: Vec<_> = mesh.unheld_ends.iter().filter(|u| u.owner == f).cloned().collect();
        let edges: HashSet<_> = records.iter().map(|u| u.edge).collect();
        if records.len() != picks.len() || edges.len() != if opposite { 2 } else { 1 } || edges.contains(&None) {
            faults.push(format!("{cell}: {} records on edges {edges:?}", records.len()));
        }
        let words = notice_of(&format!("{cell}: the notice"), &d, &records);
        let (expected, counts) = if opposite {
            (vec![elsewhere("The edge Extrude 1 edge (Line 3 / end)", 3), gone.clone()], (1, 1))
        } else {
            (vec![elsewhere(front, 2), gone.clone()], (1, 0))
        };
        if words.sentences != expected || (words.elsewhere, words.gone) != counts {
            faults.push(format!("{cell}: {:?}, {} ending elsewhere, {} gone; not {expected:?}", words.sentences, words.elsewhere, words.gone));
        }
        eprintln!("{cell}: {:?}", words.text());
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// A fixture of this test's folder.
fn fixture(file: &str) -> Document {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/refgone").join(file);
    Document::open(&path).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// The subject a stored edge whose words cannot be made now is said by (N-223): its stored
/// words, quoted whole, with the mark of a removed owner inside the quotation, where the words
/// it is held by carry it.
fn saved_as(text: &str) -> String {
    if text.is_empty() { "The edge saved with no description (owner removed)".into() } else { format!("The edge saved as \"{text} (owner removed)\"") }
}

/// Review AL's third read, finding 3, and the ruling (N-223): stored text of unknown form is
/// quoted, never dressed. Words made now get their start from what the edge is; words that
/// cannot be made now (an owner gone, recorded nowhere) are the stored text, said whole inside
/// a frame true of any text: `The edge saved as "..."`, the mark "(owner removed)" inside the
/// quotation, as the words held for the pick carry it.
///
/// The reviewer's real old files, written at 0a38d5c1 (format 13, before removed owners were
/// recorded): an 80 x 20 x 80 block with a through Hole of 40 mm and a 1 mm Chamfer on the
/// Hole's rim at the top; `old-before.solid` as saved (the block less the bore, 128000 - 8000
/// pi, less the bevel, 0.5 x 2 pi (20 + 1/3)); `old-after.solid` saved after the Hole was
/// released, so the Chamfer's edge is gone (128000, the Chamfer failing and passing the block
/// on): the notice and Edges' status, each whole. Then names made by hand on the old file, the
/// Hole's id with no owner recorded, whose stored text begins "the edge between", "edge at",
/// "The edge", is a row's name, or is nothing: Edges' status for each lost, and the row's
/// notice for each found with an end elsewhere. Before, a two-row name was said "The {text}":
/// "The the edge between the top of Box 1 and the wall of Hole 1 (owner removed) is gone".
#[test]
fn stored_words_of_unknown_form_are_quoted_whole_in_the_notice_and_in_edges() {
    use std::f64::consts::PI;
    let mut faults = vec![];
    // The old files.
    let before = fixture("old-before.solid");
    let b = built(&before);
    let bevel = 0.5 * 2. * PI * (20. + 1. / 3.);
    if !b.failing.is_empty() || (b.volumes[0] - (128000. - 8000. * PI - bevel)).abs() > 1e-3 || (b.volumes[0] - 102803.380).abs() > 1e-3 {
        faults.push(format!("old-before: {b:?}"));
    }
    let d = fixture("old-after.solid");
    let b = built(&d);
    let text = "the edge between the top of Box 1 and the wall of Hole 1";
    let notice = vec![("Chamfer 1".to_owned(), format!("Chamfer 1: {text} (owner removed) is gone. The saved pick needs a replacement."))];
    if b.failing != notice || (b.volumes[0] - 128000.).abs() > 1e-3 { faults.push(format!("old-after: {b:?}, not {notice:?}")); }
    let f = by_name(&d, "Chamfer 1");
    let edges = d.finish_edges(f).unwrap();
    let input = history(&d).rows[&edges.input].mesh.clone().unwrap();
    let found = input.stored_edges(&edges.points, &edges.names, edges.input_pose);
    let lost: Vec<String> = found.iter().zip(edges.names.iter().zip(&edges.points)).filter_map(|(f, (n, p))| match f {
        solid_engine::StoredEdge::Lost(why) => Some(lost_sentence(&d, n.as_ref(), *p, &why.words())),
        _ => None,
    }).collect();
    let status = status_of("old-after: Edges", &edges, 1, &lost);
    let expected = format!("Chamfer 1: 1 edge, 1 lost. {} is gone; it stays as saved until another edge is added and Take Away Lost takes it out. Click an edge to add it, a lit edge to take it away; Return applies", saved_as(text));
    if status != expected { faults.push(format!("old-after: Edges says {status:?}, not {expected:?}")); }
    // Names made by hand.
    let face = |item: u64, role: &str| solid_engine::SurfaceName { item, role: role.into(), curve: None, parents: vec![] };
    for text in ["the edge between the top of Box 1 and the wall of Hole 1", "edge at Box 1 top / Hole 1 wall", "The edge", "Box 1", ""] {
        let name = PickName::new(vec![face(1, "top"), face(2, "wall")], text.into());
        let lost = lost_sentence(&d, Some(&name), [0.; 3], "is gone");
        let expected = format!("{} is gone", saved_as(text));
        if lost != expected { faults.push(format!("{text:?}: lost, {lost:?}, not {expected:?}")); }
        let end = solid_engine::UnheldEnd { owner: f, name, missing: vec![face(1, "top")], gone: vec![], length: 10., edge: Some(0), split: false };
        let said = notice_of(&format!("{text:?}: the notice"), &d, &[end]).sentences;
        let expected = vec![format!("{} no longer ends at the top of Box 1 where it was picked; it is bevelled from end to end, 10 mm", saved_as(text))];
        if said != expected { faults.push(format!("{text:?}: the notice {said:?}, not {expected:?}")); }
    }
    eprintln!("old-after: {:?}; {status:?}", b.failing);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

// ------------------------------------------------- a whole name beside a piece (N-259)

/// Where the first line of a sketch's reference (the whole top front edge, saved without
/// ends) beside a second reference of the same sketch on one piece of it ends up.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beside { Nearer, Far, Tie, Farther, ThreeOneHeld, ThreeTwoHeld }

/// The root rule of N-243 withdrawn (review AL's sixth read, N-259): a reference saved without
/// ends beside another reference of the same row on one of its pieces is, as on the v0.34.3
/// tag, not taken for the piece the other holds: the matcher is shared, and a sketch's caller
/// breaks a tie by the nearest middle, so without that rule the whole name lands on the piece
/// the other reference holds (`pp-far`: 540 on the tag, 2700 without). Generated from the
/// matcher's callers that pass the row's other references, here the sketch's two (a sketch on
/// the part's face, through `project_sketch`; a sketch on a free plane, through
/// `prepare_plane_projection`; both by `find_edge_ends`) by the states. Built by the model as
/// review AL built them (`pieceplane.rs`; no name is edited): a 100 x 40 x 20 block cut by a
/// circle of radius 5 at (10, 0); the whole top front edge converted as Line 5 of Sketch 3 (on
/// the top face, or on a plane at z 40), a 12 mm wide rectangle whose width is Equal to it,
/// extruded 3 mm (Extrude 3); the circle moved to (10, -20), splitting the edge, and the right
/// piece (15 to 50) converted too, held by its own ends. Then the states:
/// - the held piece the nearer to the first line's stored middle (x 0): the circle moved to
///   x -10, the first line the left piece, 35 x 12 x 3 = 1260 mm3; to x -30, 15 x 12 x 3 = 540;
/// - the exact tie: x 0, the left piece, 45 x 12 x 3 = 1620;
/// - the held piece the farther (the control): x 10, the left piece, 55 x 12 x 3 = 1980;
/// - three pieces, one held: the circle at x -20 and a second at x -35; of the two not held
///   (-50 to -40, -30 to -25) the nearer, 5 x 12 x 3 = 180;
/// - three pieces, two held: a second circle at x -30 and the left piece (-50 to -35) converted
///   as a third line, then the first circle moved to x 35 and the second to x 20; the one not
///   held, 25 to 30, 5 x 12 x 3 = 180 (the nearest to x 0 is the held piece -50 to 15).
#[test]
fn a_whole_reference_beside_a_reference_on_one_of_its_pieces_builds_as_the_tag() {
    use solid_engine::{Engine, ProjectedCurve};
    let mut faults = vec![];
    let mut cells = 0;
    for on_face in [true, false] {
        for (state, by_hand) in [(Beside::Nearer, 1260.), (Beside::Far, 540.), (Beside::Tie, 1620.), (Beside::Farther, 1980.),
            (Beside::ThreeOneHeld, 180.), (Beside::ThreeTwoHeld, 180.)] {
            let cell = format!("{}, {state:?}", if on_face { "on the face" } else { "on a free plane" });
            let mut d = Document::new();
            let mut engine = MeshEngine::new();
            let s = d.add_sketch(Plane::Xy);
            d.sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
            let b = d.extrude(s, 20.).unwrap();
            let c = d.add_sketch(Plane::Xy);
            d.sketch_add(c, Outline::Circle { center: [10., 0.], radius: 5. }).unwrap();
            let tool = d.extrude(c, 40.).unwrap();
            let cut = d.combine(CombineMode::Cut, &[b, tool]).unwrap();
            let top = engine.build(&d.tagged_solid_of(cut).unwrap()).unwrap();
            let face = top.face_at([0., 10., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = top.sketch_support(face).unwrap();
            let frame = top.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = if on_face {
                let id = d.add_sketch(plane);
                d.attach_sketch(id, cut, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
                id
            } else { d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap() };
            d.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [100., 12.] }).unwrap();
            // The piece of the top front edge from `from` to `to` (in x), as the sketch projects it.
            let convert = |d: &mut Document, from: f64, to: f64| {
                let edges = if on_face {
                    MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap().project_edges(&name, frame).unwrap()
                } else {
                    MeshEngine::new().build(&d.sketch_projection_query(sk, &[cut], &Default::default(), &Default::default()).unwrap()).unwrap().sketch_edges.to_vec()
                };
                let e = edges.iter().find(|e| e.unique && e.name.faces.len() == 2 && e.name.faces.iter().any(|f| f.role == "top")
                    && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[1] + 20.).abs() < 1e-5 && (b[1] + 20.).abs() < 1e-5
                        && (a[0].min(b[0]) - from).abs() < 1e-5 && (a[0].max(b[0]) - to).abs() < 1e-5))
                    .unwrap_or_else(|| panic!("no piece of the top front edge from {from} to {to}")).clone();
                d.edit_on_part(sk, None, |d| d.convert_edges(sk, &[e], true)).unwrap()[0]
            };
            let first = convert(&mut d, -50., 50.);
            d.edit_on_part(sk, None, |d| d.sketch_constrain_many(sk, &[Constraint::Equal(1, first), Constraint::Length(2, 12.)])).unwrap();
            let Curve::Circle { center, .. } = crv(&geometry(&d, c), circle_at(&d, c, 10.)) else { panic!() };
            let fe = d.extrude(sk, 3.).unwrap();
            d.sketch_move_point(c, center, [10., -20.]).unwrap();
            let second = convert(&mut d, 15., 50.);
            if first == second { faults.push(format!("{cell}: one line")); }
            match state {
                Beside::Nearer => d.sketch_move_point(c, center, [-10., -20.]).unwrap(),
                Beside::Far => d.sketch_move_point(c, center, [-30., -20.]).unwrap(),
                Beside::Tie => d.sketch_move_point(c, center, [0., -20.]).unwrap(),
                Beside::Farther => {}
                Beside::ThreeOneHeld => {
                    d.sketch_move_point(c, center, [-20., -20.]).unwrap();
                    d.sketch_add(c, Outline::Circle { center: [-35., -20.], radius: 5. }).unwrap();
                }
                Beside::ThreeTwoHeld => {
                    d.sketch_add(c, Outline::Circle { center: [-30., -20.], radius: 5. }).unwrap();
                    convert(&mut d, -50., -35.);
                    let Curve::Circle { center: other, .. } = crv(&geometry(&d, c), circle_at(&d, c, -30.)) else { panic!() };
                    d.sketch_move_point(c, center, [35., -20.]).unwrap();
                    d.sketch_move_point(c, other, [20., -20.]).unwrap();
                }
            }
            match MeshEngine::new().build(&d.tagged_solid_of(fe).unwrap()) {
                Ok(m) if (m.volume - by_hand).abs() > 1e-6 => faults.push(format!("{cell}: Extrude 3 is {} mm3, by hand {by_hand}", m.volume)),
                Ok(_) => {}
                Err(e) => faults.push(format!("{cell}: Extrude 3 fails: {}", message_of(&cell, &e))),
            }
            let b = built(&d);
            if !b.failing.is_empty() { faults.push(format!("{cell}: {:?}", b.failing)); }
            eprintln!("{cell}: {:?}", b.volumes);
            cells += 1;
        }
    }
    assert_eq!(cells, 12);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
