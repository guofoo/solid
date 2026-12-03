//! Review H throw-away: a Linear Pattern's second direction (file version 34).
use solid_engine::{Engine, FacePick, Mesh, MeshEngine, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternDirection, PatternKind, Shape, ShapeKind};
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
        eprintln!("grid {n1}x{n2} s=({s1},{s2}): exact={} volume={:.4} hand={:.4}", mesh.exact, mesh.volume, hand);
        assert!((mesh.volume - hand).abs() < 1e-3);
        // save, open, save: same bytes
        let a = doc.to_json();
        let b = Document::from_json(&a).unwrap().to_json();
        assert_eq!(a, b);
        // Undo and redo
        assert!(doc.undo());
        let back = build(&doc, row).unwrap();
        eprintln!("  after undo: volume={:.4} (2 copies would be {:.4})", back.volume, 60000. - 2. * BORE);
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
        eprintln!("{label}: set_pattern -> {}", doc.set_pattern(row, p));
    }
    // copies that leave the part: rows at z = -18, 2, 22, 42 (the last is off the plate).
    assert!(doc.set_pattern(row, grid(Some(Axis::X), 14., 5, Axis::Z, 20., 4)));
    match build(&doc, row) {
        Ok(mesh) => eprintln!("leaving copies: exact={} volume={:.4}, hand (15 inside) {:.4}, combination {:?}",
            mesh.exact, mesh.volume, 60000. - 15. * BORE, mesh.combination),
        Err(e) => eprintln!("leaving copies: refused: {e}"),
    }
    // a copy that straddles the rim: rows at z = -18, 11, 40? use 29 -> rim at 31
    assert!(doc.set_pattern(row, grid(Some(Axis::X), 14., 2, Axis::Z, 47., 2)));
    match build(&doc, row) {
        Ok(mesh) => eprintln!("straddling copies (z=29): exact={} volume={:.4}", mesh.exact, mesh.volume),
        Err(e) => eprintln!("straddling copies: refused: {e}"),
    }
}

#[test]
fn review_h_edge_grids() {
    let (mut doc, stock, hole) = plate_hole([-40., 5., -18.]);
    let mut engine = MeshEngine::new();
    let seed = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
    // The top front edge runs along X.
    let p: P3 = [0., 5., 30.];
    let name = seed.edge_name_at(seed.edge_at(p).unwrap() as usize, p).unwrap();
    let row = doc.pattern_on_edge(hole, 14., 3, name.clone()).unwrap();
    for (label, a2, s2) in [("Z", Axis::Z, 12.), ("Z opposite", Axis::Z, -12.), ("X parallel", Axis::X, 12.), ("Y", Axis::Y, 12.)] {
        let ok = doc.set_pattern(row, grid(None, 14., 3, a2, s2, 2));
        let r = build(&doc, row);
        eprintln!("edge X, second {label}: set={ok} build={:?}", r.as_ref().map(|m| (m.exact, (m.volume * 1000.).round() / 1000.)));
        if ok { doc.undo(); }
    }
    assert!(doc.set_pattern(row, grid(None, 14., 3, Axis::Z, 12., 2)));
    let hand = 60000. - 6. * BORE;
    eprintln!("edge grid 3x2: {:.4} hand {:.4}", build(&doc, row).unwrap().volume, hand);
    // resize the plate: the edge moves; holes stay where?
    doc.set_shape(stock, Shape::Box { width: 120., height: 10., depth: 80. });
    match build(&doc, row) { Ok(m) => eprintln!("after resize: exact={} {:.4} hand {:.4}", m.exact, m.volume, 120.*10.*80. - 6. * BORE), Err(e) => eprintln!("after resize: {e}") }
    doc.undo();
    // save open save
    let a = doc.to_json(); assert_eq!(Document::from_json(&a).unwrap().to_json(), a);
    // A pattern and a mirror of that pattern
    let outer = doc.pattern(row, PatternKind::Linear { axis: Axis::Z, spacing: 30., count: 2 });
    eprintln!("pattern of grid: {:?}", outer.map(|o| build(&doc, o).map(|m| (m.exact, m.volume))));
    if outer.is_some() { doc.undo(); }
    let mirror = doc.mirror_with_mode(row, solid_model::Plane3::Yz, 0., true, false);
    eprintln!("mirror of grid: {:?} hand {:.4}", mirror.map(|o| build(&doc, o).map(|m| (m.exact, m.volume))), 60000. - 12. * BORE);
}

#[test]
fn review_h_rim_as_a_linear_direction() {
    // A cylinder boss on the plate; its rim is round.
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 100., height: 10., depth: 60. });
    let boss = doc.add(ShapeKind::Cylinder);
    doc.set_shape(boss, Shape::Cylinder { radius: 8., height: 10. });
    doc.set_position(boss, [20., 10., 0.]);
    let part = doc.combine(CombineMode::Union, &[stock, boss]).unwrap();
    let hole = doc.hole(part, 4., None, FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    let mut engine = MeshEngine::new();
    let seed = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
    let p: P3 = [28., 15., 0.];
    let edge = seed.edge_at(p).unwrap() as usize;
    let name = seed.edge_name_at(edge, p);
    eprintln!("rim: straight={:?} round={:?} name={:?}", seed.straight_edge(edge).is_some(), seed.round_edge(edge).is_some(), name.as_ref().map(|n| n.description.clone()));
    let row = doc.pattern_on_edge(hole, 8., 3, name.unwrap());
    eprintln!("pattern_on_edge with the rim -> {:?}", row);
    if let Some(row) = row { eprintln!("build: {:?}", build(&doc, row).map(|m| m.volume)); }
}
