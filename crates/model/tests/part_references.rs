use solid_engine::{Constraint, Engine, MeshEngine, Outline, ProjectedCurve};
use solid_model::{CombineMode, Document, Shape, ShapeKind};

#[test]
fn a_wall_bore_holds_two_edge_distances_after_resizing_and_reopening() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(
        plate,
        Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let i = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(i).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(
        sk,
        plate,
        name,
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [20., 15.],
            radius: 3.5,
        },
    )
    .unwrap();
    let circle = doc.sketch_geometry(sk).unwrap().curves[0]
        .1
        .center()
        .unwrap();
    for (axis, side, distance) in [(0, 40., 20.), (1, 30., 15.)] {
        let edge=edges.iter().find(|e|e.boundary && matches!(e.curve, Some(ProjectedCurve::Line{a,b}) if a[axis]==side && b[axis]==side)).unwrap();
        let line = doc
            .convert_edges(sk, std::slice::from_ref(edge), true)
            .unwrap()[0];
        doc.sketch_constrain_many(sk, &[Constraint::DistanceToLine(circle, line, distance)])
            .unwrap();
    }
    let (cut, _) = doc
        .extrude_on_body(CombineMode::Cut, plate, sk, -10.)
        .unwrap();
    for (width, depth) in [(80., 60.), (140., 110.), (34., 26.)] {
        doc.set_shape(
            plate,
            Shape::Box {
                width,
                height: 10.,
                depth,
            },
        );
        let text = doc.to_json();
        let opened = Document::from_json(&text).unwrap();
        for d in [&doc, &opened] {
            let q = engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();
            let g = q.sketch_geometry.as_ref().unwrap();
            let p = g.points.iter().find(|(id, _)| *id == circle).unwrap().1;
            assert!(
                (p[0] - (width / 2. - 20.)).abs() < 1e-5
                    && (p[1] - (depth / 2. - 15.)).abs() < 1e-5,
                "{p:?}"
            );
            let body = engine.build(&d.tagged_solid_of(cut).unwrap()).unwrap();
            assert!(
                body.exact
                    && (body.volume
                        - 10. * (width * depth - std::f64::consts::PI * 3.5f64.powi(2)))
                    .abs()
                        < 1e-5
            );
            let frame = q.sketch_frame.unwrap();
            let (u, v, _) = solid_engine::plane_axes(frame.plane);
            let turn = solid_engine::placement_matrix(frame.position, frame.rotation);
            let local: [f64; 3] = std::array::from_fn(|i| u[i] * (p[0] + 3.5) + v[i] * p[1]);
            let hit = turn.map(|r| r[3] + (0..3).map(|i| r[i] * local[i]).sum::<f64>());
            assert!(body.edge_at(hit).is_some(), "{frame:?} {hit:?}");
            assert_eq!(text, d.to_json());
        }
    }
}

fn attached_box() -> (
    Document,
    u64,
    u64,
    MeshEngine,
    Vec<solid_engine::ProjectedEdge>,
) {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(
        plate,
        Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(
        sk,
        plate,
        name,
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    (doc, plate, sk, engine, edges)
}

#[test]
fn two_converted_and_two_drawn_edges_make_a_flush_boss_through_resizing_and_reopen() {
    use solid_engine::Segment;
    use solid_model::DrawRelation;
    let (mut doc, stock, sk, mut eng, edges) = attached_box();
    let adjacent=edges.iter().filter(|e|e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[0]==40.&&b[0]==40. || a[1]==30.&&b[1]==30.)).cloned().collect::<Vec<_>>();
    let ids = doc.convert_edges(sk, &adjacent, false).unwrap();
    assert_eq!(ids.len(), 2);
    let g = doc.sketch_geometry(sk).unwrap();
    let at = |p| g.points.iter().find(|(_, v)| *v == p).unwrap().0;
    let (start, end) = ([-40., 30.], [40., -30.]);
    doc.sketch_add_path(
        sk,
        start,
        &[Segment::Line { to: [0., -6.] }, Segment::Line { to: end }],
        &[
            DrawRelation::Shared(0, at(start)),
            DrawRelation::Shared(2, at(end)),
        ],
    )
    .unwrap();
    let corner = doc
        .sketch_geometry(sk)
        .unwrap()
        .points
        .into_iter()
        .find(|(_, p)| *p == [0., -6.])
        .unwrap()
        .0;
    doc.sketch_constrain(sk, Constraint::Fix(corner)).unwrap();
    let (root, _) = doc
        .extrude_on_body(CombineMode::Union, stock, sk, 8.)
        .unwrap();
    for (w, d) in [(80., 60.), (120., 60.), (120., 90.), (60., 40.)] {
        doc.set_shape(
            stock,
            Shape::Box {
                width: w,
                height: 10.,
                depth: d,
            },
        );
        for ddoc in [&doc, &Document::from_json(&doc.to_json()).unwrap()] {
            let body = eng.build(&ddoc.tagged_solid_of(root).unwrap()).unwrap();
            let target = w * d * 10. + (w * d / 2. + 3. * w) * 8.;
            assert!(
                body.exact && (body.volume - target).abs() < 1e-4,
                "{w} x {d}: {} expected {target}, {:?}",
                body.volume,
                body.approximation_reason()
            );
        }
    }
}

#[test]
fn one_face_converts_to_one_fully_constrained_outline_and_undo_releases_every_edge() {
    let (mut doc, _, sk, _, edges) = attached_box();
    let before = doc.to_json();
    let face = edges
        .iter()
        .filter(|e| e.boundary)
        .cloned()
        .collect::<Vec<_>>();
    let ids = doc.convert_edges(sk, &face, false).unwrap();
    assert_eq!(ids.len(), 4);
    assert_eq!(doc.profile_of(sk).unwrap().outlines.len(), 1);
    assert_eq!(doc.sketch_state(sk).unwrap().freedom, 0);
    let p = doc.sketch_geometry(sk).unwrap().points[0].0;
    assert!(doc
        .sketch_move_point(sk, p, [1., 2.])
        .unwrap_err()
        .contains("follows the part"));
    let saved = doc.to_json();
    assert!(doc.undo());
    assert!(doc.profile_of(sk).unwrap().outlines.is_empty());
    assert!(!before.contains("part_curves"));
    assert!(doc.redo());
    assert_eq!(saved, doc.to_json());
    for c in ids {
        doc.release_part_edge(sk, c).unwrap();
    }
    assert!(!doc.to_json().contains("part_curves"));
    assert!(doc.sketch_state(sk).unwrap().freedom > 0);
}

#[test]
fn a_shortened_plate_rejects_a_conflicting_dimension_and_keeps_the_authored_sketch() {
    let (mut doc, stock, sk, mut eng, edges) = attached_box();
    let edge = edges
        .iter()
        .find(|e| {
            e.boundary
                && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[0]==40. && b[0]==40.)
        })
        .unwrap();
    let c = doc
        .convert_edges(sk, std::slice::from_ref(edge), true)
        .unwrap()[0];
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [20., 0.],
            radius: 3.5,
        },
    )
    .unwrap();
    let g = doc.sketch_geometry(sk).unwrap();
    let p = g.curves[1].1.center().unwrap();
    let dim = doc
        .sketch_constrain(sk, Constraint::DistanceToLine(p, c, 20.))
        .unwrap();
    doc.sketch_constrain(sk, Constraint::Fix(p)).unwrap();
    let (cut, _) = doc
        .extrude_on_body(CombineMode::Cut, stock, sk, -10.)
        .unwrap();
    let good = eng.build(&doc.tagged_solid_of(cut).unwrap()).unwrap();
    assert!(good.exact);
    doc.set_shape(
        stock,
        Shape::Box {
            width: 60.,
            height: 10.,
            depth: 60.,
        },
    );
    let before = doc.to_json();
    let reason = eng.build(&doc.tagged_solid_of(cut).unwrap()).unwrap_err();
    let label = doc.sketch_constraint_name(sk, dim).unwrap();
    assert!(reason.message.contains(&label), "{reason}, {label}");
    let q = eng.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
    assert!(q.sketch_error.is_some() && !q.sketch_edges.is_empty() && q.sketch_geometry.is_none());
    assert_eq!(before, doc.to_json());
    assert!(doc.undo());
    assert_eq!(
        good.volume,
        eng.build(&doc.tagged_solid_of(cut).unwrap())
            .unwrap()
            .volume
    );
}

#[test]
fn a_hole_driven_by_two_edges_follows_them_inward_and_outward_and_roundtrips() {
    let (mut doc, stock, sk, mut engine, edges) = attached_box();
    doc.remove(&[sk]);
    let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let entry = solid_engine::FacePick {
        point: [20., 5., -15.],
        normal: [0., 1., 0.],
    };
    let f = mesh.face_at(entry.point, entry.normal).unwrap() as usize;
    let face = mesh.face_name(f).unwrap().clone();
    let placement = solid_engine::HolePlacement::new(
        &mesh,
        solid_engine::placement_matrix([0.; 3], [0.; 3]),
        entry,
        Some(&face),
    )
    .unwrap();
    let named = [(0, 40.), (1, 30.)].map(|(axis, v)| {
        edges
            .iter()
            .find(|e| {
                e.boundary
                    && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[axis]==v&&b[axis]==v)
            })
            .unwrap()
            .name
            .clone()
    });
    let (hit, names) = placement.from_edges(&named).unwrap();
    let id = doc.hole(stock, 7., None, hit).unwrap();
    doc.set_pick_names(id, names);
    assert_eq!(doc.hole_edge_distances(id), Some([20., 15.]));
    assert!(placement
        .from_edges(&[named[0].clone(), named[0].clone()])
        .is_err());
    for (w, d) in [(140., 110.), (34., 26.)] {
        doc.set_shape(
            stock,
            Shape::Box {
                width: w,
                height: 10.,
                depth: d,
            },
        );
        for loaded in [&doc, &Document::from_json(&doc.to_json()).unwrap()] {
            let mesh = engine.build(&loaded.tagged_solid_of(id).unwrap()).unwrap();
            assert!(mesh.exact);
            assert!(mesh
                .edge_at([w / 2. - 20. + 3.5, 5., -(d / 2. - 15.)])
                .is_some());
            assert!(
                (mesh.volume - (w * d - std::f64::consts::PI * 3.5f64.powi(2)) * 10.).abs() < 1e-5
            );
        }
    }
}

#[test]
fn a_joined_bracket_wall_exposes_both_the_top_and_the_end_for_dimensions() {
    let mut d = Document::new();
    let foot = d.add(ShapeKind::Box);
    let wall = d.add(ShapeKind::Box);
    for (id, size, pos) in [(foot,[80.,6.,30.],[0.,-27.,12.]),(wall,[80.,60.,6.],[0.;3])] {
        d.set_shape(id,Shape::Box{width:size[0],height:size[1],depth:size[2]});
        d.set_position(id,pos);
    }
    let base=d.combine(CombineMode::Union,&[foot,wall]).unwrap();
    let mut engine=MeshEngine::new();
    let mesh=engine.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let i=mesh.face_at([20.,15.,3.],[0.,0.,1.]).unwrap() as usize;
    let (name,grid,plane)=mesh.sketch_support(i).unwrap();
    let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let edges=mesh.project_edges(&name,frame).unwrap();
    for (axis,value) in [(0,40.), (1,30.)] {
        assert!(edges.iter().any(|e|e.boundary&&matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[axis]==value && b[axis]==value)), "{name:?} {frame:?}: {edges:#?}");
    }
}
