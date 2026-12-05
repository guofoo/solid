//! After any Delete a part has the body its remaining buildable rows make, and no row waits for
//! a row that is neither being built nor failed for a reason of its own (v0.34.1, N-097). The
//! eighth by-hand session's plate: two bosses joined to it, a rib between them, holes at the
//! points of a sketch, a slot, fillets and chamfers.
use solid_engine::MeshEngine;
use solid_model::{Document, HistoryBuild, ItemId};
use std::collections::HashSet;
use std::f64::consts::PI;

const PLATE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid");

fn by_name(d: &Document, name: &str) -> ItemId {
    d.items().iter().find(|i| i.name == name).unwrap().id
}

fn history(d: &Document) -> (ItemId, HistoryBuild) {
    let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    (root, d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap())
}

/// Every row's state a person can act on, and the part's volume.
fn checked(d: &Document, label: &str) -> (f64, Vec<(String, String)>) {
    let (root, history) = history(d);
    let mut states = vec![];
    for id in d.tree_order() {
        let item = d.item(id).unwrap();
        let state = match history.rows.get(&id) {
            Some(row) if row.waiting_for.is_some() => {
                let cause = row.waiting_for.unwrap();
                // A row waits only for a row that failed for a reason of its own.
                let theirs = history.rows.get(&cause);
                assert!(theirs.is_some_and(|r| r.failure.is_some() && r.waiting_for.is_none()),
                    "{label}: {} waits for {}, which did not fail on its own", item.name, d.item(cause).unwrap().name);
                format!("waiting for {}", d.item(cause).unwrap().name)
            }
            Some(row) if row.failure.is_some() => format!("failed: {}", row.reason().unwrap()),
            _ => "built".into(),
        };
        states.push((item.name.clone(), state));
    }
    let body = history.rows.get(&root).and_then(|r| r.mesh.clone())
        .unwrap_or_else(|| MeshEngine::new().build_history_free(d, root));
    (body.volume, states)
}

trait Free { fn build_history_free(&mut self, d: &Document, root: ItemId) -> std::sync::Arc<solid_engine::Mesh>; }
impl Free for MeshEngine {
    fn build_history_free(&mut self, d: &Document, root: ItemId) -> std::sync::Arc<solid_engine::Mesh> {
        solid_engine::Engine::build(self, &d.tagged_solid_of(root).unwrap()).unwrap_or_else(|e| panic!("the part has no body: {e}"))
    }
}

fn state<'a>(states: &'a [(String, String)], name: &str) -> &'a str {
    &states.iter().find(|(n, _)| n == name).unwrap().1
}

#[test]
fn the_plate_after_delete_six_and_after_delete_union_only_has_a_body_and_no_row_waits_for_good() {
    let original = Document::from_json(PLATE).unwrap();
    let (whole, _) = checked(&original, "before");
    // Delete 6: the bosses, the holes' sketch and the Chamfer on the bosses go.
    let mut all = Document::from_json(PLATE).unwrap();
    let union = by_name(&all, "Union 1");
    let plan = all.delete_plan(&[union], &HashSet::new()).unwrap();
    assert_eq!(plan.confirm_label(), "Delete 6");
    assert_eq!(plan.alone_label(), Some("Delete Union 1 only"));
    all.delete_planned(&plan).unwrap();
    let (after_all, states) = checked(&all, "Delete 6");
    assert!(state(&states, "Rib 1").starts_with("failed: Rib is open"), "{states:?}");
    assert_eq!(state(&states, "Sketch 5"), "built", "the slot's sketch stands on the plate's edge");
    assert_eq!(state(&states, "Cut 1"), "built");
    assert!(after_all < whole);
    // Delete Union 1 only: Sketch 4 fails, the Hole fails with it and says where to press,
    // the Chamfer on the bosses fails; the plate, the slot and the fillets are built.
    let mut only = Document::from_json(PLATE).unwrap();
    only.delete_rows(&[union], &HashSet::new()).unwrap();
    let (after_only, states) = checked(&only, "Delete Union 1 only");
    assert!(state(&states, "Sketch 4").ends_with("is gone."), "{states:?}");
    // Sketch 4 is on a plane: Delete of the lost curve is the repair there (delete4, ruling 2).
    assert!(state(&states, "Hole 1").contains("its sketch Sketch 4 failed. Select Sketch 4, press Edit Sketch, click the lost curve, then press Delete to remove it"), "{states:?}");
    assert!(state(&states, "Chamfer 1").starts_with("failed:"));
    for name in ["Extrude 1", "Cut 1", "Extrude 3", "Sketch 5", "Fillet 1"] { assert_eq!(state(&states, name), "built", "{name}"); }
    assert!((after_only - after_all).abs() < 1e-6, "{after_only} {after_all}");
    // The repair the bar implies: release the two lost curves; the holes are drilled again,
    // through the plate alone, 6 mm in diameter and 6 mm deep.
    let sketch = by_name(&only, "Sketch 4");
    for curve in [1, 2] { only.release_part_edge(sketch, curve).unwrap(); }
    let (repaired, states) = checked(&only, "released");
    assert_eq!(state(&states, "Hole 1"), "built");
    assert_eq!(state(&states, "Sketch 4"), "built");
    let holes = 2. * PI * 3. * 3. * 6.;
    assert!((after_only - holes - repaired).abs() < 0.05 * holes, "{after_only} - {holes} = {repaired}?");
}

#[test]
fn every_row_of_the_plate_deleted_with_only_leaves_a_part_whose_rows_wait_for_nothing_gone() {
    // The walk: wherever the bar offers "Delete ... only", take it; every row left is built or
    // failed with a reason, nothing waits for a row that is not failed on its own, and the part
    // has a body.
    let original = Document::from_json(PLATE).unwrap();
    let mut offered = 0;
    for id in original.tree_order() {
        let mut d = Document::from_json(PLATE).unwrap();
        let plan = d.delete_plan(&[id], &HashSet::new()).unwrap();
        let name = original.item(id).unwrap().name.clone();
        if plan.alone_label().is_some() {
            offered += 1;
            d.delete_rows(&[id], &HashSet::new()).unwrap();
        } else if !plan.asks() {
            if d.delete_unasked(&[id], &HashSet::new()).is_err() { continue; }
        } else {
            d.delete_planned(&plan).unwrap();
        }
        if d.roots().iter().any(|r| r.is_body()) { checked(&d, &format!("Delete {name}")); }
    }
    assert!(offered >= 1, "{offered}");
}

#[test]
fn a_chamfer_on_a_keyway_deleted_with_only_fails_and_the_block_is_whole_again() {
    use solid_model::{CombineMode, Shape, ShapeKind};
    let mut d = Document::new();
    let block = d.add(ShapeKind::Box);
    d.set_position(block, [0.; 3]);
    let tool = d.add(ShapeKind::Box);
    d.set_shape(tool, Shape::Box { width: 10., height: 10., depth: 40. });
    d.set_position(tool, [0., 10., 0.]);
    let cut = d.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let mesh = solid_engine::Engine::build(&mut MeshEngine::new(), &d.tagged_solid_of(cut).unwrap()).unwrap();
    let edge = mesh.edge_at([5., 10., 0.]).unwrap();
    let chamfer = d.chamfer(cut, 1., vec![[5., 10., 0.]]).unwrap();
    d.set_pick_names(chamfer, vec![mesh.edge_name(edge as usize)]);
    let plan = d.delete_plan(&[cut], &HashSet::new()).unwrap();
    assert_eq!(plan.alone_label(), Some("Delete Cut 1 only"));
    d.delete_rows(&[cut], &HashSet::new()).unwrap();
    let (volume, states) = checked(&d, "keyway only");
    assert!(state(&states, "Chamfer 1").starts_with("failed:"), "{states:?}");
    assert!((volume - 24000.).abs() < 1e-6, "{volume}");
}
