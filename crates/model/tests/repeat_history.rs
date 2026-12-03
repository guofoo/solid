//! A feature repeat keeps its verified body and its notices through the document history.
use solid_engine::{FacePick, Mesh, StepFile};
use solid_model::{Axis, Document, ItemId, PatternKind, Plane3};
use std::sync::Arc;

#[path = "../../engine/tests/support/display.rs"]
mod display;

fn displayed(doc: &Document, id: ItemId) -> Arc<Mesh> {
    display::final_mesh(doc.tagged_solid_of(id).unwrap())
}

fn exact(mesh: &Mesh, expected: f64) {
    assert!(mesh.exact, "volume {}, {:?}", mesh.volume, mesh.approximation_reason());
    assert!((mesh.volume - expected).abs() < 1e-6, "{} vs {expected}", mesh.volume);
}

fn bracket() -> (Document, ItemId, ItemId) {
    let mut doc = Document::from_json(include_str!("fixtures/bracket-slots.solid")).unwrap();
    let cut = doc.items().iter().find(|i| i.name == "Cut 1").unwrap().id;
    let mirror = doc.mirror_with_mode(cut, Plane3::Xz, 0., true, false).unwrap();
    (doc, cut, mirror)
}

#[test]
fn a_hole_after_the_mirrored_slots_stays_exact_and_exports() {
    let (mut doc, _, mirror) = bracket();
    let hole = doc.hole(mirror, 3., Some(2.), FacePick { point: [30., 0., 0.], normal: [0., -1., 0.] }).unwrap();
    exact(&displayed(&doc, hole), 94186.261328);
    let rolled = doc.history_input(hole).unwrap();
    assert_eq!(rolled, mirror);
    exact(&displayed(&doc, rolled), 94200.398495);
    let mut step = StepFile::default();
    let (volume, _) = step.add("Bracket", &doc.tagged_solid_of(hole).unwrap(), [0.; 3], [0.; 3]).unwrap();
    assert!((volume - 94186.261328).abs() < 1e-6);
    assert_eq!(step.body_count(), 1);
    assert!(!step.finish().unwrap().is_empty());
}

#[test]
fn another_feature_repeat_can_use_the_mirrored_slots() {
    for pattern in [true, false] {
        let (mut doc, _, mirror) = bracket();
        let repeat = if pattern {
            doc.pattern(mirror, PatternKind::Linear { axis: Axis::Y, spacing: -20., count: 2 })
        } else {
            doc.mirror_with_mode(mirror, Plane3::Xz, -10., true, false)
        }.unwrap();
        assert_eq!(doc.item(repeat).unwrap().kind.whole_body(), Some(false));
        exact(&displayed(&doc, repeat), 94200.398495);
    }
}

#[test]
fn finishes_on_the_mirrored_slots_match_the_same_finishes_on_the_cut() {
    for shell in [false, true] {
        let (mut doc, cut, mirror) = bracket();
        let finish = |d: &mut Document, stock| if shell {
            d.shell(stock, 0.5, None)
        } else {
            d.fillet(stock, 1., vec![[60., 3., 60.]])
        }.unwrap();
        let mut control = Document::from_json(&doc.to_json()).unwrap();
        control.delete_features(&[mirror]).unwrap();
        let id = finish(&mut control, cut);
        let before = displayed(&control, id);
        exact(&before, if shell { 17078.283697 } else { 94199.110884 });
        let id = finish(&mut doc, mirror);
        exact(&displayed(&doc, id), before.volume);
    }
}
