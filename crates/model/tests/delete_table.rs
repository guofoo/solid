//! Delete's table by every route, on real documents (decisions N-100, N-101).
//!
//! Every cell is a document whose rows all build before the delete, whose references are
//! taken from a build (never written by hand), and whose bodies, tools and features each sit
//! at a placement of their own. After the delete, what is asserted is measured on what was
//! built: the rows present, each part's volume and its bounds in the world from its built
//! mesh against an oracle (the same document built without what went), each row's state, a
//! surviving sketch's or plane's place, the receipt's words, and the same bytes after Undo.
//! Nothing is read from the planner. The lists (routes, entries, positions, answers, owners)
//! are matched exhaustively, and a cell the document does not allow says why by name.
//! `delete_table_mutations.md` beside this file lists the known faults that the table must
//! catch when each is put back.
use solid_engine::{Engine, Mesh, MeshEngine, MeshHit, MeshPart, Outline, PickName, Plane, Plane3, P3};
use solid_model::{CombineMode, Document, ItemId, PlaneFace, PlaneSupport, ReferencePlane, Shape, ShapeKind};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
#[path = "support/said_once.rs"]
mod said_once;
use said_once::said_once;

/// Where the row that is deleted sits relative to the body its dependents stand on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Route { StockChain, ToolBranch, ToolBranchTwoDeep, PatternCopy, MirrorCopy, FinishBetween, UnionTop, IntersectTop, FilletedCutter }
const ROUTES: [Route; 9] = [Route::StockChain, Route::ToolBranch, Route::ToolBranchTwoDeep, Route::PatternCopy, Route::MirrorCopy,
    Route::FinishBetween, Route::UnionTop, Route::IntersectTop, Route::FilletedCutter];

/// What stands on the route's body: one entry of the table at the head of `delete_plan.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry { Stock, Seed, Tool, Face, EdgeEnd, Attachment, PlaneSupport, Projection, CylinderEnd }
const ENTRIES: [Entry; 9] = [Entry::Stock, Entry::Seed, Entry::Tool, Entry::Face, Entry::EdgeEnd, Entry::Attachment,
    Entry::PlaneSupport, Entry::Projection, Entry::CylinderEnd];

/// Which row is deleted.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Position { StoodOn, Standing, Between, Maker, First }
const POSITIONS: [Position; 5] = [Position::StoodOn, Position::Standing, Position::Between, Position::Maker, Position::First];

/// The bar's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer { All, Only, Cancel }
const ANSWERS: [Answer; 3] = [Answer::All, Answer::Only, Answer::Cancel];

/// The Intersect's maker: a box turned 45 degrees on the Z axis (in `route`), its lower edge about
/// 10 mm above the base's middle, so that it takes the base's lower end and keeps its upper rim.
const INTERSECT_MAKER: Shape = Shape::Box { width: 80., height: 80., depth: 40. };
const INTERSECT_Y: f64 = 47.;

/// The bounds in the world of the IntersectTop route's maker, a box centred on its own origin,
/// placed by its own placement (the second row made: `place` with n = 2, raised by `INTERSECT_Y`,
/// turned 45 degrees more on Z) inside the part's ([30, 5, -8], [10, 30, 5]). A rotation is
/// degrees about X, then Y, then Z: R = Rz Ry Rx, and a point goes to R p + t.
fn intersect_operand_by_hand() -> [P3; 2] {
    fn turn(r: P3) -> [[f64; 3]; 3] {
        let [(sx, cx), (sy, cy), (sz, cz)] = r.map(|a| a.to_radians().sin_cos());
        let rx = [[1., 0., 0.], [0., cx, -sx], [0., sx, cx]];
        let ry = [[cy, 0., sy], [0., 1., 0.], [-sy, 0., cy]];
        let rz = [[cz, -sz, 0.], [sz, cz, 0.], [0., 0., 1.]];
        let mul = |a: [[f64; 3]; 3], b: [[f64; 3]; 3]| -> [[f64; 3]; 3] { std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())) };
        mul(rz, mul(ry, rx))
    }
    let go = |r: [[f64; 3]; 3], t: P3, p: P3| -> P3 { std::array::from_fn(|i| (0..3).map(|k| r[i][k] * p[k]).sum::<f64>() + t[i]) };
    let own = ([0.4 * 2., -0.3 * 2. + INTERSECT_Y, 0.2 * 2.], [0.7 * 2., 1.1 * 2., -0.5 * 2. + 45.]);
    let part = ([30., 5., -8.], [10., 30., 5.]);
    let Shape::Box { width, height, depth } = INTERSECT_MAKER else { unreachable!() };
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for k in 0..8 {
        let corner = [width, height, depth].map(|x| x / 2.);
        let corner: P3 = std::array::from_fn(|i| if k >> i & 1 == 1 { corner[i] } else { -corner[i] });
        let w = go(turn(part.1), part.0, go(turn(own.1), own.0, corner));
        for i in 0..3 { lo[i] = lo[i].min(w[i]); hi[i] = hi[i].max(w[i]); }
    }
    [lo, hi]
}

/// A move and a turn of its own for the n-th row made.
fn place(d: &mut Document, id: ItemId, n: f64) {
    d.set_position(id, [0.4 * n, -0.3 * n, 0.2 * n]);
    d.set_rotation(id, [0.7 * n, 1.1 * n, -0.5 * n]);
}

fn involves(name: &PickName, id: ItemId, ends: bool) -> bool {
    fn walk(f: &solid_engine::SurfaceName, id: ItemId) -> bool { f.item == id || f.parents.iter().any(|p| walk(p, id)) }
    if ends { name.ends.iter().flatten().any(|f| walk(f, id)) } else { name.faces.iter().any(|f| walk(f, id)) }
}

fn build(d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    MeshEngine::new().build(&d.tagged_solid_of(id).ok_or("no solid")?).map_err(|e| e.message)
}

/// A built document with its rows by tag.
struct Cell { d: Document, tags: HashMap<&'static str, ItemId>, top: Option<ItemId>, r: Route }

impl Cell {
    fn id(&self, tag: &str) -> Option<ItemId> { self.tags.get(tag).copied() }
}

/// The route's part, without the rows whose tags are in `skip` (a Boolean or a finish left out
/// passes its stock on; an Intersect left out leaves its operand as a part of its own where it
/// was).
fn route(r: Route, skip: &HashSet<&'static str>) -> Cell {
    let mut d = Document::new();
    let mut tags = HashMap::new();
    let mut n = 1.;
    let mut add = |d: &mut Document, tags: &mut HashMap<&'static str, ItemId>, tag: &'static str, kind: ShapeKind, shape: Shape, y: f64| -> Option<ItemId> {
        // Every row keeps its own place whether or not the oracle leaves another out.
        n += 1.;
        if skip.contains(tag) { return None; }
        let id = d.add(kind);
        d.set_shape(id, shape);
        place(d, id, n - 1.);
        let p = d.item(id).unwrap().position;
        d.set_position(id, [p[0], p[1] + y, p[2]]);
        if r == Route::IntersectTop && tag == "maker" {
            // Turned on its edge: the edge where two of its faces meet lies inside the base, so
            // the Intersect has an edge the maker alone made (a Projection's on that route).
            let q = d.item(id).unwrap().rotation;
            d.set_rotation(id, [q[0], q[1], q[2] + 45.]);
        }
        tags.insert(tag, id);
        Some(id)
    };
    let Some(base) = add(&mut d, &mut tags, "base", ShapeKind::Cylinder, Shape::Cylinder { radius: 12., height: 40. }, 0.) else {
        // The part's first feature left out: an Intersect's operand stays where it stood.
        if r == Route::IntersectTop {
            if let Some(m) = add(&mut d, &mut tags, "maker", ShapeKind::Box, INTERSECT_MAKER, INTERSECT_Y) {
                let own = { let i = d.item(m).unwrap(); (i.position, i.rotation) };
                let (p, turn) = solid_engine::compose_placements(([30., 5., -8.], [10., 30., 5.]), own);
                d.set_position(m, p);
                d.set_rotation(m, turn);
                return Cell { d, tags, top: Some(m), r };
            }
        }
        return Cell { d, tags, top: None, r };
    };
    let slab = Shape::Box { width: 40., height: 10., depth: 40. };
    let combine = |d: &mut Document, tags: &mut HashMap<&'static str, ItemId>, tag: &'static str, mode, stock: ItemId, tool: Option<ItemId>| -> ItemId {
        match tool {
            Some(tool) if !skip.contains(tag) => {
                let id = d.combine(mode, &[stock, tool]).unwrap();
                tags.insert(tag, id);
                id
            }
            _ => stock,
        }
    };
    let top = match r {
        Route::StockChain | Route::PatternCopy | Route::MirrorCopy | Route::FinishBetween => {
            let maker = add(&mut d, &mut tags, "maker", ShapeKind::Box, slab, -19.);
            if let Some(m) = maker { let p = d.item(m).unwrap().position; d.set_position(m, [p[0] + 14., p[1], p[2]]); }
            let m = combine(&mut d, &mut tags, "M", CombineMode::Cut, base, maker);
            match r {
                Route::PatternCopy if !skip.contains("copy") && tags.contains_key("M") => {
                    let id = d.pattern(m, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 2., count: 2 }).unwrap();
                    tags.insert("copy", id);
                    id
                }
                Route::MirrorCopy if !skip.contains("copy") && tags.contains_key("M") => {
                    let id = d.mirror_with_mode(m, Plane3::Yz, 0., true, false).unwrap();
                    tags.insert("copy", id);
                    id
                }
                Route::FinishBetween if !skip.contains("finish") => {
                    // The finish rounds the edge between two of the maker's own faces: what the
                    // entries stand on (the base's top rim, the maker's longest edge with the base, a
                    // face) is the same without it, and the kernel rounds it exactly, so that the
                    // part's edges can be projected (a round edge between the maker's face and the
                    // base's wall is rounded only approximately, and an approximate part projects
                    // nothing).
                    let mesh = build(&d, m).unwrap();
                    let mk = tags.get("maker").copied();
                    let (at, name) = edge_where(&mesh, |n| n.faces.iter().all(|f| Some(f.item) == mk))
                        .or_else(|| edge_where(&mesh, |n| involves(n, base, false)))
                        .unwrap();
                    let id = d.fillet(m, 0.2, vec![at]).unwrap();
                    d.set_pick_names(id, vec![Some(name)]);
                    tags.insert("finish", id);
                    id
                }
                _ => m,
            }
        }
        Route::ToolBranch => {
            let tool = add(&mut d, &mut tags, "slab", ShapeKind::Box, slab, -19.);
            let maker = add(&mut d, &mut tags, "maker", ShapeKind::Box, Shape::Box { width: 6., height: 20., depth: 6. }, -19.);
            let inner = tool.map(|t| combine(&mut d, &mut tags, "M", CombineMode::Cut, t, maker));
            combine(&mut d, &mut tags, "outer", CombineMode::Cut, base, inner)
        }
        Route::ToolBranchTwoDeep => {
            let wide = add(&mut d, &mut tags, "wide", ShapeKind::Box, Shape::Box { width: 40., height: 12., depth: 40. }, -20.);
            let tool = add(&mut d, &mut tags, "slab", ShapeKind::Box, Shape::Box { width: 20., height: 20., depth: 20. }, -20.);
            let maker = add(&mut d, &mut tags, "maker", ShapeKind::Box, Shape::Box { width: 6., height: 30., depth: 6. }, -20.);
            let inner = tool.map(|t| combine(&mut d, &mut tags, "M", CombineMode::Cut, t, maker));
            let middle = wide.map(|w| combine(&mut d, &mut tags, "middle", CombineMode::Cut, w, inner));
            combine(&mut d, &mut tags, "outer", CombineMode::Cut, base, middle)
        }
        Route::UnionTop | Route::IntersectTop => {
            let (mode, shape, y) = if r == Route::UnionTop {
                (CombineMode::Union, Shape::Box { width: 10., height: 10., depth: 30. }, 22.)
            } else {
                (CombineMode::Intersect, INTERSECT_MAKER, INTERSECT_Y)
            };
            let maker = add(&mut d, &mut tags, "maker", ShapeKind::Box, shape, y);
            let m = combine(&mut d, &mut tags, "M", mode, base, maker);
            if r == Route::IntersectTop && skip.contains("M") && !skip.contains("maker") {
                // The Intersect left out: its operand is a part of its own, where it was.
            }
            m
        }
        Route::FilletedCutter => {
            let maker = add(&mut d, &mut tags, "maker", ShapeKind::Box, slab, -19.);
            let round = maker.filter(|_| !skip.contains("cutter_round")).map(|m| {
                let mesh = build(&d, m).unwrap();
                let (at, name) = edge_where(&mesh, |_| true).unwrap();
                let id = d.fillet(m, 1., vec![at]).unwrap();
                d.set_pick_names(id, vec![Some(name)]);
                tags.insert("cutter_round", id);
                id
            }).or(maker);
            combine(&mut d, &mut tags, "M", CombineMode::Cut, base, round)
        }
    };
    // The part's own move and turn: a jump shows in the world. An Intersect's operand left on
    // its own (the oracle of deleting the Intersect) stands where it stood inside it.
    if r == Route::IntersectTop && skip.contains("M") {
        if let Some(&m) = tags.get("maker") {
            let own = { let i = d.item(m).unwrap(); (i.position, i.rotation) };
            let (p, r) = solid_engine::compose_placements(([30., 5., -8.], [10., 30., 5.]), own);
            d.set_position(m, p);
            d.set_rotation(m, r);
        }
    }
    if d.parent_of(top).is_none() {
        let own = { let i = d.item(top).unwrap(); (i.position, i.rotation) };
        let (p, r) = solid_engine::compose_placements(([30., 5., -8.], [10., 30., 5.]), own);
        d.set_position(top, p);
        d.set_rotation(top, r);
    }
    Cell { d, tags, top: Some(top), r }
}

/// The longest edge whose lasting name passes: the same edge in a document and in its oracle.
fn edge_where(mesh: &Mesh, pred: impl Fn(&PickName) -> bool) -> Option<(P3, PickName)> {
    (0..mesh.edge_info.len())
        .filter_map(|i| { let name = mesh.edge_name(i)?; pred(&name).then_some((i, name)) })
        .max_by(|a, b| mesh.edge_info[a.0].length.total_cmp(&mesh.edge_info[b.0].length)
            .then(mesh.edge_info[a.0].middle[1].total_cmp(&mesh.edge_info[b.0].middle[1])))
        .map(|(i, name)| (mesh.edge_info[i].middle, name))
}

fn flat_face_where(mesh: &Mesh, pred: impl Fn(&PickName) -> bool) -> Option<usize> {
    (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal.is_some() && mesh.face_name(i).is_some_and(&pred))
}

/// The entry's row on the cell's top body, its references taken from a build.
fn other_box(d: &mut Document) -> ItemId {
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 80., height: 60., depth: 80. });
    place(d, other, 9.);
    other
}

fn entry(c: &mut Cell, e: Entry) -> Result<(), String> {
    let mut top = c.top.ok_or("no part")?;
    let maker = c.id("maker");
    let made = |n: &PickName| maker.is_some_and(|m| involves(n, m, false));
    let mut mesh = build(&c.d, top)?;
    // A face of the maker that stands as a part of its own (an Intersect's operand left on its own).
    if matches!(e, Entry::Attachment | Entry::PlaneSupport | Entry::Projection) && flat_face_where(&mesh, |n| made(n)).is_none() {
        if let Some(m) = maker.filter(|&m| c.d.parent_of(m).is_none() && m != top) {
            top = m;
            mesh = build(&c.d, top)?;
        }
    }
    let d = &mut c.d;
    let dep = match e {
        Entry::Stock => {
            let base = c.tags["base"];
            // An edge both of whose faces the base made, the one at its top where there is one: the
            // same edge in the document and in its oracle.
            let alone = |n: &PickName| n.faces.iter().chain(n.ends.iter().flatten()).all(|f| f.item == base);
            // The rim away from the maker, by the route, by hand: the maker stands above the base on
            // a Union on top and below it on every other route. Never by where a row stands in the
            // document: without the maker (the oracle of deleting it) that reads the base's own
            // place, and the oracle rounded the other rim (the nine cells off by 0.078 mm).
            let away = if c.r == Route::UnionTop { -1. } else { 1. };
            let (at, name) = (0..mesh.edge_info.len())
                .filter_map(|i| { let n = mesh.edge_name(i)?; alone(&n).then_some((i, n)) })
                .max_by(|a, b| (away * mesh.edge_info[a.0].middle[1]).total_cmp(&(away * mesh.edge_info[b.0].middle[1])))
                .map(|(i, n)| (mesh.edge_info[i].middle, n))
                .ok_or("no edge of the base alone")?;
            let id = d.fillet(top, 0.5, vec![at]).ok_or("no Fillet here")?;
            d.set_pick_names(id, vec![Some(name)]);
            c.tags.insert("dep", id);
            stock_hole(c)?;
            return Ok(());
        }
        Entry::Seed => {
            let m = c.tags.get("M").copied().ok_or("no feature to repeat")?;
            d.mirror_with_mode(m, Plane3::Xy, 0., true, false).ok_or("the document repeats only the last feature of a part's history")?
        }
        Entry::Tool => {
            let other = other_box(d);
            let id = d.combine(CombineMode::Cut, &[other, top]).unwrap();
            c.tags.insert("other", other);
            id
        }
        Entry::Face => {
            // On FinishBetween the finish rounds the edge between two of the maker's own faces:
            // the Face takes the longest edge the maker made with the base, the same edge in the
            // document and in its oracle without the finish.
            let own = |n: &PickName| maker.is_some_and(|m| n.faces.iter().all(|f| f.item == m));
            let finish_between = c.r == Route::FinishBetween;
            let (at, name) = edge_where(&mesh, |n| made(n) && !(finish_between && own(n))).ok_or("no edge that the maker made")?;
            let id = d.chamfer(top, 0.1, vec![at]).ok_or("no Chamfer here")?;
            d.set_pick_names(id, vec![Some(name)]);
            id
        }
        Entry::EdgeEnd => {
            let (at, name) = edge_where(&mesh, |n| maker.is_some_and(|m| involves(n, m, true)) && !made(n))
                .ok_or("no edge of the part ends on a face the maker made")?;
            let id = d.chamfer(top, 0.1, vec![at]).ok_or("no Chamfer here")?;
            d.set_pick_names(id, vec![Some(name)]);
            id
        }
        Entry::Attachment | Entry::PlaneSupport => {
            let face = flat_face_where(&mesh, |n| made(n)).ok_or("no flat face that the maker made")?;
            let (name, grid, plane) = mesh.sketch_support(face).ok_or("the face gives no support")?;
            if e == Entry::Attachment {
                let s = d.add_sketch(Plane::Xy);
                let frame = mesh.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
                d.attach_sketch(s, top, name, grid, plane, (frame.position, frame.rotation))?;
                d.sketch_add(s, Outline::Rect { center: [0.5; 2], size: [2.; 2] }).ok_or("no outline")?;
                s
            } else {
                d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: top, grid, plane }), offset: 1. }, vec![name])?
            }
        }
        Entry::Projection => {
            // A sketch on Top, then on Front: the first where an edge the maker made projects.
            let mut found = None;
            for plane in [Plane::Xz, Plane::Xy] {
                let s = d.add_sketch(plane);
                let query = d.sketch_plane_query(s).ok_or("no plane query")?;
                let mesh = MeshEngine::new().build(&query).map_err(|e| e.message)?;
                // An edge the maker alone made first: what is re-pointed follows the face that
                // names the edge (an Intersect's operand left on its own makes it).
                let alone = |x: &solid_engine::ProjectedEdge| maker.is_some_and(|m| x.name.faces.iter().all(|f| f.item == m));
                let line = |x: &solid_engine::ProjectedEdge| matches!(x.curve, Some(solid_engine::ProjectedCurve::Line { .. }));
                if let Some(edge) = mesh.sketch_edges.iter().filter(|x| x.unique && x.curve.is_some() && x.source == Some(top) && made(&x.name))
                    .max_by_key(|x| (alone(x), line(x))) {
                    found = Some((s, edge.clone()));
                    break;
                }
                d.remove(&[s]);
            }
            let (s, edge) = found.ok_or("no edge that the maker made projects into a sketch on Top or Front")?;
            // A point 3 mm off a projected line, with a dimension of 3 to it: the sketch solves
            // only while the line is found on the part.
            let point = match edge.curve {
                Some(solid_engine::ProjectedCurve::Line { a, b }) => {
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let l = dx.hypot(dy);
                    Some(d.sketch_add_point(s, [(a[0] + b[0]) / 2. - 3. * dy / l, (a[1] + b[1]) / 2. + 3. * dx / l], &[])?)
                }
                _ => None,
            };
            d.edit_on_part(s, None, |d| {
                let c = d.convert_edges(s, std::slice::from_ref(&edge), true)?[0];
                if let Some(p) = point { d.sketch_constrain(s, solid_engine::Constraint::DistanceToLine(p, c, 3.))?; }
                Ok(())
            })?;
            s
        }
        Entry::CylinderEnd => {
            let base = c.tags["base"];
            let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal.is_none()
                && mesh.face_name(i).is_some_and(|n| involves(n, base, false))).ok_or("no round face of the base")?;
            // A pick near the middle of the round face's height, where the drill has room.
            let middle = mesh.face_info[face].middle;
            let mut found = None;
            'tries: for y in [5., 0., 10., -5.] {
                for normal in [[1., 0., 0.], [-1., 0., 0.], [0., 0., 1.], [0., 0., -1.]] {
                    let point = [middle[0], y, middle[2]];
                    let Some(pick) = mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face as u32), point, normal }).ok().flatten() else { continue };
                    let mut trial = Document::from_json(&d.to_json()).unwrap();
                    let Some(h) = trial.hole_on_cylinder(top, pick.clone(), 2.) else { continue };
                    if build(&trial, h).is_ok() && trial.build_history(top, &mut MeshEngine::new(), &|| false).is_some_and(|hb| hb.rows.get(&h).is_none_or(|r| r.failure.is_none())) {
                        found = Some(pick);
                        break 'tries;
                    }
                }
            }
            d.hole_on_cylinder(top, found.ok_or("no Hole on this round face has room to drill")?, 2.).ok_or("no Hole here")?
        }
    };
    c.tags.insert("dep", dep);
    Ok(())
}

/// A Hole after the Stock entry's finish, on the base's end away from the maker, 5 mm off its
/// axis: a feature that stays when the rows under it go, so that one moved inside its part is
/// seen (by the part's centre of mass, which its volume and bounds do not show). Placed by the
/// base's place in the world, the same in a document and in its oracle without the finish. Taken
/// on four routes, as the routes are paired, to keep the table's time (a Hole makes a cell about
/// 2.6 times as long): a Cut on the stock chain, an outer Cut and its tool branch, a finish
/// between, an Intersect.
fn stock_hole(c: &mut Cell) -> Result<(), String> {
    if !matches!(c.r, Route::StockChain | Route::ToolBranch | Route::FinishBetween | Route::IntersectTop) { return Ok(()); }
    let mut top = c.top.ok_or("no part")?;
    while let Some(up) = c.d.parent_of(top) { top = up; }
    let base = c.tags["base"];
    let d = &mut c.d;
    let end = if c.r == Route::UnionTop { -1. } else { 1. };
    let (b, t) = (d.world_matrix(base), d.world_matrix(top));
    let world = |m: &[[f64; 4]; 3], p: P3, w: f64| -> P3 { std::array::from_fn(|i| (0..3).map(|k| m[i][k] * p[k]).sum::<f64>() + w * m[i][3]) };
    // Into the top's own frame: the rigid inverse.
    let local = |q: P3, w: f64| -> P3 { std::array::from_fn(|i| (0..3).map(|k| t[k][i] * (q[k] - w * t[k][3])).sum::<f64>()) };
    let point = local(world(&b, [5., 20. * end, 0.], 1.), 1.);
    let normal = local(world(&b, [0., end, 0.], 0.), 0.);
    let mesh = build(d, top)?;
    let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal.is_some()
        && mesh.face_name(i).is_some_and(|n| n.faces.iter().all(|f| f.item == base) && n.faces.iter().any(|f| f.role == if end > 0. { "top" } else { "bottom" })))
        .ok_or("no end face of the base")?;
    let name = mesh.face_name(face).unwrap().clone();
    // A Plane on the same end face, 1 mm off: a second kind of row that names the face (its
    // support), held by the same cells (it must build after every delete that keeps it).
    // It stands on the body under the Hole (the finish, where there is one).
    let (support, grid, plane) = mesh.sketch_support(face).ok_or("the end face gives no support")?;
    let on = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: top, grid, plane }), offset: 1. }, vec![support])?;
    c.tags.insert("plane", on);
    let id = d.hole(top, 6., Some(8.), solid_engine::FacePick { point, normal }).ok_or("no Hole here")?;
    d.set_pick_names(id, vec![Some(name)]);
    c.tags.insert("hole", id);
    Ok(())
}

/// What a person sees of every part, from its built body: its volume, its bounds in the world,
/// its centre of mass in the world, and its second moments about that centre (a feature that
/// moves inside its part moves the centre; two that move opposite ways change the moments).
#[derive(Debug, Clone, PartialEq)]
struct Part { volume: f64, bounds: [P3; 2], centre: P3, moments: [f64; 6] }

fn parts(d: &Document) -> Result<Vec<Part>, String> {
    let mut out = vec![];
    for root in d.roots().into_iter().filter(|r| r.is_body()) {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).ok_or("no history")?;
        let mesh = match history.rows.get(&root.id).and_then(|r| r.mesh.clone()) {
            Some(mesh) => mesh,
            None => build(d, root.id)?,
        };
        // The body's vertices in the world: a bound that does not depend on the body's own frame.
        let m = d.world_matrix(root.id);
        let world = |p: P3| -> P3 { std::array::from_fn(|i| (0..3).map(|k| m[i][k] * p[k]).sum::<f64>() + m[i][3]) };
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        let points: Vec<P3> = mesh.positions.iter().map(|v| world(std::array::from_fn(|i| f64::from(v[i])))).collect();
        for w in &points {
            for i in 0..3 { lo[i] = lo[i].min(w[i]); hi[i] = hi[i].max(w[i]); }
        }
        // The centre of mass the kernel measured, in the world; the second moments about it from
        // the triangles (each with the centre as a tetrahedron: V/20 (sum p p^T + s s^T)).
        let centre = world(mesh.centre);
        let mut moments = [0.; 6];
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| { let p = points[t[k] as usize]; [p[0] - centre[0], p[1] - centre[1], p[2] - centre[2]] });
            let v = (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.;
            let sum: P3 = std::array::from_fn(|i| a[i] + b[i] + c[i]);
            for (k, (i, j)) in [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
                moments[k] += v / 20. * (a[i] * a[j] + b[i] * b[j] + c[i] * c[j] + sum[i] * sum[j]);
            }
        }
        out.push(Part { volume: mesh.volume, bounds: [lo, hi], centre, moments });
    }
    out.sort_by(|a, b| a.volume.total_cmp(&b.volume));
    Ok(out)
}

/// Every row's state: what failed or waits, by name.
fn failed(d: &Document) -> Vec<String> {
    let mut out = vec![];
    let mut seen = HashSet::new();
    let mut omitted = HashSet::new();
    for root in d.roots().into_iter().filter(|r| r.is_body()) {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        omitted.extend(history.omitted.iter().copied());
        for (id, row) in &history.rows {
            seen.insert(*id);
            if row.failure.is_some() { out.push(said_once("Delete's table, a failure", &format!("{}: {}", d.item(*id).unwrap().name, row.reason().unwrap_or(""))).to_owned()); }
        }
    }
    // A sketch or a plane in a part's history has its state there. One on no part's history is
    // built as the window builds it (`nested_recipe`): on a face, without the rows the histories
    // left out (a failed finish passes its body on); else by its own query.
    for item in d.items().iter().filter(|i| !i.is_body() && !seen.contains(&i.id)) {
        let query = if item.reference_plane().is_some() || d.sketch_has_support(item.id) { d.drawing_plane_in_history(item.id, &omitted) }
            else { d.sketch_plane_query(item.id) };
        if let Some(q) = query {
            match MeshEngine::new().build(&q) {
                Ok(m) if m.sketch_error.is_none() => {}
                Ok(m) => out.push(format!("{}: {}", item.name, m.sketch_error.as_ref().map(|e| e.message.clone()).unwrap_or_default())),
                Err(e) => out.push(format!("{}: {}", item.name, e.message)),
            }
        }
    }
    out.sort();
    out
}

/// How far a part may be from its oracle: the volume to 1e-6 of itself; the bounds to 1e-3 mm
/// (a vertex's place, in f32); the centre of mass to `CENTRE` mm; each second moment to
/// `MOMENTS` of the largest. The largest differences that cells which pass have shown are
/// printed by `DELETE_TABLE_MEASURE=1`: 1.6e-12 mm for the centre (the kernel's own measure),
/// 2.7e-8 for the moments (from the f32 triangles). A feature of volume v in a part of volume V
/// is seen moved by 1e-7 V / v: the Stock entry's Hole (226.2 mm3 in 17,865 mm3) by 8e-6 mm.
const CENTRE: f64 = 1e-7;
const MOMENTS: f64 = 1e-7;

fn differences(a: &Part, b: &Part) -> (f64, f64, f64, f64) {
    let volume = (a.volume - b.volume).abs() / a.volume.abs().max(1.);
    let bounds = a.bounds.iter().flatten().zip(b.bounds.iter().flatten()).map(|(p, q)| (p - q).abs()).fold(0., f64::max);
    let centre = (0..3).map(|i| (a.centre[i] - b.centre[i]).abs()).fold(0., f64::max);
    let scale = a.moments.iter().map(|m| m.abs()).fold(1., f64::max);
    let moments = a.moments.iter().zip(&b.moments).map(|(p, q)| (p - q).abs() / scale).fold(0., f64::max);
    (volume, bounds, centre, moments)
}

fn close(a: &[Part], b: &[Part]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| {
        let (volume, bounds, centre, moments) = differences(x, y);
        volume <= 1e-6 && bounds < 1e-3 && centre < CENTRE && moments < MOMENTS
    })
}

/// The tags that go, by hand, for each position: never read from the planner.
/// `held`: the edge's end is a reference between rows here (N-151): the Chamfer on it does not
/// build once that row alone goes, read from the build, never from the planner.
fn goes(r: Route, e: Entry, p: Position, c: &Cell, held: bool) -> Result<(Vec<&'static str>, &'static str), String> {
    let breaks = matches!(e, Entry::Seed | Entry::Face | Entry::Attachment | Entry::PlaneSupport | Entry::Projection | Entry::CylinderEnd)
        || e == Entry::EdgeEnd && held;
    let copies = matches!(r, Route::PatternCopy | Route::MirrorCopy);
    let cutter = |out: &mut Vec<&'static str>| {
        out.push("maker");
        if r == Route::FilletedCutter { out.push("cutter_round"); }
    };
    Ok(match p {
        Position::StoodOn if r == Route::IntersectTop => {
            // An Intersect's operand stays, a part of its own where it was; what stood on its
            // faces stands on it.
            let mut out = vec!["M"];
            if matches!(e, Entry::Seed | Entry::CylinderEnd) { out.push("dep"); }
            (out, "M")
        }
        Position::StoodOn | Position::Maker => {
            let mut out = vec!["M"];
            cutter(&mut out);
            if copies { out.push("copy"); }
            // The finish between rounds an edge the maker made: it stands on the maker too.
            if r == Route::FinishBetween { out.push("finish"); }
            if breaks { out.push("dep"); }
            (out, "M")
        }
        Position::Standing => {
            let mut out = vec!["dep"];
            if e == Entry::Tool {
                // A Cut takes its tool with it: here, the whole route's part.
                out.extend(c.tags.keys().copied().filter(|t| *t != "dep" && *t != "other"));
            }
            (out, "dep")
        }
        Position::First => {
            // The part's first feature: the whole part goes with what stands on it, but an
            // Intersect's operand stays, a part of its own where it was, and a sketch on its face
            // or projecting its own edge stays with it. Held for the Stock entry on every route,
            // and for CylinderEnd, Attachment and Projection taken in turn by the routes (as the
            // routes are paired, to keep the table's time): IntersectTop takes Attachment.
            const TURN: [Entry; 3] = [Entry::CylinderEnd, Entry::Attachment, Entry::Projection];
            let index = ROUTES.iter().position(|x| *x == r).unwrap();
            // IntersectTop takes Projection too: the two routes to its operand's faces (the first
            // feature deleted, the Intersect deleted) give one answer (delete6).
            if e != Entry::Stock && TURN[index % 3] != e && !(r == Route::IntersectTop && e == Entry::Projection) {
                return Err("the first feature is taken for the Stock entry, and for one of CylinderEnd, Attachment and Projection by route in turn".into());
            }
            let mut out: Vec<&'static str> = c.tags.keys().copied().filter(|t| *t != "other").collect();
            if r == Route::IntersectTop {
                out.retain(|t| *t != "maker");
                if matches!(e, Entry::Attachment | Entry::Projection) { out.retain(|t| *t != "dep"); }
            }
            (out, "base")
        }
        Position::Between => {
            let between = match r {
                Route::FinishBetween => "finish",
                Route::ToolBranch | Route::ToolBranchTwoDeep => "outer",
                _ => return Err("this route has no row between".into()),
            };
            let mut out = vec![between];
            if between == "outer" {
                // The outer Cut takes its tool branch, maker and all.
                out.extend(["M", "maker", "slab", "middle", "wide"].into_iter().filter(|t| c.tags.contains_key(t)));
                if breaks { out.push("dep"); }
            } else if e == Entry::CylinderEnd {
                out.push("dep");
            }
            (out, between)
        }
    })
}

/// Delete's bar against the build (N-142, point 3), in every cell: the rows the bar names as
/// built on the row deleted, against the rows that fail once that row alone is taken out (on a
/// copy, whatever the answer). Each mismatch is kept, by cell and row, with the row's reason.
#[derive(Default)]
struct BarAgainstBuild { cells: usize, names_a_row_that_builds: Vec<String>, fails_unnamed: Vec<String> }
static BAR: std::sync::Mutex<BarAgainstBuild> = std::sync::Mutex::new(BarAgainstBuild { cells: 0, names_a_row_that_builds: vec![], fails_unnamed: vec![] });

fn bar_against_build(bytes: &str, delete: ItemId, built_on: &[ItemId], names: &HashMap<ItemId, String>, label: &str) {
    let mut alone = Document::from_json(bytes).unwrap();
    if alone.delete_rows(&[delete], &HashSet::new()).is_err() { return; }
    let failing = failed(&alone);
    let fails = |name: &str| failing.iter().find(|f| f.starts_with(&format!("{name}: ")));
    let mut bar = BAR.lock().unwrap();
    bar.cells += 1;
    for id in built_on {
        if fails(&names[id]).is_none() { bar.names_a_row_that_builds.push(format!("{label}: {} builds", names[id])); }
    }
    for f in &failing {
        if !built_on.iter().any(|id| f.starts_with(&format!("{}: ", names[id]))) { bar.fails_unnamed.push(format!("{label}: {f}")); }
    }
}

/// One cell and one answer: Ok(true) when it ran, Ok(false) when the answer is not offered.
fn run(r: Route, e: Entry, p: Position, a: Answer) -> Result<bool, String> {
    let mut c = route(r, &HashSet::new());
    entry(&mut c, e).map_err(|why| format!("cannot be built: {why}"))?;
    let (_, delete_tag) = goes(r, e, p, &c, false).map_err(|why| format!("cannot be built: {why}"))?;
    let delete_tag = if p == Position::Maker { "maker" } else { delete_tag };
    let Some(delete) = c.id(delete_tag) else { return Err("cannot be built: no such row on this route".into()) };
    // N-151: an edge's end holds the Chamfer when the build, with that row alone taken out, cannot
    // find the edge again (its other end does not excuse the silent one).
    let held = e == Entry::EdgeEnd && matches!(p, Position::StoodOn | Position::Maker) && c.id("dep").is_some_and(|dep| {
        let mut alone = Document::from_json(&c.d.to_json()).unwrap();
        let name = alone.item(dep).map(|i| i.name.clone()).unwrap_or_default();
        alone.delete_rows(&[delete], &HashSet::new()).is_ok() && failed(&alone).iter().any(|f| f.starts_with(&format!("{name}: ")))
    });
    let (gone_tags, _) = goes(r, e, p, &c, held).map_err(|why| format!("cannot be built: {why}"))?;
    let label = format!("{e:?} by {r:?}, {p:?}, {a:?}");
    if a == Answer::Cancel {
        let bytes = c.d.to_json();
        c.d.delete_plan(&[delete], &HashSet::new())?;
        return if c.d.to_json() == bytes { Ok(true) } else { Err(format!("{label}: Cancel changed the file")) };
    }
    // A cell is a real document: every row builds before the delete.
    let before_failed = failed(&c.d);
    if !before_failed.is_empty() { return Err(format!("{label}: before the delete {before_failed:?} fail")); }
    let names: HashMap<ItemId, String> = c.d.items().iter().map(|i| (i.id, i.name.clone())).collect();
    let bytes = c.d.to_json();
    let plan = c.d.delete_plan(&[delete], &HashSet::new())?;
    said_once("Delete's question", plan.question());
    if a == Answer::All { bar_against_build(&bytes, delete, &plan.built_on, &names, &label.replace(", All", "")); }
    let mut gone: HashSet<&'static str> = gone_tags.into_iter().collect();
    let receipt = match a {
        Answer::Cancel => { if c.d.to_json() != bytes { return Err(format!("{label}: Cancel changed the file")); } return Ok(true); }
        Answer::Only => {
            // "Only" is withheld only where the document could not hold the rows left without the
            // one deleted, and then the bar says why (delete4, ruling 1).
            // Nothing stands on the row: Delete takes it alone, and there is no "only" to offer.
            if plan.alone_label().is_none() && plan.built_on.is_empty() { return Ok(false); }
            if plan.alone_label().is_none() {
                let why = plan.question().split_once(" cannot go alone: ").map(|(_, why)| why.to_owned());
                let refused = Document::from_json(&bytes).unwrap().delete_rows(&[delete], &HashSet::new()).is_err();
                return match (why, refused) {
                    (Some(why), true) => Err(format!("withheld: {label}: {why}")),
                    (None, _) => Err(format!("{label}: \"only\" is withheld and the bar does not say why: {}", plan.question())),
                    (Some(_), false) => Err(format!("{label}: \"only\" is withheld where it can be taken: {}", plan.question())),
                };
            }
            // What stood on the row stays, to fail and be repaired.
            gone.remove("dep");
            gone.remove("finish");
            // The row deleted goes, whichever it is (the finish between, on its own).
            gone.insert(delete_tag);
            c.d.delete_rows(&[delete], &HashSet::new()).map(|r| r.1)?
        }
        Answer::All if plan.asks() => c.d.delete_planned(&plan).map(|r| r.1)?,
        Answer::All => c.d.delete_unasked(&[delete], &HashSet::new()).map(|r| r.1)?,
    };
    let mut faults = vec![];
    // What "only" leaves is a file that saves and opens as the same bytes (delete4, ruling 1).
    if a == Answer::Only {
        let saved = c.d.to_json();
        match Document::from_json(&saved) {
            Ok(d) if d.to_json() == saved => {}
            Ok(_) => faults.push("the file saved after \"only\" does not open as the same bytes".into()),
            Err(why) => faults.push(format!("the file saved after \"only\" does not open: {why}")),
        }
    }
    // The rows present.
    for (tag, id) in &c.tags {
        let present = c.d.item(*id).is_some();
        if gone.contains(tag) == present {
            faults.push(format!("{} ({tag}) {}", names[id], if present { "stays, but goes by the table" } else { "went, but stays by the table" }));
        }
    }
    // The words: the receipt or the bar names every row that went.
    for id in names.keys().filter(|id| c.d.item(**id).is_none()) {
        let words = if plan.asks() && a == Answer::All { plan.question().to_string() + " " + &receipt } else { receipt.clone() };
        said_once("Delete's receipt", &words);
        if !words.contains(names[id].as_str()) { faults.push(format!("{} went unnamed (\"{receipt}\")", names[id])); }
    }
    // What was built: each part's volume and place in the world against the oracle, the same
    // document built without what went (and without what stood on it, for "only").
    let mut skip = gone.clone();
    // With "only", what stood on the row stays and fails, passing its body on: the oracle leaves
    // it out, and keeps what does not stand on the row (a Tool's Cut, a Stock's finish).
    let breaks = matches!(e, Entry::Seed | Entry::Face | Entry::Attachment | Entry::PlaneSupport | Entry::Projection | Entry::CylinderEnd)
        || e == Entry::EdgeEnd && held;
    if a == Answer::Only {
        if breaks { skip.insert("dep"); }
        if r == Route::FinishBetween && matches!(p, Position::StoodOn | Position::Maker) {
            skip.insert("finish");
            // The finish between rounds an edge the maker made, so it fails and passes its body
            // on. A Cut whose tool did not build is skipped whole and passes its stock on
            // (history's rule, `a_failed_tool_skips_its_whole_cut...`): the Tool's Cut is left
            // out, and its tool with it, so the other box stands alone, uncut.
            if e == Entry::Tool { skip.extend(["dep", "base"]); }
        }
    }
    // A Chamfer on an edge where the Intersect met its operand has no edge left when the
    // Intersect goes: it fails and passes its body on, so the oracle leaves it out.
    if r == Route::IntersectTop && p == Position::StoodOn && matches!(e, Entry::Face | Entry::EdgeEnd) { skip.insert("dep"); }
    // N-142 (3), N-151: the Chamfer on an edge whose end the maker made, where the end does not
    // hold it, stays when the maker goes, with either answer, and is rebuilt. Where it builds, the oracle chamfers the edge its
    // lasting name finds there (N-135: an end whose face can no longer be made says nothing);
    // where it fails, the oracle is without it, and the bar's count below says so.
    let dep_stays = e == Entry::EdgeEnd && matches!(p, Position::StoodOn | Position::Maker) && c.id("dep").is_some_and(|id| c.d.item(id).is_some());
    let dep_fails = dep_stays && failed(&c.d).iter().any(|f| f.starts_with(&format!("{}: ", names[&c.id("dep").unwrap()])));
    let edge_stays = dep_stays && !dep_fails && !skip.contains("dep");
    if dep_stays && dep_fails { skip.insert("dep"); }
    let mut oracle = route(r, &skip);
    if edge_stays {
        let name = c.id("dep").and_then(|id| c.d.item(id)).and_then(|i| i.pick_names.first().cloned().flatten())
            .ok_or(format!("{label}: the Chamfer has no lasting name"))?;
        let top = oracle.top.ok_or(format!("{label}: the oracle has no part"))?;
        let mesh = build(&oracle.d, top)?;
        let solid_engine::NamedEdge::Found(edge) = mesh.named_edge(&name, "Chamfer") else {
            return Err(format!("{label}: the oracle has no edge {}", name.description));
        };
        let id = oracle.d.chamfer(top, 0.1, vec![mesh.edge_info[edge].middle]).ok_or(format!("{label}: no Chamfer in the oracle"))?;
        oracle.d.set_pick_names(id, vec![Some(name)]);
        oracle.tags.insert("dep", id);
    } else if !skip.contains("dep") { entry(&mut oracle, e).map_err(|why| format!("{label}: the oracle: {why}"))?; }
    else if e == Entry::Tool { other_box(&mut oracle.d); }
    else if e == Entry::Stock && !skip.contains("hole") { stock_hole(&mut oracle).map_err(|why| format!("{label}: the oracle: {why}"))?; }
    // The oracle finishes the same edge as the document, by its lasting name: a finish on another
    // edge of the same part can have the same volume and a different place (the nine Stock cells
    // whose oracle rounded the other rim of the cylinder).
    if matches!(e, Entry::Stock | Entry::Face | Entry::EdgeEnd) {
        let words = |d: &Document, id: Option<ItemId>| id.and_then(|id| d.item(id))
            .map(|i| i.pick_names.iter().flatten().map(|n| n.description.clone()).collect::<Vec<_>>());
        if let (Some(now), Some(expected)) = (words(&c.d, c.id("dep")), words(&oracle.d, oracle.id("dep"))) {
            if now != expected { faults.push(format!("the finish is on {now:?}, the oracle's on {expected:?}")); }
        }
    }
    // A Hole on a round face whose end went, left by "only": it is measured from the end that is
    // there now, so it builds where that end puts it, or fails with its reason. Against the
    // oracle without it: the same parts, each of no more volume (delete4, ruling 1).
    let measured_again = a == Answer::Only && e == Entry::CylinderEnd && c.id("dep").is_some_and(|id| c.d.item(id).is_some());
    match (parts(&c.d), parts(&oracle.d)) {
        (Ok(now), Ok(expected)) if measured_again => {
            if now.len() != expected.len() || now.iter().zip(&expected).any(|(x, y)| x.volume > y.volume + 1e-6 * y.volume) {
                faults.push(format!("parts {now:?}, by the oracle without the Hole {expected:?}"));
            }
        }
        (Ok(now), Ok(expected)) => {
            if std::env::var("DELETE_TABLE_MEASURE").is_ok() && now.len() == expected.len() {
                for (x, y) in now.iter().zip(&expected) { println!("MEASURE {label}: {:?}", differences(x, y)); }
            }
            if !close(&now, &expected) { faults.push(format!("parts {now:?}, by the oracle {expected:?}")); }
        }
        (now, expected) => faults.push(format!("parts {now:?} / oracle {expected:?}")),
    }
    // The Fillet under the Stock entry's Hole deleted: the Hole stays on the end face, whole again,
    // and is where it was. By hand: the part without the Hole (built so), less a cylinder of 6 by
    // 8 whose centre is 4 mm under the end face, 5 mm off the base's axis, in the base's frame.
    if e == Entry::Stock && p == Position::Standing && a == Answer::All && c.id("hole").is_some() {
        let bare = route(r, &["dep", "hole", "plane"].into_iter().collect());
        match (parts(&c.d), parts(&bare.d)) {
            (Ok(now), Ok(without)) if now.len() == 1 && without.len() == 1 => {
                let (v0, c0) = (without[0].volume, without[0].centre);
                let v = std::f64::consts::PI * 9. * 8.;
                let end = if r == Route::UnionTop { -1. } else { 1. };
                let m = c.d.world_matrix(c.tags["base"]);
                let local = [5., 16. * end, 0.];
                let ch: P3 = std::array::from_fn(|i| (0..3).map(|k| m[i][k] * local[k]).sum::<f64>() + m[i][3]);
                let volume = v0 - v;
                let centre: P3 = std::array::from_fn(|i| (v0 * c0[i] - v * ch[i]) / volume);
                let off = (0..3).map(|i| (now[0].centre[i] - centre[i]).abs()).fold(0., f64::max);
                if (now[0].volume - volume).abs() > 1e-6 * volume || off > 1e-6 {
                    faults.push(format!("the Hole is not where it was: {} mm3 at {:?}, by hand {volume} at {centre:?}", now[0].volume, now[0].centre));
                }
            }
            (now, without) => faults.push(format!("the Hole's hand figure: parts {now:?}, without the Hole {without:?}")),
        }
    }
    // The Intersect's operand left on its own when the part's first feature goes: its place in
    // the world by hand, from its own placement and the part's, multiplied as matrices here and
    // not through `compose_placements` (which Delete and the oracle both use).
    if r == Route::IntersectTop && p == Position::First && a == Answer::All {
        let hand = intersect_operand_by_hand();
        match parts(&c.d) {
            Ok(now) if now.iter().any(|x| x.bounds.iter().flatten().zip(hand.iter().flatten()).all(|(p, q)| (p - q).abs() < 1e-3)) => {}
            now => faults.push(format!("the Intersect's operand is not where it was: by hand {hand:?}, parts {now:?}")),
        }
    }
    // Each row's state: after "all" nothing fails; after "only" the row that stood on what went
    // fails, and nothing else.
    let now_failed = failed(&c.d);
    // A Chamfer on an edge where the Intersect met its operand has no edge left: it fails, as
    // what merely comes later does (N-050).
    let lost_edge = r == Route::IntersectTop && p == Position::StoodOn && matches!(e, Entry::Face | Entry::EdgeEnd) || dep_fails;
    let allowed: Vec<_> = if a == Answer::Only || lost_edge {
        ["dep", "finish"].iter().filter_map(|t| c.id(t)).map(|id| names[&id].clone()).collect()
    } else { vec![] };
    if now_failed.iter().any(|n| !allowed.iter().any(|a| n.starts_with(&format!("{a}:")))) { faults.push(format!("after the delete {now_failed:?} fail")); }
    // A row that fails says why, and names only a repair there is where it sends the person
    // (delete4, ruling 2): Release and Replace Reference are on the toolbar of a sketch on a face.
    for f in &now_failed {
        let reason = f.split_once(": ").map_or("", |(_, why)| why);
        if reason.trim().is_empty() { faults.push(format!("{f} fails with no reason")); }
        for button in ["Release Reference", "Replace Reference"] {
            if !reason.contains(button) { continue; }
            // "... Select Sketch 4, press Edit Sketch, ...": the sketch it sends the person to.
            let sent = reason.split_once("Select ").map(|(_, rest)| rest.split(',').next().unwrap_or("").trim())
                .and_then(|name| c.d.items().iter().find(|i| i.name == name).map(|i| i.id));
            if !sent.is_some_and(|id| c.d.sketch_attachment(id).is_some()) { faults.push(format!("{f} names {button}, which its sketch does not offer")); }
        }
    }
    // The same bytes after one Undo.
    if !c.d.undo() || c.d.to_json() != bytes { faults.push("Undo does not give the same bytes".into()); }
    if faults.is_empty() { Ok(true) } else { Err(format!("{label}: {}", faults.join("; "))) }
}

/// The owners of sketches deleted, and the rows deleted with their own sketch, beside a route's part.
const OWNERS: [&str; 4] = ["Loft", "Sweep", "Extrude with its own sketch selected", "Two sketches selected together"];

/// An owner of sketches deleted, and a row deleted with its own sketch, beside a route's part.
fn owners() -> Vec<Result<(), String>> {
    let mut out = vec![];
    for owner in OWNERS {
        let mut c = route(Route::StockChain, &HashSet::new());
        let before = parts(&c.d);
        let d = &mut c.d;
        let low = d.add_sketch_placed(Plane::Xz, [80., 0., 0.], [0.; 3]).unwrap();
        d.sketch_add(low, Outline::Rect { center: [0.; 2], size: [6.; 2] }).unwrap();
        let (row, select) = match owner {
            "Loft" => {
                let high = d.add_sketch_placed(Plane::Xz, [80., 10., 0.], [0.; 3]).unwrap();
                d.sketch_add(high, Outline::Rect { center: [0.; 2], size: [3.; 2] }).unwrap();
                let id = d.loft(&[low, high]).unwrap();
                (id, vec![id])
            }
            "Sweep" => {
                let path = d.add_sketch_placed(Plane::Xy, [80., 0., 0.], [0.; 3]).unwrap();
                d.sketch_add_path(path, [0., 0.], &[solid_engine::Segment::Line { to: [0., 10.] }], &[]).unwrap();
                match d.sweep(low, path) {
                    Ok(id) => (id, vec![id]),
                    Err(why) => { out.push(Err(format!("cannot be built: Sweep: {why}"))); continue; }
                }
            }
            "Two sketches selected together" => {
                // Two rows that go without a question: the receipt names both ("Deleted A, B").
                let other = d.add_sketch_placed(Plane::Xz, [90., 0., 0.], [0.; 3]).unwrap();
                d.sketch_add(other, Outline::Rect { center: [0.; 2], size: [4.; 2] }).unwrap();
                (low, vec![low, other])
            }
            _ => {
                let id = d.extrude(low, 4.).unwrap();
                (id, vec![low, id])
            }
        };
        let names: Vec<_> = d.items().iter().filter(|i| d.parent_of(i.id) == Some(row) || select.contains(&i.id)).map(|i| i.name.clone()).collect();
        let bytes = d.to_json();
        let plan = d.delete_plan(&select, &Default::default()).unwrap();
        said_once("Delete's question", plan.question());
        let receipt = if plan.asks() { d.delete_planned(&plan).map(|r| r.1) } else { d.delete_unasked(&select, &Default::default()).map(|r| r.1) };
        let mut faults = vec![];
        if owner.starts_with("Two") && plan.asks() { faults.push("asks, where two loose sketches go without a question".into()); }
        match receipt {
            Err(why) => faults.push(format!("refused: {why}")),
            Ok(receipt) => {
                for n in &names { if !receipt.contains(n.as_str()) { faults.push(format!("{n} went unnamed (\"{receipt}\")")); } }
                if d.items().iter().any(|i| names.contains(&i.name)) { faults.push("a row of it stays".into()); }
            }
        }
        if parts(d) != before { faults.push("the route's part changed".into()); }
        if !d.undo() || d.to_json() != bytes { faults.push("Undo does not give the same bytes".into()); }
        out.push(if faults.is_empty() { Ok(()) } else { Err(format!("{owner}: {}", faults.join("; "))) });
    }
    out
}

/// Cells that do not pass yet, each asserted to still fail so that it is noticed when it starts
/// to pass. None: the two faults the table found in delete6 are repaired (a Hole on a filleted
/// end left failing when the Fillet went, in the engine's reading of a piece's name; a sketch
/// on an Intersect's operand deleted with the part's first feature, by `surviving_operand`).
const FAILING: [&str; 0] = [];

#[test]
fn the_table_by_every_route_on_real_documents() {
    let (mut ran, mut answers, mut not_built, mut faults, mut withheld) = (0, 0, vec![], vec![], vec![]);
    // Routes are paired where one varies the other (a tool branch one or two deep, a Pattern's
    // or a Mirror's copy, a Union or an Intersect on top): each pair takes the entries in turn.
    let pairs: [&[Route]; 7] = [&[Route::StockChain], &[Route::ToolBranch, Route::ToolBranchTwoDeep], &[Route::PatternCopy, Route::MirrorCopy],
        &[Route::FinishBetween], &[Route::IntersectTop], &[Route::UnionTop], &[Route::FilletedCutter]];
    for pair in pairs {
        for (k, e) in ENTRIES.into_iter().enumerate() {
            let r = pair[k % pair.len()];
            for p in POSITIONS {
                let mut real = false;
                for a in ANSWERS {
                    // DELETE_TABLE_CELLS=<words> runs only the cells whose label has them (for the
                    // mutations' runs); the table's acceptance runs all.
                    let label = format!("{e:?} by {r:?}, {p:?}, {a:?}");
                    if std::env::var("DELETE_TABLE_CELLS").is_ok_and(|w| !w.split('|').any(|w| label.contains(w))) { continue; }
                    if std::env::var("DELETE_TABLE_SKIP").is_ok_and(|w| w.split('|').any(|w| label.contains(w))) { continue; }
                    match run(r, e, p, a) {
                        Ok(true) => { answers += 1; real = true; }
                        Ok(false) => {}
                        Err(why) if why.starts_with("withheld: ") => withheld.push(why["withheld: ".len()..].to_owned()),
                        Err(why) if why.starts_with("cannot be built") => { not_built.push(format!("{e:?} by {r:?}, {p:?}: {why}")); break; }
                        Err(why) => { faults.push(why); real = true; }
                    }
                }
                if real { ran += 1; }
            }
        }
    }
    for result in owners() {
        match result {
            Ok(()) => { ran += 1; answers += 1; }
            Err(why) if why.starts_with("cannot be built") => not_built.push(why),
            Err(why) => faults.push(why),
        }
    }
    // The cells counted from the lists that make them (the record said 318 for 319; review N5).
    let cells = pairs.len() * ENTRIES.len() * POSITIONS.len() + OWNERS.len();
    assert_eq!(ROUTES.len(), 9, "a new route goes into a pair");
    println!("{cells} cells: {ran} real ({answers} answers), {} cannot be built:", not_built.len());
    for why in &not_built { println!("  {why}"); }
    if std::env::var("DELETE_TABLE_CELLS").is_err() && std::env::var("DELETE_TABLE_SKIP").is_err() {
        assert_eq!(ran + not_built.len(), cells, "every cell the lists make is run or says why it cannot be built");
    }
    println!("{} cells where \"only\" is withheld, each with the bar's reason:", withheld.len());
    for why in &withheld { println!("  {why}"); }
    let filtered = std::env::var("DELETE_TABLE_CELLS").is_ok() || std::env::var("DELETE_TABLE_SKIP").is_ok();
    {
        let bar = BAR.lock().unwrap();
        println!("the bar against the build, over {} cells: {} where the bar names a row that builds, {} where a row fails that the bar did not name",
            bar.cells, bar.names_a_row_that_builds.len(), bar.fails_unnamed.len());
        for m in bar.names_a_row_that_builds.iter().chain(&bar.fails_unnamed) { println!("  BAR {m}"); }
    }
    let (known, faults): (Vec<_>, Vec<_>) = faults.into_iter().partition(|f| FAILING.iter().any(|l| f.starts_with(&format!("{l}:"))));
    println!("{} cells listed as failing still fail", known.len());
    if !filtered { assert_eq!(known.len(), FAILING.len(), "a listed cell passes now: take it off the list\n{known:?}"); }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}



/// The part's one body as the history builds it.
fn top_volume(d: &Document) -> f64 {
    let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap().rows[&root].mesh.as_ref().unwrap().volume
}

/// Review AL, finding 3: a rim of one feature split by other rows. A cylinder of radius 20 and
/// height 20 about the origin; `notches` boxes 6 mm on a side, each its own Cut, at the top rim
/// on +X, then +Z, then -X; a 1 mm Chamfer on the rim at 45 degrees between +X and +Z, named
/// from the build. With one notch the rim is one edge with no ends; with more, the Chamfer is
/// on the piece between the first two notches, ended by their faces.
fn notched_rim(notches: usize) -> (Document, Vec<ItemId>, ItemId) {
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Cylinder);
    d.set_shape(stock, Shape::Cylinder { radius: 20., height: 20. });
    d.set_position(stock, [0.; 3]);
    let mut body = stock;
    let mut cuts = vec![];
    for at in [[20., 10., 0.], [0., 10., 20.], [-20., 10., 0.]].into_iter().take(notches) {
        let tool = d.add(ShapeKind::Box);
        d.set_shape(tool, Shape::Box { width: 6., height: 6., depth: 6. });
        d.set_position(tool, at);
        body = d.combine(CombineMode::Cut, &[body, tool]).unwrap();
        cuts.push(body);
    }
    let at = [200f64.sqrt(), 10., 200f64.sqrt()];
    let mesh = build(&d, body).unwrap();
    let name = mesh.edge_name(mesh.edge_at(at).expect("the rim") as usize).expect("its name");
    let chamfer = d.chamfer(body, 1., vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name)]);
    (d, cuts, chamfer)
}

/// Delete's question names every row the answer leaves failed (the architect's ruling on review
/// AL's finding 3): a rim's ends hold nothing only where the rim is whole after the answer, every
/// row at its stored ends going; where one stays, the rim stays split and the Chamfer on the
/// piece is named. Each cell: the question's words, then each answer offered on a copy, with
/// what is built after it: the rows that fail and the volume against a hand figure.
#[test]
fn a_rim_split_by_cuts_names_its_chamfer_unless_the_answer_leaves_it_whole() {
    use std::f64::consts::PI;
    // By hand: the cylinder; a notch, 3 mm deep under the top and 6 mm across at the rim,
    // 3 (the integral of sqrt(400 - z^2) from -3 to 3, less 17 x 6); a 1 mm Chamfer round the
    // whole rim, a 0.5 mm2 triangle about the axis at its centroid, 20 - 1/3 from it.
    let cylinder = PI * 400. * 20.;
    let notch = 3. * (3. * 391f64.sqrt() + 400. * 0.15f64.asin() - 17. * 6.);
    let whole_rim = 0.5 * 2. * PI * (20. - 1. / 3.);
    let piece = piece_bevel();
    let changed = "Chamfer 1: Chamfer 1: Cylinder 1 edge (top / wall) has changed its ends. The saved pick needs a replacement.";
    // `all_fails`: the Chamfer is left failed after "Delete N" (only the known limit); `after`: the
    // volume by hand once the Chamfer is rebuilt, or fails passing its body on.
    struct Cell { name: &'static str, notches: usize, delete: &'static [usize], question: &'static str, all_fails: bool, after: f64 }
    let cells = [
        // (i) One notch: the rim is one edge, with no end to hold; deleted, the rim is whole and
        // the Chamfer is rebuilt round all of it.
        Cell { name: "(i) one notch, deleted", notches: 1, delete: &[0], question: "Delete Cut 1 together with Box 1?", all_fails: false,
            after: cylinder - whole_rim },
        // The two notches that end the piece, both deleted, and no other: whole again, as N-142.
        Cell { name: "two notches, both deleted", notches: 2, delete: &[0, 1], question: "Delete Cut 1 and Cut 2 together with Box 1 and Box 2?",
            all_fails: false, after: cylinder - whole_rim },
        // (ii) Review AL's rim-three: the first of three deleted. The second still ends the
        // piece, which cannot be found as it was picked: the Chamfer is named.
        Cell { name: "(ii) three notches, the first deleted", notches: 3, delete: &[0],
            question: "Delete Cut 1 and what is built on it: Chamfer 1? Box 1 goes with them", all_fails: false, after: cylinder - 2. * notch },
        // The same with two notches: the one left still splits the rim.
        Cell { name: "two notches, the first deleted", notches: 2, delete: &[0],
            question: "Delete Cut 1 and what is built on it: Chamfer 1? Box 1 goes with them", all_fails: false, after: cylinder - notch },
        // A notch at neither end of the piece: the piece is as it was, bevelled between the
        // first two notches (review AL's second read, finding 4: this volume was not asserted).
        Cell { name: "three notches, the third deleted", notches: 3, delete: &[2], question: "Delete Cut 3 together with Box 3?", all_fails: false,
            after: cylinder - 2. * notch - piece },
        // (iii) The known limit: both notches at the piece's ends deleted, a third elsewhere on
        // the rim kept. The rim stays split, so the Chamfer fails, but which rows split a rim is
        // known only from the built body, which the plan does not hold: it is not named.
        Cell { name: "(iii) three notches, both at the piece's ends deleted (the known limit)", notches: 3, delete: &[0, 1],
            question: "Delete Cut 1 and Cut 2 together with Box 1 and Box 2?", all_fails: true, after: cylinder - notch },
    ];
    let mut faults = vec![];
    for cell in &cells {
        let (d, cuts, chamfer) = notched_rim(cell.notches);
        let before = top_volume(&d);
        if cell.notches == 3 && (before - 24962.371).abs() > 1e-3 { faults.push(format!("{}: before, {before}, review AL's 24962.371", cell.name)); }
        if !failed(&d).is_empty() { faults.push(format!("{}: before, {:?}", cell.name, failed(&d))); }
        let ids: Vec<_> = cell.delete.iter().map(|&k| cuts[k]).collect();
        let mut all = Document::from_json(&d.to_json()).unwrap();
        let plan = all.plan_deletion(&ids, &HashSet::new(), false).unwrap();
        said_once("Delete's question", plan.question());
        if plan.question() != cell.question { faults.push(format!("{}: asks {:?}, not {:?}", cell.name, plan.question(), cell.question)); }
        let named = plan.built_on.contains(&chamfer);
        // "Delete N": what the question names goes; nothing is left failed.
        all.delete_planned(&plan).unwrap();
        let fails = failed(&all);
        let left_failed = fails.iter().any(|f| f == changed);
        if left_failed != cell.all_fails { faults.push(format!("{}: after \"Delete {}\": {fails:?}", cell.name, plan.rows.len())); }
        if named && all.item(chamfer).is_some() { faults.push(format!("{}: named, yet the Chamfer stays", cell.name)); }
        if !named && fails.iter().any(|f| f.starts_with("Chamfer 1: ")) && !cell.name.contains("known limit") {
            faults.push(format!("{}: the Chamfer fails unnamed: {fails:?}", cell.name));
        }
        // The volume by hand: the Chamfer gone (named), or rebuilt round the whole rim, or failed
        // and passing its body on.
        let volume = top_volume(&all);
        let by_hand = if named { cylinder - (cell.notches - cell.delete.len()) as f64 * notch } else { cell.after };
        if (volume - by_hand).abs() > 1e-3 { faults.push(format!("{}: after \"Delete {}\", {volume}, by hand {by_hand}", cell.name, plan.rows.len())); }
        if cell.delete == [2] && (volume - 25015.016).abs() > 1e-3 { faults.push(format!("{}: {volume}, review AL's 25015.016", cell.name)); }
        // "Delete Cut 1 only", where offered: the Chamfer stays and fails with its reason.
        if named {
            if plan.alone_label().is_none() { faults.push(format!("{}: no \"only\"", cell.name)); continue; }
            let mut only = Document::from_json(&d.to_json()).unwrap();
            only.delete_rows(&ids, &HashSet::new()).unwrap();
            let fails = failed(&only);
            if fails != [changed] { faults.push(format!("{}: after \"only\": {fails:?}", cell.name)); }
            let volume = top_volume(&only);
            if (volume - cell.after).abs() > 1e-3 { faults.push(format!("{}: after \"only\", {volume}, by hand {}", cell.name, cell.after)); }
            if cell.notches == 3 && (volume - 25027.450).abs() > 1e-3 { faults.push(format!("{}: after \"only\", {volume}, review AL's 25027.450", cell.name)); }
        }
        eprintln!("{}: {:?}; after \"Delete {}\": {fails:?}, {volume:.3} mm3", cell.name, plan.question(), plan.rows.len());
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Clause (c) of `Document::makes_faces`: a row that is itself switched off makes no face
/// (refgone2 round 5, A4 (i); review AL's fourth read, `self-off.solid`, `read_self`). The
/// table's lists cannot carry it: their Hole drills the first tool above the cylinder, so the
/// Box still makes the rim's end there, and their switched-off row is never the one whose own
/// face ends the rim. Here a blind Hole, 6 mm across and 3 deep, centred 19 mm from the axis on
/// the cylinder's top, cuts through the outside rim and makes one stored end of the piece the
/// Chamfer is on; a Box 6 mm on a side at +Z, Cut 1, makes the other. The Hole switched off,
/// Delete on Cut 1 leaves the rim whole: the question is "Delete Cut 1 together with Box 1?",
/// and after it the Chamfer is bevelled round the whole rim, 8000 pi - pi (20 - 1/3) =
/// 25070.957 mm3, no row failed. With (c) out the plan names the Chamfer.
#[test]
fn a_rims_end_made_by_a_row_itself_switched_off_holds_nothing() {
    use std::f64::consts::PI;
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Cylinder);
    d.set_shape(stock, Shape::Cylinder { radius: 20., height: 20. });
    d.set_position(stock, [0.; 3]);
    let hole = d.hole(stock, 6., Some(3.), solid_engine::FacePick { point: [19., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let tool = d.add(ShapeKind::Box);
    d.set_shape(tool, Shape::Box { width: 6., height: 6., depth: 6. });
    d.set_position(tool, [0., 10., 20.]);
    let cut = d.combine(CombineMode::Cut, &[hole, tool]).unwrap();
    let at = [200f64.sqrt(), 10., 200f64.sqrt()];
    let mesh = build(&d, cut).unwrap();
    let name = mesh.edge_name(mesh.edge_at(at).expect("the rim") as usize).expect("its name");
    assert!(name.ends.iter().flatten().any(|f| f.item == hole), "the Hole makes an end of the piece: {:?}", name.ends);
    let chamfer = d.chamfer(cut, 1., vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name)]);
    assert!(failed(&d).is_empty(), "before: {:?}", failed(&d));
    assert!(d.set_suppressed(hole, true));
    let plan = d.plan_deletion(&[cut], &HashSet::new(), false).unwrap();
    said_once("Delete's question", plan.question());
    assert_eq!(plan.question(), "Delete Cut 1 together with Box 1?");
    assert!(!plan.built_on.contains(&chamfer));
    d.delete_planned(&plan).unwrap();
    assert!(failed(&d).is_empty(), "after: {:?}", failed(&d));
    let by_hand = 8000. * PI - PI * (20. - 1. / 3.);
    assert!((top_volume(&d) - by_hand).abs() < 1e-3 && (by_hand - 25070.957).abs() < 1e-3, "{}, by hand {by_hand}", top_volume(&d));
}

/// The 1 mm Chamfer on the piece of the rim between the notches on +X and +Z, by hand: at depth
/// u under the top, the bevel's section is 1 - u wide at radius 20 - u, across the angle the two
/// notches leave there, a right angle less twice asin(3 / (20 - u)) (each notch's wall is a
/// plane 3 mm from its axis); the integral from 0 to 1 of (20 - u) times that angle times (1 - u),
/// by Simpson's rule (review AL's second read: 12.4344005).
fn piece_bevel() -> f64 {
    use std::f64::consts::PI;
    let f = |u: f64| (20. - u) * (PI / 2. - 2. * (3. / (20. - u)).asin()) * (1. - u);
    let n = 1000;
    let h = 1. / n as f64;
    let sum: f64 = (0..=n).map(|i| {
        let w = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. };
        w * f(i as f64 * h)
    }).sum();
    let bevel = sum * h / 3.;
    assert!((bevel - 12.4344005).abs() < 1e-6, "{bevel}");
    bevel
}

/// Review AL's second read, finding 1, and the architect's ruling (N-214): a maker of a stored
/// end that is no longer a live row (deleted, or switched off) does not hold the rim split. Two
/// notches; Cut 1 taken out first, by "Delete Cut 1 only" (the Chamfer left failed with changed
/// ends) or switched off; then Delete on Cut 2. After the answer the rim is whole: the question
/// does not name the Chamfer, and "Delete 2" leaves it rebuilt round the whole rim, 8000 pi less
/// the bevel 0.5 x 2 pi (20 - 1/3), review AL's 25070.957. Before, the question named it and
/// "Delete 3" left the bare cylinder, 25132.741.
#[test]
fn a_rim_whose_other_divider_no_longer_makes_a_face_is_whole_after_the_answer() {
    use std::f64::consts::PI;
    let whole = PI * 400. * 20. - 0.5 * 2. * PI * (20. - 1. / 3.);
    let mut faults = vec![];
    for first in ["deleted alone", "switched off"] {
        let (mut d, cuts, chamfer) = notched_rim(2);
        match first {
            "deleted alone" => { d.delete_rows(&cuts[..1], &HashSet::new()).unwrap(); }
            _ => assert!(d.set_suppressed(cuts[0], true)),
        }
        let before = failed(&d);
        let mut all = Document::from_json(&d.to_json()).unwrap();
        let plan = all.plan_deletion(&cuts[1..2], &HashSet::new(), false).unwrap();
        said_once("Delete's question", plan.question());
        let question = "Delete Cut 2 together with Box 2?";
        if plan.question() != question || plan.built_on.contains(&chamfer) {
            faults.push(format!("Cut 1 {first}: asks {:?} ({}), not {question:?}", plan.question(), plan.confirm_label()));
        }
        all.delete_planned(&plan).unwrap();
        let after = failed(&all);
        if all.item(chamfer).is_none() || !after.is_empty() { faults.push(format!("Cut 1 {first}: after \"{}\", the Chamfer {}: {after:?}",
            plan.confirm_label(), if all.item(chamfer).is_some() { "stays" } else { "is gone" })); }
        let volume = top_volume(&all);
        if (volume - whole).abs() > 1e-3 || (volume - 25070.957).abs() > 1e-3 {
            faults.push(format!("Cut 1 {first}: after \"{}\", {volume}, by hand {whole}, review AL's 25070.957", plan.confirm_label()));
        }
        eprintln!("Cut 1 {first}: before {before:?}; {:?} {}; after {after:?}, {volume:.3} mm3", plan.question(), plan.confirm_label());
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// What makes a notch of the rim in the table of switched-off rows (review AL's third read,
/// finding 1, N-223): a Box cut straight in; a Hole in that first tool; a Linear Pattern's copy
/// (the source well off the cylinder); a Mirror's copy (the source well off it, not kept).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Divider { Cut, HoleInTool, PatternCopy, MirrorCopy }
const DIVIDERS: [Divider; 4] = [Divider::Cut, Divider::HoleInTool, Divider::PatternCopy, Divider::MirrorCopy];
/// Which row on the kept notch's path up the tree is switched off: none; the divider (the row
/// that makes the notch's faces); its parent; its grandparent.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Off { None, Divider, Parent, Grandparent }
const OFFS: [Off; 4] = [Off::None, Off::Divider, Off::Parent, Off::Grandparent];
/// The divider's place under its parent: its stock or its tool.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place { Stock, Tool }
const PLACES: [Place; 2] = [Place::Stock, Place::Tool];

/// One document of the table: a cylinder of radius 20 and height 20 about the origin; a notch
/// at the top rim on +X (A) and one on +Z (B), each 6 mm on a side, each its own Cut, made by
/// `divider`. At depth 1 the divider is the notch's Cut's tool (a notch is cut by a tool, so
/// it has no cell as a stock there). At depth 2 the notch's Cut takes a row of the divider's
/// own: with the divider as its stock, a Cut whose tool (a 2 mm box) takes a bite out of the
/// divider's top, above the cylinder; with the divider as its tool, a Union of such a box with
/// it (`place`). Then a
/// pocket 6 x 6 x 3 in the middle of the bottom (Cut 3 at depth 1), which no rim touches; a
/// 1 mm Chamfer on the piece of the rim between A and B, named from the build. Returns the
/// document, the two notches' Cuts, each notch's path up from its divider, the pocket's Cut and
/// the Chamfer.
fn notch_table_part(divider: Divider, depth: usize, place: Place) -> Result<(Document, [ItemId; 2], [Vec<ItemId>; 2], ItemId, ItemId), &'static str> {
    if depth == 1 && place == Place::Stock { return Err("at depth 1 the divider is the notch's Cut's tool: a notch is cut by a tool"); }
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Cylinder);
    d.set_shape(stock, Shape::Cylinder { radius: 20., height: 20. });
    d.set_position(stock, [0.; 3]);
    let boxed = |d: &mut Document, at: P3, side: f64| {
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: side, height: side, depth: side });
        d.set_position(b, at);
        b
    };
    let mut body = stock;
    let mut cuts = [0; 2];
    let mut paths: [Vec<ItemId>; 2] = [vec![], vec![]];
    for (k, at) in [[20., 10., 0.], [0., 10., 20.]].into_iter().enumerate() {
        let maker = match divider {
            Divider::Cut => boxed(&mut d, at, 6.),
            Divider::HoleInTool => {
                let b = boxed(&mut d, at, 6.);
                d.hole(b, 1., Some(1.), solid_engine::FacePick { point: [0., 3., 0.], normal: [0., 1., 0.] }).expect("a Hole in the tool")
            }
            Divider::PatternCopy => {
                let source = if k == 0 { [60., 10., 0.] } else { [0., 10., 60.] };
                let b = boxed(&mut d, source, 6.);
                let axis = if k == 0 { solid_model::Axis::X } else { solid_model::Axis::Z };
                d.pattern(b, solid_model::PatternKind::Linear { axis, spacing: -40., count: 2 }).expect("a pattern")
            }
            Divider::MirrorCopy => {
                let source = if k == 0 { [40., 10., 0.] } else { [0., 10., 40.] };
                let b = boxed(&mut d, source, 6.);
                d.mirror(b, if k == 0 { Plane3::Yz } else { Plane3::Xy }, 30., false).expect("a mirror")
            }
        };
        paths[k].push(maker);
        let tool = if depth == 2 {
            let bite = boxed(&mut d, [at[0], 13., at[2]], 2.);
            let inner = match place {
                Place::Stock => d.combine(CombineMode::Cut, &[maker, bite]).unwrap(),
                Place::Tool => d.combine(CombineMode::Union, &[bite, maker]).unwrap(),
            };
            paths[k].push(inner);
            inner
        } else { maker };
        body = d.combine(CombineMode::Cut, &[body, tool]).unwrap();
        cuts[k] = body;
        paths[k].push(body);
    }
    let pocket_tool = boxed(&mut d, [0., -10., 0.], 6.);
    let pocket = d.combine(CombineMode::Cut, &[body, pocket_tool]).unwrap();
    // The path goes on up to the row that takes the notch's Cut: B for A, the pocket for B.
    if depth == 1 {
        paths[0].push(cuts[1]);
        paths[1].push(pocket);
    }
    let at = [200f64.sqrt(), 10., 200f64.sqrt()];
    let mesh = build(&d, pocket).unwrap();
    let name = mesh.edge_name(mesh.edge_at(at).expect("the rim") as usize).expect("its name");
    let chamfer = d.chamfer(pocket, 1., vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name)]);
    Ok((d, cuts, paths, pocket, chamfer))
}

/// The rows in an item's tree as the tree lists them: its stock's, the row, then its tools'.
fn subtree(d: &Document, id: ItemId, out: &mut Vec<ItemId>) {
    let inputs: Vec<_> = d.inputs_of(id).into_iter().map(|i| i.id).collect();
    if let Some(&stock) = inputs.first() { subtree(d, stock, out); }
    out.push(id);
    for &tool in inputs.iter().skip(1) { subtree(d, tool, out); }
}

/// "A", "A and B", "A, B and C".
fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Delete's question never leaves out a dependent it cannot be sure survives (review AL's third
/// read, finding 1, and the ruling N-223). A rim's ends hold nothing only where every row at
/// them certainly makes no face after the answer: it goes with the answer, it is no longer in
/// the document, it is itself switched off, or it is a tool (not the stock) of a switched-off
/// row at any depth. The stock of a switched-off row is live: it passes its stock on.
///
/// Generated from the lists: what the divider is (`DIVIDERS`), its place under its parent
/// (`PLACES`), its depth (1, 2), which row on the kept notch's path is switched off (`OFFS`),
/// and which notch is deleted (A or B); the place where the path enters the switched-off row
/// (stock or tool) is read from the document, and both occur at both depths. Each cell: the question's words, then each answer offered on
/// a copy, with the rows that fail and the volume against a hand figure. One check runs over
/// every cell: no answer leaves a row failed that the question did not name.
///
/// The overcalls, listed: a switched-off Pattern or Mirror on the kept notch's path leaves only
/// its source, off the cylinder, but the source is its stock and makes faces, so the end is held
/// and the Chamfer is named, though "only" would leave it whole round the rim (12 cells); and
/// clear-miss, a Cut switched on whose tool misses the part. Neither leaves a row failed.
#[test]
fn a_switched_off_row_on_a_rims_divider_is_named_by_what_it_passes_on() {
    use std::f64::consts::PI;
    // By hand, as `a_rim_split_by_cuts_names_its_chamfer_unless_the_answer_leaves_it_whole`;
    // the pocket, 6 x 6 and 3 deep, wholly inside the bottom.
    let cylinder = PI * 400. * 20.;
    let notch = 3. * (3. * 391f64.sqrt() + 400. * 0.15f64.asin() - 17. * 6.);
    let whole_rim = 0.5 * 2. * PI * (20. - 1. / 3.);
    let pocket = 6. * 6. * 3.;
    let changed = "Chamfer 1: Chamfer 1: Cylinder 1 edge (top / wall) has changed its ends. The saved pick needs a replacement.";
    let mut faults = vec![];
    let mut unnamed = vec![];
    let (mut cells, mut not_made, mut overcalls) = (0, vec![], 0);
    let mut places = HashSet::new();
    for divider in DIVIDERS { for under in PLACES { for depth in [1, 2] { for off in OFFS { for deleted in [0usize, 1] {
        let kept = 1 - deleted;
        let (mut d, cuts, paths, pocket_cut, chamfer) = match notch_table_part(divider, depth, under) {
            Ok(part) => part,
            Err(why) => { not_made.push(format!("{divider:?}, the {under:?} of its parent, depth {depth}, {off:?} off, notch {deleted}: {why}")); continue }
        };
        let name = |d: &Document, id: ItemId| d.item(id).unwrap().name.clone();
        let label = format!("{divider:?}, the {under:?} of its parent, depth {depth}, {off:?} off on {}'s path, {} deleted",
            ["A", "B"][kept], name(&d, cuts[deleted]));
        let before = top_volume(&d);
        let piece = cylinder - 2. * notch - pocket - before;
        if !failed(&d).is_empty() || !(12.43..12.44).contains(&piece) { faults.push(format!("{label}: before, {:?}, bevel {piece}", failed(&d))); continue; }
        let path = &paths[kept];
        let switched = match off { Off::None => None, Off::Divider => Some(0), Off::Parent => Some(1), Off::Grandparent => Some(2) };
        let mut place = "nothing";
        if let Some(i) = switched {
            let row = path[i];
            if !d.set_suppressed(row, true) || !d.item(row).unwrap().suppressed {
                not_made.push(format!("{label}: {} cannot be switched off", name(&d, row)));
                continue;
            }
            place = if i == 0 { "itself" } else if d.inputs_of(row).first().map(|i| i.id) == Some(path[i - 1]) { "stock" } else { "tool" };
            places.insert((depth, place));
        }
        cells += 1;
        // By hand: a switched-off row passes its stock on and drops its tools; a switched-off
        // pattern or mirror leaves only its source, off the cylinder; a switched-off Hole leaves
        // its box, which makes the notch as before.
        let kept_made = match (off, divider) {
            (Off::None, _) => true,
            (Off::Divider, Divider::HoleInTool) => true,
            (Off::Divider, _) => false,
            _ => place == "stock",
        };
        let pocket_made = switched.map(|i| path[i]) != Some(pocket_cut);
        let rest = cylinder - if kept_made { notch } else { 0. } - if pocket_made { pocket } else { 0. };
        // The Chamfer must be named where the rim stays split after the answer, and is not
        // named where it is whole, but for the overcalls the rule cannot tell (`overcall`).
        let overcall = off == Off::Divider && matches!(divider, Divider::PatternCopy | Divider::MirrorCopy);
        let must_name = kept_made || overcall;
        if overcall { overcalls += 1; }
        // What goes with the Cut: its tool's rows.
        let mut with = vec![];
        for tool in d.inputs_of(cuts[deleted]).into_iter().skip(1).map(|i| i.id).collect::<Vec<_>>() { subtree(&d, tool, &mut with); }
        let with: Vec<_> = with.into_iter().map(|id| name(&d, id)).collect();
        let cut = name(&d, cuts[deleted]);
        let question = if must_name {
            format!("Delete {cut} and what is built on it: Chamfer 1? {} {} with them", and_list(&with), if with.len() == 1 { "goes" } else { "go" })
        } else { format!("Delete {cut} together with {}?", and_list(&with)) };
        let mut all = Document::from_json(&d.to_json()).unwrap();
        let plan = all.plan_deletion(&[cuts[deleted]], &HashSet::new(), false).unwrap();
        said_once("Delete's question", plan.question());
        let named = plan.built_on.contains(&chamfer);
        let says: HashSet<String> = plan.rows.iter().map(|&id| name(&d, id)).collect();
        if plan.question() != question { faults.push(format!("{label} (enters at its {place}): asks {:?}, not {question:?}", plan.question())); }
        // "Delete N".
        all.delete_planned(&plan).unwrap();
        let after = failed(&all);
        for f in &after { if !says.iter().any(|n| f.starts_with(&format!("{n}: "))) { unnamed.push(format!("{label}, \"{}\": {f}", plan.confirm_label())); } }
        let by_hand = rest - if !named && !kept_made { whole_rim } else { 0. };
        let volume = top_volume(&all);
        if (volume - by_hand).abs() > 1e-3 { faults.push(format!("{label}: after \"{}\", {volume}, by hand {by_hand}", plan.confirm_label())); }
        // "Delete Cut N only", where offered: the Chamfer stays, failed where the rim stays split.
        if named {
            if plan.alone_label().is_none() { faults.push(format!("{label}: no \"only\"")); continue; }
            let mut only = Document::from_json(&d.to_json()).unwrap();
            only.delete_rows(&[cuts[deleted]], &HashSet::new()).unwrap();
            let fails = failed(&only);
            for f in &fails { if !says.iter().any(|n| f.starts_with(&format!("{n}: "))) { unnamed.push(format!("{label}, \"only\": {f}")); } }
            let expected: Vec<String> = if kept_made { vec![changed.into()] } else { vec![] };
            if fails != expected { faults.push(format!("{label}: after \"only\", {fails:?}, not {expected:?}")); }
            let by_hand = rest - if kept_made { 0. } else { whole_rim };
            let volume = top_volume(&only);
            if (volume - by_hand).abs() > 1e-3 { faults.push(format!("{label}: after \"only\", {volume}, by hand {by_hand}")); }
        }
        eprintln!("{label} (enters at its {place}): {:?}; after \"{}\": {after:?}, {volume:.3} mm3", plan.question(), plan.confirm_label());
    }}}}}
    for depth in [1, 2] { for place in ["stock", "tool"] {
        if !places.contains(&(depth, place)) { faults.push(format!("no cell at depth {depth} switches off a row the path enters at its {place}")); }
    }}
    // The limit, an enabled row that makes no face (review AL's third read, clear-miss): notch
    // A's box moved clear of the cylinder, to x = 50, so that Cut 1 removes nothing and the
    // Chamfer already fails; Delete on Cut 2 still names the Chamfer, which "only" leaves whole
    // round the rim. A row that is in the document and switched on is taken to make its faces.
    {
        let (mut d, cuts, paths, _, chamfer) = notch_table_part(Divider::Cut, 1, Place::Tool).unwrap();
        d.set_position(paths[0][0], [50., 10., 0.]);
        let mut all = Document::from_json(&d.to_json()).unwrap();
        let plan = all.plan_deletion(&[cuts[1]], &HashSet::new(), false).unwrap();
        said_once("Delete's question", plan.question());
        let question = "Delete Cut 2 and what is built on it: Chamfer 1? Box 2 goes with them";
        if plan.question() != question { faults.push(format!("clear-miss: asks {:?}, not {question:?}", plan.question())); }
        all.delete_planned(&plan).unwrap();
        let volume = top_volume(&all);
        if all.item(chamfer).is_some() || (volume - (cylinder - pocket)).abs() > 1e-3 { faults.push(format!("clear-miss: after \"Delete 3\", {volume}")); }
        let mut only = d;
        only.delete_rows(&[cuts[1]], &HashSet::new()).unwrap();
        let volume = top_volume(&only);
        if !failed(&only).is_empty() || (volume - (cylinder - pocket - whole_rim)).abs() > 1e-3 {
            faults.push(format!("clear-miss: after \"only\", {:?}, {volume}", failed(&only)));
        }
        eprintln!("clear-miss (the limit): {:?}; after \"only\", {volume:.3} mm3", plan.question());
    }
    eprintln!("{cells} cells, {overcalls} of them overcalls; not made: {not_made:#?}");
    if overcalls != 12 { faults.push(format!("{overcalls} overcalls, not the 12 listed")); }
    if cells + not_made.len() != 128 || cells != 90 { faults.push(format!("{cells} cells and {} not made, not 90 of 128", not_made.len())); }
    if !unnamed.is_empty() { faults.push(format!("an answer leaves a row failed that the question did not name:\n  {}", unnamed.join("\n  "))); }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
