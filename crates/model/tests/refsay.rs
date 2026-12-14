//! `refsay1`, stage 1 (decisions N-254, N-289, N-290, N-293): what each kind of stored
//! reference to an edge of a part says today when the edge it stands on changes. A table of
//! what IS, in the manner of `refgone.rs` and its `refgone/cells.txt`: no cell here is a
//! promise, and a cell that changes is a change to be ruled.
//!
//! The kinds are the stored edge references of the model's rows (an `Item`'s `pick_names`
//! entry with two faces) by the engine function that finds each again (see `KINDS`): a
//! Fillet's and a Chamfer's picks (`Bindings::finish`, `require_finish_edge`); a Hole's two
//! edge distances (`Mesh::boundary_line`); a Linear Pattern's direction and a Circular
//! Pattern's axis from an edge (`build_edge_index`, from `DeferredRepeat`); a sketch's line on
//! the part's face (`Bindings::project_sketch`) and on a free plane
//! (`Bindings::prepare_plane_projection`), both by `ReferenceSketch::find_edge_ends`. Every one
//! asks the one rule (`edge_match::find`).
//!
//! The part: a block 100 x 40 x 20 (Sketch 1, Extrude 1) cut by r5 circles extruded 40
//! (Sketch 2, Extrude 2, Cut 1), or by a Loft of two 10 x 10 squares (a prism, whose side faces
//! carry no names). The reference stands on a piece of the top front edge (y -20, z 20). Each
//! change is an everyday edit of an earlier row, through the document's commands:
//! - longer: the circle that ends the piece moved inside the block, (0, -20) to (0, 0); the
//!   edge runs from end to end, 45 to 100 mm;
//! - shorter: a circle added at the block's corner (50, -20) clips the piece's other end, 45 to
//!   40 mm;
//! - split, picked whole: the whole edge picked (its circle at (10, 0), inside), then the circle
//!   moved onto the front line, (10, -20): pieces -50..5 and 15..50;
//! - split, a piece cut again: a second circle added at (30, -20) on the piece 5..50;
//! - merged again: the piece 5..25 between circles at 0 and 30 picked, then the second circle
//!   moved inside, (30, 0): the piece runs 5..50 again;
//! - gone: Sketch 1's Line 1 (the front side) deleted and drawn again on its ends, so no face
//!   of Line 1 is made and no edge stands between the reference's faces;
//! - end face without a name: the piece's end at the Loft's side, the Loft moved 12 inward, the
//!   edge runs from end to end, 45 to 100 mm (review AL's fifth read, `loft-start`).
//!
//! `loftnames1`, stage 1: the same end at the other faces of a tool whose sides carry no name,
//! or carry one where a Loft's do not, by how the engine lowers the tool (`exact/recipe.rs`),
//! each moved 12 inward so the edge runs from end to end, 100 mm:
//! - a Sweep of the 10 x 10 square along a straight path (an Extrude tagged as the Sweep: its
//!   sides are named);
//! - the same square along a path straight through the block and bent above it, a quarter turn
//!   of radius 10 (the triangles: no face of the part has a name);
//! - a Loft of three equal squares (the triangles);
//! - a Loft of two rectangles 10 x 12 and 10 x 8, tapered in depth only, its walls at x 5
//!   upright (the kernel's loft: caps named, sides not);
//! - a Loft of two circles, r 6 at z -5 and r 4.5 at z 25, a cone that meets the top at r 4.75
//!   (the kernel's loft: caps named, side not).
//!
//! In each cell: what is built, against a figure worked by hand (the part's volume, then what
//! the row built: the volume a Fillet, a Chamfer, a Hole or a pattern takes away and where its
//! bores stand, or the volume of the 3 mm extrusion of a sketch whose 12 mm wide rectangle is
//! Equal to its line, 36 mm3 a mm of line); then what the rows say, word for word (each failing
//! row's reason, and each row's notice of an end no longer at its edge with the caption the
//! window puts on the row, `State::unheld_notice`); then the mark: "said", "silent and the same
//! number", or "silent and a number moved".
//!
//! Stage 2 (N-294): a sketch on a free plane says an end no longer held as a sketch on a face
//! does, and a sketch's line on an edge picked whole that has split says so, with the length
//! of the nearer piece it follows. **A Hole's edge distances and a pattern's direction or axis
//! are silent on purpose:** they read the edge's line, not its ends, so no number they drive
//! moves when the edge gets longer, and their cells assert that figure (where their bores or
//! their copy stand): the day one moves, the cell fails. The end face without a name (a Loft's
//! side) said nothing until a Loft's side faces had names: `loftnames1`, stage 2 (N-315), names a
//! Loft's side by the curve of its first section an edge of it lies on, and the twelve cells on
//! an exact Loft say the move; the four on bodies of triangles (a bent Sweep, a Loft of three
//! sections) have no names and stay silent, listed. A whole edge that
//! split, whose other piece another reference of the sketch holds by its ends, is found as
//! the only piece left and says nothing (review AL's eleventh read, N-316): three lines after
//! the reviewer's two, recorded as they are for stage 3.
#[path = "support/said_once.rs"]
mod said_once;
use said_once::said_once;

use solid_engine::{Constraint, Curve, Engine, FacePick, HolePlacement, Mesh, MeshEngine, Outline, Plane, ProjectedCurve, Segment};
use solid_model::{CombineMode, Document, DrawRelation, HistoryBuild, ItemId};
use std::f64::consts::PI;
use std::sync::Arc;

/// The kinds of stored reference to an edge, each with the engine function that finds it again.
const KINDS: [(Kind, &str); 7] = [
    (Kind::Fillet, "Bindings::finish -> Mesh::require_finish_edge -> index_of_edge -> edge_match::find_pieces; unheld collected (bindings.rs:1018)"),
    (Kind::Chamfer, "the same as the Fillet"),
    (Kind::HoleEdges, "Bindings::finish -> Mesh::hole_between_edges -> boundary_line -> edge_match::find; not collected"),
    (Kind::PatternEdge, "DeferredRepeat (AlongEdge, GridAlongEdge) -> build_edge_index -> index_of_edge; not collected"),
    (Kind::PatternAxis, "DeferredRepeat (AboutPick) -> build_edge_index -> index_of_edge; not collected"),
    (Kind::FaceSketch, "Bindings::project_sketch -> ReferenceSketch::unheld_ends / find_edge_ends -> edge_match::find_nearest; collected"),
    (Kind::PlaneSketch, "Bindings::prepare_plane_projection -> ReferenceSketch::unheld_ends / find_edge_ends -> edge_match::find_nearest; collected (stage 2, N-294)"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Fillet, Chamfer, HoleEdges, PatternEdge, PatternAxis, FaceSketch, PlaneSketch }

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Fillet => "a Fillet's pick", Self::Chamfer => "a Chamfer's pick", Self::HoleEdges => "a Hole's edge distance",
            Self::PatternEdge => "a Linear Pattern's direction", Self::PatternAxis => "a Circular Pattern's axis",
            Self::FaceSketch => "a sketch's line on the face", Self::PlaneSketch => "a sketch's line on a free plane",
        }
    }
    fn sketch(self) -> bool { matches!(self, Self::FaceSketch | Self::PlaneSketch) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Change { Longer, Shorter, SplitWhole, SplitPiece, Merged, Gone, Loft, SweepStraight, SweepBent, LoftThree, LoftTaper, LoftCone }

const CHANGES: [Change; 12] = [Change::Longer, Change::Shorter, Change::SplitWhole, Change::SplitPiece, Change::Merged, Change::Gone, Change::Loft,
    Change::SweepStraight, Change::SweepBent, Change::LoftThree, Change::LoftTaper, Change::LoftCone];

/// The cone's radius at height z (`Change::LoftCone`): 6 at z -5, 4.5 at z 25.
fn cone_r(z: f64) -> f64 { 6. - (z + 5.) / 20. }

impl Change {
    fn label(self) -> &'static str {
        match self {
            Self::Longer => "longer", Self::Shorter => "shorter", Self::SplitWhole => "split, picked whole",
            Self::SplitPiece => "split, a piece cut again", Self::Merged => "merged again", Self::Gone => "gone",
            Self::Loft => "end face without a name",
            Self::SweepStraight => "end at a straight Sweep's side, moved",
            Self::SweepBent => "end at a bent Sweep's side, moved",
            Self::LoftThree => "end at a three-section Loft's side, moved",
            Self::LoftTaper => "end at a tapered Loft's side, moved",
            Self::LoftCone => "end at a conical Loft's side, moved",
        }
    }
    /// Sketch 2's circles as made (none for the Loft).
    fn circles(self) -> Vec<[f64; 2]> {
        match self {
            Self::SplitWhole => vec![[10., 0.]],
            Self::Merged => vec![[0., -20.], [30., -20.]],
            Self::Loft => vec![],
            _ if self.tool() => vec![],
            _ => vec![[0., -20.]],
        }
    }
    /// The piece of the top front edge the reference stands on, from and to in x.
    fn piece(self) -> (f64, f64) {
        match self {
            Self::SplitWhole => (-50., 50.),
            Self::Merged => (5., 25.),
            Self::LoftCone => (cone_r(20.), 50.),
            _ => (5., 50.),
        }
    }
    /// The part's volume as made and after the change, by hand: the block less half a circle
    /// (250 pi) for each circle on the front line, a whole one (500 pi) inside, a quarter at the
    /// corner (125 pi); the Loft's notch 10 x 5 x 20, moved inside 10 x 10 x 20.
    fn part(self) -> (f64, f64) {
        let b = 80000.;
        match self {
            Self::Longer => (b - 250. * PI, b - 500. * PI),
            Self::Shorter => (b - 250. * PI, b - 375. * PI),
            Self::SplitWhole => (b - 500. * PI, b - 250. * PI),
            Self::SplitPiece => (b - 250. * PI, b - 500. * PI),
            Self::Merged => (b - 500. * PI, b - 750. * PI),
            Self::Gone => (b - 250. * PI, b - 250. * PI),
            Self::Loft | Self::SweepStraight | Self::SweepBent | Self::LoftThree | Self::LoftTaper => (b - 1000., b - 2000.),
            // Half a frustum of the cone between z 0 and 20, then a whole one.
            Self::LoftCone => {
                let (a, c) = (cone_r(0.), cone_r(20.));
                let half = PI / 6. * 20. * (a * a + a * c + c * c);
                (b - half, b - 2. * half)
            }
        }
    }
    /// The length of the edge the reference stands on after the change, where a row follows
    /// an edge: the whole edge, the clipped piece, the nearer piece by its middle (a sketch's
    /// rule, N-135 step 5: the whole edge's middle at x 0; pieces -50..5 and 15..50), the piece
    /// joined again. None where no edge can be followed.
    /// How many ends of the piece as made, and of the edge followed after, are at a circle's
    /// wall (the Loft's notch has flat walls).
    fn circles_at_ends(self) -> (usize, usize) {
        match self {
            Self::SplitWhole => (0, 1),
            Self::Merged => (2, 1),
            Self::Shorter => (1, 2),
            Self::Loft => (0, 0),
            _ if self.tool() => (0, 0),
            Self::Longer => (1, 0),
            _ => (1, 1),
        }
    }
    fn followed(self) -> Option<f64> {
        match self {
            Self::Longer | Self::Loft | Self::SweepStraight | Self::SweepBent | Self::LoftThree | Self::LoftTaper | Self::LoftCone => Some(100.),
            Self::Shorter => Some(40.),
            Self::SplitWhole => Some(55.),
            Self::Merged => Some(45.),
            Self::SplitPiece | Self::Gone => None,
        }
    }
    /// A change of `loftnames1`: the tool is a Sweep or a Loft, moved 12 inward.
    fn tool(self) -> bool { matches!(self, Self::SweepStraight | Self::SweepBent | Self::LoftThree | Self::LoftTaper | Self::LoftCone) }
    /// How many ends of the piece as made, and of the edge followed after, are at the cone.
    fn cones_at_ends(self) -> (usize, usize) { if self == Self::LoftCone { (1, 0) } else { (0, 0) } }
}

fn geometry(d: &Document, s: ItemId) -> solid_engine::SketchGeometry { d.sketch_geometry(s).unwrap() }
fn pt(g: &solid_engine::SketchGeometry, p: u32) -> [f64; 2] { g.points.iter().find(|r| r.0 == p).unwrap().1 }

/// The centre point of the circle of `s` centred at `at`.
fn centre(d: &Document, s: ItemId, at: [f64; 2]) -> u32 {
    let g = geometry(d, s);
    g.curves.iter().find_map(|r| match r.1 { Curve::Circle { center, .. } if pt(&g, center) == at => Some(center), _ => None })
        .unwrap_or_else(|| panic!("no circle at {at:?}"))
}

/// The front side of Sketch 1's rectangle (y -20) deleted and drawn again on its ends, with
/// every relation that named it made again, as a designer does (`refgone.rs`, `redraw`).
fn redraw_front(d: &mut Document, s: ItemId) {
    let g = geometry(d, s);
    let (curve, a, b) = g.curves.iter().find_map(|r| match r.1 {
        Curve::Line { a, b } if pt(&g, a)[1] == -20. && pt(&g, b)[1] == -20. => Some((r.0, a, b)),
        _ => None,
    }).expect("the front side");
    let keep: Vec<Constraint> = g.constraints.iter().map(|r| r.1).filter(|c| c.operands().1.contains(&curve)).collect();
    d.sketch_remove_curve(s, curve).unwrap();
    let new = d.sketch_add_path(s, pt(&g, a), &[Segment::Line { to: pt(&g, b) }], &[DrawRelation::Shared(0, a), DrawRelation::Shared(1, b)]).unwrap()[0];
    let c_ = |x: u32| if x == curve { new } else { x };
    for c in keep {
        use Constraint::*;
        let again = match c {
            Horizontal(x) => Horizontal(c_(x)), Vertical(x) => Vertical(c_(x)), Length(x, v) => Length(c_(x), v),
            Parallel(x, y) => Parallel(c_(x), c_(y)), Perpendicular(x, y) => Perpendicular(c_(x), c_(y)), Equal(x, y) => Equal(c_(x), c_(y)),
            other => panic!("{other:?} is not made again here"),
        };
        if let Err(e) = d.sketch_constrain(s, again) { assert!(e.contains("redundant"), "{again:?}: {e}"); }
    }
}

/// A cell's document: the part, the referencing row and the root whose build is measured.
struct Cell { d: Document, s1: ItemId, s2: ItemId, tool: ItemId, row: ItemId, root: ItemId, cut: ItemId }

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }

/// The part of `change` with the reference of `kind` on its piece, or why a designer could not
/// make it (a part of triangles has no names: an edge pick is stored as its point alone, as the
/// window stores it, and what needs a name to be made is refused here as the command refuses it).
fn made(kind: Kind, change: Change) -> Result<Cell, String> {
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let (s2, tool) = if change == Change::Loft {
        let a = d.add_sketch_placed(Plane::Xy, [0., 0., -5.], [0.; 3]).unwrap();
        d.sketch_add(a, Outline::Rect { center: [0., -20.], size: [10., 10.] }).unwrap();
        let b = d.add_sketch_placed(Plane::Xy, [0., 0., 25.], [0.; 3]).unwrap();
        d.sketch_add(b, Outline::Rect { center: [0., -20.], size: [10., 10.] }).unwrap();
        (a, d.loft(&[a, b]).unwrap())
    } else if change.tool() {
        let section = |d: &mut Document, z: f64, o: Outline| {
            let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
            d.sketch_add(s, o).unwrap();
            s
        };
        let square = || Outline::Rect { center: [0., -20.], size: [10., 10.] };
        match change {
            Change::SweepStraight | Change::SweepBent => {
                let a = section(&mut d, -5., square());
                // The path on the YZ plane through the square's centre: up 30 along z, then (bent)
                // a quarter turn of radius 10 toward -y above the block.
                let (u, v, _) = solid_engine::plane_axes(Plane::Yz);
                let p = d.add_sketch_placed(Plane::Yz, [0., -20., -5.], [0.; 3]).unwrap();
                let at = |q: [f64; 3]| [q[0] * u[0] + q[1] * u[1] + q[2] * u[2], q[0] * v[0] + q[1] * v[1] + q[2] * v[2]];
                let mut path = vec![Segment::Line { to: at([0., 0., 30.]) }];
                if change == Change::SweepBent {
                    let s = std::f64::consts::FRAC_1_SQRT_2;
                    path.push(Segment::Arc { through: at([0., -10. + 10. * s, 30. + 10. * s]), to: at([0., -10., 40.]) });
                }
                d.sketch_add_path(p, [0.; 2], &path, &[]).unwrap();
                (a, d.sweep(a, p).unwrap())
            }
            Change::LoftThree => {
                let s: Vec<ItemId> = [-5., 10., 25.].into_iter().map(|z| section(&mut d, z, square())).collect();
                (s[0], d.loft(&s).unwrap())
            }
            Change::LoftTaper => {
                let a = section(&mut d, -5., Outline::Rect { center: [0., -20.], size: [10., 12.] });
                let b = section(&mut d, 25., Outline::Rect { center: [0., -20.], size: [10., 8.] });
                (a, d.loft(&[a, b]).unwrap())
            }
            _ => {
                let a = section(&mut d, -5., Outline::Circle { center: [0., -20.], radius: cone_r(-5.) });
                let b = section(&mut d, 25., Outline::Circle { center: [0., -20.], radius: cone_r(25.) });
                (a, d.loft(&[a, b]).unwrap())
            }
        }
    } else {
        let s2 = d.add_sketch(Plane::Xy);
        for c in change.circles() { d.sketch_add(s2, Outline::Circle { center: c, radius: 5. }).unwrap(); }
        (s2, d.extrude(s2, 40.).unwrap())
    };
    let cut = d.combine(CombineMode::Cut, &[e1, tool]).unwrap();
    let (from, to) = change.piece();
    let at = [(from + to) / 2., -20., 20.];
    let part = build(&d, cut);
    let edge = part.edge_at(at).unwrap_or_else(|| panic!("no edge at {at:?}")) as usize;
    let drill = FacePick { point: [-30., -8., 20.], normal: [0., 0., 1.] };
    let (row, root) = match kind {
        Kind::Fillet | Kind::Chamfer => {
            let name = part.edge_name(edge);
            let f = if kind == Kind::Fillet { d.fillet(cut, 1., vec![at]) } else { d.chamfer(cut, 1., vec![at]) }.unwrap();
            d.set_pick_names(f, vec![name]);
            (f, f)
        }
        Kind::HoleEdges => {
            // 12 mm from the piece, 20 from the block's left top edge (x -50): at (-30, -8).
            let face = part.face_name(part.face_at(drill.point, drill.normal).unwrap() as usize).cloned();
            let p = HolePlacement::new(&part, solid_engine::placement_matrix([0.; 3], [0.; 3]), drill, face.as_ref()).ok_or("no hole placement on the face")?;
            let left = [-50., 0., 20.];
            let a = p.edge_at(edge, at).map_err(|e| e.message)?;
            let b = p.edge_at(part.edge_at(left).unwrap() as usize, left).map_err(|e| e.message)?;
            let (_, names) = p.from_edges(&[a, b]).map_err(|e| e.message)?;
            let (at, names) = p.at_edge_distances(&names, [12., 20.]).map_err(|e| e.message)?;
            let h = d.hole(cut, 4., None, at).unwrap();
            d.set_pick_names(h, names);
            (h, h)
        }
        Kind::PatternEdge | Kind::PatternAxis => {
            let seed = d.hole(cut, 4., None, drill).unwrap();
            let body = build(&d, seed);
            let edge = body.edge_at(at).unwrap() as usize;
            let p = if kind == Kind::PatternEdge {
                d.pattern_on_edge(seed, 8., 3, body.straight_edge_name(edge)?)
            } else {
                // The whole body, turned 90 degrees about the edge's line: a copy that stands
                // on the block's top along the edge, touching it, so where it stands is the axis.
                let p = d.pattern_about_pick(seed, 90., 2, body.edge_name(edge).ok_or("the edge has no name to take an axis from")?).unwrap();
                assert!(d.set_whole_body(p, true));
                Some(p)
            }.unwrap();
            (p, p)
        }
        Kind::FaceSketch | Kind::PlaneSketch => {
            let sk = if kind == Kind::FaceSketch {
                let face = part.face_at([0., 10., 20.], [0., 0., 1.]).unwrap() as usize;
                let (name, grid, plane) = part.sketch_support(face).ok_or("the top face offers no sketch support")?;
                let frame = part.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let id = d.add_sketch(plane);
                d.attach_sketch(id, cut, name, grid, plane, (frame.position, frame.rotation)).unwrap();
                id
            } else { d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap() };
            d.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [100., 12.] }).unwrap();
            let edges = if kind == Kind::FaceSketch {
                let face = part.face_at([0., 10., 20.], [0., 0., 1.]).unwrap() as usize;
                let (name, grid, plane) = part.sketch_support(face).unwrap();
                let frame = part.resolve_sketch_plane(&name, &grid, plane).unwrap();
                part.project_edges(&name, frame).unwrap()
            } else {
                MeshEngine::new().build(&d.sketch_projection_query(sk, &[cut], &Default::default(), &Default::default()).unwrap()).unwrap().sketch_edges.to_vec()
            };
            let e = edges.iter().find(|e| e.unique && e.name.faces.len() == 2 && e.name.faces.iter().any(|f| f.role == "top")
                && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[1] + 20.).abs() < 1e-5 && (b[1] + 20.).abs() < 1e-5
                    && (a[0].min(b[0]) - from).abs() < 1e-5 && (a[0].max(b[0]) - to).abs() < 1e-5))
                .ok_or_else(|| format!("no named piece of the top front edge from {from} to {to} to convert"))?.clone();
            let line = d.edit_on_part(sk, None, |d| d.convert_edges(sk, &[e], true)).unwrap()[0];
            d.edit_on_part(sk, None, |d| d.sketch_constrain_many(sk, &[Constraint::Equal(1, line), Constraint::Length(2, 12.)])).unwrap();
            let x = d.extrude(sk, 3.).unwrap();
            (sk, x)
        }
    };
    Ok(Cell { d, s1, s2, tool, row, root, cut })
}

/// The change, made on the cell's document.
fn change(c: &mut Cell, change: Change) {
    let d = &mut c.d;
    match change {
        Change::Longer => { let p = centre(d, c.s2, [0., -20.]); d.sketch_move_point(c.s2, p, [0., 0.]).unwrap(); }
        Change::Shorter => { d.sketch_add(c.s2, Outline::Circle { center: [50., -20.], radius: 5. }).unwrap(); }
        Change::SplitWhole => { let p = centre(d, c.s2, [10., 0.]); d.sketch_move_point(c.s2, p, [10., -20.]).unwrap(); }
        Change::SplitPiece => { d.sketch_add(c.s2, Outline::Circle { center: [30., -20.], radius: 5. }).unwrap(); }
        Change::Merged => { let p = centre(d, c.s2, [30., -20.]); d.sketch_move_point(c.s2, p, [30., 0.]).unwrap(); }
        Change::Gone => redraw_front(d, c.s1),
        Change::Loft => d.set_position(c.tool, [0., 12., 0.]),
        _ => d.set_position(c.tool, [0., 12., 0.]),
    }
}

/// The last edit of review AL's silent split (N-316): the cut's X, or Sketch 2's circle's x.
enum Far { X(f64), Circle(f64) }

/// In the sketch of `c`, the piece of the top front edge from `piece.0` to `piece.1` in x
/// projected, as construction, and given its length, as a dimension on a projected edge
/// does it in the window (`Pick::Datum` materialized, then a Length): a reference of the
/// sketch stored with the piece's ends.
fn dimension_piece(kind: Kind, c: &mut Cell, piece: (f64, f64)) {
    let (sk, d) = (c.row, &mut c.d);
    let part = build(d, c.cut);
    let edges = if kind == Kind::FaceSketch {
        let face = part.face_at([0., 10., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = part.sketch_support(face).unwrap();
        let frame = part.resolve_sketch_plane(&name, &grid, plane).unwrap();
        part.project_edges(&name, frame).unwrap()
    } else {
        MeshEngine::new().build(&d.sketch_projection_query(sk, &[c.cut], &Default::default(), &Default::default()).unwrap()).unwrap().sketch_edges.to_vec()
    };
    let (from, to) = piece;
    let e = edges.iter().find(|e| e.unique && e.name.faces.len() == 2 && e.name.faces.iter().any(|f| f.role == "top")
        && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[1] + 20.).abs() < 1e-5 && (b[1] + 20.).abs() < 1e-5
            && (a[0].min(b[0]) - from).abs() < 1e-5 && (a[0].max(b[0]) - to).abs() < 1e-5))
        .unwrap_or_else(|| panic!("no piece of the top front edge from {from} to {to}")).clone();
    let line = d.edit_on_part(sk, None, |d| d.convert_edges(sk, &[e], true)).unwrap()[0];
    d.edit_on_part(sk, None, |d| d.sketch_constrain_many(sk, &[Constraint::Length(line, to - from)])).unwrap();
}

// ---- reading: begin
/// What a document builds and says: the part's volume; what the referencing row built (the
/// volume it takes away from the part, or the volume of the sketch's extrusion), where its
/// bores stand; each failing row with its reason; each row's notice with its caption.
#[derive(Clone, Debug, PartialEq)]
struct Built { part: f64, value: Option<f64>, bores: Vec<String>, centre: Option<String>, failing: Vec<String>, says: Vec<String> }

fn histories(d: &Document) -> Vec<HistoryBuild> {
    d.roots().into_iter().filter(|r| r.is_body()).map(|r| d.build_history(r.id, &mut MeshEngine::new(), &|| false).unwrap()).collect()
}

fn built(kind: Kind, c: &Cell) -> Built { built_of(kind, &c.d, c.cut, c.root) }

fn built_of(kind: Kind, d: &Document, cut: ItemId, root: ItemId) -> Built {
    let hs = histories(d);
    let part = build(d, cut).volume;
    let mesh = hs.iter().find_map(|h| h.rows.get(&root).and_then(|r| r.mesh.clone()));
    let value = mesh.as_ref().map(|m| if kind.sketch() || kind == Kind::PatternAxis { m.volume } else { part - m.volume });
    // Where the Circular Pattern's body stands: its bounding box, which the circles do not
    // change and the axis does.
    let centre = mesh.as_ref().filter(|_| kind == Kind::PatternAxis).map(|m| {
        // A coordinate within half a thousandth of zero is "0.000", whichever its sign.
        let at = |p: [f32; 3]| p.map(|v| { let f = format!("{:.3}", f64::from(v) + 0.); if f == "-0.000" { "0.000".into() } else { f } }).join(", ");
        format!("box ({})..({})", at(m.min), at(m.max))
    });
    let mut bores: Vec<String> = mesh.iter().flat_map(|m| (0..m.edge_info.len()).filter_map(|i| m.round_edge(i))
        .filter(|g| (g.diameter - 4.).abs() < 1e-6)
        .map(|g| {
            let k = (0..3).max_by(|&a, &b| g.axis[a].abs().total_cmp(&g.axis[b].abs())).unwrap();
            let rest: Vec<String> = (0..3).filter(|&i| i != k).map(|i| format!("{:.3}", g.center[i] + 0.)).collect();
            format!("{}({})", ["x", "y", "z"][k], rest.join(", "))
        })).collect();
    bores.sort();
    bores.dedup();
    let mut failing = vec![];
    for h in &hs {
        for id in d.tree_order() {
            let name = d.item(id).unwrap().name.clone();
            if let Some(why) = h.rows.get(&id).and_then(|r| r.reason()) {
                let line = format!("{name}: {}", said_once(&format!("refsay, {name}'s failure"), why));
                if !failing.contains(&line) { failing.push(line); }
            }
        }
    }
    let mut records: Vec<solid_engine::UnheldEnd> = vec![];
    for h in &hs {
        for end in h.rows.values().flat_map(|r| r.mesh.iter().flat_map(|m| m.unheld_ends.clone())) {
            if !records.iter().any(|r| r.owner == end.owner && r.name == end.name) { records.push(end); }
        }
    }
    let mut owners: Vec<u64> = records.iter().map(|r| r.owner).collect();
    owners.sort();
    owners.dedup();
    let mut says = vec![];
    for owner in owners {
        let mine: Vec<_> = records.iter().filter(|r| r.owner == owner).cloned().collect();
        let name = &d.item(owner).unwrap().name;
        let words = d.unheld_words(&mine, true);
        said_once(&format!("refsay, {name}'s notice"), &words.text());
        let caption = if words.elsewhere > 0 { "ends elsewhere" } else if words.gone > 0 { "end face gone" } else { "edge split" };
        says.extend(words.sentences.into_iter().map(|w| format!("{name} [{caption}]: {w}")));
    }
    Built { part, value, bores, centre, failing, says }
}
// ---- reading: end

/// The volume a 1 mm Fillet's round (`chamfer` false) or a 1 mm Chamfer's bevel takes away past
/// an end of its edge at the wall of an r5 circle, by hand: the part of the corner's section
/// at u mm from the front (u in 0..1; the round's depth 1 - sqrt(1 - (1 - u)^2), the bevel's
/// 1 - u) runs on to the wall, 5 - sqrt(25 - u^2) mm further. Simpson's rule.
fn end_at_circle(chamfer: bool) -> f64 {
    let f = |u: f64| (if chamfer { 1. - u } else { 1. - (1. - (1. - u).powi(2)).sqrt() }) * (5. - (25. - u * u).sqrt());
    let (n, h) = (2000, 1. / 2000.);
    (0..=n).map(|k| f(k as f64 * h) * if k == 0 || k == n { 1. } else if k % 2 == 1 { 4. } else { 2. }).sum::<f64>() * h / 3.
}

/// The same past an end of its edge at the cone of `Change::LoftCone`, whose edge ends at
/// x = r(20) on the front line (the cone's axis is on it): at u mm from the front and w below the
/// top, the wall stands at sqrt(r(20 - w)^2 - u^2), so the section's piece there runs
/// r(20) - sqrt(r(20 - w)^2 - u^2) mm further (less where the wall leans out). Simpson's rule in
/// u and in w (from 0 to the depth at u).
fn end_at_cone(chamfer: bool) -> f64 {
    let simpson = |n: usize, a: f64, b: f64, f: &dyn Fn(f64) -> f64| {
        let h = (b - a) / n as f64;
        (0..=n).map(|k| f(a + k as f64 * h) * if k == 0 || k == n { 1. } else if k % 2 == 1 { 4. } else { 2. }).sum::<f64>() * h / 3.
    };
    let depth = |u: f64| if chamfer { 1. - u } else { 1. - (1. - (1. - u).powi(2)).sqrt() };
    let top = cone_r(20.);
    simpson(400, 0., 1., &|u| simpson(400, 0., depth(u), &|w| top - (cone_r(20. - w).powi(2) - u * u).sqrt()))
}

/// What the row builds, by hand. `length`: the edge it follows (none where none can be
/// followed); `circles`: how many of that edge's ends are at a circle's wall; `part`: the
/// part's volume by hand; `refused`: the row has failed, so it builds nothing of its own (a
/// Fillet, a Chamfer, a Hole pass the part on; a pattern passes its seed on; a sketch's
/// extrusion is not built).
/// - a 1 mm Fillet's round, 1 - pi / 4 a mm, and a 1 mm Chamfer's bevel, 1/2 a mm, with
///   `end_at_circle` for each end at a circle's wall;
/// - a through hole of 4 mm in the 20 mm block, 80 pi, at (-30, -8); the Linear Pattern's
///   three of them, 8 mm apart along the edge;
/// - the Circular Pattern: the part with its seed hole, and a copy of it turned about the
///   edge's line, which only touches it: twice the part less the hole;
/// - the sketch's extrusion, 12 x 3 on the line, 36 a mm.
fn by_hand(kind: Kind, length: Option<f64>, (circles, cones): (usize, usize), part: f64, refused: bool) -> Option<f64> {
    let ends = |chamfer| circles as f64 * end_at_circle(chamfer) + cones as f64 * end_at_cone(chamfer);
    match kind {
        Kind::Fillet | Kind::Chamfer | Kind::HoleEdges if refused => Some(0.),
        Kind::PatternEdge if refused => Some(80. * PI),
        Kind::PatternAxis if refused => Some(part - 80. * PI),
        _ if refused => None,
        Kind::Fillet => length.map(|l| l * (1. - PI / 4.) + ends(false)),
        Kind::Chamfer => length.map(|l| l / 2. + ends(true)),
        Kind::HoleEdges => Some(80. * PI),
        Kind::PatternEdge => Some(240. * PI),
        Kind::PatternAxis => Some(2. * (part - 80. * PI)),
        Kind::FaceSketch | Kind::PlaneSketch => length.map(|l| 36. * l),
    }
}

fn shown(v: Option<f64>) -> String { v.map_or("none".into(), |v| format!("{v:.3}")) }

/// The figures of `loftnames1`'s cells that differ from the hand figure today, each recorded on
/// its line (cell, which figure, why it is thought to differ): the day one meets its hand figure,
/// the table fails until this list is changed. Each is a finding, not a promise. A cell is the
/// line's name or its end (the change, in every kind's cell).
const DIFFERS: [(&str, &str, &str); 6] = [
    // A part of triangles: the round is facets (N-088), a little more than the true round.
    ("a Fillet's pick | end at a bent Sweep's side, moved", "row as made", "the round of a part of triangles is facets"),
    ("a Fillet's pick | end at a bent Sweep's side, moved", "row after", "the round of a part of triangles is facets"),
    ("a Fillet's pick | end at a three-section Loft's side, moved", "row as made", "the round of a part of triangles is facets"),
    ("a Fillet's pick | end at a three-section Loft's side, moved", "row after", "the round of a part of triangles is facets"),
    // Not looked into in `loftnames1` (stage 1 changes nothing that ships): the bevel that ends
    // at the conical Loft's wall takes 1.1 mm3 less than the hand figure; the round's matches.
    ("a Chamfer's pick | end at a conical Loft's side, moved", "row as made", "not known: the bevel ending at the cone"),
    // The kernel's volume of the whole cone, 1.1e-3 mm3 over the hand figure (7e-7 of it), in
    // every kind's cell.
    ("end at a conical Loft's side, moved", "part after", "the kernel's volume of the cone"),
];

/// The table, as built on this branch: `tests/refsay/cells.txt`.
const TABLE: &str = include_str!("refsay/cells.txt");

/// Every kind by every change: what is built against the hand figure, what is said, the mark.
#[test]
fn every_kind_of_edge_reference_by_every_change_of_its_edge_says_what_the_table_records() {
    let mut lines = vec![];
    let mut faults = vec![];
    let mut marks = std::collections::BTreeMap::<&str, usize>::new();
    let mut seen: Vec<(&str, &str)> = vec![];
    for (kind, _) in KINDS {
        for ch in CHANGES {
            let name = format!("{} | {}", kind.label(), ch.label());
            let mut c = match made(kind, ch) {
                Ok(c) => c,
                Err(why) => { *marks.entry("not made").or_default() += 1; lines.push(format!("{name} | not made: {why}")); continue; }
            };
            let before = built(kind, &c);
            change(&mut c, ch);
            let after = built(kind, &c);
            let (hand_before, hand_after) = ch.part();
            let mut differs = vec![];
            let mut fault = |what: &str, text: String, faults: &mut Vec<String>| match DIFFERS.iter().find(|k| name.ends_with(k.0) && k.1 == what) {
                Some(k) => { seen.push((k.0, k.1)); differs.push(format!("{text} ({})", k.2)); }
                None => faults.push(format!("{name}: {text}")),
            };
            for (when, b, h) in [("as made", &before, hand_before), ("after", &after, hand_after)] {
                if (b.part - h).abs() > 1e-3 { fault(&format!("part {when}"), format!("the part {when} is {:.4}, by hand {h:.4}", b.part), &mut faults); }
            }
            if !before.failing.is_empty() || !before.says.is_empty() { faults.push(format!("{name}: as made it says {:?} {:?}", before.failing, before.says)); }
            let (from, to) = ch.piece();
            let value_hand = |b: &Built, length: Option<f64>, circles: (usize, usize), part: f64| {
                let refused = b.failing.iter().any(|f| f.starts_with(&format!("{}:", c.d.item(c.row).unwrap().name))
                    || f.starts_with(&format!("{}:", c.d.item(c.root).unwrap().name)));
                by_hand(kind, length, circles, part, refused)
            };
            let hb = value_hand(&before, Some(to - from), (ch.circles_at_ends().0, ch.cones_at_ends().0), hand_before);
            let ha = value_hand(&after, ch.followed(), (ch.circles_at_ends().1, ch.cones_at_ends().1), hand_after);
            for (when, v, h) in [("as made", before.value, hb), ("after", after.value, ha)] {
                match (v, h) {
                    (Some(v), Some(h)) if (v - h).abs() <= 1e-3 => {}
                    (None, None) => {}
                    _ => fault(&format!("row {when}"), format!("the row {when} builds {}, by hand {}", shown(v), shown(h)), &mut faults),
                }
            }
            // The number the reference drives: what a Fillet, a Chamfer or a sketch's extrusion
            // builds; where a Hole's or a pattern's bores, or the Circular Pattern's copy, stand
            // (their volumes move with the part, whatever the reference does).
            let same = match kind {
                Kind::HoleEdges | Kind::PatternEdge => before.bores == after.bores,
                Kind::PatternAxis => before.centre == after.centre,
                _ => before.value.zip(after.value).is_some_and(|(a, b)| (a - b).abs() < 1e-6),
            };
            let mark = if !after.failing.is_empty() || !after.says.is_empty() { "said" }
                else if same { "silent and the same number" }
                else { "silent and a number moved" };
            *marks.entry(mark).or_default() += 1;
            let said: Vec<String> = after.failing.iter().chain(&after.says).cloned().collect();
            let place = |b: &Built| b.centre.clone().unwrap_or_else(|| b.bores.join(" "));
            let differs = if differs.is_empty() { String::new() } else { format!(" | differs from the hand figure: {}", differs.join("; ")) };
            lines.push(format!("{name} | part {:.3} -> {:.3} | row {} -> {} (by hand {}) | at {} -> {} | {} | {mark}{differs}",
                before.part, after.part, shown(before.value), shown(after.value), shown(ha),
                place(&before), place(&after), if said.is_empty() { "nothing said".into() } else { said.join(" ; ") }));
        }
    }
    // Review AL's fifth read, its two parts as it saved them (items 1 and 2): `driven-0`, Sketch
    // 2's opening moved from (20, -20) to (20, 0), Part 3 (Extrude 5) from 65 x 60 x 3 to
    // 100 x 60 x 3; `loft-start`, Loft 1 moved 12 in y, Chamfer 1 from 42.5 to 100 mm, by the
    // reviewer's hand figures (`hand5.py`: the notch 1750 and the bevel 42.5 / 2 less 0.125 / 6
    // for the taper; moved, 3500 and 50).
    // `loftnames1` (N-315): `loft-start` was saved before a Loft's sides had names, so its
    // Chamfer's stored end at the Loft's side names no face and it stays silent; picked again
    // (the stored name made anew from the part, as a pick in the window makes it), it says the
    // move.
    for (file, kind, cut, root, before_hand, after_hand, again) in [
        ("driven-0", Kind::PlaneSketch, "Cut 1", "Extrude 5", 11700., 18000., false),
        ("loft-start", Kind::Chamfer, "Cut 1", "Chamfer 1", 78228.771, 76450., false),
        ("loft-start", Kind::Chamfer, "Cut 1", "Chamfer 1", 78228.771, 76450., true),
    ] {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../docs/notes/2026-12-12/review-al-5-evidence/parts/{file}.solid.unchecked"));
        let mut d = Document::open(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
        let id = |d: &Document, name: &str| d.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no {name}")).id;
        let (cut, root) = (id(&d, cut), id(&d, root));
        let total = |d: &Document, b: &Built| if kind.sketch() { b.value } else { histories(d).iter().find_map(|h| h.rows.get(&root).and_then(|r| r.mesh.as_ref().map(|m| m.volume))) };
        if again {
            let Some(solid_model::Kind::Chamfer { edges, .. }) = d.item(root).map(|i| i.kind.clone()) else { panic!("{file}: no Chamfer") };
            let part = build(&d, cut);
            let names = edges.iter().map(|at| part.edge_name(part.edge_at(*at).unwrap_or_else(|| panic!("{file}: no edge at {at:?}")) as usize)).collect();
            d.set_pick_names(root, names);
        }
        let before = built_of(kind, &d, cut, root);
        let v0 = total(&d, &before);
        if file == "driven-0" {
            let s2 = id(&d, "Sketch 2");
            let p = centre(&d, s2, [20., -20.]);
            d.sketch_move_point(s2, p, [20., 0.]).unwrap();
        } else {
            let loft = id(&d, "Loft 1");
            d.set_position(loft, [0., 12., 0.]);
        }
        let after = built_of(kind, &d, cut, root);
        let v1 = total(&d, &after);
        for (when, v, h) in [("as saved", v0, before_hand), ("after", v1, after_hand)] {
            if v.is_none_or(|v| (v - h).abs() > 1e-3) { faults.push(format!("{file}: {root} {when} is {}, by hand {h}", shown(v))); }
        }
        let said: Vec<String> = after.failing.iter().chain(&after.says).cloned().collect();
        let mark = if !said.is_empty() { "said" } else if v0 == v1 { "silent and the same number" } else { "silent and a number moved" };
        let row = d.item(root).unwrap().name.clone();
        lines.push(format!("review AL's {file}{} | {} | {row} {} -> {} (by hand {after_hand}) | {} | {mark}",
            if again { ", its edge picked again" } else { "" },
            if file == "driven-0" { "Sketch 2's opening moved inward" } else { "Loft 1 moved 12 inward" },
            shown(v0), shown(v1), if said.is_empty() { "nothing said".into() } else { said.join(" ; ") }));
    }
    // Review AL's eleventh read, finding 1 (N-316): a split that says nothing. The whole edge
    // picked and split (the cell "split, picked whole"); the other piece then dimensioned in the
    // sketch, which stores it by its ends and clears the notice; then the cut moved, so that
    // piece is found again by its own ends and the whole reference takes the only piece left:
    // the one rule answers Found with no pieces to choose among, and nothing is said. The
    // geometry is the tag's. Recorded as it is, for stage 3 (what it should say is a change
    // to the one rule's answer). Its routes: `pp-true-1` (the cut's X to 20, the 15 mm piece
    // dimensioned, X to -40: 75 to 15 mm of line, 2700 to 540 mm3), and `pp-true-3` and
    // `pp-false-3` (the 35 mm piece dimensioned, the circle moved to x -10: 55 to 35 mm, 1980
    // to 1260 mm3), on a face and on a free plane, made here by the table's own builders.
    for (file, kind, first, piece, last, hand) in [
        ("pp-true-1", Kind::FaceSketch, Some(20.), (35., 50.), Far::X(-40.), (2700., 540.)),
        ("pp-true-3", Kind::FaceSketch, None, (15., 50.), Far::Circle(-10.), (1980., 1260.)),
        ("pp-false-3", Kind::PlaneSketch, None, (15., 50.), Far::Circle(-10.), (1980., 1260.)),
    ] {
        let mut c = made(kind, Change::SplitWhole).unwrap();
        change(&mut c, Change::SplitWhole);
        if let Some(x) = first { c.d.set_position(c.tool, [x, 0., 0.]); }
        let split = built(kind, &c);
        if split.says.len() != 1 || !split.says[0].contains("has split; the line follows the piece nearer where it was") {
            faults.push(format!("{file}: before the piece is dimensioned it says {:?}", split.says));
        }
        dimension_piece(kind, &mut c, piece);
        let before = built(kind, &c);
        match &last {
            Far::X(x) => c.d.set_position(c.tool, [*x, 0., 0.]),
            Far::Circle(x) => { let p = centre(&c.d, c.s2, [10., -20.]); c.d.sketch_move_point(c.s2, p, [*x, -20.]).unwrap(); }
        }
        let after = built(kind, &c);
        for (when, v, h) in [("dimensioned", before.value, hand.0), ("moved", after.value, hand.1)] {
            if v.is_none_or(|v| (v - h).abs() > 1e-3) { faults.push(format!("{file}: Extrude 3 {when} is {}, by hand {h}", shown(v))); }
        }
        let said: Vec<String> = before.failing.iter().chain(&before.says).chain(&after.failing).chain(&after.says).cloned().collect();
        let same = before.value.zip(after.value).is_some_and(|(a, b)| (a - b).abs() < 1e-6);
        let mark = if !said.is_empty() { "said" } else if same { "silent and the same number" } else { "silent and a number moved" };
        let route = match last {
            Far::X(x) => format!("split, the cut's X to {}, the other {} mm piece dimensioned, X to {x}", first.unwrap(), piece.1 - piece.0),
            Far::Circle(x) => format!("split, the other {} mm piece dimensioned, the circle to x {x}", piece.1 - piece.0),
        };
        lines.push(format!("review AL's {file} (eleventh read) | {} | {route} | Extrude 3 {} -> {} (by hand {}) | {} | {mark}",
            kind.label(), shown(before.value), shown(after.value), hand.1, if said.is_empty() { "nothing said".into() } else { said.join(" ; ") }));
    }
    // `loftnames1` (N-315): of the cells of the kinds by the changes, only those on a body of
    // triangles (no names) may move a number in silence.
    for l in lines.iter().filter(|l| !l.starts_with("review AL") && l.contains("| silent and a number moved")) {
        if !(l.contains("| end at a bent Sweep's side, moved |") || l.contains("| end at a three-section Loft's side, moved |")) {
            faults.push(format!("a number moved in silence on a body with names: {l}"));
        }
    }
    for k in DIFFERS { if !seen.contains(&(k.0, k.1)) { faults.push(format!("{}: the {} meets its hand figure now; take it from DIFFERS", k.0, k.1)); } }
    let counts = marks.iter().map(|(m, n)| format!("{m}: {n}")).collect::<Vec<_>>().join(", ");
    lines.push(format!("--- the {} cells of the kinds by the changes: {counts}", KINDS.len() * CHANGES.len()));
    let now = lines.join("\n");
    eprintln!("{now}");
    if let Ok(path) = std::env::var("REFSAY_TABLE") { std::fs::write(path, format!("{now}\n")).unwrap(); }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    let expected: Vec<&str> = TABLE.lines().collect();
    let differ: Vec<_> = lines.iter().zip(&expected).filter(|(a, b)| a.as_str() != **b)
        .map(|(a, b)| format!("  built:    {a}\n  recorded: {b}")).collect();
    assert_eq!(lines.len(), expected.len(), "the table has {} lines, the record {}", lines.len(), expected.len());
    assert!(differ.is_empty(), "{} of {} lines differ from the record:\n{}", differ.len(), lines.len(), differ.join("\n"));
}
