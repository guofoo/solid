//! The ninth by-hand session's parts, deleted as the designer did (delete4): the bushing's foot
//! Fillet and groove, the plate's Union with "only" and its repair, the block's pocket and
//! Mirror, and the handle-and-funnel's Loft. Each asserts the bar's words and buttons, the
//! saved file after each choice, and the built volume against the designer's hand figure.
use solid_engine::MeshEngine;
use solid_model::{CurveRepair, DeletePlan, Document, ItemId, Kind, MeasuredEnds};
use std::collections::HashSet;

const BUSHING: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/bushing-changed.solid");
const PLATE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid");
const BLOCK: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/block-changed.solid");
const HANDLE_AND_FUNNEL: &str = include_str!("../../../samples/handle-and-funnel.solid");

fn by_name(d: &Document, name: &str) -> ItemId {
    d.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no {name}")).id
}

fn names(d: &Document) -> Vec<String> { d.tree_order().into_iter().map(|id| d.item(id).unwrap().name.clone()).collect() }

/// Each part's volume, in the order of the roots, from its built history.
fn volumes(d: &Document) -> Vec<f64> {
    d.roots().into_iter().filter(|r| r.is_body()).map(|root| {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        history.rows[&root.id].mesh.as_ref().unwrap_or_else(|| panic!("{} has no body", root.name)).volume
    }).collect()
}

/// What fails, by name, with its reason.
fn failures(d: &Document) -> Vec<(String, String)> {
    let mut out = vec![];
    for root in d.roots().into_iter().filter(|r| r.is_body()) {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        for id in d.tree_order() {
            if let Some(why) = history.rows.get(&id).and_then(|r| r.reason()) { out.push((d.item(id).unwrap().name.clone(), why.to_owned())); }
        }
    }
    out
}

/// What the part's build says each Hole on a round face is measured from: read on the Hole's
/// input, as the window reads it on the body it was built on.
fn measured(d: &Document) -> MeasuredEnds {
    let mut ends = MeasuredEnds::new();
    for root in d.roots().into_iter().filter(|r| r.is_body()) {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        for item in d.items().iter().filter(|i| d.cylinder_hole(i.id).is_some()) {
            let source = d.inputs_of(item.id)[0].id;
            if let Some(rows) = history.rows.get(&source).and_then(|r| r.mesh.as_ref()).and_then(|m| d.measured_end_rows(item.id, m)) {
                ends.insert(item.id, rows);
            }
        }
    }
    ends
}

/// The file as saved, and that it opens as the same bytes.
fn saved(d: &Document) -> String {
    let bytes = d.to_json();
    assert_eq!(Document::from_json(&bytes).unwrap().to_json(), bytes, "the saved file does not open as the same bytes");
    bytes
}

fn plan(d: &Document, ids: &[ItemId], ends: &MeasuredEnds) -> DeletePlan {
    d.plan_deletion_measured(ids, &HashSet::new(), false, ends).unwrap()
}

fn close(volume: f64, hand: f64, label: &str) {
    assert!((volume - hand).abs() < 0.01, "{label}: {volume}, by hand {hand}");
}

#[test]
fn the_bushings_fillet_and_groove_go_without_the_grease_hole_which_is_measured_from_the_free_end() {
    let original = Document::from_json(BUSHING).unwrap();
    close(volumes(&original)[0], 49074.2005, "the bushing as saved");
    let ends = measured(&original);
    let (hole, fillet, groove, revolve) = (by_name(&original, "Hole 2"), by_name(&original, "Fillet 1"), by_name(&original, "Cut 1"), by_name(&original, "Revolve 1"));
    // The reference the Hole really has: the end the Revolve makes from Line 7, the free end,
    // which neither the Fillet nor the groove makes.
    assert_eq!(ends.get(&hole), Some(&vec![]), "Hole 2 is measured from the end Revolve 1 makes, the face's own maker: {ends:?}");
    assert!(original.item(hole).unwrap().pick_names[0].as_ref().unwrap().faces.iter().all(|f| f.item == revolve));

    // Delete Fillet 1: no question; the Hole stays; 48974.71 as the designer's suppressed Fillet.
    let mut d = Document::from_json(BUSHING).unwrap();
    let asked = plan(&d, &[fillet], &ends);
    assert!(!asked.asks(), "{}", asked.question());
    let (_, receipt, _) = d.delete_unasked(&[fillet], &HashSet::new()).unwrap();
    assert!(receipt.starts_with("Removed Fillet 1"), "{receipt}");
    assert!(!receipt.contains("Hole") && !receipt.contains("stays"), "{receipt}");
    let file = saved(&d);
    assert!(file.contains("\"Hole 2\"") && !file.contains("\"Fillet 1\""));
    close(volumes(&d)[0], 48974.71, "the Fillet gone, the Hole kept");
    assert!(failures(&d).is_empty(), "{:?}", failures(&d));

    // Delete the groove: its tool goes with it, and nothing built on it; the Hole is not named.
    let mut d = Document::from_json(BUSHING).unwrap();
    let asked = plan(&d, &[groove], &ends);
    assert_eq!(asked.question(), "Delete Cut 1 together with Revolve 2 and Sketch 2?");
    assert_eq!((asked.confirm_label(), asked.alone_label()), ("Delete 3".into(), None));
    let (_, receipt) = d.delete_planned(&asked).unwrap();
    assert_eq!(receipt, "Deleted 3 rows: Cut 1, Revolve 2 and Sketch 2");
    let file = saved(&d);
    assert!(file.contains("\"Hole 2\"") && !file.contains("\"Revolve 2\""));
    // The groove removed nothing after the change (it lies in the bore), so the part is as it was.
    close(volumes(&d)[0], 49074.2005, "the groove gone");

    // Where the build has not said (the part not yet built), the Hole is asked about with the
    // old sentence, and "only" is offered: it builds the same part.
    let mut d = Document::from_json(BUSHING).unwrap();
    let asked = plan(&d, &[fillet], &MeasuredEnds::new());
    assert_eq!(asked.question(), "Delete Fillet 1 and what is built on it: Hole 2? Hole 2 is measured from an end of a round face that what goes may make");
    assert_eq!((asked.confirm_label(), asked.alone_label()), ("Delete 2".into(), Some("Delete Fillet 1 only")));
    d.delete_rows(&[fillet], &HashSet::new()).unwrap();
    saved(&d);
    close(volumes(&d)[0], 48974.71, "Delete Fillet 1 only");
}

#[test]
fn a_hole_measured_from_an_end_a_row_makes_is_asked_about_by_the_end_and_that_row() {
    // The bushing's grease Hole turned to measure from the other end, the foot: the end there is
    // the Fillet's round face, so deleting the Fillet moves the end, and the bar says so.
    let mut d = Document::from_json(BUSHING).unwrap();
    let (hole, fillet) = (by_name(&d, "Hole 2"), by_name(&d, "Fillet 1"));
    let mut place = d.cylinder_hole(hole).unwrap();
    place.upper = !place.upper;
    assert!(d.set_cylinder_hole(hole, place));
    let ends = measured(&d);
    assert_eq!(ends.get(&hole), Some(&vec![fillet]), "{ends:?}");
    let asked = plan(&d, &[fillet], &ends);
    assert_eq!(asked.question(), "Delete Fillet 1 and what is built on it: Hole 2? Hole 2 is measured from the end of its round face that Fillet 1 makes");
    assert_eq!(asked.alone_label(), Some("Delete Fillet 1 only"));
}

#[test]
fn the_plates_union_only_names_the_repair_its_sketch_offers_and_that_repair_builds_the_plate() {
    let original = Document::from_json(PLATE).unwrap();
    let union = by_name(&original, "Union 1");
    let asked = plan(&original, &[union], &measured(&original));
    assert_eq!(asked.question(), "Delete Union 1 and what is built on it: Hole 1, Sketch 4 and Chamfer 1? Extrude 2 and Sketch 2 go with them");
    assert_eq!((asked.confirm_label(), asked.alone_label()), ("Delete 6".into(), Some("Delete Union 1 only")));
    // Delete 6.
    let mut all = Document::from_json(PLATE).unwrap();
    let asked = plan(&all, &[union], &measured(&all));
    let (_, receipt) = all.delete_planned(&asked).unwrap();
    assert_eq!(receipt, "Deleted 6 rows: Union 1, Extrude 2, Sketch 2, Hole 1, Sketch 4 and Chamfer 1");
    saved(&all);
    close(volumes(&all)[0], 35280., "Delete 6");
    // Delete Union 1 only: the receipt names the Union and its tool, not the Extrude it stood on.
    let mut only = Document::from_json(PLATE).unwrap();
    let (_, receipt, _) = only.delete_rows(&[union], &HashSet::new()).unwrap();
    assert_eq!(receipt, "Removed Union 1 with its tool Extrude 2, Sketch 2");
    saved(&only);
    close(volumes(&only)[0], 35280., "Delete Union 1 only");
    // Sketch 4 is on the Top plane: Release and Replace Reference are not on its toolbar, so
    // the words name Delete of the lost curve alone.
    let sketch = by_name(&only, "Sketch 4");
    assert!(only.sketch_attachment(sketch).is_none());
    assert_eq!(only.lost_curve_repairs(sketch), vec![CurveRepair::Delete]);
    let failed = failures(&only);
    let hole = &failed.iter().find(|(n, _)| n == "Hole 1").unwrap().1;
    assert_eq!(hole, "Hole 1: its sketch Sketch 4 failed. Select Sketch 4, press Edit Sketch, click the lost curve, then press Delete to remove it");
    for (name, why) in &failed {
        assert!(!why.contains("Release Reference") && !why.contains("Replace Reference") && !why.contains("replace or release"), "{name}: {why}");
    }
    // The repair the words name: the two lost circles deleted, the holes are drilled again
    // through the plate alone, 6 mm across and 6 mm deep: 35280 - 2 pi 3^2 6 = 34940.708.
    let curves: Vec<_> = match &only.item(sketch).unwrap().kind { Kind::Sketch(sk) => sk.part_curves.iter().map(|c| c.0).collect(), _ => unreachable!() };
    assert_eq!(curves.len(), 2);
    only.sketch_remove_entities(sketch, &[], &curves, &[]).unwrap();
    assert!(failures(&only).iter().all(|(n, _)| n == "Rib 1" || n == "Chamfer 1"), "{:?}", failures(&only));
    saved(&only);
    close(volumes(&only)[0], 34940.708, "the lost circles deleted");
}

#[test]
fn the_blocks_pocket_and_mirror_receipts_name_what_went_and_nothing_else() {
    let mut d = Document::from_json(BLOCK).unwrap();
    let pocket = by_name(&d, "Cut 1");
    let asked = plan(&d, &[pocket], &measured(&d));
    let receipt = if asked.asks() { d.delete_planned(&asked).unwrap().1 } else { d.delete_unasked(&[pocket], &HashSet::new()).unwrap().1 };
    assert!(receipt == "Removed Cut 1 with its tool Extrude 2, Sketch 2" || receipt == "Deleted 3 rows: Cut 1, Extrude 2 and Sketch 2", "{receipt}");
    let mirror = by_name(&d, "Mirror 1");
    let (_, receipt, _) = d.delete_unasked(&[mirror], &HashSet::new()).unwrap();
    assert_eq!(receipt, "Removed Mirror 1");
    let file = saved(&d);
    assert!(file.contains("\"Hole 2\"") && file.contains("\"Hole 4"), "the rows the receipts named before are still there");
    close(volumes(&d)[0], 64840.8404, "the pocket and Mirror 1 gone");
}

#[test]
fn deleting_the_loft_says_that_its_part_went_with_it() {
    let mut d = Document::from_json(HANDLE_AND_FUNNEL).unwrap();
    let before = volumes(&d);
    assert_eq!(before.len(), 3);
    let loft = by_name(&d, "Loft 1");
    let lofted = d.roots().iter().position(|r| r.id == loft).unwrap();
    let asked = plan(&d, &[loft], &MeasuredEnds::new());
    assert_eq!(asked.question(), "Delete Loft 1 together with Sketch 3 and Sketch 4? That is all of Part 2, as Shift+Delete");
    let (_, receipt) = d.delete_planned(&asked).unwrap();
    assert_eq!(receipt, "Deleted 3 rows: Part 2 (Loft 1), Sketch 3 and Sketch 4");
    let file = saved(&d);
    assert!(!file.contains("\"Loft 1\""));
    let mut left = before.clone();
    left.remove(lofted);
    assert_eq!(volumes(&d), left, "the other parts are as they were");
    assert!(!names(&d).iter().any(|n| n.starts_with("Sketch 3") || n.starts_with("Sketch 4")));
    // The same Loft by the way that asks nothing (the row alone): the receipt names the part.
    let mut d = Document::from_json(HANDLE_AND_FUNNEL).unwrap();
    let (_, receipt, _) = d.delete_rows(&[loft], &HashSet::new()).unwrap();
    assert_eq!(receipt, "Deleted Part 2 (Loft 1 with Sketch 3 and Sketch 4)");
}

