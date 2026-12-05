use solid_engine::{Engine, FacePick, Mesh, MeshEngine, Outline, PickName, Plane, RepeatReferenceKind, Segment, StraightEdge};
use solid_model::{Axis, CombineMode, Document, PatternKind, Shape, ShapeKind};

fn name(mesh: &Mesh, point: [f64; 3]) -> PickName {
    let edge = mesh.edge_at(point).unwrap();
    mesh.edge_name_at(edge as usize, point).unwrap()
}

fn straight(mesh: &Mesh, point: [f64; 3]) -> StraightEdge {
    mesh.straight_edge_name(mesh.edge_at(point).unwrap() as usize).unwrap()
}

fn trapezoid(u: f64, v: f64) -> Outline {
    Outline::Path {
        start: [-40., -25.],
        segments: [[u, v], [40., 30.], [-40., 30.], [-40., -25.]]
            .into_iter().map(|to| Segment::Line { to }).collect(),
    }
}

#[test]
fn rows_of_holes_and_cuts_follow_a_slanted_named_edge_after_the_sketch_changes() {
    for cut in [false, true] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xz);
        let outline = doc.sketch_add(sketch, trapezoid(40., -5.)).unwrap();
        let plate = doc.extrude(sketch, 10.).unwrap();
        let seed = if cut {
            let drill = doc.add(ShapeKind::Cylinder);
            doc.set_shape(drill, Shape::Cylinder { radius: 2., height: 20. });
            doc.set_position(drill, [-25., 5., 10.]);
            doc.combine(CombineMode::Cut, &[plate, drill]).unwrap()
        } else {
            doc.hole(plate, 4., None, FacePick { point: [-25., 10., 10.], normal: [0., 1., 0.] }).unwrap()
        };
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(seed).unwrap()).unwrap();
        let edge = straight(&mesh, [0., 10., 15.]);
        let row = doc.pattern_on_edge(seed, 15., 4, edge).unwrap();
        let written = doc.to_json();
        assert!(written.contains("\"version\": 15") && written.contains("\"linear_edge\""));
        doc = Document::from_json(&written).unwrap();
        let mut last_rim = None;
        for rise in [20_f64, 44.] {
            let mesh = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
            assert!(mesh.exact);
            let step = 15. / 80_f64.hypot(rise);
            for i in 0..4 {
                let rim = [-25. + f64::from(i) * step * 80. + 2., 10., 10. - f64::from(i) * step * rise];
                assert!(mesh.edge_at(rim).is_some(), "cut={cut}, rise={rise}, rim={rim:?}");
                if i == 3 {
                    if let Some(old) = last_rim {
                        assert!(mesh.edge_at(old).is_none(), "the moved row left a bore in its old place");
                    }
                    last_rim = Some(rim);
                }
            }
            if rise == 20. {
                assert!(doc.sketch_set(sketch, outline, trapezoid(40., 19.)));
            }
        }
    }
}

#[test]
fn a_whole_body_row_respects_the_seeds_rotation_and_can_switch_back_to_an_axis() {
    let mut doc = Document::new();
    let box_id = doc.add(ShapeKind::Box);
    doc.set_position(box_id, [-8., 12., 9.]);
    doc.set_rotation(box_id, [0., 30., 0.]);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(box_id).unwrap()).unwrap();
    let edge = straight(&mesh, [0., 10., 15.]);
    assert!(doc.pattern(box_id, PatternKind::LinearEdge { spacing: -50., count: 3 }).is_none());
    let row = doc.pattern_on_edge(box_id, -50., 3, edge).unwrap();
    let body = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!(body.exact);
    let x = -8. - 50. * 30_f64.to_radians().cos();
    assert!((body.centre[0] - x).abs() < 1e-7 && (body.centre[2] - 34.).abs() < 1e-7);

    assert!(doc.set_pattern(row, PatternKind::Linear { axis: Axis::Z, spacing: 50., count: 3 }));
    assert!(doc.item(row).unwrap().pick_names.is_empty());
    assert!(!doc.set_pattern(row, PatternKind::LinearEdge { spacing: 50., count: 3 }));
    assert!(!doc.to_json().contains("linear_edge"));
    let axis = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!((axis.centre[0] - -8.).abs() < 1e-7 && (axis.centre[2] - 59.).abs() < 1e-7);
    assert!(doc.undo());
    assert!(!doc.item(row).unwrap().pick_names.is_empty());
}

#[test]
fn a_removed_edge_is_named_in_the_failure_and_a_curved_edge_cannot_direct_a_row() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xz);
    let rect = |x| Outline::Rect { center: [x, 0.], size: [60., 40.] };
    let first = doc.sketch_add(sketch, rect(0.)).unwrap();
    doc.sketch_add(sketch, rect(100.)).unwrap();
    let base = doc.extrude(sketch, 10.).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(base).unwrap()).unwrap();
    let edge = straight(&mesh, [30., 10., 0.]);
    let row = doc.pattern_on_edge(base, 80., 2, edge.clone()).unwrap();
    let edge = edge.name();
    assert!(doc.sketch_remove(sketch, first));
    let error = engine.build(&doc.solid_of(row).unwrap()).unwrap_err();
    assert!(error.message.contains(&edge.description) && error.message.contains("is gone"), "{error}");

    let history = doc.build_history(row, &mut engine, &|| false).unwrap();
    assert_eq!(history.omitted, [row].into());
    assert_eq!(history.rows[&row].mesh.as_ref().unwrap().volume, 24000.);

    let cylinder = doc.add(ShapeKind::Cylinder);
    let mesh = engine.build(&doc.tagged_solid_of(cylinder).unwrap()).unwrap();
    // A round edge never becomes a direction: the engine refuses it at the pick, with its name,
    // so the document cannot be given one (review H, finding 5).
    let rim = mesh.edge_at([15., 20., 0.]).unwrap();
    let error = mesh.straight_edge_name(rim as usize).unwrap_err();
    assert_eq!(error, format!("{} is not a straight edge.", name(&mesh, [15., 20., 0.]).description));
    let rim = solid_engine::MeshPart::Edge(rim);
    assert_eq!(RepeatReferenceKind::LinearDirection.candidate(Some(&mesh), rim), Err(error));
    assert_eq!(RepeatReferenceKind::CircularAxis.candidate(Some(&mesh), rim), Ok(()));
}

#[test]
fn an_open_profile_and_its_edge_pattern_roundtrip_together_in_version_17() {
    use solid_model::DrawRelation::Shared;

    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xz);
    doc.sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [60., 40.] }).unwrap();
    let seed = doc.extrude(sketch, 10.).unwrap();
    let mut engine = MeshEngine::new();
    let original = engine.build(&doc.tagged_solid_of(seed).unwrap()).unwrap();
    let direction = straight(&original, [0., 10., 20.]);
    let row = doc.pattern_on_edge(seed, 80., 2, direction.clone()).unwrap();
    let direction = direction.into_name();
    assert!(doc.to_json().contains(r#""version": 15"#));

    let geometry = doc.sketch_geometry(sketch).unwrap();
    let (a, b) = geometry.curves.iter().find(|(id, _)| *id == 2).unwrap().1.ends().unwrap();
    let point = |id| geometry.points.iter().find(|(key, _)| *key == id).unwrap().1;
    doc.sketch_remove_curve(sketch, 2).unwrap();
    let saved = doc.to_json();
    assert!(saved.contains(r#""version": 17"#));
    assert!(saved.contains(r#""drawing": true"#) && saved.contains(r#""cap":"#));
    let mut reopened = Document::from_json(&saved).unwrap();
    assert_eq!(reopened.to_json(), saved);
    assert_eq!(reopened.item(row).unwrap().pick_names, vec![Some(direction)]);
    reopened.sketch_add_path(sketch, point(b), &[Segment::Line { to: point(a) }],
        &[Shared(0, b), Shared(1, a)]).unwrap();
    let body = engine.build(&reopened.tagged_solid_of(row).unwrap()).unwrap();
    assert!(body.exact);
    assert!((body.volume - 48_000.).abs() < 1e-6);
    assert!(reopened.to_json().contains(r#""version": 15"#));
}

#[test]
fn the_named_edge_direction_is_resolved_on_stock_that_skips_a_failed_finish() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let blend = doc.fillet(stock, 1., vec![[20., 0., 15.]]).unwrap();
    let hole = doc
        .hole(
            blend,
            2.,
            None,
            FacePick {
                point: [-10., 10., -4.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let mut engine = MeshEngine::new();
    let original = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
    let direction = straight(&original, [0., 10., -15.]);
    let row = doc.pattern_on_edge(hole, 5., 3, direction).unwrap();
    doc.set_fillet(blend, 800.);
    let recovered = doc.build_history(row, &mut engine, &|| false).unwrap();
    assert_eq!(recovered.omitted, [blend].into());
    let mesh = recovered.rows[&row].mesh.as_ref().unwrap();
    doc.set_suppressed(blend, true);
    let control = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!((mesh.volume - (24000. - 60. * std::f64::consts::PI)).abs() < 1e-6);
    assert_eq!(mesh.edge_info, control.edge_info);
}

#[test]
fn a_named_edge_turns_through_vertical_without_reversing_a_row_or_partial_turn() {
    let profile = |x| Outline::Path { start: [0.,0.], segments: [[x,20.],[-10.,20.],[-10.,0.],[0.,0.]]
        .map(|to| Segment::Line { to }).to_vec() };
    for circular in [false,true] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xy);
        let curve = doc.sketch_add(sketch,profile(0.01)).unwrap();
        let seed = doc.extrude(sketch,2.).unwrap();
        let mut engine = MeshEngine::new();
        let original = engine.build(&doc.tagged_solid_of(seed).unwrap()).unwrap();
        let row = if circular { doc.pattern_about_pick(seed,90.,2,name(&original, [0.005,10.,2.])) }
            else { doc.pattern_on_edge(seed,30.,2,straight(&original, [0.005,10.,2.])) }.unwrap();
        let saved = doc.to_json();
        doc = Document::from_json(&saved).unwrap();
        assert_eq!(doc.to_json(), saved);
        let mut before = None;
        for x in [0.01,0.,-0.01] {
            if x != 0.01 { assert!(doc.sketch_set(sketch,curve,profile(x))); }
            let body = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
            assert!(body.exact);
            if let Some(previous) = before {
                assert!(body.centre.iter().zip(previous).all(|(a,b): (&f64, f64)| (a-b).abs() < 0.05),
                    "circular={circular}, x={x}, before={previous:?}, after={:?}",body.centre);
            }
            before = Some(body.centre);
        }
    }
}

/// Review H, finding 5, and its neighbours: on a box, a cylinder (its rims), a D-shaped
/// extrusion (two arcs, open edges) and a cylinder cut on a slant (a slanted rim), the engine checks a row's straight direction and
/// a ring's circular rim independently.
#[test]
fn linear_directions_take_straight_edges_and_circular_axes_also_take_round_edges() {
    let mut doc = Document::new();
    let block = doc.add(ShapeKind::Box);
    let cylinder = doc.add(ShapeKind::Cylinder);
    let sketch = doc.add_sketch(Plane::Xz);
    doc.sketch_add(sketch, Outline::Path { start: [-20., 0.], segments: vec![
        Segment::Line { to: [20., 0.] }, Segment::Arc { through: [0., 20.], to: [-20., 0.] },
    ] }).unwrap();
    let d_shape = doc.extrude(sketch, 10.).unwrap();
    let drum = doc.add(ShapeKind::Cylinder);
    doc.set_shape(drum, Shape::Cylinder { radius: 10., height: 40. });
    let wedge = doc.add(ShapeKind::Box);
    doc.set_shape(wedge, Shape::Box { width: 80., height: 40., depth: 80. });
    let [x, y, z] = doc.item(drum).unwrap().position;
    doc.set_position(wedge, [x, y + 30., z]);
    doc.set_rotation(wedge, [0., 0., 30.]);
    let slanted = doc.combine(CombineMode::Cut, &[drum, wedge]).unwrap();
    let mut engine = MeshEngine::new();
    for (body, rounds) in [(block, 0), (cylinder, 2), (d_shape, 2), (slanted, 2)] {
        let mesh = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
        assert!(mesh.exact);
        let mut refused = 0;
        for edge in 0..mesh.edge_info.len() {
            let part = solid_engine::MeshPart::Edge(edge as u32);
            let straight = mesh.straight_edge(edge).is_some();
            for kind in [RepeatReferenceKind::LinearDirection, RepeatReferenceKind::CircularAxis] {
                let answer = kind.candidate(Some(&mesh), part);
                let linear = kind == RepeatReferenceKind::LinearDirection;
                let takes = straight || !linear && mesh.round_edge(edge).is_some();
                assert_eq!(answer.is_ok(), takes, "{body:?} edge {edge}: {answer:?}");
                if let Err(reason) = answer {
                    let middle = mesh.edge_info[edge].middle;
                    let what = mesh.edge_name_at(edge, middle).map_or("That edge".into(), |n| n.description);
                    assert_eq!(reason, if linear { format!("{what} is not a straight edge.") } else { "Click a round face, a round edge or a straight edge for the pattern axis".into() });
                }
            }
            // An edge without a unique name cannot be stored as a direction either.
            let named = mesh.edge_name_at(edge, mesh.edge_info[edge].middle).is_some();
            assert_eq!(mesh.straight_edge_name(edge).is_ok(), straight && named, "{body:?} edge {edge}");
            refused += usize::from(!straight);
        }
        assert_eq!(refused, rounds, "{body:?}");
        // A face is never refused here: Mirror's flat faces and Circular's round faces have
        // their own rules.
        assert!(RepeatReferenceKind::LinearDirection.candidate(Some(&mesh), solid_engine::MeshPart::Face(0)).is_ok());
    }
}
