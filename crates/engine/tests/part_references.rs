use solid_engine::{Engine, MeshEngine, NodeTag, Solid};

#[test]
fn a_flat_support_offers_four_distinct_named_boundary_lines_or_one_round_rim() {
    let mut engine = MeshEngine::new();
    for (solid, expected) in [
        (
            Solid::Box {
                size: [60., 10., 40.],
            },
            4,
        ),
        (
            Solid::Cylinder {
                radius: 18.,
                top_radius: 18.,
                height: 10.,
            },
            1,
        ),
    ] {
        let mesh = engine.build(&solid.tagged(NodeTag::new(4, "Stock"))).unwrap();
        let face = mesh
            .face_info
            .iter()
            .position(|f| f.normal == Some([0., 1., 0.]))
            .unwrap();
        let (name, grid, plane) = mesh.sketch_support(face).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let edges = mesh.project_edges(&name, frame).unwrap();
        assert_eq!(edges.iter().filter(|e| e.boundary).count(), expected);
        assert!(edges.iter().filter(|e| e.boundary).all(|e| e.curve.is_some()));
        let preview = MeshEngine::mesh_only()
            .build(&Solid::Box { size: [2.; 3] })
            .unwrap();
        assert!(preview
            .project_edges(&name, frame)
            .unwrap_err()
            .message
            .contains("exact"));
    }
}

#[test]
fn a_round_corner_converts_as_an_arc_and_an_oblique_rim_is_refused_as_an_ellipse() {
    use solid_engine::{ProjectedCurve, SketchFrame};
    let mut engine = MeshEngine::new();
    let stock = Solid::Box {
        size: [60., 10., 40.],
    }
    .tagged(NodeTag::new(1, "Plate"));
    let round = Solid::Fillet {
        solid: stock.into(),
        radius: 3.,
        edges: vec![[30., 0., 20.]],
    }
    .tagged(NodeTag::new(2, "Corner"));
    let mesh = engine.build(&round).unwrap();
    assert!(mesh.exact);
    let face = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let arc = edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Arc { .. })))
        .unwrap();
    let ProjectedCurve::Arc {
        center, start, end, ..
    } = arc.curve.unwrap()
    else {
        unreachable!()
    };
    let dist = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    assert!((dist(center, start) - 3.).abs() < 1e-6 && (dist(center, end) - 3.).abs() < 1e-6);
    let mid = arc
        .curve
        .unwrap()
        .nearest([(start[0] + end[0]) / 2., (start[1] + end[1]) / 2.]);
    assert!((dist(mid, center) - 3.).abs() < 1e-6 && dist(start, mid) > 1.);
    for angle in [30., 90.] {
        let other = SketchFrame {
            rotation: [angle, 0., 0.],
            ..frame
        };
        let projected = mesh.project_edges(&name, other).unwrap();
        let edge = projected.iter().find(|e| e.name == arc.name).unwrap();
        if angle == 90. {
            assert!(matches!(edge.curve, Some(ProjectedCurve::Line { .. })));
            assert!(edge.seen_edge_on);
        } else {
            assert!(edge.curve.is_none() && edge.trace.len() > 2, "{angle}");
            assert!(arc.dimension_gap(edge).unwrap_err().contains("plane parallel"));
        }
    }
}

#[test]
fn a_nearby_parallel_edge_on_the_other_face_places_a_hole_and_is_told_apart() {
    // Until v0.32 only the edges of the hole's face were taken; now any straight edge of the
    // part parallel to it is (N-083). The two edges 0.08 apart are still told apart by name.
    use solid_engine::{placement_matrix, FacePick, HolePlacement};
    let mut engine = MeshEngine::new();
    let mesh = engine
        .build(
            &Solid::Box {
                size: [80., 0.08, 60.],
            }
            .tagged(NodeTag::new(1, "Sheet")),
        )
        .unwrap();
    assert!(mesh.exact);
    let top = FacePick {
        point: [0., 0.04, 0.],
        normal: [0., 1., 0.],
    };
    let f = mesh.face_at(top.point, top.normal).unwrap() as usize;
    let placed =
        HolePlacement::new(&mesh, placement_matrix([0.; 3], [0.; 3]), top, mesh.face_name(f)).unwrap();
    let names: Vec<_> = [0.04, -0.04].into_iter().map(|y| {
        let click = [40., y, 0.];
        let index = mesh.edge_at(click).unwrap() as usize;
        placed.edge_at(index, click).unwrap_or_else(|e| panic!("edge of y={y}: {}", e.message))
    }).collect();
    assert_ne!(names[0], names[1]);
}

#[test]
fn three_named_shell_openings_rebuild_as_openings_and_two_hole_distances_remain_hole_parameters() {
    use solid_engine::FacePick;
    let mut engine = MeshEngine::new();
    let stock = Solid::Box {
        size: [50., 30., 20.],
    }
    .tagged(NodeTag::new(1, "Stock"));
    let body = engine.build(&stock).unwrap();
    let mut tag = NodeTag::new(2, "Shell");
    let open = [
        ([25., 0., 0.], [1., 0., 0.]),
        ([0., 15., 0.], [0., 1., 0.]),
        ([0., 0., 10.], [0., 0., 1.]),
    ]
    .map(|(point, normal)| {
        let id = body.face_at(point, normal).unwrap();
        tag.picks.push(Some(body.face_name(id as usize).unwrap().clone()));
        FacePick { point, normal }
    });
    let mesh = engine
        .build(
            &Solid::Shell {
                solid: stock.into(),
                open: open.to_vec(),
                thickness: 2.,
            }
            .tagged(tag),
        )
        .unwrap();
    assert!(mesh.exact && (mesh.volume - (30000. - 48. * 28. * 18.)).abs() < 1e-6);
}
