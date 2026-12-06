//! Delete removes exactly what it names, moves nothing that stays, and reads every way one row
//! stands on another (decision N-097; review I, second pass, findings 2, 9, 11, 14 and 15).
//! Each case saves the file, deletes, undoes and saves again: the bytes are the same.
#[path = "support/temp_place.rs"]
mod temp_place;

use solid_engine::{Engine, MeshEngine, MeshHit, MeshPart, PickName, Plane, SurfaceName};
use solid_model::{CombineMode, DeletePlan, Document, ItemId, Shape, ShapeKind};
use std::collections::HashSet;

fn face(item: u64) -> SurfaceName {
    SurfaceName { item, role: "side".into(), curve: None, parents: vec![] }
}

fn edge(a: u64, b: u64) -> Option<PickName> {
    Some(PickName::new(vec![face(a), face(b)], "an edge".into()))
}

fn plan(doc: &Document, ids: &[ItemId]) -> DeletePlan {
    doc.delete_plan(ids, &HashSet::new()).unwrap()
}

/// Delete as the window does (the question answered yes, or no question), check, and then Undo
/// to the same saved bytes.
fn deleted(doc: &mut Document, ids: &[ItemId], label: &str, check: impl FnOnce(&Document, &DeletePlan)) {
    let place = temp_place::TempPlace::new(label);
    let path = place.join("part.solid");
    doc.save(&path).unwrap();
    let before = std::fs::read(&path).unwrap();
    let plan = plan(doc, ids);
    let ids_before: HashSet<_> = doc.items().iter().map(|i| i.id).collect();
    if plan.asks() { doc.delete_planned(&plan).unwrap(); } else { doc.delete_unasked(ids, &HashSet::new()).unwrap(); }
    let after: HashSet<_> = doc.items().iter().map(|i| i.id).collect();
    if plan.asks() {
        // Whatever goes was named; whatever was named goes.
        let removed: HashSet<_> = ids_before.difference(&after).copied().collect();
        assert_eq!(removed, plan.rows.iter().copied().collect::<HashSet<_>>(), "{label}: {}", plan.question());
    }
    doc.save(&path).unwrap();
    let reopened = Document::open(&path).unwrap();
    let rows = |d: &Document| d.items().iter().map(|i| (i.id, i.name.clone(), i.position, i.rotation)).collect::<Vec<_>>();
    assert_eq!(rows(&reopened), rows(doc), "{label}: the reopened file is what was left, where it was");
    check(doc, &plan);
    assert!(doc.undo());
    doc.save(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before, "{label}: one Undo gives the same bytes");
}

/// A block cut by a filleted Box 2, with a Chamfer named on the wall Box 2 made.
fn filleted_cutter() -> (Document, [ItemId; 5]) {
    let mut d = Document::new();
    let block = d.add(ShapeKind::Box);
    let cutter = d.add(ShapeKind::Box);
    d.set_shape(cutter, Shape::Box { width: 10., height: 10., depth: 40. });
    d.set_position(cutter, [0., 10., 0.]);
    let round = d.fillet(cutter, 1., vec![[5., 0., 20.]]).unwrap();
    let cut = d.combine(CombineMode::Cut, &[block, round]).unwrap();
    let chamfer = d.chamfer(cut, 0.5, vec![[5., 10., 0.]]).unwrap();
    d.set_pick_names(chamfer, vec![edge(cutter, block)]);
    (d, [block, cutter, round, cut, chamfer])
}

#[test]
fn a_filleted_cutter_goes_with_its_cut_and_is_named() {
    let (mut d, [block, cutter, round, cut, chamfer]) = filleted_cutter();
    deleted(&mut d, &[cut], "nested-cutter", |d, plan| {
        assert_eq!(plan.built_on, [chamfer]);
        assert_eq!(plan.with, [cutter, round], "{}", plan.question());
        assert_eq!(plan.question(), "Delete Cut 1 and what is built on it: Chamfer 1? Box 2 and Fillet 1 go with them");
        assert_eq!(d.items().iter().map(|i| i.id).collect::<Vec<_>>(), [block]);
    });
    // From the first feature: the whole part goes, Box 2 too, and the bar says so.
    deleted(&mut d, &[block], "nested-cutter-first", |d, plan| {
        assert_eq!(plan.confirm_label(), "Delete 5");
        // "Only" is withheld, and the bar says why (delete4, ruling 1).
        assert!(plan.question().ends_with("That is all of Part 1, as Shift+Delete. Box 1 cannot go alone: Cut 1 is built on it"), "{}", plan.question());
        assert!(d.items().is_empty());
    });
    // Without the Chamfer there is no question, and the receipt names every row under the tool.
    let (mut d, [block, cutter, _, cut, chamfer]) = filleted_cutter();
    d.delete_unasked(&[chamfer], &HashSet::new()).unwrap();
    let (_, message, _) = d.delete_unasked(&[cut], &HashSet::new()).unwrap();
    assert!(message.contains("Fillet 1") && message.contains("Box 2"), "{message}");
    assert!(d.item(cutter).is_none() && d.item(block).is_some());
}

#[test]
fn a_cutter_that_is_itself_a_union_goes_whole() {
    let mut d = Document::new();
    let block = d.add(ShapeKind::Box);
    let a = d.add(ShapeKind::Box);
    let b = d.add(ShapeKind::Cylinder);
    let cutter = d.combine(CombineMode::Union, &[a, b]).unwrap();
    let cut = d.combine(CombineMode::Cut, &[block, cutter]).unwrap();
    let chamfer = d.chamfer(cut, 0.5, vec![[0.; 3]]).unwrap();
    d.set_pick_names(chamfer, vec![edge(b, block)]);
    deleted(&mut d, &[cut], "union-cutter", |d, plan| {
        assert_eq!(plan.built_on, [chamfer]);
        assert_eq!(plan.rows.len(), 5);
        assert_eq!(d.items().iter().map(|i| i.id).collect::<Vec<_>>(), [block]);
    });
}

#[test]
fn what_stays_keeps_its_place_in_the_world() {
    // Finding 9: an Intersect at X = 50 of a block and a cylinder at local X = 2. The block goes;
    // the cylinder stays at world X = 52.
    let mut d = Document::new();
    let block = d.add(ShapeKind::Box);
    let cylinder = d.add(ShapeKind::Cylinder);
    d.set_position(block, [0.; 3]);
    d.set_position(cylinder, [2., 0., 0.]);
    let both = d.combine(CombineMode::Intersect, &[block, cylinder]).unwrap();
    d.set_position(both, [50., 0., 0.]);
    d.set_rotation(both, [0., 30., 0.]);
    let world = d.world_matrix(cylinder);
    deleted(&mut d, &[block], "intersect-stock", |d, plan| {
        assert_eq!(plan.rows, [block, both]);
        assert_eq!(plan.question(), "Delete Box 1 and what is built on it: Intersect 1? Cylinder 1 stays as a part of its own, where it is. Box 1 cannot go alone: Intersect 1 is built on it");
        assert_eq!(d.parent_of(cylinder), None);
        let now = d.world_matrix(cylinder);
        for (a, b) in now.iter().flatten().zip(world.iter().flatten()) { assert!((a - b).abs() < 1e-9, "{now:?} {world:?}"); }
    });
    // The surviving body of a Union and of a Cut, moved and turned, when its tool goes.
    for mode in [CombineMode::Union, CombineMode::Cut] {
        let mut d = Document::new();
        let block = d.add(ShapeKind::Box);
        let tool = d.add(ShapeKind::Cylinder);
        let combined = d.combine(mode, &[block, tool]).unwrap();
        d.set_position(combined, [50., 5., 0.]);
        d.set_rotation(combined, [10., 20., 30.]);
        let world = d.world_matrix(block);
        deleted(&mut d, &[tool], "tool-goes", |d, _| {
            assert!(d.item(combined).is_none());
            let now = d.world_matrix(block);
            for (a, b) in now.iter().flatten().zip(world.iter().flatten()) { assert!((a - b).abs() < 1e-9); }
        });
    }
}

#[test]
fn neither_the_end_faces_of_a_named_edge_nor_a_face_pieces_borders_hold_a_row() {
    // Review J's second pass, finding 14, had the bar name the Chamfer for the cutter's face
    // at its edge's end. N-142 (3) withdrew that: an edge is found again by its two faces, and
    // its ends only choose among pieces, so what made an end going does not hold the row. The
    // Chamfer stays, and is rebuilt on the whole edge once the cut that shortened it is gone.
    let mut d = Document::new();
    // A block 40 x 20 x 30 about the origin; a 10 mm box across the middle of its top front
    // edge, which leaves the edge in two pieces.
    let block = d.add(ShapeKind::Box);
    d.set_shape(block, Shape::Box { width: 40., height: 20., depth: 30. });
    d.set_position(block, [0.; 3]);
    let notch = d.add(ShapeKind::Box);
    d.set_shape(notch, Shape::Box { width: 10., height: 10., depth: 10. });
    d.set_position(notch, [0., 10., 15.]);
    let cut = d.combine(CombineMode::Cut, &[block, notch]).unwrap();
    // The Chamfer on the left piece, named from the build: one end is the notch's face.
    let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let mesh = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap().rows[&cut].mesh.clone().unwrap();
    let at = [-10., 10., 15.];
    let name = mesh.edge_name(mesh.edge_at(at).expect("the top front edge") as usize).expect("its name");
    assert!(name.ends.iter().flatten().any(|f| f.item == notch), "{name:?}");
    let chamfer = d.chamfer(cut, 1., vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name)]);
    // A sketch on a piece of a divided face names the notch as a border: when the notch goes
    // the face is whole again, and the sketch stays.
    let sketch = d.add_sketch(Plane::Xz);
    let mut piece = PickName::new(vec![face(block)], "a piece of the top".into());
    piece.ends = vec![vec![face(notch)]];
    d.set_pick_names(sketch, vec![Some(piece)]);
    deleted(&mut d, &[cut], "edge-end", |d, plan| {
        assert!(plan.built_on.is_empty(), "{}", plan.question());
        assert!(d.item(chamfer).is_some());
        assert!(d.item(sketch).is_some());
        // What is built: the Chamfer, now on the block, builds on the whole top front edge.
        // By hand: the block less a 1 x 1 mm triangle along all 40 mm, 40 x 20 x 30 - 20.
        let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
        let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
        let row = &h.rows[&chamfer];
        assert_eq!(row.reason(), None);
        let volume = row.mesh.as_ref().unwrap().volume;
        assert!((volume - (40. * 20. * 30. - 0.5 * 40.)).abs() < 1e-6, "{volume}");
    });
}

#[test]
fn a_row_selected_with_its_own_sketch_goes_with_it_in_either_order() {
    // Finding 15.
    for order in [true, false] {
        let mut d = Document::new();
        let sketch = d.add_sketch(Plane::Xy);
        d.sketch_add(sketch, solid_engine::Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let extrude = d.extrude(sketch, 5.).unwrap();
        let other = d.add(ShapeKind::Sphere);
        let ids = if order { [extrude, sketch] } else { [sketch, extrude] };
        assert!(!plan(&d, &ids).asks());
        deleted(&mut d, &ids, "own-sketch", |d, _| {
            assert_eq!(d.items().iter().map(|i| i.id).collect::<Vec<_>>(), [other]);
        });
    }
    // Several rows, some built on others, ask once for the union.
    let (d, [block, _, _, cut, chamfer]) = filleted_cutter();
    let both = plan(&d, &[chamfer, block]);
    assert_eq!(both.built_on, [cut]);
    assert_eq!(both.rows.len(), 5);
}

/// A cylinder shortened by a Cut, with a Hole on its round face measured from an end.
fn hole_on_shortened_cylinder(upper: bool) -> (Document, ItemId, ItemId, ItemId) {
    let mut d = Document::new();
    let cylinder = d.add(ShapeKind::Cylinder);
    d.set_shape(cylinder, Shape::Cylinder { radius: 12., height: 40. });
    d.set_position(cylinder, [0.; 3]);
    let trim = d.add(ShapeKind::Box);
    d.set_shape(trim, Shape::Box { width: 40., height: 10., depth: 40. });
    d.set_position(trim, [0., -19., 0.]);
    let cut = d.combine(CombineMode::Cut, &[cylinder, trim]).unwrap();
    let stock = MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
    let (point, normal) = ([12., -5., 0.], [1., 0., 0.]);
    let found = stock.face_at(point, normal).unwrap();
    let picked = stock.cylinder_hole_pick(MeshHit { part: MeshPart::Face(found), point, normal }).unwrap().unwrap();
    let guide = picked.guide.clone();
    let hole = d.hole_on_cylinder(cut, picked, 2.).unwrap();
    if upper { d.use_other_cylinder_end(hole, &guide); }
    (d, cylinder, cut, hole)
}

#[test]
fn a_hole_measured_from_an_end_that_may_go_is_named_and_not_left_to_move() {
    // Finding 11 (version 38): the Cut that made the cylinder's near end goes.
    let (mut d, cylinder, cut, hole) = hole_on_shortened_cylinder(false);
    deleted(&mut d, &[cut], "radial-end", |d, plan| {
        assert_eq!(plan.built_on, [hole], "{}", plan.question());
        assert!(plan.question().contains("Hole 1 is measured from an end of a round face that what goes may make"), "{}", plan.question());
        // "Only" is offered wherever it can be taken (delete4, ruling 1): the Hole left behind is
        // measured from the end that is there then, and the bar has said which end it measures.
        assert_eq!(plan.alone_label(), Some("Delete Cut 1 only"));
        assert_eq!(d.items().iter().map(|i| i.id).collect::<Vec<_>>(), [cylinder]);
    });
    // Its maker goes: the Hole goes with the face.
    let (mut d, cylinder, _, hole) = hole_on_shortened_cylinder(true);
    deleted(&mut d, &[cylinder], "radial-maker", |d, plan| {
        assert!(plan.built_on.contains(&hole));
        assert!(d.items().is_empty());
    });
}

#[test]
fn a_hole_measured_from_an_end_a_fillet_made_is_named_when_the_fillet_goes() {
    let mut d = Document::new();
    let cylinder = d.add(ShapeKind::Cylinder);
    d.set_shape(cylinder, Shape::Cylinder { radius: 12., height: 40. });
    let round = d.fillet(cylinder, 2., vec![[12., 20., 0.]]).unwrap();
    let stock = MeshEngine::new().build(&d.tagged_solid_of(round).unwrap()).unwrap();
    let (point, normal) = ([12., 0., 0.], [1., 0., 0.]);
    let found = stock.face_at(point, normal).unwrap();
    let picked = stock.cylinder_hole_pick(MeshHit { part: MeshPart::Face(found), point, normal }).unwrap().unwrap();
    let hole = d.hole_on_cylinder(round, picked, 2.).unwrap();
    deleted(&mut d, &[round], "radial-fillet-end", |d, plan| {
        assert_eq!(plan.built_on, [hole]);
        assert_eq!(d.items().iter().map(|i| i.id).collect::<Vec<_>>(), [cylinder]);
    });
}

#[test]
fn a_sketch_in_another_part_on_a_patterns_face_is_named_with_its_part() {
    let mut d = Document::new();
    let block = d.add(ShapeKind::Box);
    let row = d.pattern(block, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 50., count: 2 }).unwrap();
    let other = d.add(ShapeKind::Cylinder);
    let round = d.fillet(other, 1., vec![[0.; 3]]).unwrap();
    d.set_pick_names(round, vec![edge(row, other)]);
    deleted(&mut d, &[row], "pattern-other-part", |d, plan| {
        assert_eq!(plan.built_on, [round]);
        assert!(plan.question().contains("Fillet 1 in Part 2"), "{}", plan.question());
        assert!(d.item(other).is_some() && d.item(block).is_some());
    });
}

#[test]
fn a_hole_measured_from_an_end_a_nested_cutter_made_on_the_tool_branch_is_named() {
    // Review I, third pass, finding 4: a slab shortens the cylinder; on the slab's own branch a
    // Cut makes the slab's top face, which is the end the Hole is measured from.
    let mut d = Document::new();
    let shaft = d.add(ShapeKind::Cylinder);
    d.set_shape(shaft, Shape::Cylinder { radius: 12., height: 40. });
    d.set_position(shaft, [0.; 3]);
    let slab = d.add(ShapeKind::Box);
    d.set_shape(slab, Shape::Box { width: 60., height: 12., depth: 60. });
    d.set_position(slab, [0., -16., 0.]);
    let cutter = d.add(ShapeKind::Box);
    d.set_shape(cutter, Shape::Box { width: 70., height: 8., depth: 70. });
    d.set_position(cutter, [0., -10., 0.]);
    let nested = d.combine(CombineMode::Cut, &[slab, cutter]).unwrap();
    let cut = d.combine(CombineMode::Cut, &[shaft, nested]).unwrap();
    let stock = MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
    let (point, normal) = ([12., -5., 0.], [1., 0., 0.]);
    let found = stock.face_at(point, normal).unwrap();
    let picked = stock.cylinder_hole_pick(MeshHit { part: MeshPart::Face(found), point, normal }).unwrap().unwrap();
    let hole = d.hole_on_cylinder(cut, picked, 2.).unwrap();
    deleted(&mut d, &[nested], "nested-end", |d, plan| {
        assert!(plan.built_on.contains(&hole), "{}", plan.question());
        assert!(plan.question().contains("Hole 1 is measured from an end"), "{}", plan.question());
        assert!(d.item(hole).is_none() && d.item(shaft).is_some());
    });
}

#[test]
fn a_loft_names_its_owned_sketches_before_they_are_deleted() {
    // Review I, third pass, finding 3.
    use solid_engine::Outline;
    let mut d = Document::new();
    let low = d.add_sketch(Plane::Xz);
    d.sketch_add(low, Outline::Rect { center: [0.; 2], size: [20.; 2] }).unwrap();
    let high = d.add_sketch_placed(Plane::Xz, [0., 20., 0.], [0.; 3]).unwrap();
    d.sketch_add(high, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
    let loft = d.loft(&[low, high]).unwrap();
    let asked = plan(&d, &[loft]);
    assert!(asked.asks() && asked.question().contains("Sketch 1 and Sketch 2"));
    d.delete_planned(&asked).unwrap();
    assert!(d.items().is_empty());
}
