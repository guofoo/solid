//! The words for a pick on a copy, by construction (decision N-367, `loftnames1` round 6).
//!
//! The law: a number in the words for a pick is one the window shows under the same name, or
//! one a person would count on the part. Three reads found one that is not ("copy 202" of a
//! grid's copy, twice; "copy 5 of Hole 1" of the second of two bores). The bore at a sketch's
//! point is called by its point, by the name the window gives that point: Edit Sketch says
//! "Selected Point 4" and "Point 4 at (-6, 0)" and lists "Point on: Point 4, Horizontal axis",
//! and the Hole's notice says "The hole at Point 5 lands off the part" (measured on hidden
//! windows of this build); the number is the point's id, which is also what the name holds, so
//! the words stay true when another point is deleted or added.
//!
//! The table is generated from the lists that define the class:
//! - the kinds of repeat a name's instance can belong to (a Hole at a sketch's points alone; a
//!   Mirror; a Linear Pattern in one direction; one in two directions; a Circular Pattern);
//! - every place an instance enters a name in the engine: the drill of a Hole at a sketch's
//!   point (`bindings.rs`, the point's id; `exact/recipe.rs` puts it on the drill and
//!   `exact/names.rs` on the bore's wall), a Hole repeated as a feature (`repeat.rs` adds the
//!   repeat's slot to the drill's path; the same two places), a body repeated whole and a cut
//!   repeated as a feature (`exact/recipe.rs`, each copy; `exact/names.rs` translates it);
//! - the bodies (a Box drilled from a sketch on the plane at its top, a Loft's side drilled
//!   from a sketch on that side);
//! - the picks (a bore's wall, a face; its rim, an edge; for the cut, the cut's wall and rim);
//! - the readings (the selection's words, as the window takes them from `picked_surface`; the
//!   words Properties shows, `finish_edges` for a Chamfer's edge and the pick's words for a
//!   Shell's face; the description stored with the pick after Save and reopen; the failure's
//!   notice when the pick is gone), before and after the document is written and read back.
//!
//! The sketch's points are made so their ids are not in a row: points 2 and 3 are made and
//! deleted before the Hole; after the Hole (and the repeat), point 1 is deleted and point 5
//! added. Every expected sentence is typed here from where the bore and its copy stand, never
//! made by the words' own function. The grid's two tables (`gridwords.rs`) stay as they are.
use solid_engine::{Engine, FacePick, Mesh, MeshEngine, MeshHit, MeshPart, Outline, PickName, Plane, Plane3, RepeatKind};
use solid_model::{Axis, CombineMode, Document, HoleSpec, ItemId, Kind, PatternDirection, PatternKind};
use std::sync::Arc;

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }
fn rect(c: [f64; 2], w: f64, h: f64) -> Outline { Outline::Rect { center: c, size: [w, h] } }

fn sketch(d: &mut Document, z: f64, o: Outline) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, o).unwrap();
    s
}

type Map = Box<dyn Fn([f64; 3]) -> [f64; 3]>;
fn same() -> Map { Box::new(|p| p) }
fn shift(v: [f64; 3]) -> Map { Box::new(move |p| [p[0] + v[0], p[1] + v[1], p[2] + v[2]]) }
/// A quarter turn about the line along `axis` (0 x, 2 z) through `c`, by the right hand.
fn quarter(axis: usize, c: [f64; 3]) -> (Map, Map) {
    let turn = move |v: [f64; 3]| match axis {
        0 => [v[0], -v[2], v[1]],
        _ => [-v[1], v[0], v[2]],
    };
    (Box::new(move |p| { let q = turn([p[0] - c[0], p[1] - c[1], p[2] - c[2]]); [q[0] + c[0], q[1] + c[1], q[2] + c[2]] }), Box::new(turn))
}
/// The reflection in the plane across `axis` at `at`.
fn reflect(axis: usize, at: f64) -> (Map, Map) {
    (Box::new(move |mut p| { p[axis] = 2. * at - p[axis]; p }), Box::new(move |mut n| { n[axis] = -n[axis]; n }))
}

/// The two bodies: how a bore is drilled into each.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Body { Box, LoftSide }

impl Body {
    /// The world places (on the face drilled) of the points A, B and C, the drill's direction
    /// into the part, a direction across the bore, and how deep the wall is picked.
    fn places(self) -> ([[f64; 3]; 3], [f64; 3], [f64; 3], f64) {
        match self {
            // A plate 100 x 100, 20 thick; its top at z 20.
            Body::Box => ([[-10., 0., 20.], [10., 0., 20.], [0., 10., 20.]], [0., 0., -1.], [1., 0., 0.], 10.),
            // A cube Loft 60 on a side, its side along Line 2 at x 30.
            Body::LoftSide => ([[30., -10., 30.], [30., 10., 30.], [30., 0., 40.]], [-1., 0., 0.], [0., 1., 0.], 30.),
        }
    }

    /// The face the rim lies on, as the words say it.
    fn entry(self) -> (&'static str, &'static str) {
        match self { Body::Box => ("Extrude 1", "end"), Body::LoftSide => ("Loft 1", "Line 2") }
    }
}

/// The kinds of repeat, as a person makes each, generated from the closed list
/// (`RepeatKind::ALL`, which the enum itself writes) by a match with no default arm (copysay1): a
/// kind added to the list does not compile here until the table says how a document makes it.
fn kinds() -> Vec<&'static str> {
    RepeatKind::ALL.into_iter().filter_map(|kind| match kind {
        // A feature that makes no copies gives no instance on any document: the engine's table
        // (`finish.rs`) holds its words.
        RepeatKind::Uncounted => None,
        RepeatKind::SketchPoints => Some("alone"),
        RepeatKind::Mirror => Some("Mirror"),
        RepeatKind::LinearRow => Some("Linear Pattern"),
        RepeatKind::LinearGrid => Some("Linear Pattern in two directions"),
        RepeatKind::Circular => Some("Circular Pattern"),
    }).collect()
}

/// The place an instance of `seed` enters a name, alone (`whole` none) or under a repeat with its
/// Whole body tick: a match over the document's closed list of kinds of feature with no default
/// arm (copysay1), so a kind of feature added does not compile here until the table says whether
/// it is a route.
fn route(seed: &Kind, whole: Option<bool>) -> Option<&'static str> {
    match (seed, whole) {
        (Kind::Hole { sketch: Some(_), .. }, None) => Some("the Hole's drill at a point"),
        (Kind::Hole { sketch: Some(_), .. }, Some(false)) => Some("the Hole repeated as a feature"),
        (Kind::Hole { sketch: Some(_), .. }, Some(true)) => Some("the drilled body repeated whole"),
        (Kind::Combine { mode: CombineMode::Cut, .. }, Some(false)) => Some("a cut repeated as a feature"),
        // The cut alone has no instance; repeated whole it is a body repeated whole, the drilled
        // body's route.
        (Kind::Combine { mode: CombineMode::Cut, .. }, _) => None,
        // A Hole at a face pick has one bore and no instance of its own; repeated, it enters a
        // name as the Hole at points does (the route of its repeat, `repeat.rs`).
        (Kind::Hole { sketch: None, .. }, _) => None,
        // These make no instance in a name of a face that a drill or a cut makes.
        (Kind::Imported(_) | Kind::Shape(_) | Kind::Sketch(_) | Kind::Plane(_) | Kind::Extrude { .. } | Kind::Rib { .. }
            | Kind::Sweep { .. } | Kind::Loft { .. } | Kind::Revolve { .. } | Kind::Fillet { .. } | Kind::Chamfer { .. }
            | Kind::Shell { .. } | Kind::Combine { .. } | Kind::Pattern { .. } | Kind::Mirror { .. }, _) => None,
    }
}

/// The routes, generated: each seed the table makes (a Hole at a sketch's points, a Cut, made by
/// the document's commands so their kinds are its own), alone and under a repeat with Whole body
/// off and on, through [`route`].
fn routes() -> Vec<&'static str> {
    let mut found = vec![];
    for cut in [false, true] {
        let mut d = Document::new();
        let stock = plate(&mut d, Body::Box);
        let (seed, _) = seed(&mut d, Body::Box, stock, cut).unwrap();
        for whole in [None, Some(false), Some(true)] {
            if let Some(r) = route(&d.item(seed).unwrap().kind, whole) { if !found.contains(&r) { found.push(r); } }
        }
    }
    found
}

/// A copy: where a point of the original is in it, how a direction turns, and the words typed
/// for it after the owner's name.
struct Copy { at: Map, dir: Map, words: String }

/// The repeat `kind` of `seed` on `body` by `route`, made with the document's commands; and every
/// copy it makes, the original first. `None` where the kind does not meet the route.
fn repeat(d: &mut Document, seed: ItemId, body: Body, kind: &str, route: &str) -> Option<(ItemId, Vec<Copy>)> {
    let original = || Copy { at: same(), dir: same(), words: String::new() };
    let whole = route == "the drilled body repeated whole";
    if kind == "alone" { return (route == "the Hole's drill at a point").then(|| (seed, vec![original()])); }
    if route == "the Hole's drill at a point" { return None; }
    // A body repeated whole is copied clear of itself; a feature's copies land on the part.
    let (id, mut copies) = match (kind, body, whole) {
        ("Mirror", Body::Box, false) => { let (a, n) = reflect(1, -15.); (d.mirror_with_mode(seed, Plane3::Xz, -15., true, false)?, vec![Copy { at: a, dir: n, words: ", the copy of Mirror 1".into() }]) }
        ("Mirror", Body::LoftSide, false) => { let (a, n) = reflect(2, 22.); (d.mirror_with_mode(seed, Plane3::Xy, 22., true, false)?, vec![Copy { at: a, dir: n, words: ", the copy of Mirror 1".into() }]) }
        ("Mirror", Body::Box, true) => { let (a, n) = reflect(0, 60.); (d.mirror_with_mode(seed, Plane3::Yz, 60., true, true)?, vec![Copy { at: a, dir: n, words: ", the copy of Mirror 1".into() }]) }
        ("Mirror", Body::LoftSide, true) => { let (a, n) = reflect(0, 50.); (d.mirror_with_mode(seed, Plane3::Yz, 50., true, true)?, vec![Copy { at: a, dir: n, words: ", the copy of Mirror 1".into() }]) }
        ("Linear Pattern", _, _) => {
            let (axis, spacing, v) = match (body, whole) {
                (Body::Box, false) => (Axis::Y, 20., [0., 20., 0.]),
                (Body::LoftSide, false) => (Axis::Z, -15., [0., 0., -15.]),
                (Body::Box, true) => (Axis::X, 120., [120., 0., 0.]),
                (Body::LoftSide, true) => (Axis::X, 100., [100., 0., 0.]),
            };
            (d.pattern(seed, PatternKind::Linear { axis, spacing, count: 2 })?, vec![Copy { at: shift(v), dir: same(), words: ", copy 2 of Linear Pattern 1".into() }])
        }
        ("Linear Pattern in two directions", _, _) => {
            // The first direction's step `a` (columns) and the second's `b` (rows).
            let ((ax, sa, a), (bx, sb, b)) = match (body, whole) {
                (Body::Box, false) => ((Axis::X, 30., [30., 0., 0.]), (Axis::Y, 20., [0., 20., 0.])),
                (Body::LoftSide, false) => ((Axis::Z, -15., [0., 0., -15.]), (Axis::Y, 6., [0., 6., 0.])),
                (Body::Box, true) => ((Axis::X, 120., [120., 0., 0.]), (Axis::Y, 120., [0., 120., 0.])),
                (Body::LoftSide, true) => ((Axis::X, 100., [100., 0., 0.]), (Axis::Y, 100., [0., 100., 0.])),
            };
            let p = d.pattern(seed, PatternKind::LinearGrid { axis: Some(ax), spacing: sa, count: 2, second: PatternDirection { axis: bx, spacing: sb, count: 2 } })?;
            let cell = |c: f64, r: f64, words: &str| Copy { at: shift([a[0] * c + b[0] * r, a[1] * c + b[1] * r, a[2] * c + b[2] * r]), dir: same(), words: words.into() };
            (p, vec![cell(1., 0., ", the copy in row 1, column 2 of Linear Pattern 1"), cell(0., 1., ", the copy in row 2, column 1 of Linear Pattern 1"),
                cell(1., 1., ", the copy in row 2, column 2 of Linear Pattern 1")])
        }
        ("Circular Pattern", _, _) => {
            let (axis, centre, turn) = match (body, whole) {
                (Body::Box, false) => (Axis::Z, [0., -30., 0.], 2),
                (Body::LoftSide, false) => (Axis::X, [0., 0., 15.], 0),
                (Body::Box, true) => (Axis::Z, [0., -200., 0.], 2),
                (Body::LoftSide, true) => (Axis::Z, [0., -150., 0.], 2),
            };
            let (a, n) = quarter(turn, centre);
            (d.pattern(seed, PatternKind::Circular { axis, center: centre, angle: 90., count: 2 })?, vec![Copy { at: a, dir: n, words: ", copy 2 of Circular Pattern 1".into() }])
        }
        _ => unreachable!(),
    };
    // A Hole is repeated as a feature unless the route asks for the body.
    if whole && kind != "Mirror" { assert!(d.set_whole_body(id, true), "{kind}: whole body"); }
    copies.insert(0, original());
    Some((id, copies))
}

/// A sketch on the face drilled, and the inverse of its placement: a world point to the
/// sketch's (u, v).
fn drill_sketch(d: &mut Document, body: Body, stock: ItemId) -> (ItemId, Box<dyn Fn([f64; 3]) -> [f64; 2]>) {
    let s = match body {
        Body::Box => d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap(),
        Body::LoftSide => {
            let m = build(d, stock);
            let face = m.face_at([30., 0., 20.], [1., 0., 0.]).expect("the Loft's side along Line 2") as usize;
            let (name, grid, plane) = m.sketch_support(face).expect("a named flat side carries a sketch");
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let s = d.add_sketch(plane);
            d.attach_sketch(s, stock, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            s
        }
    };
    (s, sketch_frame(d, s, body))
}

/// A document of `body` drilled at the sketch's points 1 and 4 (2 and 3 made and deleted
/// first) and repeated; with `edited`, point 1 is then deleted and point 5 added (at C).
struct Made { d: Document, body: ItemId, sketch: ItemId, copies: Vec<Copy>, points: Vec<(u32, [f64; 3])> }

/// The stock: the plate or the Loft.
fn plate(d: &mut Document, body: Body) -> ItemId {
    match body {
        Body::Box => { let s = sketch(d, 0., rect([0.; 2], 100., 100.)); d.extrude(s, 20.).unwrap() }
        Body::LoftSide => {
            let a = sketch(d, 0., rect([0.; 2], 60., 60.));
            let b = sketch(d, 60., rect([0.; 2], 60., 60.));
            d.loft(&[a, b]).unwrap()
        }
    }
}

/// The seed on `stock`: with `cut`, a round tool 6 across through the plate at A, cut from it
/// (the plate only), else a Hole at the points 1 and 4 of a sketch on the face drilled. Its row
/// and its sketch (0 for the cut).
fn seed(d: &mut Document, body: Body, stock: ItemId, cut: bool) -> Option<(ItemId, ItemId)> {
    let ([a, b, _], ..) = body.places();
    Some(if cut {
        if body != Body::Box { return None; }
        let t = d.add_sketch_placed(Plane::Xy, [0., 0., -5.], [0.; 3]).unwrap();
        d.try_sketch_add(t, Outline::Circle { center: [a[0], a[1]], radius: 3. }).unwrap();
        let tool = d.extrude(t, 30.).unwrap();
        (d.combine(CombineMode::Cut, &[stock, tool]).unwrap(), 0)
    } else {
        let (s, local) = drill_sketch(d, body, stock);
        // Points 1 to 4; 2 and 3 deleted before the Hole, so its points are 1 and 4.
        let ids: Vec<u32> = [Some(a), None, None, Some(b)].iter().enumerate().map(|(k, p)| {
            let at = p.map_or([5. * k as f64, 5.], |p| local(p));
            d.sketch_add_point(s, at, &[]).unwrap()
        }).collect();
        assert_eq!(ids, [1, 2, 3, 4], "{body:?}: the sketch's point ids");
        d.sketch_remove_points(s, &[2, 3]).unwrap();
        (d.hole_at_sketch_points(stock, s, HoleSpec::default(), 4., None).unwrap(), s)
    })
}

fn made(body: Body, kind: &str, route: &str, edited: bool) -> Option<Made> {
    let mut d = Document::new();
    let stock = plate(&mut d, body);
    let ([a, b, c], ..) = body.places();
    let (seed, s) = seed(&mut d, body, stock, route == "a cut repeated as a feature")?;
    let (id, copies) = repeat(&mut d, seed, body, kind, route)?;
    // The cut has one place, A; the Hole's points are 1 and 4.
    let mut points = if s == 0 { vec![(0, a)] } else { vec![(1, a), (4, b)] };
    if edited && s != 0 {
        let local = sketch_frame(&d, s, body);
        d.sketch_remove_points(s, &[1]).unwrap();
        assert_eq!(d.sketch_add_point(s, local(c), &[]).unwrap(), 5, "{body:?}: the point added after the Hole");
        points = vec![(4, b), (5, c)];
    }
    Some(Made { d, body: id, sketch: s, copies, points })
}

/// The inverse placement of the drill's sketch: a world point to the sketch's (u, v). The plane
/// is the one the sketch was made on: the plate's XY at its top, or the Loft's side (YZ).
fn sketch_frame(d: &Document, s: ItemId, body: Body) -> Box<dyn Fn([f64; 3]) -> [f64; 2]> {
    let plane = match body { Body::Box => Plane::Xy, Body::LoftSide => Plane::Yz };
    let (u, v, _) = solid_engine::plane_axes(plane);
    let m = d.world_matrix(s);
    Box::new(move |w: [f64; 3]| -> [f64; 2] {
        let r = [w[0] - m[0][3], w[1] - m[1][3], w[2] - m[2][3]];
        // The rotation is orthonormal: its transpose is its inverse.
        let l: [f64; 3] = std::array::from_fn(|j| (0..3).map(|i| m[i][j] * r[i]).sum());
        [(0..3).map(|i| l[i] * u[i]).sum(), (0..3).map(|i| l[i] * v[i]).sum()]
    })
}

/// A pick of the table: where on the original it is (a point and, for a face, its normal) and
/// its words with `{}` where the copy's words go, typed.
struct Pick { what: String, at: [f64; 3], normal: Option<[f64; 3]>, typed: String }

/// The picks of a bore at `place` named by point `id`: its wall and its rim. For the cut, its
/// wall and its rim at the top.
fn picks(body: Body, route: &str, id: u32, place: [f64; 3], whole: bool) -> Vec<Pick> {
    let (_, down, across, depth) = body.places();
    let (entry, role) = body.entry();
    let r = if route == "a cut repeated as a feature" { 3. } else { 2. };
    let wall = std::array::from_fn(|i| place[i] + down[i] * depth + across[i] * r);
    let rim = std::array::from_fn(|i| place[i] + across[i] * r);
    let inward = across.map(|v| -v);
    // A copy of the body repeated whole is a copy of its entry face too.
    let e = if whole { "{}" } else { "" };
    if route == "a cut repeated as a feature" {
        return vec![
            Pick { what: "the cut's wall".into(), at: wall, normal: Some(inward), typed: "the side of Extrude 2{} along Circle 1".into() },
            Pick { what: "the cut's rim".into(), at: rim, normal: None, typed: format!("edge at {entry}{e} {role} / Extrude 2{{}} Circle 1") },
        ];
    }
    vec![
        Pick { what: format!("the wall of the bore at Point {id}"), at: wall, normal: Some(inward), typed: format!("the wall of Hole 1 at Point {id}{{}}") },
        Pick { what: format!("the rim of the bore at Point {id}"), at: rim, normal: None, typed: format!("edge at {entry}{e} {role} / Hole 1 at Point {id}{{}} wall") },
    ]
}

/// The id a stock's pick goes by in the table's cells: no sketch point's (the cut's own place is 0).
const STOCK: u32 = u32::MAX;

/// The stock's picks of the first reads (`gridwords.rs`'s five), where the stock has them
/// (copysay1): the plate, an Extrude, has its end; the Loft its section cap, its side along Line
/// 2, the edge between them and the edge between its sides along Lines 2 and 3. Each away from
/// the bores; a copy's words where the body is repeated whole, else none (the original).
fn stock_picks(body: Body, whole: bool) -> Vec<Pick> {
    let e = if whole { "{}" } else { "" };
    let pick = |what: &str, at: [f64; 3], normal: Option<[f64; 3]>, typed: String| Pick { what: what.into(), at, normal, typed };
    match body {
        Body::Box => vec![pick("the top of an Extrude's copy", [-40., -40., 20.], Some([0., 0., 1.]), format!("the end of Extrude 1{e}"))],
        Body::LoftSide => vec![
            pick("a Loft's cap", [-20., -20., 0.], Some([0., 0., -1.]), format!("the section cap of Loft 1{e}")),
            pick("a Loft's side", [30., -25., 50.], Some([1., 0., 0.]), format!("the side of Loft 1{e} along Line 2")),
            pick("the edge between a Loft's cap and side", [30., -25., 0.], None, format!("Loft 1{e} edge (section cap / Line 2)")),
            pick("the edge between two of a Loft's sides", [30., 30., 50.], None, format!("Loft 1{e} edge (Line 2 / Line 3)")),
        ],
    }
}

/// The history of `root`: its volume and the rows that failed and why.
fn state(d: &Document, root: ItemId) -> (Option<f64>, Vec<String>) {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let mut why: Vec<String> = h.rows.iter().filter_map(|(id, r)| r.reason().map(|s| format!("{}: {s}", d.item(*id).unwrap().name))).collect();
    why.sort();
    (h.rows[&root].mesh.as_ref().map(|m| m.volume), why)
}

/// One cell's pick on a built body: its part and name, or why there is none.
fn find(m: &Mesh, at: [f64; 3], normal: Option<[f64; 3]>) -> Result<(MeshPart, PickName), &'static str> {
    match normal {
        Some(n) => { let i = m.face_at(at, n).ok_or("no face there")?; Ok((MeshPart::Face(i), m.face_name(i as usize).cloned().ok_or("no name")?)) }
        None => { let i = m.edge_at(at).ok_or("no edge there")?; Ok((MeshPart::Edge(i), m.edge_name(i as usize).ok_or("no name")?)) }
    }
}

#[derive(Default)]
struct Table { cells: usize, faults: Vec<String>, skipped: Vec<String> }

impl Table {
    fn check(&mut self, cell: &str, reading: &str, got: Option<&str>, want: &str) {
        self.cells += 1;
        if got != Some(want) { self.faults.push(format!("{cell}, {reading}: {got:?}, typed {want:?}")); }
    }
}

/// Read every pick of `m` three ways (the selection, Properties, the stored description, and
/// Properties again after the file is read back): a Chamfer holds the edges, a Shell the faces.
/// Returns the Chamfer (if any) and its edges' cells, words and whether each bore is point 1.
fn read_picks(t: &mut Table, d: &mut Document, body: ItemId, m: &Mesh, cells: Vec<(String, MeshPart, [f64; 3], Option<[f64; 3]>, PickName, String, u32)>)
    -> Option<(ItemId, Vec<(String, String, u32, [f64; 3], PickName)>)> {
    let mut edges = vec![];
    let mut faces = vec![];
    for (cell, part, at, normal, name, want, id) in cells {
        let hit = MeshHit { part, point: at, normal: normal.unwrap_or([0., 0., 1.]) };
        let picked = d.picked_surface(d.item(body).unwrap(), m, hit).unwrap();
        let selected = picked.details.description.map(str::to_owned).unwrap_or_else(|| picked.origin.clone());
        t.check(&cell, "the selection", Some(&selected), &want);
        match part { MeshPart::Edge(_) => edges.push((cell, at, name, want, id)), MeshPart::Face(_) => faces.push((cell, at, normal.unwrap(), name, want)) }
    }
    let chamfer = (!edges.is_empty()).then(|| {
        let c = d.chamfer(body, 0.5, edges.iter().map(|e| e.1).collect()).unwrap();
        d.set_pick_names(c, edges.iter().map(|e| Some(e.2.clone())).collect());
        c
    });
    let last = chamfer.unwrap_or(body);
    let shell = (!faces.is_empty()).then(|| {
        let s = d.shell_faces(last, 0.5, faces.iter().map(|f| FacePick { point: f.1, normal: f.2 }).collect()).unwrap();
        d.set_pick_names(s, faces.iter().map(|f| Some(f.3.clone())).collect());
        s
    });
    let back = Document::from_json(&d.to_json()).unwrap();
    for (doc, again) in [(&*d, ""), (&back, ", read back")] {
        if let Some(c) = chamfer {
            let shown = doc.finish_edges(c).unwrap();
            for (k, e) in edges.iter().enumerate() {
                t.check(&e.0, &format!("Properties{again}"), shown.names.get(k).and_then(|n| n.as_ref()).map(|n| n.description.as_str()), &e.3);
            }
        }
        if let Some(s) = shell {
            for (k, f) in faces.iter().enumerate() {
                let words = doc.item(s).unwrap().pick_names[k].as_ref().map(|n| doc.pick_description(n));
                t.check(&f.0, &format!("Properties{again}"), words.as_deref(), &f.4);
            }
        }
    }
    let stored = |id: ItemId, k: usize| back.item(id).unwrap().pick_names.get(k).cloned().flatten().map(|n| n.description);
    if let Some(c) = chamfer { for (k, e) in edges.iter().enumerate() { t.check(&e.0, "stored", stored(c, k).as_deref(), &e.3); } }
    if let Some(s) = shell { for (k, f) in faces.iter().enumerate() { t.check(&f.0, "stored", stored(s, k).as_deref(), &f.4); } }
    chamfer.map(|c| (c, edges.into_iter().map(|e| (e.0, e.3, e.4, e.1, e.2)).collect()))
}

/// N-367: every kind of repeat by every place an instance enters a name, on a Box and on a
/// Loft's side, by every bore and copy, by the picks, by the readings; as drilled, after a point
/// is deleted and one added (the picks made before the edit and picks made after it).
#[test]
fn a_copy_is_said_by_what_the_window_shows_for_every_kind_and_route() {
    let unit = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|c| c / l) };
    // The lists, generated from the program's closed lists (copysay1), and their sizes.
    assert_eq!((kinds().len(), routes().len()), (5, 4), "the kinds {:?} and the routes {:?}", kinds(), routes());
    let mut t = Table::default();
    let mut met = 0;
    let mut met_kinds = vec![];
    for body in [Body::Box, Body::LoftSide] {
        for kind in kinds() {
            for route in routes() {
                let Some(first) = made(body, kind, route, false) else { t.skipped.push(format!("{body:?}, {kind}, {route}")); continue };
                met += 1;
                // The kinds the document says its repeats are, read through its one maker.
                for item in first.d.items() {
                    let k = item.kind.repeat_kind();
                    if k != RepeatKind::Uncounted && !met_kinds.contains(&k) { met_kinds.push(k); }
                }
                let whole = route == "the drilled body repeated whole";
                let at = format!("{body:?}, {kind}, {route}");
                // As drilled: points 1 and 4.
                let mut d = first.d;
                let m = build(&d, first.body);
                assert!(m.exact, "{at}: an exact body");
                let (_, why) = state(&d, first.body);
                if !why.is_empty() { t.faults.push(format!("{at}, as drilled: the body does not build: {why:?}")); }
                let cells = |m: &Mesh, points: &[(u32, [f64; 3])], stage: &str, t: &mut Table| {
                    let mut out = vec![];
                    // The stock's own picks, once a stage (`STOCK`: no bore's), then each bore's.
                    let stock = stock_picks(body, whole).into_iter().map(|p| (STOCK, p));
                    let bores = points.iter().flat_map(|(id, place)| picks(body, route, *id, *place, whole).into_iter().map(move |p| (*id, p)));
                    for (id, p) in stock.chain(bores).collect::<Vec<_>>() {
                        let id = &id;
                        // The stock is copied only where the body is repeated whole.
                        let copies = if *id == STOCK && !whole { &first.copies[..1] } else { &first.copies[..] };
                        for copy in copies {
                            {
                                let point = (copy.at)(p.at);
                                let normal = p.normal.map(|n| (copy.dir)(unit(n)));
                                let want = p.typed.replace("{}", &copy.words);
                                let cell = format!("{at}, {stage}, {}{}", p.what, if copy.words.is_empty() { " (the original)".to_owned() } else { copy.words.clone() });
                                match find(m, point, normal) {
                                    Ok((part, name)) => out.push((cell, part, point, normal, name, want, *id)),
                                    Err(why) => { t.cells += 1; t.faults.push(format!("{cell}: {why}")) }
                                }
                            }
                        }
                    }
                    out
                };
                let picked = cells(&m, &first.points, "as drilled", &mut t);
                // The document as drilled, before the finishes that read its picks.
                let drilled = d.to_json();
                let chamfer = read_picks(&mut t, &mut d, first.body, &m, picked);
                if route == "a cut repeated as a feature" { continue; }
                // Point 1 deleted and point 5 added after the Hole: a pick on point 1's bore is
                // said gone by its point, one on point 4's stays with it.
                let s = first.sketch;
                let c = body.places().0[2];
                let edit = |d: &mut Document| {
                    let local = sketch_frame(d, s, body);
                    d.sketch_remove_points(s, &[1]).unwrap();
                    assert_eq!(d.sketch_add_point(s, local(c), &[]).unwrap(), 5, "{at}: the point added after the Hole");
                };
                edit(&mut d);
                if let Some((ch, edges)) = chamfer {
                    let back = Document::from_json(&d.to_json()).unwrap();
                    for (doc, again) in [(&d, ""), (&back, ", read back")] {
                        let (_, why) = state(doc, ch);
                        let notice = why.join(" | ");
                        let shown = doc.finish_edges(ch).unwrap();
                        for (k, (cell, want, id, _, _)) in edges.iter().enumerate() {
                            let cell = format!("{cell}, after point 1 is deleted and point 5 added");
                            // A finish names the first of its picks that is gone: the bore at
                            // point 4 is there and is never the one said gone.
                            if *id == 4 {
                                t.cells += 1;
                                if why.iter().any(|w| w.contains(&format!("{want} is gone"))) {
                                    t.faults.push(format!("{cell}, the notice{again}: {notice:?}, typed {want:?} not said gone"));
                                }
                            }
                            t.check(&cell, &format!("Properties{again}"), shown.names.get(k).and_then(|n| n.as_ref()).map(|n| n.description.as_str()), want);
                        }
                    }
                    // Each pick on point 1's bore alone on a Chamfer of its own: its notice.
                    for (cell, want, id, at, name) in edges.iter().filter(|e| e.2 == 1) {
                        let cell = format!("{cell}, after point 1 is deleted and point 5 added");
                        let mut one = Document::from_json(&drilled).unwrap();
                        let f = one.chamfer(first.body, 0.5, vec![*at]).unwrap();
                        one.set_pick_names(f, vec![Some(name.clone())]);
                        edit(&mut one);
                        let back = Document::from_json(&one.to_json()).unwrap();
                        for (doc, again) in [(&one, ""), (&back, ", read back")] {
                            let (_, why) = state(doc, f);
                            t.cells += 1;
                            if !why.iter().any(|w| w.contains(&format!("{want} is gone"))) {
                                t.faults.push(format!("{cell}, the notice{again}: {:?}, typed {want:?} is gone (point {id})", why.join(" | ")));
                            }
                        }
                    }
                }
                // Fresh picks after the edit: points 4 and 5.
                let second = made(body, kind, route, true).unwrap();
                let mut d2 = second.d;
                let m2 = build(&d2, second.body);
                let (_, why) = state(&d2, second.body);
                if !why.is_empty() { t.faults.push(format!("{at}, after point 1 is deleted and point 5 added: the body does not build: {why:?}")); }
                let picked = cells(&m2, &second.points, "after point 1 is deleted and point 5 added", &mut t);
                read_picks(&mut t, &mut d2, second.body, &m2, picked);
            }
        }
    }
    eprintln!("a copy's words, by kind and route: {met} arrangements met, {} cells, {} faults; not met: {:?}", t.cells, t.faults.len(), t.skipped);
    // Every kind of the closed list is met by a document here, but the one no document gives an
    // instance (a feature that makes no copies), which the engine's table holds
    // (`finish.rs`, `a_surface_names_the_copies_it_lies_in_and_leaves_the_original_plain`).
    for k in RepeatKind::ALL {
        assert!(k == RepeatKind::Uncounted || met_kinds.contains(&k), "the table meets no {k:?}");
    }
    assert_eq!((met, t.cells), (MET, CELLS), "the table's size");
    assert!(t.faults.is_empty(), "{} of {} cells say otherwise:\n{}", t.faults.len(), t.cells, t.faults.join("\n"));
}

/// The table's size: 22 arrangements met (of 2 bodies by 5 kinds by 4 routes, 40: "alone" meets
/// only the drill at a point, the others every route but that one, and the cut is on the Box
/// alone), and the cells they make: 1,760 for the bores' wall and rim, and 676 for the stock's
/// picks (copysay1): the plate's end, 8 cells a copy read (2 stages by 4 readings) on 15 copies
/// read (alone 1, the Hole as a feature 4 originals, repeated whole 2 + 2 + 4 + 2) and 4 on each
/// of the 4 cuts' originals (one stage), 136; the Loft's cap, side and two edges, 36 a copy read
/// (a face 8, an edge 10: its Properties twice more after the edit) on 15 copies read, 540.
const MET: usize = 22;
const CELLS: usize = 2436;

/// Review BE's fifth read (`rim_words.rs`), as written, beside the part its window made
/// (`copywords/hole.solid`: two points sketched on a Loft's side, a construction guide between
/// them taking ids 2 and 3, drilled). The second bore's rim is not "copy 5 of Hole 1".
#[test]
fn two_sketch_holes_on_a_loft_side_have_no_fifth_rim() {
    // The free points are at z = 14 and 6. Sketch 3's guide uses the two intervening IDs.
    let mut d=Document::from_json(include_str!("copywords/hole.solid")).unwrap();
    let body=5;
    let m=MeshEngine::new().build(&d.tagged_solid_of(body).unwrap()).unwrap();
    assert!(m.exact && (m.volume-(2000.-125.*std::f64::consts::PI)).abs()<0.001);
    let p=[5.,2.5,6.];
    let i=m.edge_at(p).unwrap();
    let hit=MeshHit{part:MeshPart::Edge(i),point:p,normal:[1.,0.,0.]};
    let picked=d.picked_surface(d.item(body).unwrap(),&m,hit).unwrap();
    let selected=picked.details.description.unwrap_or(&picked.origin).to_owned();
    let f=d.chamfer(body,1.,vec![p]).unwrap();
    d.set_pick_names(f,vec![Some(m.edge_name(i as usize).unwrap())]);
    let back=Document::from_json(&d.to_json()).unwrap();
    let panel=back.finish_edges(f).unwrap().names[0].clone().unwrap().description;
    let stored=back.item(f).unwrap().pick_names[0].clone().unwrap().description;
    let readings=[selected,panel,stored];
    println!("second of two bores, selection, Properties and file {readings:?}");
    assert!(readings.iter().all(|w| w.contains("Loft 1") && !w.contains("copy 5 of Hole 1")), "two bores, no copy 5: {readings:?}");
    // N-367: each bore by its point, as Edit Sketch names it (the first bore is at point 1).
    assert_eq!(readings, ["edge at Loft 1 Line 2 / Hole 1 at Point 4 wall"; 3].map(str::to_owned));
    let first = m.edge_name(m.edge_at([5., 2.5, 14.]).unwrap() as usize).unwrap();
    assert_eq!(d.pick_description(&first), "edge at Loft 1 Line 2 / Hole 1 at Point 1 wall");
}


/// An old file (rule 6 of N-367): review BE's part with the Chamfer on the second bore's rim,
/// saved by the fifth read's build with the old words in the pick's description ("copy 5 of
/// Hole 1"). It opens with nothing said, builds as before (1598.4 mm³, by hand 2000 − 125π −
/// π(2.5 + 1/3)), Properties says the rim by its point, and a Save writes the stored
/// description again as it was: the file is not rewritten until the edge is picked again.
#[test]
fn an_old_file_with_copy_5_of_hole_1_reads_by_its_point_and_saves_as_it_was() {
    let text = include_str!("copywords/chamfer.solid");
    let d = Document::from_json(text).unwrap();
    let (volume, why) = state(&d, 6);
    let hand = 2000. - 125. * std::f64::consts::PI - std::f64::consts::PI * (2.5 + 1. / 3.);
    assert!(why.is_empty(), "{why:?}");
    assert!((volume.unwrap() - hand).abs() < 0.001, "{volume:?} against {hand}");
    let shown = d.finish_edges(6).unwrap().names[0].clone().unwrap().description;
    assert_eq!(shown, "edge at Loft 1 Line 2 / Hole 1 at Point 4 wall");
    let saved = d.save_snapshot().into_document().to_json();
    assert_eq!(saved, text, "a Save with no edit writes the same bytes");
    assert!(saved.contains(r#""description":"edge at Loft 1 Line 2 / Hole 1, copy 5 of Hole 1 wall""#));
}

/// Rule 5 of N-367: a sketch's point is called by one name in every sentence, the one Edit
/// Sketch gives it (its id), never its place among the points still there. Points 1 to 4 made,
/// 2 and 3 deleted, then 1: point 4 is "Point 4" when deleted and in the Hole's refusal when it
/// alone misses the part, as in the bore's words ("Hole 1 at Point 4").
#[test]
fn a_sketch_point_is_called_by_its_id_in_every_sentence() {
    let mut d = Document::new();
    let s = sketch(&mut d, 0., rect([0.; 2], 100., 100.));
    let stock = d.extrude(s, 20.).unwrap();
    let k = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
    let ids: Vec<u32> = [[-10., 0.], [0., 5.], [5., 5.], [80., 0.]].iter().map(|&at| d.sketch_add_point(k, at, &[]).unwrap()).collect();
    assert_eq!(ids, [1, 2, 3, 4]);
    d.sketch_remove_points(k, &[2, 3]).unwrap();
    let names: Vec<_> = [1, 4].iter().map(|&p| d.sketch_point_label(k, p)).collect();
    assert_eq!(names, [Some("Point 1".to_owned()), Some("Point 4".to_owned())], "the names the Delete message gives");
    d.sketch_remove_points(k, &[1]).unwrap();
    assert_eq!(d.sketch_point_label(k, 4).as_deref(), Some("Point 4"));
    let hole = d.hole_at_sketch_points(stock, k, HoleSpec::default(), 4., None).unwrap();
    let (_, why) = state(&d, hole);
    assert_eq!(why, ["Hole 1: Hole 1: Point 4 of Sketch 2 is not over the part: its axis misses it."]);
}
