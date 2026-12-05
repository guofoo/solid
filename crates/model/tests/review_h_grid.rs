//! Review H's tests that stay (its list, number 7): a Linear Pattern's second direction, its
//! volumes against hand figures and its refusals.
use solid_engine::{Engine, FacePick, Mesh, MeshEngine, P3};
use solid_model::{Axis, Document, ItemId, PatternDirection, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;

const BORE: f64 = PI * 4. * 10.;

fn plate_hole(at: P3) -> (Document, ItemId, ItemId) {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 100., height: 10., depth: 60. });
    let hole = doc.hole(stock, 4., None, FacePick { point: at, normal: [0., 1., 0.] }).unwrap();
    (doc, stock, hole)
}

fn grid(axis: Option<Axis>, s1: f64, n1: u32, a2: Axis, s2: f64, n2: u32) -> PatternKind {
    PatternKind::LinearGrid { axis, spacing: s1, count: n1, second: PatternDirection { axis: a2, spacing: s2, count: n2 } }
}

fn build(doc: &Document, id: ItemId) -> Result<std::sync::Arc<Mesh>, String> {
    MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).map_err(|e| e.message)
}

#[test]
fn review_h_grid_counts_and_refusals() {
    // n1 x n2 volumes against the hand figure 60000 - n1*n2*bore (all inside the plate).
    for (n1, n2, s1, s2) in [(2, 2, 14., 12.), (5, 4, 14., 12.), (5, 4, -14., -12.)] {
        let at = if s1 > 0. { [-40., 5., -18.] } else { [40., 5., 18.] };
        let (mut doc, _, hole) = plate_hole(at);
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: s1, count: 2 }).unwrap();
        assert!(doc.set_pattern(row, grid(Some(Axis::X), s1, n1, Axis::Z, s2, n2)), "{n1}x{n2}");
        let mesh = build(&doc, row).unwrap();
        let hand = 60000. - f64::from(n1 * n2) * BORE;
        assert!((mesh.volume - hand).abs() < 1e-3);
        // save, open, save: same bytes
        let a = doc.to_json();
        let b = Document::from_json(&a).unwrap().to_json();
        assert_eq!(a, b);
        // Undo and redo
        assert!(doc.undo());
        assert!((build(&doc, row).unwrap().volume - (60000. - 2. * BORE)).abs() < 1e-3);
        assert!(doc.redo());
        assert!((build(&doc, row).unwrap().volume - hand).abs() < 1e-3);
    }
    // 1 x N and N x 1, spacing 0, the same axis twice.
    let (mut doc, _, hole) = plate_hole([-40., 5., -18.]);
    let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 14., count: 2 }).unwrap();
    for (label, p) in [
        ("1x4", grid(Some(Axis::X), 14., 1, Axis::Z, 12., 4)),
        ("4x1", grid(Some(Axis::X), 14., 4, Axis::Z, 12., 1)),
        ("s2=0", grid(Some(Axis::X), 14., 2, Axis::Z, 0., 2)),
        ("s2=1e-9", grid(Some(Axis::X), 14., 2, Axis::Z, 1e-9, 2)),
        ("same axis", grid(Some(Axis::X), 14., 2, Axis::X, 12., 2)),
        ("same axis opposite", grid(Some(Axis::X), 14., 2, Axis::X, -12., 2)),
    ] {
        let before = doc.to_json();
        assert!(!doc.set_pattern(row, p), "{label} was taken");
        assert_eq!(doc.to_json(), before, "{label} changed the document");
    }
    // copies that leave the part: rows at z = -18, 2, 22, 42 (the last is off the plate).
    // Since v0.34.1 (by-hand 8, finding 6, and the ruling on it): the five copies off the plate
    // are left out and said, and the fifteen that cut are built.
    assert!(doc.set_pattern(row, grid(Some(Axis::X), 14., 5, Axis::Z, 20., 4)));
    let mesh = build(&doc, row).unwrap();
    assert!((mesh.volume - (60000. - 15. * BORE)).abs() < 1e-3, "{}", mesh.volume);
    assert_eq!(mesh.left_out.iter().filter(|c| c.owner == row && c.kind == solid_engine::LeftOutKind::OffPart).count(), 5);
}

#[test]
fn review_h_edge_grids() {
    let (mut doc, stock, hole) = plate_hole([-40., 5., -18.]);
    let mut engine = MeshEngine::new();
    let seed = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
    // The top front edge runs along X.
    let p: P3 = [0., 5., 30.];
    let name = seed.straight_edge_name(seed.edge_at(p).unwrap() as usize).unwrap();
    let row = doc.pattern_on_edge(hole, 14., 3, name.clone()).unwrap();
    for (label, a2, s2) in [("Z", Axis::Z, 12.), ("Z opposite", Axis::Z, -12.), ("X parallel", Axis::X, 12.), ("Y", Axis::Y, 12.)] {
        assert!(doc.set_pattern(row, grid(None, 14., 3, a2, s2, 2)), "{label}");
        match (label, build(&doc, row)) {
            // Copies half off the plate cut half bores: 60 000 - 4.5 bores.
            ("Z opposite", Ok(m)) => assert!(m.exact && (m.volume - (60000. - 4.5 * BORE)).abs() < 1e-3, "{}", m.volume),
            ("Z", Ok(m)) => assert!(m.exact && (m.volume - (60000. - 6. * BORE)).abs() < 1e-3, "{}", m.volume),
            ("X parallel", Err(e)) => assert_eq!(e, "Choose an Axis 2 that is not parallel to the picked edge."),
            // Since v0.34.1 (by-hand 8, finding 6, and the rulings on hole3's reviews): the row
            // above the plate is its seed's drill moved, through (Through All). Each lies on the
            // axis of a copy on the plate and drills the same bore again, so it removes nothing
            // more and is not counted (review K, finding 2): three bores, "3 of 6 cut", each
            // copy of the second row named as landing where the one under it has cut.
            ("Y", Ok(m)) => {
                assert!(m.exact && (m.volume - (60000. - 3. * BORE)).abs() < 1e-3, "{} {:?}", m.volume, m.left_out);
                let left: Vec<_> = m.left_out.iter().filter(|c| c.owner == row).collect();
                assert_eq!(left.iter().map(|c| (c.slot, c.of, c.kind, c.lands_on)).collect::<Vec<_>>(),
                    [(200, 6, solid_engine::LeftOutKind::Coincides, Some((row, 0))), (201, 6, solid_engine::LeftOutKind::Coincides, Some((row, 1))),
                     (202, 6, solid_engine::LeftOutKind::Coincides, Some((row, 2)))], "{left:?}");
                assert_eq!(left[0].reason, "lands where Hole 1 has already cut, and its drill fits entirely within that cut");
            }
            (label, other) => panic!("{label}: {:?}", other.map(|m| m.volume)),
        }
        assert!(doc.undo());
    }
    assert!(doc.set_pattern(row, grid(None, 14., 3, Axis::Z, 12., 2)));
    assert!((build(&doc, row).unwrap().volume - (60000. - 6. * BORE)).abs() < 1e-3);
    // The plate resized under the grid: its edge moves with it.
    doc.set_shape(stock, Shape::Box { width: 120., height: 10., depth: 80. });
    assert!((build(&doc, row).unwrap().volume - (120. * 10. * 80. - 6. * BORE)).abs() < 1e-3);
    doc.undo();
    // save open save
    let a = doc.to_json(); assert_eq!(Document::from_json(&a).unwrap().to_json(), a);
    // A pattern and a mirror of that pattern
    // A pattern and a mirror of the grid: 12 bores each.
    let outer = doc.pattern(row, PatternKind::Linear { axis: Axis::Z, spacing: 30., count: 2 }).unwrap();
    assert!((build(&doc, outer).unwrap().volume - (60000. - 12. * BORE)).abs() < 1e-3);
    assert!(doc.undo());
    let mirror = doc.mirror_with_mode(row, solid_model::Plane3::Yz, 0., true, false).unwrap();
    assert!((build(&doc, mirror).unwrap().volume - (60000. - 12. * BORE)).abs() < 1e-3);
}

