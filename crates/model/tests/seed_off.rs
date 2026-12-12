//! A feature repeat stands on what the row below it made (seedoff; decisions N-125 and the
//! architect's ruling of 2026-12-06). A row that is switched off made nothing; a feature repeat
//! that stands on a row that made nothing makes nothing and hands its stock on unchanged. So the
//! features cut or added are the seed's (if it is live) times the factor of each live repeat up
//! to the first row of the chain that is switched off; every repeat above that row repeats
//! nothing. A repeat never takes "whatever feature tops its input's recipe".
//!
//! The fault this holds: with the seed switched off, the first repeat handed on its stock and the
//! repeat above it repeated the feature that happened to top that stock. In the reviewer's
//! enclosure (by-hand 5) Mirror 2 mirrored Hole 2, the dia 5 hole through the 3 mm floor, across
//! XY: the 58.905 mm3 too few was one image of Hole 2 (pi x 2.5^2 x 3), not two M3 holes (one M3
//! hole, pi x 1.25^2 x 12, happens to be 58.905 too). A Mirror on a reference plane had no check
//! at all, so there one repeat deep was enough.
//!
//! The table is the product of the lists below, built of real documents through the document's
//! commands, each cell's body the display worker's final answer:
//! - `Seed`: every kind a feature repeat takes: a Hole on a face, a Hole at a sketch's points, a
//!   Hole from a plane, a Cut and a boss from a sketch on the part, a Rib;
//! - `Route`: every constructor of a feature repeat: a Mirror on a principal plane, on a
//!   reference plane, on a face; a Linear Pattern along an axis, an edge, a cylinder, a grid; a
//!   Circular Pattern about a chosen axis and about a pick;
//! - the chain: one, two or three repeats of the route;
//! - what is switched off: each single row of the chain (the seed among them), each pair, all;
//! - `Under`: what lies under the seed on the stock: nothing repeatable (the plate, one
//!   Extrude), another Hole, a Cut and a boss from a sketch on the part, a Rib, an earlier
//!   repeat (a Hole and its Linear Pattern).
//! Two tables cover them: every route by every chain and every switch by every `Under` (the seed
//! a Hole on a face), and every route by every chain and every switch by every `Seed` (another
//! Hole under it).
//!
//! The part: a plate 400 x 10 x 240 (x from -200 to 200, z from -120 to 120), extruded from a
//! sketch on Top with a square window 10 x 10 in its middle, whose four faces and four upright
//! edges are the faces a Mirror and the edges a Circular Pattern pick; the Linear Pattern along
//! a cylinder uses a plate extruded along Z from a side view with a round end (radius 5) at
//! x = 200 instead. The seed sits at (20, 15) on the top (30, 25 for the pick about a window
//! corner; 20, 0 on the round-ended plate), what lies under it at (-150, 90). Each level of a
//! chain moves its copies another way (the first along X, the second along Z, the third further),
//! so that the copies of two levels never touch each other, the window or what lies under the
//! seed, and stay on the plate: `copies` lays them out and the table checks that first.
//! Hand figures: a drill 4 x 6 deep with a flat floor removes 24 pi; the Cut, a circle r 3, 4
//! deep, 36 pi; the boss, r 3, 5 high, adds 45 pi; the Rib, a tent 12 wide and 6 high, 2 thick,
//! adds 72. Under the seed: a drill 6 x 5 deep removes 45 pi; the Cut r 4, 3 deep, 48 pi; the
//! boss r 4, 3 high, adds 48 pi; the Rib adds 72; the earlier repeat removes 90 pi.
//!
//! Each cell asserts: the final answer is exact and its volume is the hand figure within
//! 0.001 mm3; every repeat above the first switched-off row has no count and no copy left out
//! of its own and says it repeats nothing, every live repeat below it has its count of holes
//! cut; the saved document opens to the same bytes and builds the same body; switching every row
//! back on gives the first document back, byte for byte.
use solid_engine::{DisplayWorker, FacePick, Job, Mesh, MeshEngine, Outline, Plane, Segment, Solid, P3};
use solid_model::{Axis, CombineMode, Document, HoleSpec, ItemId, Kind, PatternDirection, PatternKind, PlaneSupport, Plane3, ReferencePlane};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Duration;

const HANG: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const CPU: Duration = Duration::from_secs(120);
const PLATE: f64 = 400. * 10. * 240. - 10. * 10. * 10.;
const UNDER_AT: [f64; 2] = [-150., 90.];
/// The ids of the first bodies of the chains in a batch of cells.
const FIRST: u64 = 1 << 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Seed { HoleFace, HolePoints, HolePlane, Cut, Boss, Rib }
const SEEDS: [Seed; 6] = [Seed::HoleFace, Seed::HolePoints, Seed::HolePlane, Seed::Cut, Seed::Boss, Seed::Rib];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Route { MirrorPlane, MirrorReference, MirrorFace, LinearAxis, LinearEdge, LinearCylinder, Grid, CircularAxis, CircularPick }
const ROUTES: [Route; 9] = [Route::MirrorPlane, Route::MirrorReference, Route::MirrorFace, Route::LinearAxis,
    Route::LinearEdge, Route::LinearCylinder, Route::Grid, Route::CircularAxis, Route::CircularPick];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Under { Plain, Hole, Cut, Boss, Rib, Repeat }
const UNDERS: [Under; 6] = [Under::Plain, Under::Hole, Under::Cut, Under::Boss, Under::Rib, Under::Repeat];

impl Seed {
    /// One feature's change of volume, by hand.
    fn unit(self) -> f64 {
        match self {
            Seed::HoleFace | Seed::HolePoints | Seed::HolePlane => -24. * PI,
            Seed::Cut => -36. * PI,
            Seed::Boss => 45. * PI,
            Seed::Rib => 72.,
        }
    }
    fn drills(self) -> bool { matches!(self, Seed::HoleFace | Seed::HolePoints | Seed::HolePlane) }
}

impl Under {
    fn volume(self) -> f64 {
        match self {
            Under::Plain => 0.,
            Under::Hole => -45. * PI,
            Under::Cut => -48. * PI,
            Under::Boss => 48. * PI,
            Under::Rib => 72.,
            Under::Repeat => -90. * PI,
        }
    }
}

impl Route {
    fn round_end(self) -> bool { self == Route::LinearCylinder }
    fn seed_at(self) -> [f64; 2] {
        match self {
            Route::CircularPick => [30., 25.],
            Route::LinearCylinder => [20., 0.],
            _ => [20., 15.],
        }
    }
    fn factor(self) -> u32 { if self == Route::Grid { 4 } else { 2 } }

    /// Where the copies of this route's level (1, 2 or 3) go, from where they stand. A pattern
    /// along a picked edge or cylinder may run either way along it: both are laid out.
    fn copies(self, level: usize, at: &[[f64; 2]], sign: f64) -> Vec<[f64; 2]> {
        let mut out = at.to_vec();
        let mirror_x = |o: f64| at.iter().map(move |p| [2. * o - p[0], p[1]]);
        let mirror_z = |o: f64| at.iter().map(move |p| [p[0], 2. * o - p[1]]);
        let shift = |d: [f64; 2]| at.iter().map(move |p| [p[0] + d[0], p[1] + d[1]]);
        let turn = |c: [f64; 2]| at.iter().map(move |p| [2. * c[0] - p[0], 2. * c[1] - p[1]]);
        match (self, level) {
            (Route::MirrorPlane | Route::MirrorReference, 1) => out.extend(mirror_x(0.)),
            (Route::MirrorPlane | Route::MirrorReference, 2) => out.extend(mirror_z(0.)),
            (Route::MirrorPlane | Route::MirrorReference, _) => out.extend(mirror_x(60.)),
            (Route::MirrorFace, 1) => out.extend(mirror_x(-5.)),
            (Route::MirrorFace, 2) => out.extend(mirror_z(-5.)),
            (Route::MirrorFace, _) => out.extend(mirror_x(5.)),
            (Route::LinearAxis, 1) => out.extend(shift([40., 0.])),
            (Route::LinearAxis, 2) => out.extend(shift([0., 30.])),
            (Route::LinearAxis, _) => out.extend(shift([80., 0.])),
            (Route::LinearEdge, 1) => out.extend(shift([40. * sign, 0.])),
            (Route::LinearEdge, 2) => out.extend(shift([0., 30. * sign])),
            (Route::LinearEdge, _) => out.extend(shift([80. * sign, 0.])),
            (Route::LinearCylinder, 1) => out.extend(shift([0., 25. * sign])),
            (Route::LinearCylinder, 2) => out.extend(shift([0., 50. * sign])),
            (Route::LinearCylinder, _) => out.extend(shift([0., 12. * sign])),
            (Route::Grid, level) => {
                let (a, b) = match level { 1 => (40., 30.), 2 => (80., 60.), _ => (20., -15.) };
                out.extend(shift([a, 0.]));
                out.extend(shift([0., b]));
                out.extend(shift([a, b]));
            }
            (Route::CircularAxis, 1) => out.extend(turn([0., 0.])),
            (Route::CircularAxis, 2) => out.extend(turn([60., 0.])),
            (Route::CircularAxis, _) => out.extend(turn([0., -30.])),
            (Route::CircularPick, 1) => out.extend(turn([5., 5.])),
            (Route::CircularPick, 2) => out.extend(turn([-5., 5.])),
            (Route::CircularPick, _) => out.extend(turn([5., -5.])),
        }
        out
    }
}

/// The chain's copies of two levels stand apart, off the window and what lies under the seed,
/// and on the plate, either way a picked direction runs (the precondition of the hand figures).
#[test]
fn the_layout_keeps_every_two_levels_of_copies_apart_and_on_the_plate() {
    for route in ROUTES {
        for sign in [1., -1.] {
            let mut at = vec![route.seed_at()];
            for level in 1..=3 {
                at = route.copies(level, &at, sign);
                let apart = |a: [f64; 2], b: [f64; 2], d: f64| (a[0] - b[0]).abs() >= d || (a[1] - b[1]).abs() >= d;
                for (i, a) in at.iter().enumerate() {
                    assert!(a[0].abs() <= 200. - 7. && a[1].abs() <= 120. - 7., "{route:?} level {level}: {a:?} leaves the plate");
                    if level == 3 { continue; }
                    assert!(apart(*a, [0., 0.], 12.) || route.round_end(), "{route:?} level {level}: {a:?} meets the window");
                    assert!(apart(*a, UNDER_AT, 20.), "{route:?} level {level}: {a:?} meets what lies under the seed");
                    for b in &at[i + 1..] {
                        assert!(apart(*a, *b, 13.), "{route:?} level {level}: {a:?} and {b:?} touch");
                    }
                }
            }
        }
    }
}

fn exact(doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = MeshEngine::new().build_within(&doc.tagged_solid_of(id).unwrap(), CPU).unwrap_or_else(|e| panic!("{}", e.message));
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

/// The display worker's final answers for these bodies (decision N-078: never the first).
fn finals(bodies: Vec<(u64, Solid)>) -> HashMap<u64, Result<Arc<Mesh>, String>> {
    let (wake, woken) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    let count = bodies.len();
    worker.submit(Job { revision: 1, bodies });
    let mut out = HashMap::new();
    loop {
        if let Some((built, last)) = worker.poll() {
            if last { out.extend(built.bodies.into_iter().map(|(id, r)| (id, r.map_err(|e| e.message)))); }
            if out.len() == count { return out; }
            continue;
        }
        if let Some(failure) = worker.take_failure() { panic!("the display worker stopped: {failure}"); }
        woken.recv_timeout(HANG).unwrap_or_else(|_| panic!("waited {} s for the final answer of {count} bodies", HANG.as_secs()));
    }
}

fn top_face(doc: &Document, body: ItemId) -> (Arc<Mesh>, usize) {
    let mesh = exact(doc, body);
    let face = mesh.face_at([UNDER_AT[0] - 30., 10., UNDER_AT[1] - 30.], [0., 1., 0.]).expect("the plate's top") as usize;
    (mesh, face)
}

/// A sketch on the plate's top, and how a point of the top (x, z) is written in it.
fn top_sketch(doc: &mut Document, body: ItemId) -> (ItemId, impl Fn([f64; 2]) -> [f64; 2]) {
    let (mesh, face) = top_face(doc, body);
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let (u, v, _) = frame.axes();
    let o = frame.position;
    (sketch, move |p: [f64; 2]| {
        let d = [p[0] - o[0], 10. - o[1], p[1] - o[2]];
        let dot = |a: P3| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
        [dot(u), dot(v)]
    })
}

/// A sketch on a plane parallel to a principal plane, and how a world point is written in it.
fn plane_sketch(doc: &mut Document, plane: Plane, offset: f64) -> (ItemId, impl Fn(P3) -> [f64; 2]) {
    let id = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(plane), offset }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(id).unwrap();
    let (u, v, _) = solid_engine::plane_axes(plane);
    (sketch, move |p: P3| {
        let dot = |a: P3| a[0] * p[0] + a[1] * p[1] + a[2] * p[2];
        [dot(u), dot(v)]
    })
}

fn plate(doc: &mut Document, round_end: bool) -> ItemId {
    if round_end {
        let sketch = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(sketch, Outline::Path { start: [-200., 0.], segments: vec![
            Segment::Line { to: [200., 0.] },
            Segment::Arc { through: [205., 5.], to: [200., 10.] },
            Segment::Line { to: [-200., 10.] },
        ] }).unwrap();
        let id = doc.extrude(sketch, 240.).unwrap();
        assert!(doc.set_extrude(id, 240., true));
        id
    } else {
        let sketch = doc.add_sketch(Plane::Xz);
        doc.try_sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [400., 240.] }).unwrap();
        doc.try_sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        doc.extrude(sketch, 10.).unwrap()
    }
}

/// A Rib under a tent of two lines in the plane z = at[1], 12 wide and 6 high on the top.
fn rib(doc: &mut Document, body: ItemId, at: [f64; 2]) -> ItemId {
    let (sketch, local) = plane_sketch(doc, Plane::Xy, at[1]);
    let p = |x: f64, y: f64| local([x, y, at[1]]);
    doc.sketch_add_path(sketch, p(at[0] - 6., 10.), &[Segment::Line { to: p(at[0], 16.) }, Segment::Line { to: p(at[0] + 6., 10.) }], &[]).unwrap();
    let kind = Kind::Rib { source: body, sketch, thickness: 2., flipped: false };
    doc.commit_built_section(doc.revision(), &kind).unwrap()
}

fn circle_feature(doc: &mut Document, body: ItemId, at: [f64; 2], radius: f64, mode: CombineMode, height: f64) -> ItemId {
    let (sketch, local) = top_sketch(doc, body);
    doc.try_sketch_add(sketch, Outline::Circle { center: local(at), radius }).unwrap();
    doc.extrude_on_body(mode, body, sketch, height).unwrap().0
}

fn under(doc: &mut Document, body: ItemId, under: Under) -> ItemId {
    let at = UNDER_AT;
    let drill = |doc: &mut Document| doc.hole(body, 6., Some(5.), FacePick { point: [at[0], 10., at[1]], normal: [0., 1., 0.] }).unwrap();
    match under {
        Under::Plain => body,
        Under::Hole => drill(doc),
        Under::Cut => circle_feature(doc, body, at, 4., CombineMode::Cut, -3.),
        Under::Boss => circle_feature(doc, body, at, 4., CombineMode::Union, 3.),
        Under::Rib => rib(doc, body, at),
        Under::Repeat => {
            let hole = drill(doc);
            doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap()
        }
    }
}

fn seed(doc: &mut Document, body: ItemId, seed: Seed, at: [f64; 2]) -> ItemId {
    match seed {
        Seed::HoleFace => doc.hole(body, 4., Some(6.), FacePick { point: [at[0], 10., at[1]], normal: [0., 1., 0.] }).unwrap(),
        Seed::HolePoints => {
            let (sketch, local) = top_sketch(doc, body);
            doc.sketch_add_point(sketch, local(at), &[]).unwrap();
            doc.hole_at_sketch_points(body, sketch, HoleSpec::default(), 4., Some(6.)).unwrap()
        }
        Seed::HolePlane => {
            let (sketch, local) = plane_sketch(doc, Plane::Xz, 30.);
            doc.sketch_add_point(sketch, local([at[0], 30., at[1]]), &[]).unwrap();
            doc.hole_at_sketch_points(body, sketch, HoleSpec::default(), 4., Some(6.)).unwrap()
        }
        Seed::Cut => circle_feature(doc, body, at, 3., CombineMode::Cut, -4.),
        Seed::Boss => circle_feature(doc, body, at, 3., CombineMode::Union, 5.),
        Seed::Rib => rib(doc, body, at),
    }
}

/// The face of the input's mesh at this point, by its outward normal.
fn face(mesh: &Mesh, point: P3, normal: P3) -> solid_engine::PickName {
    let i = mesh.face_at(point, normal).unwrap_or_else(|| panic!("no face at {point:?}"));
    mesh.face_name(i as usize).unwrap().clone()
}

fn edge(mesh: &Mesh, point: P3) -> usize {
    mesh.edge_at(point).unwrap_or_else(|| panic!("no edge at {point:?}")) as usize
}

/// Add the route's repeat of `level` on `input`; the new row.
fn repeat(doc: &mut Document, input: ItemId, route: Route, level: usize) -> ItemId {
    let whole = doc.default_whole_repeat(input);
    assert!(!whole, "a feature repeat");
    let id = match route {
        Route::MirrorPlane => {
            let (plane, offset) = match level { 1 => (Plane3::Yz, 0.), 2 => (Plane3::Xy, 0.), _ => (Plane3::Yz, 60.) };
            doc.mirror_with_mode(input, plane, offset, true, false)
        }
        Route::MirrorReference => {
            let (plane, offset) = match level { 1 => (Plane::Yz, 0.), 2 => (Plane::Xy, 0.), _ => (Plane::Yz, 60.) };
            let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(plane), offset }, vec![]).unwrap();
            doc.mirror_on_plane(input, plane)
        }
        Route::MirrorFace => {
            let mesh = exact(doc, input);
            let (point, normal) = match level {
                1 => ([-5., 5., 0.], [1., 0., 0.]),
                2 => ([0., 5., -5.], [0., 0., 1.]),
                _ => ([5., 5., 0.], [-1., 0., 0.]),
            };
            doc.mirror_on_face(input, face(&mesh, point, normal))
        }
        Route::LinearAxis => {
            let (axis, spacing) = match level { 1 => (Axis::X, 40.), 2 => (Axis::Z, 30.), _ => (Axis::X, 80.) };
            doc.pattern(input, PatternKind::Linear { axis, spacing, count: 2 })
        }
        Route::LinearEdge => {
            let mesh = exact(doc, input);
            let (point, spacing) = match level { 1 => ([0., 10., 120.], 40.), 2 => ([200., 10., 0.], 30.), _ => ([0., 10., 120.], 80.) };
            let straight = mesh.straight_edge_name(edge(&mesh, point)).unwrap();
            doc.pattern_on_edge(input, spacing, 2, straight)
        }
        Route::LinearCylinder => {
            let mesh = exact(doc, input);
            let spacing = match level { 1 => 25., 2 => 50., _ => 12. };
            doc.pattern_along_cylinder(input, spacing, 2, face(&mesh, [205., 5., -100.], [1., 0., 0.]))
        }
        Route::Grid => {
            let (a, b) = match level { 1 => (40., 30.), 2 => (80., 60.), _ => (20., -15.) };
            doc.pattern(input, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: a, count: 2,
                second: PatternDirection { axis: Axis::Z, spacing: b, count: 2 } })
        }
        Route::CircularAxis => {
            let center = match level { 1 => [0., 0., 0.], 2 => [60., 0., 0.], _ => [0., 0., -30.] };
            doc.pattern(input, PatternKind::Circular { axis: Axis::Y, center, angle: 360., count: 2 })
        }
        Route::CircularPick => {
            let mesh = exact(doc, input);
            let corner = match level { 1 => [5., 5.], 2 => [-5., 5.], _ => [5., -5.] };
            let i = edge(&mesh, [corner[0], 5., corner[1]]);
            let name = mesh.edge_name_at(i, [corner[0], 5., corner[1]]).unwrap();
            doc.pattern_about_pick(input, 360., 2, name)
        }
    };
    let id = id.unwrap_or_else(|| panic!("{route:?} level {level} was not made"));
    assert_eq!(doc.item(id).unwrap().kind.whole_body(), Some(false), "{route:?}: a feature repeat");
    id
}

/// One chain: its document, the plate's volume with what lies under the seed, and its rows
/// (the seed, then each repeat).
struct Chain {
    seed: Seed,
    under: Under,
    route: Route,
    file: String,
    rows: Vec<ItemId>,
    stock: f64,
}

fn chains(seed_kind: Seed, under_kind: Under, route: Route) -> Vec<Chain> {
    let mut doc = Document::new();
    let body = plate(&mut doc, route.round_end());
    let base = if route.round_end() { 400. * 10. * 240. + 12.5 * PI * 240. } else { PLATE };
    let body = under(&mut doc, body, under_kind);
    let mut rows = vec![seed(&mut doc, body, seed_kind, route.seed_at())];
    let mut out = Vec::new();
    for level in 1..=3 {
        let id = repeat(&mut doc, *rows.last().unwrap(), route, level);
        rows.push(id);
        out.push(Chain { seed: seed_kind, under: under_kind, route, file: doc.to_json(), rows: rows.clone(), stock: base + under_kind.volume() });
    }
    out
}

/// Each single row, each pair, all (the rows by their place in the chain: 0 is the seed).
fn switches(rows: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = (0..rows).map(|i| vec![i]).collect();
    for i in 0..rows { for j in i + 1..rows { out.push(vec![i, j]); } }
    if rows > 2 { out.push((0..rows).collect()); }
    out
}

struct Cell<'a> {
    chain: &'a Chain,
    off: Vec<usize>,
    doc: Document,
}

impl Cell<'_> {
    fn name(&self) -> String {
        let c = self.chain;
        format!("{:?} on {:?} under {:?}, {} deep, off {:?}", c.seed, c.route, c.under, c.rows.len() - 1, self.off)
    }
    /// The first row switched off, by its place.
    fn first_off(&self) -> usize { *self.off.iter().min().unwrap() }
    /// Features cut or added: the seed's times each live repeat's factor below the first row off.
    fn features(&self) -> u32 {
        (1..self.first_off()).fold(u32::from(self.first_off() > 0), |n, _| n * self.chain.route.factor())
    }
    fn hand(&self) -> f64 { self.chain.stock + f64::from(self.features()) * self.chain.seed.unit() }
}

fn root(doc: &Document) -> ItemId {
    let roots: Vec<_> = doc.roots().into_iter().filter(|i| i.is_body()).map(|i| i.id).collect();
    assert_eq!(roots.len(), 1);
    roots[0]
}

/// Builds and checks every cell of these chains; the names of the cells whose part is wrong.
fn run(chains: &[Chain]) -> Vec<String> {
    let mut cells = Vec::new();
    for chain in chains {
        for off in switches(chain.rows.len()) {
            let mut doc = Document::from_json(&chain.file).unwrap();
            for &i in &off { assert!(doc.set_suppressed(chain.rows[i], true)); }
            cells.push(Cell { chain, off, doc });
        }
    }
    // Each cell's document, and the same saved and opened again.
    let bodies = cells.iter().enumerate().flat_map(|(i, c)| {
        let opened = Document::from_json(&c.doc.to_json()).unwrap();
        [(2 * i as u64, c.doc.tagged_solid_of(root(&c.doc)).unwrap()), (2 * i as u64 + 1, opened.tagged_solid_of(root(&opened)).unwrap())]
    }).collect();
    let mut bodies: Vec<_> = bodies;
    // The first body of each chain, every row on: exact, each repeat with its whole count.
    for (i, chain) in chains.iter().enumerate() {
        let doc = Document::from_json(&chain.file).unwrap();
        bodies.push((FIRST + i as u64, doc.tagged_solid_of(root(&doc)).unwrap()));
    }
    let built = finals(bodies);
    for (i, chain) in chains.iter().enumerate() {
        let name = format!("{:?} on {:?} under {:?}, {} deep, every row on", chain.seed, chain.route, chain.under, chain.rows.len() - 1);
        let mesh = built[&(FIRST + i as u64)].as_ref().unwrap_or_else(|e| panic!("{name}: failed: {e}"));
        assert!(mesh.exact, "{name}: not exact");
        if chain.seed.drills() {
            for (place, &row) in chain.rows.iter().enumerate().skip(1) {
                let n = chain.route.factor().pow(place as u32);
                assert!(mesh.hole_counts.iter().any(|c| c.owner == row && c.of == n), "{name}: row {place}: {:?}", mesh.hole_counts);
            }
        }
    }
    let mut wrong = Vec::new();
    for (i, cell) in cells.iter_mut().enumerate() {
        let name = cell.name();
        let mesh = match &built[&(2 * i as u64)] {
            Ok(mesh) if mesh.exact => mesh,
            Ok(mesh) => { wrong.push(format!("{name}: not exact: {:?}", mesh.approximation_reason())); continue; }
            Err(e) => { wrong.push(format!("{name}: failed: {e}")); continue; }
        };
        if (mesh.volume - cell.hand()).abs() > 1e-3 {
            wrong.push(format!("{name}: {:.3} for {:.3}", mesh.volume, cell.hand()));
            continue;
        }
        let rows = &cell.chain.rows;
        let first = cell.first_off();
        for (place, &row) in rows.iter().enumerate().skip(1) {
            let counted: Vec<_> = mesh.hole_counts.iter().filter(|c| c.owner == row).collect();
            let left = mesh.left_out.iter().filter(|c| c.owner == row).count();
            if place >= first {
                if !counted.is_empty() || left > 0 {
                    wrong.push(format!("{name}: right volume, but row {place} is counted: {counted:?}, {left} left out"));
                }
                assert!(cell.doc.item(row).unwrap().suppressed || cell.doc.repeats_nothing(row), "{name}: row {place} says it repeats");
                // seed1 (N-203): the row it names is the nearest row below it that is off.
                let nearest = cell.off.iter().copied().filter(|&o| o < place).max().map(|o| rows[o]);
                assert_eq!(cell.doc.repeats_nothing_for(row), nearest, "{name}: row {place} names the wrong row");
            } else {
                assert!(!cell.doc.repeats_nothing(row), "{name}: row {place} says it repeats nothing");
                assert_eq!(cell.doc.repeats_nothing_for(row), None, "{name}: row {place} names a row");
                if cell.chain.seed.drills() {
                    let n = cell.chain.route.factor().pow(place as u32);
                    assert!(matches!(counted.as_slice(), [c] if c.cut == n && c.of == n), "{name}: row {place} counts {counted:?}, not {n} of {n}");
                }
            }
        }
        // Saved in this state, it opens to the same document and the same body.
        let saved = cell.doc.to_json();
        assert_eq!(Document::from_json(&saved).unwrap().to_json(), saved, "{name}: the saved file");
        let opened = built[&(2 * i as u64 + 1)].as_ref().unwrap_or_else(|e| panic!("{name}: opened again, failed: {e}"));
        assert!(opened.exact && opened.volume == mesh.volume && opened.face_info.len() == mesh.face_info.len(),
            "{name}: opened again, {} ({} faces) for {} ({} faces)", opened.volume, opened.face_info.len(), mesh.volume, mesh.face_info.len());
        // Every row back on: the first document, byte for byte, so its first body and counts.
        for &i in &cell.off { assert!(cell.doc.set_suppressed(rows[i], false)); }
        assert_eq!(cell.doc.to_json(), cell.chain.file, "{name}: switched back on");
    }
    wrong
}

/// The two tables of one route: every `Under` under a Hole on a face, every `Seed` over another
/// Hole.
fn table(route: Route) {
    let mut all = Vec::new();
    for under in UNDERS { all.extend(chains(Seed::HoleFace, under, route)); }
    for seed in SEEDS.into_iter().filter(|&s| s != Seed::HoleFace) { all.extend(chains(seed, Under::Hole, route)); }
    let wrong = run(&all);
    let cells: usize = all.iter().map(|c| switches(c.rows.len()).len()).sum();
    println!("seedoff {route:?}: {cells} cells, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{route:?}: {} of {cells} cells build a wrong part or count a row that made nothing:\n{}", wrong.len(), wrong.join("\n"));
}

#[test] fn mirror_on_a_principal_plane() { table(Route::MirrorPlane) }
#[test] fn mirror_on_a_reference_plane() { table(Route::MirrorReference) }
#[test] fn mirror_on_a_face() { table(Route::MirrorFace) }
#[test] fn linear_pattern_along_an_axis() { table(Route::LinearAxis) }
#[test] fn linear_pattern_along_an_edge() { table(Route::LinearEdge) }
#[test] fn linear_pattern_along_a_cylinder() { table(Route::LinearCylinder) }
#[test] fn linear_pattern_in_a_grid() { table(Route::Grid) }
#[test] fn circular_pattern_about_a_chosen_axis() { table(Route::CircularAxis) }
#[test] fn circular_pattern_about_a_picked_edge() { table(Route::CircularPick) }

/// The reviewer's enclosure (by-hand 5; review AA): Hole 1, an M3 tapped hole 2.5 x 12 on a
/// boss, stands on Hole 2 (dia 5 through the 3 mm floor); Mirror 1 repeats it across YZ, Mirror 2
/// repeats Mirror 1 across XY. With Hole 1 off, `main` cut one image of Hole 2 across XY
/// (pi x 2.5^2 x 3 = 58.905 mm3; one M3 hole, pi x 1.25^2 x 12, is 58.905 as well) and read
/// "Mirror 2 (2 of 2 cut)". The part with Hole 1 and both Mirrors deleted is 78209.394.
#[test]
fn the_reviewers_enclosure_with_hole_1_off_is_the_enclosure_without_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/seed_off/enclosure-utn.solid");
    let file = std::fs::read_to_string(&path).unwrap();
    let (hole, first, second) = (8, 9, 10);
    let one = PI * 1.25 * 1.25 * 12.;
    let mut deleted = Document::from_json(&file).unwrap();
    for id in [second, first, hole] { deleted.delete_features(&[id]).unwrap(); }
    // Each switch, and the M3 holes it leaves: 4 every row on; Mirror 1 off stops the chain
    // there (`main`'s rule for a repeat in the middle, kept).
    let cases: [(&[ItemId], f64); 8] = [(&[], 4.), (&[hole], 0.), (&[first], 1.), (&[second], 2.), (&[hole, first], 0.),
        (&[hole, second], 0.), (&[first, second], 1.), (&[hole, first, second], 0.)];
    let docs: Vec<Document> = cases.iter().map(|(off, _)| {
        let mut doc = Document::from_json(&file).unwrap();
        for &id in *off { assert!(doc.set_suppressed(id, true)); }
        doc
    }).collect();
    let mut bodies: Vec<_> = docs.iter().enumerate().map(|(i, d)| (i as u64, d.tagged_solid_of(root(d)).unwrap())).collect();
    bodies.push((99, deleted.tagged_solid_of(root(&deleted)).unwrap()));
    let built = finals(bodies);
    let without = built[&99].as_ref().unwrap();
    assert!(without.exact && (without.volume - 78209.394).abs() < 5e-4, "{}", without.volume);
    for (i, (off, holes)) in cases.iter().enumerate() {
        let mesh = built[&(i as u64)].as_ref().unwrap();
        let hand = without.volume - holes * one;
        assert!(mesh.exact && (mesh.volume - hand).abs() < 1e-3, "off {off:?}: {:.3} for {hand:.3}", mesh.volume);
        let counts: Vec<_> = mesh.hole_counts.iter().filter(|c| c.owner == first || c.owner == second).map(|c| (c.owner, c.cut, c.of)).collect();
        let want: Vec<(u64, u32, u32)> = match *holes as u32 { 4 => vec![(first, 2, 2), (second, 4, 4)], 2 => vec![(first, 2, 2)], _ => vec![] };
        let mut counts = counts; counts.sort();
        assert_eq!(counts, want, "off {off:?}");
        assert_eq!(docs[i].repeats_nothing(second), off.contains(&hole) || off.contains(&first), "off {off:?}");
        // seed1 (N-203): the nearest row below that is off is the one named.
        let nearest = if off.contains(&first) { Some(first) } else if off.contains(&hole) { Some(hole) } else { None };
        assert_eq!(docs[i].repeats_nothing_for(second), nearest, "off {off:?}");
        assert_eq!(docs[i].repeats_nothing_for(first), off.contains(&hole).then_some(hole), "off {off:?}");
    }
}

/// The other ways a seed hands on nothing, found in the code (`build_history`): it fails with a
/// reason (a Rib open on its side), or it is a Hole that meets no material (moved over the
/// window, "The hole axis no longer meets the body"). Each passes its stock on, and every repeat
/// above it fails with "... failed, so there is no feature to repeat" and passes its stock on:
/// the part is the plate with what lies under the seed. `main` does the same (run with the
/// repair out). Ruled out: rolled back, because rolling back at a row rolls back every row above
/// it, so no repeat stands above a seed that is rolled back (asserted here too).
#[test]
fn a_seed_that_fails_or_meets_no_material_hands_on_nothing_through_every_route() {
    for route in ROUTES {
        for how in ["a Rib open on its side", "a Hole over the window"] {
            let mut doc = Document::new();
            let body = plate(&mut doc, route.round_end());
            let stock = if route.round_end() { 400. * 10. * 240. + 12.5 * PI * 240. } else { PLATE } + Under::Hole.volume();
            let body = under(&mut doc, body, Under::Hole);
            let first = seed(&mut doc, body, if how.contains("Rib") { Seed::Rib } else { Seed::HoleFace }, route.seed_at());
            let mut rows = vec![first];
            for level in 1..=2 { let id = repeat(&mut doc, *rows.last().unwrap(), route, level); rows.push(id); }
            if how.contains("Rib") {
                assert!(doc.set_rib(first, 2., true));
            } else {
                let over = if route.round_end() { [210., 10., 0.] } else { [0., 10., 0.] };
                assert!(doc.set_hole_pick(first, FacePick { point: over, normal: [0., 1., 0.] }));
            }
            let id = root(&doc);
            let name = format!("{how} under {route:?}");
            let history = doc.build_history(id, &mut MeshEngine::new(), &|| false).unwrap();
            for (place, row) in rows.iter().enumerate() {
                assert!(history.omitted.contains(row), "{name}: row {place} is not passed over");
                let reason = history.rows[row].reason().unwrap_or_else(|| panic!("{name}: row {place} has no reason"));
                if place > 0 { assert!(reason.ends_with("failed, so there is no feature to repeat"), "{name}: row {place}: {reason}"); }
            }
            let part = history.rows[&id].mesh.as_ref().unwrap_or_else(|| panic!("{name}: no part"));
            assert!(part.exact && (part.volume - stock).abs() < 1e-3, "{name}: {} for {stock}", part.volume);
            let rolled = doc.rolled_back_rows(first);
            assert!(rows.iter().all(|r| rolled.contains(r)), "{name}: a repeat stands above the bar");
        }
    }
}

/// Review AB's files (`reviewAB/probes/variants.py`, `variants2.py`, from the enclosure): the
/// chain over Hole 1 made Mirror-Mirror (MM), Mirror alone (M, Mirror 2 deleted so Cut 3 fails
/// in every build), Linear (L), Circular (C), Linear-Linear (LL), Mirror over Linear (ML), Linear
/// over Mirror (LM), Circular over Mirror (CM), a Mirror on Plane 1 on YZ (RP) and on XY (RPxy),
/// on a face offset -70 and +70 (F70n, F70p), on YZ with Mirror 2 off (Y); each with every row
/// on, the seed off, Mirror 1 off, the seed's face name broken. D6: Hole 2 made dia 6, so an
/// image of Hole 2 (pi x 9 x 3) differs from an M3 hole (pi x 1.5625 x 12). Each figure is the
/// reviewer's on v0.34's tag build or on the candidate where the two agree; the seed off is the
/// part with no Hole 1 copies (78209.394, 78809.394 where Cut 3 fails, 78183.476 for D6). No row
/// over a row that is off has a count.
#[test]
fn review_ab_files_hold_their_figures() {
    let (none, cut3_fails, d6) = (78209.394, 78809.394, 78183.476);
    let m3 = PI * 1.25 * 1.25 * 12.;
    let mut cells: Vec<(String, f64)> = Vec::new();
    // In these files an M3 hole (pi x 1.25^2 x 12) and one image of Hole 2 (pi x 2.5^2 x 3) are
    // both 58.905 mm3, so an `-on` or `-m1sup` cell cannot tell a copy of the wrong feature from
    // the right one by its volume; only the D6 cells (Hole 2 made dia 6) can. The generated
    // table above gives every feature a volume of its own.
    for (shape, on, m1sup, fails) in [("MM", none - 4. * m3, none - m3, none), ("M", cut3_fails - 2. * m3, cut3_fails - m3, cut3_fails),
        ("L", cut3_fails - m3, cut3_fails - m3, cut3_fails), ("C", cut3_fails - 2. * m3, cut3_fails - m3, cut3_fails),
        ("LL", none - 2. * m3, none - m3, none), ("ML", none - 2. * m3, none - m3, none),
        ("LM", none - 4. * m3, none - m3, none), ("CM", none - 4. * m3, none - m3, none)] {
        let seedsup = if matches!(shape, "M" | "L" | "C") { cut3_fails } else { none };
        cells.extend([(format!("{shape}-on"), on), (format!("{shape}-seedsup"), seedsup), (format!("{shape}-m1sup"), m1sup), (format!("{shape}-seedfail"), fails)]);
    }
    for (name, on) in [("Y", none - 2. * m3), ("F70n", none - 2. * m3), ("F70p", none - m3), ("RP", none - 2. * m3), ("RPxy", none - 2. * m3)] {
        cells.extend([(format!("{name}-on"), on), (format!("{name}-seedsup"), none)]);
    }
    cells.extend([("RPxy-seedfail".into(), none), ("allsup".into(), none), ("D6-allsup".into(), d6), ("D6-seedsup".into(), d6)]);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/seed_off/review_ab");
    let docs: Vec<Document> = cells.iter().map(|(name, _)| {
        Document::from_json(&std::fs::read_to_string(dir.join(format!("{name}.solid"))).unwrap()).unwrap_or_else(|e| panic!("{name}: {e:?}"))
    }).collect();
    let built = finals(docs.iter().enumerate().map(|(i, d)| (i as u64, d.tagged_solid_of(root(d)).unwrap())).collect());
    let mut wrong = Vec::new();
    for (i, (name, hand)) in cells.iter().enumerate() {
        let doc = &docs[i];
        // A part whose seed fails, or whose Cut 3 fails (Mirror 2 deleted), is built as the
        // window builds it: through its history, the failed rows passed over.
        let history;
        let mesh = match &built[&(i as u64)] {
            Ok(mesh) if mesh.exact => mesh,
            Ok(mesh) => { wrong.push(format!("{name}: not exact: {:?}", mesh.approximation_reason())); continue; }
            Err(_) => {
                history = doc.build_history(root(doc), &mut MeshEngine::new(), &|| false).unwrap();
                match history.rows[&root(doc)].mesh.as_ref() {
                    Some(mesh) if mesh.exact => mesh,
                    other => { wrong.push(format!("{name}: through its history: {:?}", other.map(|m| m.approximation_reason()))); continue; }
                }
            }
        };
        if (mesh.volume - hand).abs() > 1e-3 { wrong.push(format!("{name}: {:.3} for {hand:.3}", mesh.volume)); }
        let off = |id: ItemId| doc.item(id).is_some_and(|it| it.suppressed);
        for row in [9, 10] {
            let below_off = (row == 10 && (off(8) || off(9))) || (row == 9 && off(8));
            if doc.item(row).is_none() || off(row) || !below_off { continue; }
            let counted: Vec<_> = mesh.hole_counts.iter().filter(|c| c.owner == row).map(|c| (c.cut, c.of)).collect();
            if !counted.is_empty() { wrong.push(format!("{name}: row {row} repeats nothing but counts {counted:?}")); }
            if !doc.repeats_nothing(row) { wrong.push(format!("{name}: row {row} is not said to repeat nothing")); }
            // seed1 (N-203): the nearest row below that is off is the one named.
            let nearest = if row == 10 && off(9) { 9 } else { 8 };
            if doc.repeats_nothing_for(row) != Some(nearest) {
                wrong.push(format!("{name}: row {row} names {:?}, not {nearest}", doc.repeats_nothing_for(row)));
            }
        }
    }
    println!("review AB: {} files, {} wrong", cells.len(), wrong.len());
    assert!(wrong.is_empty(), "{} of {} files:\n{}", wrong.len(), cells.len(), wrong.join("\n"));
}
