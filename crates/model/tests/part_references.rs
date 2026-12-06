#[path = "support/trim_check.rs"]
mod trim_check;
#[allow(unused_imports)]
use trim_check::Checked;
#[path = "support/temp_place.rs"]
mod temp_place;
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
    doc.attach_sketch(sk, plate, name, grid, plane, (frame.position, frame.rotation))
        .unwrap();
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [20., 15.],
            radius: 3.5,
        },
    )
    .unwrap();
    let circle = doc.sketch_geometry(sk).unwrap().curves[0].1.center().unwrap();
    for (axis, side, distance) in [(0, 40., 20.), (1, 30., 15.)] {
        let edge = edges
            .iter()
            .find(|e| {
                e.boundary
                    && matches!(e.curve, Some(ProjectedCurve::Line{a,b}) if a[axis]==side && b[axis]==side)
            })
            .unwrap();
        let line = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
        doc.sketch_constrain_many(sk, &[Constraint::DistanceToLine(circle, line, distance)])
            .unwrap();
    }
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -10.).unwrap();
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
                (p[0] - (width / 2. - 20.)).abs() < 1e-5 && (p[1] - (depth / 2. - 15.)).abs() < 1e-5,
                "{p:?}"
            );
            let body = engine.build(&d.tagged_solid_of(cut).unwrap()).unwrap();
            assert!(
                body.exact
                    && (body.volume - 10. * (width * depth - std::f64::consts::PI * 3.5f64.powi(2))).abs()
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

fn attached_box() -> (Document, u64, u64, MeshEngine, Vec<solid_engine::ProjectedEdge>) {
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
    doc.attach_sketch(sk, plate, name, grid, plane, (frame.position, frame.rotation))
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
    let (root, _) = doc.extrude_on_body(CombineMode::Union, stock, sk, 8.).unwrap();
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
    let face = edges.iter().filter(|e| e.boundary).cloned().collect::<Vec<_>>();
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
        .find(|e| e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[0]==40. && b[0]==40.))
        .unwrap();
    let c = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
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
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sk, -10.).unwrap();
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
    let history = doc.build_history(cut, &mut eng, &|| false).unwrap();
    let extrude = doc.inputs_of(cut)[1].id;
    assert!(
        history
            .rows
            .get(&sk)
            .and_then(|r| r.reason())
            .is_some_and(|r| r.contains(&label)),
        "the failing sketch must own the history diagnostic"
    );
    assert_eq!(history.rows[&extrude].waiting_for, Some(sk));
    assert_eq!(history.rows[&cut].waiting_for, Some(sk));
    assert_eq!(history.rows[&cut].mesh.as_ref().unwrap().volume, 60. * 10. * 60.);
    let mut with_later_hole = Document::from_json(&doc.to_json()).unwrap();
    let hole = with_later_hole
        .hole(
            cut,
            2.,
            None,
            solid_engine::FacePick {
                point: [-10., 5., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let later = with_later_hole.build_history(hole, &mut eng, &|| false).unwrap();
    assert!(later.rows[&hole].reason().is_none());
    assert!(
        (later.rows[&hole].mesh.as_ref().unwrap().volume - (36000. - 10. * std::f64::consts::PI)).abs()
            < 1e-6
    );
    assert!(doc.undo());
    assert_eq!(
        good.volume,
        eng.build(&doc.tagged_solid_of(cut).unwrap()).unwrap().volume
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
                e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[axis]==v&&b[axis]==v)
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
            assert!(mesh.edge_at([w / 2. - 20. + 3.5, 5., -(d / 2. - 15.)]).is_some());
            assert!((mesh.volume - (w * d - std::f64::consts::PI * 3.5f64.powi(2)) * 10.).abs() < 1e-5);
        }
    }
    // The seat and the three placement names are independent file payloads.
    assert!(doc.to_json().contains("\"version\": 23"));
    let (spec, diameter) = solid_model::HoleSpec::preset(solid_model::HoleKind::Counterbore,
        solid_model::Metric::named("M6").unwrap());
    assert!(doc.set_hole_spec(id, spec, diameter, None));
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 25"));
    let mut doc = Document::from_json(&bytes).unwrap();
    assert_eq!(doc.hole_edge_distances(id), Some([20., 15.]));
    doc.set_shape(stock,Shape::Box{width:100.,height:10.,depth:70.});
    let mesh = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
    let expected = 70000. - std::f64::consts::PI*(3.3_f64.powi(2)*10.+(5.5_f64.powi(2)-3.3_f64.powi(2))*6.8);
    assert!(mesh.exact && (mesh.volume-expected).abs()<0.0005);
    assert!(mesh.edge_at([30.+5.5,5.,-20.]).is_some());
}

#[test]
fn a_joined_bracket_wall_exposes_both_the_top_and_the_end_for_dimensions() {
    let mut d = Document::new();
    let foot = d.add(ShapeKind::Box);
    let wall = d.add(ShapeKind::Box);
    for (id, size, pos) in [
        (foot, [80., 6., 30.], [0., -27., 12.]),
        (wall, [80., 60., 6.], [0.; 3]),
    ] {
        d.set_shape(
            id,
            Shape::Box {
                width: size[0],
                height: size[1],
                depth: size[2],
            },
        );
        d.set_position(id, pos);
    }
    let base = d.combine(CombineMode::Union, &[foot, wall]).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let i = mesh.face_at([20., 15., 3.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(i).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    for (axis, value) in [(0, 40.), (1, 30.)] {
        assert!(
            edges.iter().any(|e| e.boundary
                && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[axis]==value && b[axis]==value)),
            "{name:?} {frame:?}: {edges:#?}"
        );
    }
}

fn sketch_data(doc: &Document, id: u64) -> &solid_model::Sketch {
    let solid_model::Kind::Sketch(s) = &doc.item(id).unwrap().kind else {
        panic!("expected a sketch")
    };
    s
}

#[test]
fn releasing_one_of_two_snaps_leaves_the_other_point_on_the_shortened_edge() {
    let (mut doc, stock, sketch, mut engine, edges) = attached_box();
    let source = edges
        .iter()
        .find(|e| {
            e.boundary
                && matches!(e.curve,
        Some(ProjectedCurve::Line{a,b}) if a[1]==30. && b[1]==30.)
        })
        .unwrap();
    let line = doc
        .convert_edges(sketch, std::slice::from_ref(source), true)
        .unwrap()[0];
    let mut snaps = Vec::new();
    for x in [-36., 32.] {
        let k = doc
            .try_sketch_add(
                sketch,
                Outline::Circle {
                    center: [x, 30.],
                    radius: 2.,
                },
            )
            .unwrap();
        let s = sketch_data(&doc, sketch);
        let circle = s.outlines.iter().find(|r| r.0 == k).unwrap().1[0];
        let p = s
            .curves
            .iter()
            .find(|r| r.0 == circle)
            .unwrap()
            .1
            .center()
            .unwrap();
        let label = doc
            .sketch_constrain(sketch, Constraint::PointOn(p, line))
            .unwrap();
        assert_eq!(
            sketch_data(&doc, sketch).part_links(Some(p), None),
            [(line, Some(label))]
        );
        snaps.push((p, label));
    }
    doc.release_part_links(sketch, line, &[snaps[0].1]).unwrap();
    doc.set_shape(
        stock,
        Shape::Box {
            width: 40.,
            height: 10.,
            depth: 40.,
        },
    );
    let mesh = engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap();
    let g = mesh.sketch_geometry.as_ref().unwrap();
    for (p, at) in [(snaps[0].0, [-36., 30.]), (snaps[1].0, [20., 20.])] {
        let xy = g.points.iter().find(|r| r.0 == p).unwrap().1;
        assert!((xy[0] - at[0]).hypot(xy[1] - at[1]) < 1e-5, "{xy:?} {at:?}");
    }
    doc.edit_on_part(sketch, Some(g), |d| {
        d.release_part_links(sketch, line, &[snaps[1].1])
    })
    .unwrap();
    assert!(!doc.to_json().contains("part_curves"));
    assert!(doc.undo());
    assert_eq!(sketch_data(&doc, sketch).part_curves.len(), 1);
}

#[test]
fn a_converted_rectangle_can_be_deleted_but_cannot_be_resized_or_trimmed_in_the_sketch() {
    let (mut doc, _, sk, _, edges) = attached_box();
    let all: Vec<_> = edges.into_iter().filter(|e| e.boundary).collect();
    let ids = doc.convert_edges(sk, &all, false).unwrap();
    let s = sketch_data(&doc, sk);
    let outline = s.outlines[0].0;
    let corner = s.points[0].0;
    let before = doc.to_json();
    assert!(doc
        .try_sketch_set(
            sk,
            outline,
            Outline::Rect {
                center: [0., 0.],
                size: [44., 33.]
            }
        )
        .is_err());
    assert!(doc.sketch_fillet_corners(sk, &[corner], 1.).is_err());
    let why = doc.trim_checked(sk, ids[0], [0., 0.]).unwrap_err();
    assert!(why.contains("Release Reference"), "{why}");
    assert_eq!(doc.to_json(), before);
    doc.sketch_remove_curve(sk, ids[0]).unwrap();
    assert_eq!(
        Document::from_json(&doc.to_json()).unwrap().item(sk),
        doc.item(sk)
    );
}

#[test]
fn a_missing_edge_can_be_replaced_and_an_impossible_repick_is_atomic() {
    let (mut doc, stock, sk, mut eng, edges) = attached_box();
    let near = edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[0]==40. && b[0]==40.))
        .unwrap();
    let far = edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[0]==-40. && b[0]==-40.))
        .unwrap();
    let line = doc.convert_edges(sk, std::slice::from_ref(near), true).unwrap()[0];
    let outline = doc
        .try_sketch_add(
            sk,
            Outline::Circle {
                center: [12., 3.],
                radius: 3.,
            },
        )
        .unwrap();
    let s = sketch_data(&doc, sk);
    let id = s.outlines.iter().find(|r| r.0 == outline).unwrap().1[0];
    let p = s.curves.iter().find(|r| r.0 == id).unwrap().1.center().unwrap();
    doc.sketch_constrain_many(
        sk,
        &[Constraint::DistanceToLine(p, line, 28.), Constraint::Fix(p)],
    )
    .unwrap();
    let before = doc.to_json();
    assert!(doc
        .replace_part_edge(sk, line, &[], far, None, &edges)
        .unwrap_err()
        .contains("conflict"));
    assert_eq!(doc.to_json(), before);
    let mut names = doc.item(sk).unwrap().pick_names.clone();
    names[1] = None;
    doc.set_pick_names(sk, names);
    let query = eng.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
    assert!(query
        .sketch_error
        .as_ref()
        .unwrap()
        .message
        .contains("saved support edge"));
    assert!(!query.sketch_edges.is_empty());
    doc.replace_part_edge(sk, line, &[], near, None, &query.sketch_edges)
        .unwrap();
    assert_eq!(doc.to_json(), before);
    assert!(eng.build(&doc.tagged_solid_of(stock).unwrap()).unwrap().exact);
}

#[test]
fn duplicate_keeps_a_projected_outline_on_its_own_rotated_stock_and_refuses_a_cycle() {
    let (mut d, stock, sk, mut engine, edges) = attached_box();
    d.convert_edges(
        sk,
        &edges.into_iter().filter(|e| e.boundary).collect::<Vec<_>>(),
        false,
    )
    .unwrap();
    let (joined, _) = d.extrude_on_body(CombineMode::Union, stock, sk, 7.).unwrap();
    assert!(d
        .check_sketch_support(sk, joined)
        .unwrap_err()
        .contains("depends"));
    let copy = d.duplicate(&[joined])[0];
    let copy_stock = d.inputs_of(copy)[0].id;
    let extrude = d.inputs_of(copy)[1].id;
    let copy_sk = d.inputs_of(extrude)[0].id;
    assert_eq!(d.sketch_attachment(copy_sk).unwrap().target, copy_stock);
    d.set_shape(
        copy_stock,
        Shape::Box {
            width: 100.,
            height: 8.,
            depth: 70.,
        },
    );
    d.set_rotation(copy, [21., 39., -17.]);
    let opened = Document::from_json(&d.to_json()).unwrap();
    for (id, expected) in [(copy, 100. * 70. * 15.), (joined, 80. * 60. * 17.)] {
        let mesh = engine.build(&opened.tagged_solid_of(id).unwrap()).unwrap();
        assert!(
            mesh.exact && (mesh.volume - expected).abs() < 1e-4,
            "{}",
            mesh.volume
        );
    }
}

#[test]
fn a_named_linear_dimension_to_a_support_edge_keeps_both_ends_of_the_other_line_parallel() {
    use solid_model::{LooseCurve, SketchPoint};
    let (mut d, stock, sk, mut engine, edges) = attached_box();
    let edge = edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[1]==30.&&b[1]==30.))
        .unwrap();
    let source = d.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    let drawn = d
        .sketch_add_curve(
            sk,
            LooseCurve::Line {
                a: SketchPoint::At([-10., 15.]),
                b: SketchPoint::At([12., 15.]),
            },
        )
        .unwrap();
    let g = d.sketch_geometry(sk).unwrap();
    let (a, b) = g.curves.iter().find(|r| r.0 == drawn).unwrap().1.ends().unwrap();
    d.sketch_constrain_many(
        sk,
        &[
            Constraint::DistanceToLine(a, source, 15.),
            Constraint::Parallel(drawn, source),
        ],
    )
    .unwrap();
    for depth in [80., 26.] {
        d.set_shape(
            stock,
            Shape::Box {
                width: 80.,
                height: 10.,
                depth,
            },
        );
        let mesh = engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();
        let g = mesh.sketch_geometry.as_ref().unwrap();
        for point in [a, b] {
            let xy = g.points.iter().find(|r| r.0 == point).unwrap().1;
            assert!((xy[1] - (depth / 2. - 15.)).abs() < 1e-5, "{xy:?}");
        }
    }
    let sketch = sketch_data(&d, sk);
    let links = sketch.curve_part_links(drawn);
    assert_eq!(links.len(), 2);
    let labels = links.into_iter().map(|(_, id)| id.unwrap()).collect::<Vec<_>>();
    d.release_part_links(sk, source, &labels).unwrap();
    assert!(sketch_data(&d, sk).part_curves.is_empty());
    assert!(d.sketch_geometry(sk).unwrap().constraints.is_empty());
    assert!(d.undo());
    assert_eq!(sketch_data(&d, sk).curve_part_links(drawn).len(), 2);
}

#[test]
fn converting_a_whole_face_closes_the_outline_when_an_edge_already_drives_a_dimension() {
    let (mut doc, _, sk, mut engine, edges) = attached_box();
    let border = edges.into_iter().filter(|e| e.boundary).collect::<Vec<_>>();
    let auxiliary = doc.convert_edges(sk, &border[2..3], true).unwrap()[0];
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [10., 10.],
            radius: 2.,
        },
    )
    .unwrap();
    let g = doc.sketch_geometry(sk).unwrap();
    let center = g.curves.iter().find_map(|(_, c)| c.center()).unwrap();
    let line = border[2].curve.unwrap();
    let foot = line.nearest([10., 10.]);
    doc.sketch_constrain_many(
        sk,
        &[Constraint::DistanceToLine(
            center,
            auxiliary,
            (foot[0] - 10.).hypot(foot[1] - 10.),
        )],
    )
    .unwrap();
    doc.convert_edges(sk, &border, false).unwrap();
    let p = doc.profile_of(sk).unwrap();
    assert_eq!(p.outlines.len(), 2, "one rectangle and one circle");
    let query = engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
    assert!(query.sketch_error.is_none());
}

#[test]
fn a_plane_keeps_its_own_file_version_and_only_a_part_reference_promotes_the_document() {
    let (mut doc, _, sk, _, edges) = attached_box();
    let version = |doc: &Document| -> u64 {
        doc.to_json()
            .lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix("\"version\": ")?
                    .trim_end_matches(',')
                    .parse()
                    .ok()
            })
            .unwrap()
    };
    assert_eq!(version(&doc), 16);
    doc.add_reference_plane(
        solid_model::ReferencePlane {
            support: solid_model::PlaneSupport::Base(solid_engine::Plane::Xy),
            offset: 7.,
        },
        vec![],
    )
    .unwrap();
    assert_eq!(version(&doc), 19);
    let edge = edges.iter().find(|e| e.boundary).unwrap();
    let line = doc.convert_edges(sk, std::slice::from_ref(edge), false).unwrap()[0];
    assert!(version(&doc) > 21);
    let saved = doc.to_json();
    let mut loaded = Document::from_json(&saved).unwrap();
    assert_eq!(loaded.to_json(), saved);
    loaded.release_part_edge(sk, line).unwrap();
    assert_eq!(version(&loaded), 19);
    loaded.try_sketch_add(sk, Outline::Circle { center: [2., 3.], radius: 4. }).unwrap();
    let circle = sketch_data(&loaded, sk).curves.last().unwrap().0;
    loaded.sketch_constrain(sk, Constraint::Diameter(circle, 8.)).unwrap();
    assert_eq!(version(&loaded), 21);
    let line = loaded.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    assert!(version(&loaded) > 21);
    let mut both = Document::from_json(&loaded.to_json()).unwrap();
    both.release_part_edge(sk, line).unwrap();
    assert_eq!(version(&both), 21);

}

#[test]
fn editing_only_the_sketch_keeps_its_stock_but_an_edit_to_the_stock_or_undo_invalidates_it() {
    let (mut doc, plate, sk, _, _) = attached_box();
    let rev = doc.revision();
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [0., 0.],
            radius: 2.,
        },
    )
    .unwrap();
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [10., 0.],
            radius: 2.,
        },
    )
    .unwrap();
    assert!(doc.only_item_edited_since(sk, rev));
    // History may publish a recovered support within the same document revision.
    // Keeping the face grid cannot make edges of an omitted feature current.
    let a = doc.drawing_plane_in_history(sk, &Default::default()).unwrap();
    let b = doc.drawing_plane_in_history(sk, &[plate].into_iter().collect()).unwrap();
    let (solid_engine::Solid::OnFace(a), solid_engine::Solid::OnFace(b)) = (a, b) else {
        panic!("expected two face queries");
    };
    assert!(!a.same_support_grid(&b), "a change in omitted stock invalidates the edge catalogue");
    doc.set_shape(
        plate,
        Shape::Box {
            width: 70.,
            height: 10.,
            depth: 50.,
        },
    );
    assert!(!doc.only_item_edited_since(sk, rev));
    doc.undo();
    assert!(!doc.only_item_edited_since(sk, rev));
}

#[test]
fn a_through_cut_on_a_referenced_sketch_preserves_both_file_features_and_releases_back_to_the_extrusion_format() {
    let (mut doc, plate, sketch, mut engine, edges) = attached_box();
    doc.try_sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
    let edge = edges.iter().find(|e| e.boundary).unwrap();
    let guide = doc.convert_edges(sketch, std::slice::from_ref(edge), true).unwrap()[0];
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, plate, sketch, -2.).unwrap();
    doc.set_extrusion_end(cut, solid_model::ExtrusionEnd::ThroughAll, None).unwrap();
    doc.set_shape(plate, Shape::Box { width: 80., height: 30., depth: 60. });
    let saved = doc.to_json();
    assert!(saved.contains(r#""version": 23"#));
    let mut opened = Document::from_json(&saved).unwrap();
    assert_eq!(opened.to_json(), saved);
    for d in [&doc, &opened] {
        let mesh = engine.build(&d.tagged_solid_of(cut).unwrap()).unwrap();
        assert!(mesh.exact);
        assert!((mesh.volume - 30. * (4800. - 9. * std::f64::consts::PI)).abs() < 1e-5);
    }
    opened.release_part_edge(sketch, guide).unwrap();
    let released = opened.to_json();
    assert!(released.contains(r#""version": 22"#));
    assert_eq!(Document::from_json(&released).unwrap().to_json(), released);
}

#[test]
fn a_missing_support_keeps_its_id_when_its_sketch_is_extruded_and_saved() {
    for converted in [false, true] {
        let (mut doc, stock, sketch, _, edges) = attached_box();
        if converted {
            let edge = edges.iter().find(|edge| edge.boundary).unwrap();
            doc.convert_edges(sketch, std::slice::from_ref(edge), true).unwrap();
        }
        doc.sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        doc.set_separate_body(sketch, true);
        let text = doc.to_json().replace(&format!(r#""body":{stock},"#), r#""body":3,"#);
        let place = crate::temp_place::TempPlace::new(&format!("missing-support-{converted}")); let path = place.join(format!("missing-support-{converted}.solid"));
        std::fs::write(&path, text).unwrap();
        let mut opened = Document::open(&path).unwrap();
        assert_eq!(opened.sketch_stock(sketch), Some((3, true)));
        let body = opened.extrude(sketch, 4.).unwrap();
        opened.save(&path).unwrap();
        let reopened = Document::open(&path).unwrap();
        assert_ne!(body, 3);
        assert_eq!(reopened.to_json(), opened.to_json());
        assert!(reopened.item(3).is_none());
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn a_converted_edge_reserves_its_missing_generator_even_when_its_stock_exists() {
    let (mut doc, _, sketch, _, edges) = attached_box();
    let edge = edges.iter().find(|edge| edge.boundary).unwrap();
    doc.convert_edges(sketch, std::slice::from_ref(edge), true).unwrap();
    let mut names = doc.item(sketch).unwrap().pick_names.clone();
    names[1].as_mut().unwrap().faces[0].item = 3;
    doc.set_pick_names(sketch, names);
    let text = doc.to_json();
    let mut opened = Document::from_json(&text).unwrap();
    assert!(opened.item(sketch).unwrap().pick_names[1].as_ref().unwrap().faces.iter().any(|f| f.item == 3));
    assert_ne!(opened.add(ShapeKind::Box), 3);
}

#[test]
fn use_pick_preserves_separate_body_edges_points_and_dimensions() {
    use solid_model::{PlaneSupport, ReferencePlane};
    for from_plane in [true, false] {
        for separate in [true, false] {
            let (mut doc, stock, direct, mut engine, edges) = attached_box();
            let name = doc.item(direct).unwrap().pick_names[0].clone().unwrap();
            let grid = doc.sketch_attachment(direct).unwrap().grid;
            let plane = doc.sketch_plane_query(direct).unwrap();
            let frame = engine.build(&plane).unwrap().sketch_frame.unwrap();
            let sk = if from_plane {
                let support = solid_model::PlaneFace { target: stock, grid, plane: frame.plane };
                let datum = doc.add_reference_plane(ReferencePlane {
                    support: PlaneSupport::Face(support), offset: 3.,
                }, vec![name.clone()]).unwrap();
                doc.add_sketch_on_plane(datum).unwrap()
            } else { direct };
            doc.sketch_add(sk, Outline::Circle { center: [20., 10.], radius: 2. }).unwrap();
            if !from_plane {
                let edge = edges.iter().find(|e| e.boundary && matches!(e.curve,
                    Some(ProjectedCurve::Line { a, b }) if a[0] == 40. && b[0] == 40.)).unwrap();
                let reference = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
                let point = doc.sketch_geometry(sk).unwrap().curves[0].1.center().unwrap();
                doc.sketch_constrain(sk, Constraint::DistanceToLine(point, reference, 20.)).unwrap();
            }
            doc.set_separate_body(sk, separate);
            let geometry = doc.sketch_geometry(sk).unwrap();
            let refs = doc.item(sk).unwrap().pick_names.iter().skip(1).cloned().collect::<Vec<_>>();
            doc.attach_sketch(sk, stock, name, grid, frame.plane, (frame.position, frame.rotation)).unwrap();
            assert_eq!(doc.sketch_stock(sk), Some((stock, separate)));
            assert!(doc.item(sk).unwrap().plane_link.is_none());
            assert_eq!(doc.sketch_geometry(sk).unwrap(), geometry);
            assert_eq!(&doc.item(sk).unwrap().pick_names[1..], refs);
            assert_eq!(doc.extrusion_inputs(CombineMode::Union, &[sk], None).unwrap(), (!separate).then_some((sk, stock)));
        }
    }
}

#[test]
fn a_corner_snap_and_edge_dimension_follow_their_own_support_across_copy_and_removal() {
    let (mut doc, stock, sk, mut engine, edges) = attached_box();
    let edge = edges.iter().find(|e| e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Line { a, b }) if a[0] == 40. && b[0] == 40.)).unwrap();
    let corner = edge.corner(true).unwrap();
    let corner_curve = doc.convert_edges(sk, &[corner], true).unwrap()[0];
    let endpoint = sketch_data(&doc, sk).part_curves.iter().find(|r| r.0 == corner_curve).unwrap().1.unwrap();
    let at = sketch_data(&doc, sk).points.iter().find(|p| p.0 == endpoint).unwrap().1;
    let line = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    for (center, on_corner) in [(at, true), ([20., 0.], false)] {
        let outline = doc.try_sketch_add(sk, Outline::Circle { center, radius: 2. }).unwrap();
        let s = sketch_data(&doc, sk);
        let curve = s.outlines.iter().find(|r| r.0 == outline).unwrap().1[0];
        let point = s.curves.iter().find(|r| r.0 == curve).unwrap().1.center().unwrap();
        doc.sketch_constrain(sk, if on_corner { Constraint::Coincident(point, endpoint) }
            else { Constraint::DistanceToLine(point, line, 20.) }).unwrap();
    }
    // A hand-edited file has both a missing stock and a missing generator
    // named only at the snapped endpoint. Neither id is free for the extrusion.
    let mut broken = Document::from_json(&doc.to_json()).unwrap();
    let mut names = broken.item(sk).unwrap().pick_names.clone();
    names[1].as_mut().unwrap().ends[0][0].item = 4;
    broken.set_pick_names(sk, names);
    let text = broken.to_json()
        .replace(r#""next_id": 5"#, r#""next_id": 3"#)
        .replace(&format!(r#""body":{stock},"#), r#""body":3,"#);
    let mut opened = Document::from_json(&text).unwrap();
    assert_eq!(opened.sketch_stock(sk).unwrap().0, 3);
    opened.set_separate_body(sk, true);
    let extrusion = opened.extrude(sk, 4.).unwrap();
    assert!(extrusion > 4);
    let saved = opened.to_json();
    let reopened = Document::from_json(&saved).unwrap();
    assert_eq!(reopened.to_json(), saved);
    assert_eq!(reopened.sketch_geometry(sk), doc.sketch_geometry(sk));
    assert_eq!(reopened.item(sk).unwrap().pick_names[1].as_ref().unwrap().ends[0][0].item, 4);

    let hole = doc.hole(stock, 3., Some(2.), solid_engine::FacePick {
        point: [0.,5.,0.], normal: [0.,1.,0.],
    }).unwrap();
    let name = doc.item(sk).unwrap().pick_names[0].clone().unwrap();
    let grid = doc.sketch_attachment(sk).unwrap().grid;
    let plane = sketch_data(&doc,sk).plane;
    doc.set_separate_body(sk, true);
    doc.attach_sketch(sk, hole, name, grid, plane, ([0.,5.,0.], [0.;3])).unwrap();
    let boss = doc.extrude(sk, 4.).unwrap();
    let world_center = |doc: &Document, engine: &mut MeshEngine, id| {
        let mesh = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
        let position = doc.item(id).unwrap().position;
        std::array::from_fn::<_,3,_>(|i| mesh.centre[i] + position[i])
    };
    let original = world_center(&doc, &mut engine, boss);
    let copies = doc.duplicate(&[boss, hole]);
    let copied_sketch = doc.inputs_of(copies[0])[0].id;
    let copied_stock = doc.inputs_of(copies[1])[0].id;
    assert_eq!(doc.sketch_stock(copied_sketch), Some((copies[1], true)));
    assert!(doc.release(copies[1]));
    assert_eq!(doc.sketch_stock(copied_sketch), Some((copied_stock, true)));
    let opened = Document::from_json(&doc.to_json()).unwrap();
    let copy = world_center(&opened, &mut engine, copies[0]);
    for i in 0..3 {
        assert!((copy[i] - original[i] - [20.,0.,20.][i]).abs() < 1e-6, "{original:?} -> {copy:?}");
    }
}

#[path = "part_references/tools.rs"]
mod tools;

#[path = "part_references/inspection.rs"]
mod inspection;

#[path = "part_references/history.rs"]
mod history;

#[path = "part_references/edit_file.rs"]
mod edit_file;

#[test]
fn an_old_length_on_a_support_line_measures_the_new_size_without_constraining_it() {
    let (mut doc, stock, sk, mut engine, edges) = attached_box();
    let edge = edges.iter().find(|e| e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Line { a,b }) if a[1]==30. && b[1]==30.)).unwrap();
    let line = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    let label = doc.sketch_constrain(sk, solid_engine::Constraint::Length(line, 80.)).unwrap();
    let mut reopened = Document::from_json(&doc.to_json()).unwrap();
    reopened.set_shape(stock, Shape::Box {width:120., height:10., depth:60.});
    let measured = engine.build(&reopened.sketch_plane_query(sk).unwrap()).unwrap();
    assert!(measured.sketch_error.is_none(), "{:?}", measured.sketch_error);
    let geometry = measured.sketch_geometry.as_ref().unwrap();
    assert!(geometry.constraints.contains(&(label, solid_engine::Constraint::Length(line,120.))));
    assert!(reopened.sketch_set_dimension(sk,label,100.).is_err());
}

#[test]
fn a_dimensioned_slot_and_its_mirror_follow_both_ends_of_a_resized_bracket() {
    let mut doc = Document::from_json(include_str!("fixtures/bracket-slots.solid")).unwrap();
    let mut engine = MeshEngine::new();
    for width in [80.,84.,90.,100.,120.,60.] {
        doc.set_extrusion_depth(2,width).unwrap();
        let query = engine.build(&doc.sketch_plane_query(9).unwrap()).unwrap();
        assert!(query.sketch_error.is_none(), "{width}: {:?}",query.sketch_error);
        let g = query.sketch_geometry.as_ref().unwrap();
        let at = |id| g.points.iter().find(|r|r.0==id).unwrap().1;
        let y = width/2.-20.;
        for (id, expected) in [(6,[23.,y]),(5,[43.,y]),(18,[23.,-y]),(17,[43.,-y])] {
            let [x,v] = at(id);
            assert!((x-expected[0]).hypot(v-expected[1]) < 1e-5,"{id} at {x}, {v}");
        }
    }
}

#[test]
fn distances_and_an_angle_between_part_edges_alone_measure_the_part_and_never_drive_it() {
    // N-075, one step beside a Length on one edge: a distance between two part edges,
    // between two part corners and an angle between two part edges are references too.
    let (mut doc, stock, sk, mut engine, edges) = attached_box();
    let line = |test: &dyn Fn([f64; 2], [f64; 2]) -> bool| edges.iter().find(|e| e.boundary
        && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if test(a, b))).unwrap().clone();
    let picked = [line(&|a, b| a[1] == 30. && b[1] == 30.), line(&|a, b| a[1] == -30. && b[1] == -30.),
        line(&|a, b| a[0] == 40. && b[0] == 40.)];
    let ids = doc.convert_edges(sk, &picked, true).unwrap();
    let (top, bottom, right) = (ids[0], ids[1], ids[2]);
    let Some(solid_engine::Curve::Line { a, b }) = doc.sketch_geometry(sk).unwrap().curves.iter()
        .find(|r| r.0 == top).map(|r| r.1) else { panic!() };
    let before = doc.revision();
    assert!(doc.sketch_constrain(sk, Constraint::Parallel(top, bottom)).unwrap_err().contains("redundant"));
    assert_eq!(doc.revision(), before);
    let labels = doc.sketch_constrain_many(sk, &[
        Constraint::DistanceToLine(a, bottom, 60.),
        Constraint::Distance(a, b, 80.),
        Constraint::Angle(top, right, 90.),
    ]).unwrap();
    let solid_model::Kind::Sketch(sketch) = &doc.item(sk).unwrap().kind else { panic!() };
    for (k, c) in &sketch.constraints {
        if labels.contains(k) && c.dimension_value().is_some() {
            assert!(sketch.is_reference_dimension(*c), "{c:?}");
        }
    }
    let mut reopened = Document::from_json(&doc.to_json()).unwrap();
    reopened.set_shape(stock, Shape::Box { width: 120., height: 10., depth: 90. });
    let built = engine.build(&reopened.sketch_plane_query(sk).unwrap()).unwrap();
    assert!(built.sketch_error.is_none(), "{:?}", built.sketch_error);
    let g = built.sketch_geometry.as_ref().unwrap();
    let value = |k| g.constraints.iter().find(|r| r.0 == k).and_then(|r| r.1.dimension_value()).unwrap();
    assert!((value(labels[0]) - 90.).abs() < 1e-6, "{}", value(labels[0]));
    assert!((value(labels[1]) - 120.).abs() < 1e-6, "{}", value(labels[1]));
    let angle = value(labels[2]);
    assert!((angle - 90.).abs() < 1e-6 || (angle - 270.).abs() < 1e-6, "{angle}");
    for k in labels {
        assert!(reopened.sketch_set_dimension(sk, k, 50.).is_err());
    }
}

#[test]
fn a_sketch_that_cannot_follow_a_resized_part_names_its_dimension_not_a_tolerance() {
    use solid_engine::Segment;
    use solid_model::DrawRelation;
    let (mut doc, stock, sk, mut engine, edges) = attached_box();
    let sides: Vec<_> = edges.iter().filter(|e| e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Line { a, b }) if a[0].abs() == 40. && a[0] == b[0])).cloned().collect();
    let part = doc.convert_edges(sk, &sides, true).unwrap();
    let left = |i: usize| sides[i].curve.map(|c| matches!(c, ProjectedCurve::Line { a, .. } if a[0] < 0.)).unwrap();
    let (l, r) = if left(0) { (part[0], part[1]) } else { (part[1], part[0]) };
    let line = doc.sketch_add_path(sk, [-40., 0.], &[Segment::Line { to: [40., 12.] }],
        &[DrawRelation::PointOn(0, l), DrawRelation::PointOn(1, r)]).unwrap()[0];
    doc.sketch_constrain(sk, Constraint::Length(line, 80_f64.hypot(12.))).unwrap();
    doc.set_shape(stock, Shape::Box { width: 120., height: 10., depth: 60. });
    let built = engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
    let message = built.sketch_error.as_ref().expect("a drawn line shorter than 120 mm cannot span the new width").message.clone();
    assert!(message.contains("Length 1"), "{message}");
    assert!(!message.contains("tolerance"), "{message}");
}

#[test]
fn rebuilding_a_named_support_does_not_reseed_a_distance_within_tolerance() {
    let (mut doc, stock, sketch, mut engine, edges) = attached_box();
    let right = edges.iter().find(|e| {
        e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if a[0] == 40. && b[0] == 40.)
    }).unwrap();
    let edge = doc.convert_edges(sketch, std::slice::from_ref(right), true).unwrap()[0];
    let point = doc.sketch_add_point(sketch, [20. + 0.00000008, 15.], &[]).unwrap();
    doc.sketch_constrain(sketch, Constraint::DistanceToLine(point, edge, 20. - 0.00000008)).unwrap();
    let before = doc.sketch_geometry(sketch).unwrap();

    let evaluate = |doc: &Document, engine: &mut MeshEngine| {
        let result = engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap();
        result.sketch_geometry.as_ref().expect("resolved support").as_ref().clone()
    };
    assert_eq!(evaluate(&doc, &mut engine), before);
    for width in [80. + 0.0000001, 90.] {
        doc.set_shape(stock, Shape::Box { width, height: 10., depth: 60. });
        let evaluated = evaluate(&doc, &mut engine);
        if width < 81. {
            assert_eq!(evaluated, before);
        } else {
            let at = evaluated.points.iter().find(|(id, _)| *id == point).unwrap().1;
            assert!((at[0] - 25.).abs() < 1e-6);
            assert_eq!(at[1], 15.);
        }
        assert_eq!(doc.sketch_geometry(sketch).unwrap(), before);
    }
}
