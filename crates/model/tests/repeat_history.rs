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

#[test]
fn a_loose_copy_is_reported_even_when_another_copy_bridges_a_gap() {
    use solid_model::{CombineMode, Shape, ShapeKind};
    fn cuboid(doc: &mut Document, x: f64, width: f64, side: f64) -> ItemId {
        let id = doc.add(ShapeKind::Box);
        doc.set_shape(id, Shape::Box { width, height: side, depth: side });
        doc.set_position(id, [x, 0., 0.]);
        id
    }
    for (count, loose) in [(4, true), (3, false), (2, false)] {
        for pattern in [true, false] {
            let mut doc = Document::new();
            let cubes = [0., 10., 20.].map(|x| cuboid(&mut doc, x, 4., 4.));
            let stock = doc.combine(CombineMode::Union, &cubes).unwrap();
            let bridge = cuboid(&mut doc, 5., 6., 2.);
            let id = if pattern {
                let seed = doc.combine(CombineMode::Union, &[stock, bridge]).unwrap();
                let row = doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 10., count }).unwrap();
                doc.set_whole_body(row, false);
                row
            } else {
                let mut inputs = vec![stock, bridge];
                inputs.extend((1..count).map(|i| cuboid(&mut doc, 5. + 10.*f64::from(i), 6., 2.)));
                doc.combine(CombineMode::Union, &inputs).unwrap()
            };
            let mesh = displayed(&doc, id);
            exact(&mesh, 192. + f64::from(count) * 24.);
            let recipe = doc.tagged_solid_of(id).unwrap();
            use solid_engine::{Engine, MeshEngine};
            let preview = MeshEngine::mesh_only().build(&recipe).unwrap();
            for mesh in [mesh, preview] {
                assert_eq!(mesh.combination.unwrap().separate_pieces, loose,
                    "pattern={pattern}, count={count}, exact={}", mesh.exact);
            }
        }
    }
}

#[test]
fn retrying_the_stock_keeps_an_intersection_with_the_union_of_copies() {
    use solid_engine::{BoolMode, PatternStep, Repeat, RepeatOperation, Solid};
    let (doc, _, mirror) = bracket();
    let tool = Solid::Placed { solid: Box::new(Solid::Box { size: [2.; 3] }),
        position: [30., 3., 0.], rotation: [0.; 3] };
    let intersection = Solid::Boolean {
        mode: BoolMode::Intersection,
        a: Box::new(doc.tagged_solid_of(mirror).unwrap()),
        tools: vec![tool],
    };
    let row = Repeat { operation: RepeatOperation::Pattern {
        step: PatternStep::Linear([1., 0., 0.]), count: 2,
    }, position: [0.; 3], rotation: [0.; 3], whole_body: false, seed: None, name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted } };
    // Intersect the bracket with a 3 x 2 x 2 tool. Intersecting with its
    // two overlapping cubes one at a time would keep only their 1 mm overlap.
    exact(&display::final_mesh(row.solid_for(intersection, Some(42)).unwrap()), 12.);
}
