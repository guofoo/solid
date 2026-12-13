//! Delete on a feature that others are built on names them and asks once; yes removes them all in
//! one step that one Undo brings back (v0.34, decision N-091). What merely comes later stays.
use solid_engine::{PickName, Plane, SurfaceName};
use solid_model::{CombineMode, Document, Kind, PlaneSupport, ReferencePlane, ShapeKind};
use std::collections::HashSet;

fn face(item: u64) -> SurfaceName {
    SurfaceName { item, role: "side".into(), curve: None, parents: vec![] }
}

fn edge(a: u64, b: u64) -> Option<PickName> {
    Some(PickName::new(vec![face(a), face(b)], "an edge".into()))
}

fn plan(doc: &Document, ids: &[u64]) -> solid_model::DeletePlan {
    doc.delete_plan(ids, &HashSet::new()).unwrap()
}

fn names(doc: &Document, ids: &[u64]) -> Vec<String> {
    ids.iter().map(|&id| doc.item(id).unwrap().name.clone()).collect()
}

/// A block with a keyway cut by a tool, a Fillet after it on an edge of the block (picked as a
/// point), and a Chamfer on the keyway's edges, named on the tool.
struct Keyway { doc: Document, block: u64, tool: u64, cut: u64, fillet: u64, chamfer: u64 }

fn keyway() -> Keyway {
    let mut doc = Document::new();
    let block = doc.add(ShapeKind::Box);
    let tool = doc.add(ShapeKind::Box);
    let cut = doc.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let fillet = doc.fillet(cut, 1., vec![[0., 10., 10.]]).unwrap();
    let chamfer = doc.chamfer(fillet, 0.5, vec![[1., 2., 3.]]).unwrap();
    doc.set_pick_names(chamfer, vec![edge(tool, block)]);
    Keyway { doc, block, tool, cut, fillet, chamfer }
}

#[test]
fn a_cut_with_a_chamfer_on_its_edges_names_it_and_one_undo_brings_both_back() {
    let Keyway { mut doc, block, tool, cut, fillet, chamfer } = keyway();
    let plan = plan(&doc, &[cut]);
    assert!(plan.asks());
    assert_eq!(plan.built_on, [chamfer]);
    assert_eq!(plan.with, [tool]);
    assert_eq!(plan.rows, [cut, tool, chamfer], "in the tree's order");
    assert_eq!(plan.question(), "Delete Cut 1 and what is built on it: Chamfer 1? Box 2 goes with them");
    assert_eq!(plan.confirm_label(), "Delete 3");
    // The Chamfer only names the keyway's faces: Cut 1 can also go alone, and the Chamfer fails.
    assert_eq!(plan.alone_label(), Some("Delete Cut 1 only"));
    let before = doc.items().to_vec();
    let (selection, message) = doc.delete_planned(&plan).unwrap();
    assert_eq!(message, "Deleted 3 rows: Cut 1, Box 2 and Chamfer 1");
    assert_eq!(selection, [block]);
    // The Fillet merely came later: it stays, now on the block.
    assert!(doc.item(cut).is_none() && doc.item(tool).is_none() && doc.item(chamfer).is_none());
    assert_eq!(doc.inputs_of(fillet)[0].id, block);
    assert_eq!(doc.roots().iter().map(|r| r.id).collect::<Vec<_>>(), [fillet]);
    assert_eq!(doc.undo_description().as_deref(), Some("deletion of Cut 1 and what is built on it (3 rows)"));
    assert!(doc.undo());
    assert_eq!(doc.items(), before.as_slice(), "names, order and values come back");
    assert!(doc.redo());
    assert!(doc.item(chamfer).is_none() && doc.item(fillet).is_some());
}

#[test]
fn nothing_built_on_it_asks_nothing_and_a_stale_plan_deletes_nothing() {
    let Keyway { mut doc, fillet, chamfer, cut, .. } = keyway();
    // The Fillet's edge is a point without a name: nothing can be told about it.
    assert!(!plan(&doc, &[fillet]).asks());
    assert!(!plan(&doc, &[chamfer]).asks());
    let asked = plan(&doc, &[cut]);
    // Something changed between the question and the answer: the plan is refused.
    doc.set_pick_names(fillet, vec![edge(doc.inputs_of(cut)[1].id, 1)]);
    let items = doc.items().to_vec();
    let err = doc.delete_planned(&asked).unwrap_err();
    assert!(err.contains("Nothing was deleted"), "{err}");
    assert_eq!(doc.items(), items.as_slice());
    assert_eq!(names(&doc, &plan(&doc, &[cut]).built_on), ["Fillet 1", "Chamfer 1"]);
}

#[test]
fn the_first_feature_of_a_part_takes_the_whole_part_as_shift_delete_does() {
    let Keyway { mut doc, block, .. } = keyway();
    let other = doc.add(ShapeKind::Sphere);
    let plan = plan(&doc, &[block]);
    assert_eq!(plan.rows.len(), 5);
    assert_eq!(plan.alone_label(), None, "the Cut cannot stand without its stock");
    // The bar says why "only" is not offered (delete4, ruling 1).
    assert_eq!(
        plan.question(),
        "Delete Box 1 and what is built on it: Cut 1, Fillet 1 and Chamfer 1? Box 2 goes with them. That is all of Part 1, as Shift+Delete. Box 1 cannot go alone: Cut 1 is built on it"
    );
    doc.delete_planned(&plan).unwrap();
    assert_eq!(doc.roots().iter().map(|r| r.id).collect::<Vec<_>>(), [other]);
    assert!(doc.undo());
    assert_eq!(doc.items().len(), 6);
}

#[test]
fn a_tool_takes_its_cut_and_what_is_built_on_that() {
    let Keyway { mut doc, block, tool, cut, fillet, chamfer } = keyway();
    let plan = plan(&doc, &[tool]);
    assert_eq!(plan.built_on, [cut, chamfer]);
    doc.delete_planned(&plan).unwrap();
    assert_eq!(doc.inputs_of(fillet)[0].id, block);
}

#[test]
fn a_repeat_goes_with_its_seed_and_a_suppressed_dependent_is_named() {
    let mut doc = Document::new();
    let block = doc.add(ShapeKind::Box);
    let tool = doc.add(ShapeKind::Box);
    let cut = doc.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let mirror = doc.mirror_with_mode(cut, solid_engine::Plane3::Yz, 0., true, false).unwrap();
    let fillet = doc.fillet(mirror, 1., vec![[0., 10., 10.]]).unwrap();
    let chamfer = doc.chamfer(fillet, 0.5, vec![[1., 2., 3.]]).unwrap();
    doc.set_pick_names(chamfer, vec![edge(tool, block)]);
    assert!(doc.set_suppressed(chamfer, true));
    let plan = plan(&doc, &[cut]);
    assert_eq!(names(&doc, &plan.built_on), ["Mirror 1", "Chamfer 1"]);
    doc.delete_planned(&plan).unwrap();
    assert!(doc.item(mirror).is_none() && doc.item(chamfer).is_none());
    assert_eq!(doc.inputs_of(fillet)[0].id, block);
}

#[test]
fn several_rows_ask_once_for_the_union() {
    let Keyway { mut doc, cut, fillet, chamfer, tool, .. } = keyway();
    let plan = plan(&doc, &[fillet, cut]);
    assert_eq!(plan.built_on, [chamfer]);
    assert_eq!(plan.rows, [cut, tool, fillet, chamfer]);
    assert!(plan.question().starts_with("Delete Fillet 1 and Cut 1 and what is built on them: Chamfer 1?"), "{}", plan.question());
    doc.delete_planned(&plan).unwrap();
    assert_eq!(doc.items().len(), 1);
}

#[test]
fn a_plane_takes_its_sketch_and_the_feature_on_it_and_a_used_plane_stays() {
    let mut doc = Document::new();
    let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 5. }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    let block = doc.add(ShapeKind::Box);
    let mirror = doc.mirror_on_plane(block, plane).unwrap();
    let plan = plan(&doc, &[plane]);
    assert_eq!(plan.built_on, [sketch, mirror], "{}", plan.question());
    doc.delete_planned(&plan).unwrap();
    assert_eq!(doc.items().iter().map(|i| i.id).collect::<Vec<_>>(), [block]);
    assert!(doc.undo());
    // The sketch alone: the plane it lies on stays.
    let only = doc.delete_plan(&[sketch], &HashSet::new()).unwrap();
    assert!(!only.asks());
}

#[test]
fn a_sketch_used_by_a_feature_takes_it_and_a_sketch_on_its_face_in_another_part_is_named_with_its_part() {
    let Keyway { mut doc, cut, chamfer, tool, .. } = keyway();
    // A second part whose sketch converts an edge of the keyway.
    let other = doc.add(ShapeKind::Cylinder);
    let sketch = doc.add_sketch(Plane::Xy);
    let mut names = vec![None, edge(tool, 1)];
    names[0] = Some(PickName::new(vec![face(other)], "the top".into()));
    doc.set_pick_names(sketch, names);
    let plan = plan(&doc, &[cut]);
    assert_eq!(plan.built_on, [chamfer, sketch]);
    assert_eq!(plan.question(), "Delete Cut 1 and what is built on it: Chamfer 1 and Sketch 1? Box 2 goes with them");
    // A feature of another part that names this part's face is named with its part.
    let round = doc.fillet(other, 1., vec![[0.; 3]]).unwrap();
    doc.set_pick_names(round, vec![edge(tool, other)]);
    let plan = doc.delete_plan(&[cut], &HashSet::new()).unwrap();
    assert!(plan.question().contains(": Chamfer 1, Sketch 1 and Fillet 2 in Part 2?"), "{}", plan.question());
    doc.delete_planned(&plan).unwrap();
    assert!(doc.item(other).is_some() && doc.item(round).is_none());
}

#[test]
fn a_file_saved_after_the_delete_opens_as_it_was_left() {
    let Keyway { mut doc, cut, fillet, .. } = keyway();
    let plan = plan(&doc, &[cut]);
    doc.delete_planned(&plan).unwrap();
    let text = doc.to_json();
    let opened = Document::from_json(&text).unwrap();
    assert_eq!(opened.items(), doc.items());
    assert!(matches!(opened.item(fillet).unwrap().kind, Kind::Fillet { .. }));
}

#[test]
fn undo_after_other_edits_on_top_still_brings_the_rows_back() {
    let Keyway { mut doc, cut, chamfer, fillet, .. } = keyway();
    let before = doc.items().to_vec();
    let plan = plan(&doc, &[cut]);
    doc.delete_planned(&plan).unwrap();
    doc.rename(fillet, "Round");
    let sphere = doc.add(ShapeKind::Sphere);
    assert!(doc.undo() && doc.undo());
    assert!(doc.item(sphere).is_none() && doc.item(chamfer).is_none());
    assert!(doc.undo());
    assert_eq!(doc.items(), before.as_slice());
}

/// smalls2 D.4 (the thirteenth by-hand session, finding 7): Delete Plane 1, under which Part 1
/// alone is built, says that is all of Part 1 and not "and what other parts build on it"; the
/// plane is not Part 1's, so it is not "as Shift+Delete" either.
#[test]
fn a_plane_under_one_part_says_all_of_it_and_no_other_part() {
    let mut doc = Document::new();
    let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 5. }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    doc.sketch_add(sketch, solid_engine::Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
    doc.extrude(sketch, 4.).unwrap();
    let question = plan(&doc, &[plane]).question().to_owned();
    assert!(question.ends_with("That is all of Part 1") || question.contains("That is all of Part 1. "), "{question}");
    assert!(!question.contains("other parts"), "{question}");
}

/// Review AS, ruling 5: "and what other parts build on it" is said of a part only where another
/// part the deletion takes builds on it. Two parts on Plane 1, the second made on its own (the
/// reviewer's `twins`) or on the first by each route a part builds on another (a sketch
/// attached to its face; a plane on its face, under a sketch of the second part).
#[derive(Clone, Copy, Debug, PartialEq)]
enum OnFirst { Alone, Attachment, PlaneSupport }

fn two_parts(on: OnFirst) -> (Document, u64) {
    use solid_engine::{Engine, MeshEngine, Outline};
    let mut doc = Document::new();
    let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 5. }, vec![]).unwrap();
    let first = doc.add_sketch_on_plane(plane).unwrap();
    doc.sketch_add(first, Outline::Rect { center: [0.; 2], size: [20.; 2] }).unwrap();
    let base = doc.extrude(first, 4.).unwrap();
    let sketch = match on {
        OnFirst::Alone => doc.add_sketch_on_plane(plane).unwrap(),
        OnFirst::Attachment | OnFirst::PlaneSupport => {
            let mesh = MeshEngine::new().build(&doc.tagged_solid_of(base).unwrap()).unwrap();
            let face = (0..mesh.face_info.len()).find(|&f| mesh.face_info[f].normal.is_some() && mesh.sketch_support(f).is_some()).unwrap();
            let (name, grid, face_plane) = mesh.sketch_support(face).unwrap();
            if on == OnFirst::Attachment {
                let s = doc.add_sketch(Plane::Xy);
                let frame = mesh.resolve_sketch_plane(&name, &grid, face_plane).unwrap();
                doc.attach_sketch(s, base, name, grid, face_plane, (frame.position, frame.rotation)).unwrap();
                s
            } else {
                let on_face = doc.add_reference_plane(ReferencePlane {
                    support: PlaneSupport::Face(solid_model::PlaneFace { target: base, grid, plane: face_plane }), offset: 1. }, vec![name]).unwrap();
                doc.add_sketch_on_plane(on_face).unwrap()
            }
        }
    };
    doc.sketch_add(sketch, Outline::Rect { center: [40., 0.], size: [6.; 2] }).unwrap();
    doc.extrude(sketch, 3.).unwrap();
    assert_eq!(doc.part_headings().len(), 2, "{on:?}: two parts");
    (doc, plane)
}

#[test]
fn deleting_a_shared_plane_calls_a_part_built_on_only_where_another_part_builds_on_it() {
    let mut wrong = Vec::new();
    for on in [OnFirst::Alone, OnFirst::Attachment, OnFirst::PlaneSupport] {
        let (doc, plane) = two_parts(on);
        let [first, second] = [0, 1].map(|i| doc.part_headings()[i].1.clone());
        let question = plan(&doc, &[plane]).question().to_owned();
        let built_on = |part: &str| question.contains(&format!("That is all of {part}, and what other parts build on it"));
        let all = |part: &str| question.contains(&format!("That is all of {part}"));
        let expect_first = on != OnFirst::Alone;
        if !all(&first) || !all(&second) || built_on(&first) != expect_first || built_on(&second) {
            wrong.push(format!("{on:?}: {question}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The reviewer's own parts: by-hand 13's `s4-twofail` (three parts on Plane 1; Part 3's Pin is
/// sketched on the side of Part 1's Extrude 1, Part 2 stands on nothing of another part), and
/// its rows 1 to 5 alone (`twins`: two independent sketches on Plane 1 with their extrusions).
#[test]
fn the_reviewers_twins_are_not_called_dependents() {
    const TWOFAIL: &str = include_str!("../../../docs/notes/2026-12-11/by-hand-13-parts/s4-twofail.solid.unchecked");
    let full = Document::from_json(TWOFAIL).unwrap();
    let mut twins = Document::from_json(TWOFAIL).unwrap();
    let later: Vec<u64> = twins.items().iter().filter(|i| i.id > 5).map(|i| i.id).collect();
    twins.delete_unasked(&later, &Default::default()).unwrap();
    for (name, doc, built_on) in [("s4-twofail", &full, &["Part 1"][..]), ("twins", &twins, &[][..])] {
        let plane = doc.items().iter().find(|i| i.name == "Plane 1").unwrap().id;
        let question = plan(doc, &[plane]).question().to_owned();
        for (_, part) in doc.part_headings() {
            let said = question.contains(&format!("That is all of {part}, and what other parts build on it"));
            assert!(question.contains(&format!("That is all of {part}")), "{name}: {question}");
            assert_eq!(said, built_on.contains(&part.as_str()), "{name}, {part}: {question}");
        }
    }
}
