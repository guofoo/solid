//! The table at the head of `delete_plan.rs`, by every route (decision N-100). Each entry of
//! the table is built by each route the document allows to the row that is deleted, and the
//! test asserts on what is observed after the delete: the rows gone, the rows that stay and
//! each one's state, where each surviving row is in the world, the receipt's words, and the
//! same bytes after one Undo. The entries and the routes are two lists, each matched
//! exhaustively: a new entry or route does not compile without its cells, and a cell that the
//! document does not allow says so by name.
use super::delete_plan::Reference;
use super::*;
use crate::{PatternKind, PlaneFace, PlaneSupport, ReferencePlane, ShapeKind};
use solid_engine::{FaceGrid, FacePick, MeshEngine, Outline, PickName, Plane, Plane3, SurfaceName};

/// How the row that is deleted is reached from what stands on it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Route { StockChain, ToolBranch, ToolBranchTwoDeep, PatternCopy, MirrorCopy, FinishBetween }

impl Route {
    const ALL: [Route; 6] = [Route::StockChain, Route::ToolBranch, Route::ToolBranchTwoDeep, Route::PatternCopy, Route::MirrorCopy, Route::FinishBetween];
}

/// An owner of sketches, for the table's line for a row and its own sketch.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Owner { Extrude, Revolve, RevolveCut, Loft, Sweep, Rib, HoleAtPoints }

impl Owner {
    const ALL: [Owner; 7] = [Owner::Extrude, Owner::Revolve, Owner::RevolveCut, Owner::Loft, Owner::Sweep, Owner::Rib, Owner::HoleAtPoints];
}

/// One entry of the table, with the owners spelled out.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry { Plain(Reference), Sketch(Owner) }

/// The table's entries: every [`Reference`], matched exhaustively.
fn entries() -> Vec<Entry> {
    let all = [Reference::Stock, Reference::Seed, Reference::Tool, Reference::Sketch, Reference::Face, Reference::EdgeEnd,
        Reference::Attachment, Reference::PlaneSupport, Reference::PlaneLink, Reference::FixedStock, Reference::Projection,
        Reference::CylinderEnd];
    let mut out = vec![];
    for r in all {
        match r {
            Reference::Sketch => out.extend(Owner::ALL.map(Entry::Sketch)),
            Reference::Stock | Reference::Seed | Reference::Tool | Reference::Face | Reference::EdgeEnd
            | Reference::Attachment | Reference::PlaneSupport | Reference::PlaneLink | Reference::FixedStock
            | Reference::Projection | Reference::CylinderEnd => out.push(Entry::Plain(r)),
        }
    }
    out
}

fn face(item: ItemId) -> SurfaceName { SurfaceName { item, role: "side".into(), curve: None, parents: vec![] } }
fn edge(a: ItemId, b: ItemId) -> Option<PickName> { Some(PickName::new(vec![face(a), face(b)], "an edge".into())) }
const GRID: FaceGrid = FaceGrid { origin: [0.; 3], u: [1., 0., 0.], normal: [0., 1., 0.] };

/// The part each route makes: a cylinder `base`, the row `deleted`, the face `maker` that goes
/// with it, and the `top` body the cell's row stands on.
struct Built { d: Document, base: ItemId, deleted: ItemId, maker: ItemId, top: ItemId }

fn boxed(d: &mut Document, size: f64, y: f64) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, crate::Shape::Box { width: size, height: size, depth: size });
    d.set_position(b, [3., y, 2.]);
    d.set_rotation(b, [0., 15., 0.]);
    b
}

fn route(route: Route) -> Result<Built, &'static str> {
    let mut d = Document::new();
    let base = d.add(ShapeKind::Cylinder);
    d.set_position(base, [40., 0., -10.]);
    d.set_rotation(base, [0., 0., 10.]);
    let maker = boxed(&mut d, 6., 20.);
    Ok(match route {
        Route::StockChain => {
            let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
            Built { d, base, deleted: cut, maker, top: cut }
        }
        Route::ToolBranch => {
            let slab = boxed(&mut d, 20., 18.);
            let inner = d.combine(CombineMode::Cut, &[slab, maker]).unwrap();
            let outer = d.combine(CombineMode::Cut, &[base, inner]).unwrap();
            Built { d, base, deleted: inner, maker, top: outer }
        }
        Route::ToolBranchTwoDeep => {
            let slab = boxed(&mut d, 20., 18.);
            let inner = d.combine(CombineMode::Cut, &[slab, maker]).unwrap();
            let middle = boxed(&mut d, 24., 17.);
            let cut = d.combine(CombineMode::Cut, &[middle, inner]).unwrap();
            let outer = d.combine(CombineMode::Cut, &[base, cut]).unwrap();
            Built { d, base, deleted: inner, maker, top: outer }
        }
        Route::PatternCopy => {
            let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
            let row = d.pattern(cut, PatternKind::Linear { axis: crate::Axis::X, spacing: 8., count: 2 })
                .ok_or("the document repeats no Cut here")?;
            Built { d, base, deleted: cut, maker, top: row }
        }
        Route::MirrorCopy => {
            let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
            let mirror = d.mirror_with_mode(cut, Plane3::Yz, 0., true, false).ok_or("the document mirrors no Cut here")?;
            Built { d, base, deleted: cut, maker, top: mirror }
        }
        Route::FinishBetween => {
            let cut = d.combine(CombineMode::Cut, &[base, maker]).unwrap();
            let round = d.fillet(cut, 1., vec![[40., 20., -10.]]).unwrap();
            Built { d, base, deleted: cut, maker, top: round }
        }
    })
}

fn sketch_on(d: &mut Document, top: ItemId, named: ItemId) -> ItemId {
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [2.; 2] }).unwrap();
    d.change(s, |i| {
        if let Kind::Sketch(sk) = &mut i.kind {
            sk.attachment = Some(Box::new(crate::SketchAttachment { target: top, grid: GRID, separate: true }));
        }
        i.pick_names = vec![Some(PickName::new(vec![face(named)], "a face".into()))];
    });
    s
}

fn raw(d: &mut Document, name: &str, kind: Kind) -> ItemId {
    let id = d.next_id;
    d.insert(Item {
        id, name: name.into(), kind, position: [0.; 3], rotation: [0.; 3], color: [1, 2, 3], density: 1.,
        visible: true, suppressed: false, pick_names: vec![], plane_link: None, part_name: None,
    })
}

/// What the cell expects of its row: it goes with the deleted row, or it stays.
#[derive(Debug, PartialEq)]
enum Expect { Goes, Stays }

/// The cell's row, and the row it deletes (the route's, unless the entry says otherwise).
fn cell(entry: Entry, b: &mut Built) -> Result<(ItemId, ItemId, Expect), &'static str> {
    let (d, top, maker, deleted, base) = (&mut b.d, b.top, b.maker, b.deleted, b.base);
    Ok(match entry {
        Entry::Plain(Reference::Stock) => (d.fillet(top, 0.5, vec![[0.; 3]]).unwrap(), deleted, Expect::Stays),
        Entry::Plain(Reference::Seed) => {
            let mirror = d.mirror_with_mode(deleted, Plane3::Xy, 0., true, false)
                .ok_or("a repeat of a feature that is not the last of its part's history")?;
            (mirror, deleted, Expect::Goes)
        }
        Entry::Plain(Reference::Tool) => {
            let other = boxed(d, 30., -40.);
            (d.combine(CombineMode::Cut, &[other, top]).unwrap(), deleted, Expect::Stays)
        }
        Entry::Plain(Reference::Face) => {
            let c = d.chamfer(top, 0.5, vec![[0.; 3]]).unwrap();
            d.set_pick_names(c, vec![edge(maker, base)]);
            (c, deleted, Expect::Goes)
        }
        Entry::Plain(Reference::EdgeEnd) => {
            let c = d.chamfer(top, 0.5, vec![[0.; 3]]).unwrap();
            let mut name = PickName::new(vec![face(base), face(base)], "the rest of an edge".into());
            name.ends = vec![vec![face(maker)], vec![]];
            d.set_pick_names(c, vec![Some(name)]);
            (c, deleted, Expect::Goes)
        }
        Entry::Plain(Reference::Attachment) => {
            // On the deleted row's face that its stock made: re-pointed, it stays.
            let s = sketch_on(d, deleted, base);
            (s, deleted, Expect::Stays)
        }
        Entry::Plain(Reference::PlaneSupport) => {
            let p = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 1. }, vec![]).unwrap();
            d.change(p, |i| {
                if let Kind::Plane(plane) = &mut i.kind {
                    plane.support = PlaneSupport::Face(PlaneFace { target: deleted, grid: GRID, plane: Plane::Xz });
                }
                i.pick_names = vec![Some(PickName::new(vec![face(base)], "a face".into()))];
            });
            (p, deleted, Expect::Stays)
        }
        Entry::Plain(Reference::PlaneLink) => {
            if b_route_is_not_direct(deleted, top) { return Err("a reference plane is not in a part's history: it is deleted only directly"); }
            let p = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 1. }, vec![]).unwrap();
            let s = d.add_sketch_on_plane(p).unwrap();
            (s, p, Expect::Goes)
        }
        Entry::Plain(Reference::FixedStock) => {
            let s = d.add_sketch(Plane::Xz);
            d.change(s, |i| if let Kind::Sketch(sk) = &mut i.kind { sk.fixed_stock = Some((deleted, false)); });
            (s, deleted, Expect::Stays)
        }
        Entry::Plain(Reference::Projection) => {
            let s = d.add_sketch(Plane::Xy);
            d.change(s, |i| {
                if let Kind::Sketch(sk) = &mut i.kind {
                    sk.projected_sources.insert(9, Some(top));
                    sk.part_curves.push((9, None));
                }
                i.pick_names = vec![None, edge(maker, base)];
            });
            (s, deleted, Expect::Goes)
        }
        Entry::Plain(Reference::CylinderEnd) => {
            let location = solid_engine::CylinderLocation { from_end: 5., angle: 0., upper: false, exact_end: false };
            let h = d.hole(top, 2., None, FacePick { point: [55., 0., -10.], normal: [1., 0., 0.] }).unwrap();
            d.change(h, |i| {
                if let Kind::Hole { radial, .. } = &mut i.kind { *radial = Some(location); }
                i.pick_names = vec![Some(PickName::new(vec![face(base)], "the round side".into()))];
            });
            (h, deleted, Expect::Goes)
        }
        Entry::Plain(Reference::Sketch) => unreachable!("spelled out by owner"),
        Entry::Sketch(owner) => {
            let s = sketch_on(d, top, maker);
            let second = d.add_sketch_placed(Plane::Xz, [0., 5., 0.], [0.; 3]).unwrap();
            d.sketch_add(second, Outline::Rect { center: [0.; 2], size: [1.; 2] }).unwrap();
            let row = match owner {
                Owner::Extrude => raw(d, "Extrude 9", Kind::Extrude { sketch: s, height: 3., both: false, draft: 0. }),
                Owner::Revolve => raw(d, "Revolve 9", Kind::Revolve { sketch: s, angle: 360., axis: None }),
                Owner::RevolveCut => {
                    let r = raw(d, "Revolve 9", Kind::Revolve { sketch: s, angle: 360., axis: None });
                    d.combine(CombineMode::Cut, &[top, r]).ok_or("a Revolve Cut on this route's part")?
                }
                Owner::Loft => raw(d, "Loft 9", Kind::Loft { sections: vec![s, second] }),
                Owner::Sweep => raw(d, "Sweep 9", Kind::Sweep { profile: s, path: second }),
                Owner::Rib => raw(d, "Rib 9", Kind::Rib { source: top, sketch: s, thickness: 1., flipped: false }),
                Owner::HoleAtPoints => d.modify(top, "Hole", Kind::Hole {
                    source: top, spec: Default::default(), diameter: 1., depth: Some(1.), at: super::UNUSED_ENTRY,
                    sketch: Some(s), reversed: false, to_next: false, side: Default::default(), radial: None,
                }).ok_or("a Hole at points on this route's part")?,
            };
            (row, deleted, Expect::Goes)
        }
    })
}

fn b_route_is_not_direct(deleted: ItemId, top: ItemId) -> bool { deleted != top }

/// Observe one cell: delete as the window does, and check what is left.
fn observe(entry: Entry, way: Route, alone: bool) -> Result<(), String> {
    let mut b = route(way).map_err(|why| format!("cannot be built: {why}"))?;
    let (row, delete, expect) = cell(entry, &mut b).map_err(|why| format!("cannot be built: {why}"))?;
    let d = &mut b.d;
    let label = format!("{entry:?} by {way:?}{}", if alone { ", Delete ... only" } else { "" });
    let before_json = d.to_json();
    let before: HashMap<ItemId, solid_engine::PlacementMatrix> = d.items().iter().map(|i| (i.id, d.world_matrix(i.id))).collect();
    let names: HashMap<ItemId, String> = d.items().iter().map(|i| (i.id, i.name.clone())).collect();
    let plan = d.delete_plan(&[delete], &HashSet::new()).map_err(|e| format!("{label}: {e}"))?;
    if alone && plan.alone_label().is_none() { return Err("not offered".into()); }
    let message = if alone { d.delete_rows(&[delete], &HashSet::new()).map(|r| r.1) }
        else if plan.asks() { d.delete_planned(&plan).map(|r| r.1) } else { d.delete_unasked(&[delete], &HashSet::new()).map(|r| r.1) }
        .map_err(|e| format!("{label}: refused: {e}"))?;
    let left: HashSet<_> = d.items().iter().map(|i| i.id).collect();
    let removed: Vec<_> = before.keys().copied().filter(|id| !left.contains(id)).collect();
    let mut faults = vec![];
    // The cell's row goes or stays as the table says.
    // With "only", the row that stood on what went stays, to fail and be repaired.
    let expect = if alone { Expect::Stays } else { expect };
    match (expect, left.contains(&row)) {
        (Expect::Goes, true) => faults.push(format!("{} stays, though it stood on what went", names[&row])),
        (Expect::Stays, false) => faults.push(format!("{} went, though it can stand on what stays", names[&row])),
        _ => {}
    }
    // What goes was named: in the question, or in the receipt.
    if plan.asks() && !alone {
        let named: HashSet<_> = plan.rows.iter().copied().collect();
        if removed.iter().copied().collect::<HashSet<_>>() != named { faults.push(format!("removed {removed:?}, named {:?}", plan.rows)); }
    } else {
        for id in &removed {
            if !message.contains(names[id].as_str()) { faults.push(format!("{} went and the receipt \"{message}\" does not name it", names[id])); }
        }
    }
    // What stays keeps its place in the world, and holds no reference to a row that went.
    for item in d.items() {
        let now = d.world_matrix(item.id);
        if now.iter().flatten().zip(before[&item.id].iter().flatten()).any(|(a, b)| (a - b).abs() > 1e-9) {
            faults.push(format!("{} moved", item.name));
        }
        for (kind, other) in d.references_of(item.id) {
            // A lasting name may name a face that went: that row fails and says so, and is repaired.
            if !left.contains(&other) && kind != Reference::Face && kind != Reference::EdgeEnd
                && !(alone && kind == Reference::Projection && item.id == row) {
                faults.push(format!("{} keeps {:?} to {}, which went", item.name, kind, names[&other]));
            }
        }
    }
    // Every part has the body its rows make, and nothing waits for a row that did not fail on its own.
    for root in d.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect::<Vec<_>>() {
        let history = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
        for (id, r) in &history.rows {
            if let Some(cause) = r.waiting_for {
                if !history.rows.get(&cause).is_some_and(|c| c.failure.is_some() && c.waiting_for.is_none()) {
                    faults.push(format!("{} waits for {}, which did not fail on its own", names[id], names[&cause]));
                }
            }
        }
        if d.tree_order().contains(&b.base) && d.ancestor_ids(b.base).last() == Some(root) && history.rows.get(&root).is_some_and(|r| r.mesh.is_none()) {
            faults.push("the cylinder's part has no body".into());
        }
    }
    // One Undo gives the same bytes.
    if !d.undo() || d.to_json() != before_json { faults.push("Undo does not give the same bytes".into()); }
    if faults.is_empty() { Ok(()) } else { Err(format!("{label}: {}", faults.join("; "))) }
}

#[test]
fn the_table_by_every_route() {
    let mut cells = 0;
    let mut only = 0;
    let mut not_built = vec![];
    let mut faults = vec![];
    for entry in entries() {
        for way in Route::ALL {
            cells += 1;
            match observe(entry, way, true) {
                Ok(()) => only += 1,
                Err(why) if why == "not offered" || why.starts_with("cannot be built") => {}
                Err(why) => faults.push(why),
            }
            match observe(entry, way, false) {
                Ok(()) => {}
                Err(why) if why.starts_with("cannot be built") => not_built.push(format!("{entry:?} by {way:?}: {why}")),
                Err(why) => faults.push(why),
            }
        }
    }
    println!("{} entries x {} routes = {cells} cells; {} cannot be built:", entries().len(), Route::ALL.len(), not_built.len());
    for why in &not_built { println!("  {why}"); }
    println!("{only} cells also taken with Delete ... only");
    assert!(only > 0);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
