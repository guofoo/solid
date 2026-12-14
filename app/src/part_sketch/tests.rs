use super::*;
use crate::sketch_tools::{Drawing, Placement};
use solid_engine::{Engine, MeshEngine};

#[test]
fn a_projected_edge_snap_keeps_grid_positions_already_on_that_edge() {
    let mut doc = Document::new();
    let stock = doc.add(solid_model::ShapeKind::Box);
    doc.set_shape(
        stock,
        solid_model::Shape::Box {
            width: 20.,
            height: 10.,
            depth: 10.,
        },
    );
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let frame = solid_engine::SketchFrame {
        plane: solid_engine::Plane::Xy,
        position: [0.; 3],
        rotation: [0.; 3],
    };
    let support = Support {
        edges: Arc::new(mesh.project_part_edges(stock, frame).unwrap()),
        ..Default::default()
    };
    // The part's edges are ranked by the document with the sketch's curves (N-101): on an edge
    // a point goes where the grid puts it across the edge, and a corner on it wins.
    let (_, edges) = support.part_edges();
    let at = |pointer, grid| Document::place_on_edges(&edges, pointer, grid, 0.2).unwrap().at;
    assert_eq!(at([3.11, 5.04], [3., 5.]), [3., 5.]);
    assert_eq!(at([3.11, 5.04], [3., 4.]), [3., 5.]);
    let corner = support.snap([9.96, 5.04], 0.2).unwrap();
    assert_eq!(at([9.96, 5.04], [9., 5.]), corner.at);
}

#[test]
fn an_inferred_horizontal_line_keeps_both_part_snaps_and_alt_keeps_the_next_end_free() {
    let mut doc = Document::new();
    let stock = doc.add(solid_model::ShapeKind::Box);
    doc.set_shape(
        stock,
        solid_model::Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    let mut engine = MeshEngine::new();
    let input = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = input.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = input.sketch_support(face).unwrap();
    let frame = input.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let support = Support {
        edges: Arc::new(input.project_edges(&name, frame).unwrap()),
        ..Default::default()
    };
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation))
        .unwrap();
    let mut drawing = Drawing::default();
    drawing.choose(SketchTool::Centreline);
    for (i, p) in [[-40., 30.], [40., 27.5]].into_iter().enumerate() {
        let effect = drawing.place_on_part(support.snap(p, 0.5).unwrap(), 0.5, Placement::default());
        if i == 1 {
            let msg = drawing.commit(&mut doc, sk, effect);
            assert!(msg.contains("Snapped"), "{msg}");
        }
    }
    let g = doc.sketch_geometry(sk).unwrap();
    assert!(g
        .constraints
        .iter()
        .any(|r| matches!(r.1, Constraint::PointOn(..))));
    assert!(g
        .constraints
        .iter()
        .any(|r| matches!(r.1, Constraint::Coincident(..))));
    let names = doc.item(sk).unwrap().pick_names.clone();
    drawing.choose(SketchTool::Centreline);
    let free = Placement {
        free: true,
        point: None,
    };
    drawing.place([0., 0.], 0.5, free);
    let effect = drawing.place([40., 10.], 0.5, free);
    drawing.commit(&mut doc, sk, effect);
    assert_eq!(doc.item(sk).unwrap().pick_names, names);
    assert_eq!(doc.sketch_geometry(sk).unwrap().constraints, g.constraints);
}
#[test]
fn rounding_the_other_end_keeps_a_snapped_corner_and_rounding_its_own_end_reports_it_gone() {
    use solid_engine::{NodeTag, Solid};
    let mut doc = Document::new();
    let stock = doc.add(solid_model::ShapeKind::Box);
    doc.set_shape(
        stock,
        solid_model::Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    let mut engine = MeshEngine::new();
    let base = doc.tagged_solid_of(stock).unwrap();
    let mesh = engine.build(&base).unwrap();
    let face = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let support = Support {
        edges: Arc::new(mesh.project_edges(&name, frame).unwrap()),
        ..Default::default()
    };
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(
        sk,
        stock,
        name.clone(),
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    let mut draw = Drawing::default();
    draw.choose(SketchTool::Centreline);
    let corner = [40., 30.];
    let snap = support.snap(corner, 0.5).unwrap();
    let ends = snap.edge.curve.unwrap().ends().unwrap();
    let opposite = *ends.iter().find(|p| **p != corner).unwrap();
    draw.place_on_part(snap, 0.5, Placement::default());
    let effect = draw.place(
        [10., 12.],
        0.5,
        Placement {
            free: true,
            point: None,
        },
    );
    assert!(draw.commit(&mut doc, sk, effect).contains("Snapped"));
    for open in [&doc, &Document::from_json(&doc.to_json()).unwrap()] {
        let Solid::OnFace(query) = open.sketch_plane_query(sk).unwrap() else {
            panic!("face query")
        };
        let recipe = query.references.unwrap();
        for (at, removed) in [(opposite, false), (corner, true)] {
            let round = Solid::Fillet {
                solid: base.clone().into(),
                radius: 3.,
                edges: vec![[at[0], 0., -at[1]]],
            }
            .tagged(NodeTag::new(33, "Fillet 1"));
            let body = engine.build(&round).unwrap();
            assert!(body.exact);
            let eval = recipe.evaluate(&body.project_edges(&name, frame).unwrap());
            if removed {
                let err = eval.expect_err("the consumed corner must not move to the tangent of the fillet");
                assert!(
                    err.message.contains("corner")
                        && err.message.contains("Box 1")
                        && err.message.contains("gone"),
                    "{}",
                    err.message
                );
            } else {
                assert!(eval.unwrap().points.iter().any(|(_, p)| *p == corner));
            }
        }
    }
}

#[test]
fn replacing_one_snapped_centre_leaves_the_other_on_its_edge_and_undo_restores_both() {
    let mut state = State::default();
    let stock = state.doc.add(solid_model::ShapeKind::Box);
    state.doc.set_shape(
        stock,
        solid_model::Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    let mut engine = MeshEngine::new();
    let body = engine.build(&state.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let f = body.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = body.sketch_support(f).unwrap();
    let frame = body.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = body.project_edges(&name, frame).unwrap();
    let sk = state.doc.add_sketch(plane);
    state
        .doc
        .attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation))
        .unwrap();
    let sides = [30., -30.].map(|y| {
        edges
            .iter()
            .find(|e| e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[1]==y && b[1]==y))
            .unwrap()
            .clone()
    });
    let line = state.doc.convert_edges(sk, &sides[..1], true).unwrap()[0];
    let mut centers = Vec::new();
    for x in [-10., 20.] {
        let circle = state
            .doc
            .try_sketch_add(
                sk,
                solid_engine::Outline::Circle {
                    center: [x, 30.],
                    radius: 2.,
                },
            )
            .unwrap();
        let sketch = features::sketch(&state.doc, sk).unwrap();
        let c = sketch.outlines.iter().find(|r| r.0 == circle).unwrap().1[0];
        let p = sketch
            .curves
            .iter()
            .find(|r| r.0 == c)
            .unwrap()
            .1
            .center()
            .unwrap();
        state
            .doc
            .sketch_constrain(sk, Constraint::PointOn(p, line))
            .unwrap();
        centers.push(p);
    }
    let before = state.doc.items().to_vec();
    state.enter_editor(sk, SketchTool::Pick, vec![]);
    state.part_sketches.entry(sk).or_default().edges = Arc::new(edges);
    let editor = state.editor.as_mut().unwrap();
    editor.picked = vec![Pick::Point(centers[0])];
    editor.source_picks = vec![sides[1].clone()];
    assert!(state.part_command(Action::Replace).contains("Reference updated"));
    let loaded = Document::from_json(&state.doc.to_json()).unwrap();
    let reply = engine.build(&loaded.sketch_plane_query(sk).unwrap()).unwrap();
    let solved = reply.sketch_geometry.as_ref().unwrap();
    let y = |p| solved.points.iter().find(|r| r.0 == p).unwrap().1[1];
    assert_eq!([y(centers[0]), y(centers[1])], [-30., 30.]);
    assert!(state.doc.undo());
    assert_eq!(state.doc.items(), before);
}

#[test]
fn overlapping_rims_of_a_neighbouring_boss_pick_its_visible_top_in_either_enumeration_order() {
    use solid_engine::{NodeTag, Solid};
    let mut engine = MeshEngine::new();
    let mesh = engine
        .build(
            &Solid::Cylinder {
                radius: 8.,
                top_radius: 8.,
                height: 10.,
            }
            .tagged(NodeTag::new(2, "Boss")),
        )
        .unwrap();
    let f = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (face, grid, plane) = mesh.sketch_support(f).unwrap();
    let frame = mesh.resolve_sketch_plane(&face, &grid, plane).unwrap();
    let mut rims = mesh.project_edges(&face, frame).unwrap();
    assert_eq!(rims.len(), 2);
    // Neither rim borders the other boss face on which the sketch is being drawn.
    for rim in &mut rims {
        rim.boundary = false;
    }
    for _ in 0..2 {
        let support = Support {
            edges: Arc::new(rims.clone()),
            ..Default::default()
        };
        assert!(support.at([8., 0.], 0.01, true).unwrap()[0]
            .name
            .faces
            .contains(&face.faces[0]));
        assert!(support
            .snap([0., 0.], 0.01)
            .unwrap()
            .edge
            .name
            .faces
            .contains(&face.faces[0]));
        rims.reverse();
    }
}

#[test]
fn a_drawn_circle_over_its_support_rim_can_be_picked_for_a_driving_diameter() {
    let mut state = State::default();
    let stock = state.doc.add(solid_model::ShapeKind::Cylinder);
    let mesh = MeshEngine::new().build(&state.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = mesh.face_at([0., 20., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let rim = edges.iter().find(|e| e.boundary).unwrap();
    let Some(ProjectedCurve::Circle {center, radius}) = rim.curve else { panic!("round rim") };
    let sk = state.doc.add_sketch(plane);
    state.doc.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    state.doc.convert_edges(sk, std::slice::from_ref(rim), true).unwrap();
    let outline = state.doc.try_sketch_add(sk, solid_engine::Outline::Circle { center, radius }).unwrap();
    let sketch = features::sketch(&state.doc, sk).unwrap();
    let drawn = sketch.outlines.iter().find(|r| r.0 == outline).unwrap().1[0];
    state.enter_editor(sk, SketchTool::Pick, vec![]);
    state.pick_sketch_at([center[0] + radius, center[1]], 0.1, false);
    let projected = dimensions::hit_projected(&state.pick_geometry(sk).unwrap(),
        [(center[0] + radius) * 10., center[1] * 10.], |[x,y]| Some([10.*x,10.*y]));
    assert_eq!(projected, Some(Pick::Curve(drawn)));
    assert_eq!(state.editor.as_ref().unwrap().picked, [Pick::Curve(drawn)]);
    assert!(state.constrain_picked(dimensions::Command::Dimension).contains("Dimension added"));
}

#[test]
fn command_first_dimension_takes_the_origin_over_a_support_face_and_then_a_named_edge() {
    use solid_model::SketchDatum;

    let mut s = State::default();
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    s.doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 60. });
    let input = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = input.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = input.sketch_support(face).unwrap();
    let frame = input.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let support = Support::on_face(&input, &name, frame).unwrap();
    assert_eq!(support.at([0., 0.], 0.05, true).unwrap().len(), 4);
    let edge = support.at([40., 10.], 0.05, false).unwrap();
    assert_eq!(edge.len(), 1);

    let sketch = s.doc.add_sketch(plane);
    s.doc.attach_sketch(sketch, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
    s.part_sketches.insert(sketch, support);
    s.enter_editor(sketch, SketchTool::Dimension, Vec::new());

    let datum = Pick::Datum(SketchDatum::Origin);
    let before = s.doc.revision();
    let hint = s.dimension_click(None, Some(([0., 0.], 0.05)), Some(datum), false);
    assert!(hint.starts_with("Dimension: click another point"), "{hint}");
    assert_eq!(s.doc.revision(), before);
    let status = s.dimension_click(None, Some(([40., 10.], 0.05)), None, false);
    assert!(status.starts_with("Added Distance Origin") && status.ends_with("= 40 mm (reference)"), "{status}");
    let sk = features::sketch(&s.doc, sketch).unwrap();
    assert!(sk.outlines.is_empty());
    assert!(s.doc.undo());
    assert!(features::sketch(&s.doc, sketch).unwrap().points.is_empty());

    let (u, _, _) = frame.axes();
    let mut edge_frame = frame;
    edge_frame.position = std::array::from_fn(|i| frame.position[i] + 40. * u[i]);
    let support = Support::on_face(&input, &name, edge_frame).unwrap();
    assert!(!support.at([0., 0.], 0.05, false).unwrap().is_empty());
    s.part_sketches.insert(sketch, support);
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
    assert_eq!(s.pick_sketch_at([0., 0.], 0.05, false), "Selected Origin");
    assert!(s.pick_sketch_at([0., 10.], 0.05, false).starts_with("Picked "));
}

#[test]
fn a_centre_rectangle_keeps_each_reported_part_snap_on_the_point_that_was_clicked() {
    for (centre,corner,snap_centre,snap_corner,freedom) in [
        ([40.,30.],[32.,24.],true,false,2),
        ([40.,10.],[32.,4.],true,false,3),
        ([32.,24.],[40.,30.],false,true,2),
        ([40.,10.],[32.,30.],true,true,2),
        ([32.,20.],[36.,24.],false,false,4),
    ] {
        let mut doc = Document::new();
        let stock=doc.add(solid_model::ShapeKind::Box);
        let plate=|width| solid_model::Shape::Box{width,height:10.,depth:60.};
        doc.set_shape(stock,plate(80.));
        let mut engine=MeshEngine::new();
        let input=engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face=input.face_at([0.,5.,0.],[0.,1.,0.]).unwrap() as usize;
        let (name,grid,plane)=input.sketch_support(face).unwrap();
        let frame=input.resolve_sketch_plane(&name,&grid,plane).unwrap();
        let support=Support::on_face(&input,&name,frame).unwrap();
        let sk=doc.add_sketch(plane);
        doc.attach_sketch(sk,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
        let mut drawing=Drawing::default();
        drawing.choose(SketchTool::CentreRectangle);
        let mut click=|p,snap| if snap {
            drawing.place_on_part(support.snap(p,0.2).unwrap(),0.2,Placement::default())
        } else { drawing.place(p,0.2,Placement{free:true,point:None}) };
        click(centre,snap_centre);
        let result=click(corner,snap_corner);
        let msg=drawing.commit(&mut doc,sk,result);
        assert_eq!(msg.contains("Snapped to the part"),snap_centre||snap_corner,"{msg}");
        assert_eq!(doc.sketch_state(sk).unwrap().freedom,freedom,"{centre:?}, {corner:?}: {msg}");
        if !snap_centre && !snap_corner { continue; }
        doc.set_shape(stock,plate(120.));
        let result=engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
        let g=result.sketch_geometry.as_ref().expect("a changed part still carries the rectangle");
        let center_id=g.constraints.iter().find_map(|r| if let Constraint::Midpoint(p,_) = r.1 { Some(p) } else { None }).unwrap();
        let at=g.points.iter().find(|r|r.0==center_id).unwrap().1;
        if snap_centre { assert!((at[0]-60.).abs()<1e-6,"{at:?}"); }
        if snap_centre && centre[1]==30. { assert!((at[1]-30.).abs()<1e-6); }
    }
}

#[test]
fn a_rectangle_snapped_to_a_round_centre_follows_the_rim_in_both_coordinates() {
    let mut doc = Document::new();
    let base = doc.add_sketch(solid_engine::Plane::Xz);
    let disk = |center| solid_engine::Outline::Circle {center,radius:15.};
    let outline = doc.try_sketch_add(base,disk([0.,0.])).unwrap();
    let stock = doc.extrude(base,8.).unwrap();
    let mut engine = MeshEngine::new();
    let input = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = input.face_info.iter().position(|f|f.normal.is_some_and(|n|n[1]>0.99)).unwrap();
    let (name,grid,plane)=input.sketch_support(face).unwrap();
    let frame=input.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let support=Support::on_face(&input,&name,frame).unwrap();
    let rim = |edges: &[ProjectedEdge]| edges.iter().find_map(|edge| match edge.curve {
        Some(ProjectedCurve::Circle{center,..}) if edge.boundary => Some(center), _ => None,
    }).unwrap();
    let c = rim(&support.edges);
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
    let mut drawing=Drawing::default();
    drawing.choose(SketchTool::CentreRectangle);
    drawing.place_on_part(support.snap(c,0.2).unwrap(),0.2,Placement::default());
    let add=drawing.place([c[0]+3.,c[1]+4.],0.2,Placement{free:true,point:None});
    assert!(drawing.commit(&mut doc,sk,add).contains("Snapped to the part"));
    doc.try_sketch_set(base,outline,disk([9.,-11.])).unwrap();
    let result=engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
    let g=result.sketch_geometry.as_ref().unwrap();
    let centre=g.constraints.iter().find_map(|r|if let Constraint::Midpoint(p,_) = r.1 {Some(p)} else {None}).unwrap();
    let (_,pt)=g.points.iter().find(|r|r.0==centre).unwrap();
    let expected=rim(&result.sketch_edges);
    assert!((pt[0]-expected[0]).hypot(pt[1]-expected[1])<1e-6,"{pt:?}, {expected:?}");
}

#[test]
fn a_dimension_click_on_a_referenced_part_edge_alone_adds_a_reference_that_drives_nothing() {
    // The third by-hand session: a second click on an edge that a distance already
    // used added "Length 1 = 80 mm" as a driving size of the part (N-075).
    use solid_model::SketchDatum;
    let mut s = State::default();
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    s.doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 60. });
    let input = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = input.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = input.sketch_support(face).unwrap();
    let frame = input.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let support = Support::on_face(&input, &name, frame).unwrap();
    let sketch = s.doc.add_sketch(plane);
    s.doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    s.part_sketches.insert(sketch, support);
    s.enter_editor(sketch, SketchTool::Dimension, Vec::new());
    s.dimension_click(None, Some(([0., 0.], 0.05)), Some(Pick::Datum(SketchDatum::Origin)), false);
    let status = s.dimension_click(None, Some(([40., 10.], 0.05)), None, false);
    assert!(status.starts_with("Added Distance Origin"), "{status}");
    let edge = features::sketch(&s.doc, sketch).unwrap().part_curves[0].0;
    // Again on the same edge, now a converted part curve, and on a fresh support edge.
    for (pick, at) in [(Some(Pick::Curve(edge)), [40., 10.]), (None, [-40., 10.])] {
        let status = s.dimension_click(pick, Some((at, 0.05)), None, false);
        assert!(status.contains("empty space for length"), "{status}");
        let status = s.dimension_click(None, Some(([12., 12.], 0.05)), None, false);
        let sk = features::sketch(&s.doc, sketch).unwrap();
        let &(id, c) = sk.constraints.last().unwrap();
        assert!(matches!(c, Constraint::Length(..)) && sk.is_reference_dimension(c), "{status}: {c:?}");
        assert!(s.doc.sketch_set_dimension(sketch, id, 100.).is_err());
        assert_eq!(s.doc.sketch_state(sketch).unwrap().freedom, 0, "{status}");
    }
    // Deeper: both side edges grow to 90 mm and the references read it.
    s.doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 90. });
    let built = MeshEngine::new().build(&s.doc.sketch_plane_query(sketch).unwrap()).unwrap();
    assert!(built.sketch_error.is_none(), "{:?}", built.sketch_error);
    let lengths: Vec<_> = built.sketch_geometry.as_ref().unwrap().constraints.iter()
        .filter_map(|r| if let Constraint::Length(_, v) = r.1 { Some(v) } else { None }).collect();
    assert!(lengths.len() == 2 && lengths.iter().all(|v| (v - 90.).abs() < 1e-6), "{lengths:?}");
}

#[test]
fn every_tool_whose_first_click_says_snapped_to_the_part_keeps_that_point_on_the_corner() {
    // One step beside the Centre Rectangle: the first click of each two-click tool,
    // snapped to the part's corner, follows the corner when the part is widened.
    for (tool, second, third) in [
        (SketchTool::Circle, [30., 24.], None),
        (SketchTool::Centreline, [20., 20.], None),
        (SketchTool::Rectangle, [20., 10.], None),
        (SketchTool::CentreRectangle, [32., 24.], None),
        (SketchTool::Slot, [20., 20.], Some([20., 24.])),
    ] {
        let mut doc = Document::new();
        let stock = doc.add(solid_model::ShapeKind::Box);
        let plate = |width| solid_model::Shape::Box { width, height: 10., depth: 60. };
        doc.set_shape(stock, plate(80.));
        let mut engine = MeshEngine::new();
        let input = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = input.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
        let (name, grid, plane) = input.sketch_support(face).unwrap();
        let frame = input.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let support = Support::on_face(&input, &name, frame).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        let mut drawing = Drawing::default();
        drawing.choose(tool);
        drawing.place_on_part(support.snap([40., 30.], 0.2).unwrap(), 0.2, Placement::default());
        let mut result = drawing.place(second, 0.2, Placement { free: true, point: None });
        if let Some(p) = third {
            result = drawing.place(p, 0.2, Placement { free: true, point: None });
        }
        let msg = drawing.commit(&mut doc, sk, result);
        assert!(msg.contains("Snapped to the part"), "{tool:?}: {msg}");
        let drawn: Vec<_> = {
            let sketch = features::sketch(&doc, sk).unwrap();
            sketch.points.iter().filter(|(p, at)| !sketch.is_part_point(*p)
                && (at[0] - 40.).hypot(at[1] - 30.) < 1e-6).map(|r| r.0).collect()
        };
        assert!(!drawn.is_empty(), "{tool:?}: nothing drawn at the corner");
        doc.set_shape(stock, plate(120.));
        let built = engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
        let g = built.sketch_geometry.as_ref().unwrap_or_else(|| panic!("{tool:?}: {:?}", built.sketch_error));
        for p in drawn {
            let at = g.points.iter().find(|r| r.0 == p).unwrap().1;
            assert!((at[0] - 60.).hypot(at[1] - 30.) < 1e-6, "{tool:?}: point {p} at {at:?}");
        }
    }
}

#[test]
fn dimension_click_pairs_parallel_support_edges_and_keeps_a_live_reference_gap() {
    let mut s = State::default();
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    let resize = |s: &mut State, width| s.doc.set_shape(stock, solid_model::Shape::Box {
        width, height: 10., depth: 60.,
    });
    resize(&mut s, 80.);
    let mut engine = MeshEngine::new();
    let input = engine.build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = input.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = input.sketch_support(face).unwrap();
    let frame = input.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = s.doc.add_sketch(plane);
    s.doc.attach_sketch(sketch, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
    let support = Support::on_face(&input, &name, frame).unwrap();
    // Exercise one already-converted edge as well as one raw support edge.
    let side = support.at([40., 10.], 0.05, false).unwrap();
    let converted = s.doc.convert_edges(sketch, &side, false).unwrap()[0];
    s.part_sketches.insert(sketch, support);
    s.enter_editor(sketch, SketchTool::Dimension, Vec::new());
    let revision = s.doc.revision();
    assert!(s.dimension_click(Some(Pick::Curve(converted)), Some(([40., 10.], 0.05)), None, false).contains("empty space for length"));
    assert!(s.dimension_click(None, Some(([40., 12.], 0.05)), None, false).contains("different support edge"));
    assert!(s.dimension_click(None, Some(([11., 30.], 0.05)), None, false).contains("not parallel"));
    assert_eq!(s.doc.revision(), revision);
    let note = s.dimension_click(None, Some(([-40., 10.], 0.05)), None, false);
    assert!(note.contains("80 mm (reference)"), "{note}");
    let &[(id, dimension)] = features::sketch(&s.doc, sketch).unwrap().constraints.as_slice() else { panic!("a single dimension") };
    assert!(matches!(dimension, Constraint::DistanceToLine(_, _, 80.)));
    assert!(features::sketch(&s.doc, sketch).unwrap().is_reference_dimension(dimension));
    assert!(s.doc.sketch_set_dimension(sketch, id, 100.).is_err());
    let mut s = State::with_document(Document::from_json(&s.doc.to_json()).unwrap());
    resize(&mut s, 95.);
    let built = engine.build(&s.doc.sketch_plane_query(sketch).unwrap()).unwrap();
    assert!(built.sketch_error.is_none(), "{:?}", built.sketch_error);
    assert!(built.sketch_geometry.as_ref().unwrap().constraints.iter()
        .any(|&(k, c)| k == id && matches!(c, Constraint::DistanceToLine(_, _, gap) if (gap - 95.).abs() < 1e-6)));
}

#[test]
fn command_first_round_edges_make_one_reference_between_centres_and_still_measure_a_single_rim() {
    let mut s = State::default();
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    s.doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 60. });
    let hole = |s: &mut State, stock, x, diameter| s.doc.hole(stock, diameter, None,
        solid_engine::FacePick { point: [x, 5., 0.], normal: [0., 1., 0.] }).unwrap();
    let first = hole(&mut s, stock, 6., 10.);
    let second = hole(&mut s, first, 22., 12.);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&s.doc.tagged_solid_of(second).unwrap()).unwrap();
    let face = mesh.face_at([0., 5., 10.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = s.doc.add_sketch(plane);
    s.doc.attach_sketch(sketch, second, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
    s.part_sketches.insert(sketch, Support::on_face(&mesh, &name, frame).unwrap());
    s.enter_editor(sketch, SketchTool::Dimension, Vec::new());
    let click = |s: &mut State, p| s.dimension_click(None, Some((p, 0.1)), None, false);
    let revision = s.doc.revision();
    assert!(click(&mut s, [11., 0.]).contains("centre distance"));
    assert_eq!(s.doc.revision(), revision);
    let status = click(&mut s, [28., 0.]);
    assert!(status.contains("16 mm (reference)"), "{status}");
    let g = s.doc.sketch_geometry(sketch).unwrap();
    let (key, c) = g.constraints[0];
    assert!(matches!(c, Constraint::Distance(_, _, _) ));
    assert!(s.doc.sketch_set_dimension(sketch, key, 17.).is_err());
    assert!(click(&mut s, [11., 0.]).contains("empty space for size"));
    let one = click(&mut s, [-20., -12.]);
    assert!(one.contains("Diameter 1 = 10 mm (reference)"), "{one}");

    let point = s.doc.sketch_add_point(sketch, [14., 0.], &[]).unwrap();
    let hint = s.dimension_click(Some(Pick::Point(point)), Some(([14., 0.], 0.1)), None, false);
    assert!(hint.contains("support edge"), "{hint}");
    let status = click(&mut s, [11., 0.]);
    assert!(status.contains("centre of the rim of Hole 1 = 8 mm"), "{status}");
    let Pick::Label(gap) = s.editor.as_ref().unwrap().picked[0] else { panic!("select the new dimension"); };
    let message = fields::apply_field(&mut s.doc, sketch, Field::RoundMeasure(gap), "Nearest side");
    assert!(message.contains("3 mm"), "{message}");
    let message = fields::apply_field(&mut s.doc, sketch, Field::RoundMeasure(gap), "Farthest side");
    assert!(message.contains("13 mm"), "{message}");
    let panel = s.sketch_panel(sketch);
    assert!(panel.rows.contains(&(gap, "Distance Point 3 to the farthest side of the rim of Hole 1 = 13 mm".into())));
    assert!(panel.fields.contains(&("Measure to", "Farthest side".into())));
}

/// smalls2 D.9 (the fourteenth by-hand session, finding 4): a projected edge clicked in a
/// sketch is named as the sketch's own list names it, not "Selected centreline".
#[test]
fn a_projected_edge_clicked_is_named_as_the_sketch_names_it() {
    let mut state = State::default();
    let stock = state.doc.add(solid_model::ShapeKind::Box);
    let mesh = MeshEngine::new().build(&state.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let edge = edges.iter().find(|e| matches!(e.curve, Some(ProjectedCurve::Line { .. }))).unwrap();
    let Some(ProjectedCurve::Line { a, b }) = edge.curve else { unreachable!() };
    let sk = state.doc.add_sketch(plane);
    state.doc.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let [curve] = state.doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[..] else { panic!("one curve") };
    let named = state.doc.sketch_curve_name(sk, curve).unwrap();
    state.enter_editor(sk, SketchTool::Pick, vec![]);
    let said = state.pick_sketch_at([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], 0.1, false);
    assert_eq!(said, format!("Selected {named}. Press Delete to remove it"));
}

#[test]
fn deleting_a_converted_line_keeps_its_shared_points_and_their_displayed_distance() {
    use solid_engine::{Outline, Plane, Segment};
    use solid_model::{DrawRelation, Shape, ShapeKind};
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let size = |width| Shape::Box { width, height: 10., depth: 60. };
    s.doc.set_shape(stock, size(45.));
    s.doc.set_position(stock, [0.; 3]);
    let mut engine = MeshEngine::new();
    let id = s.doc.add_sketch(Plane::Xy);
    let query = s.doc.sketch_projection_query(id, &[stock], &Default::default(), &Default::default()).unwrap();
    let projected = engine.build(&query).unwrap();
    let edge = projected
        .sketch_edges
        .iter()
        .find(|e| {
            e.unique
                && matches!(e.curve,
        Some(ProjectedCurve::Line {a,b}) if a[1] == 5. && b[1] == 5.)
        })
        .unwrap();
    let line = s.doc.convert_edges(id, std::slice::from_ref(edge), false).unwrap()[0];
    let g = s.doc.sketch_geometry(id).unwrap();
    let (a, b) = g.curves[0].1.ends().unwrap();
    for (point, at) in g.points {
        s.doc
            .sketch_add_path(id, at, &[Segment::Line { to: [at[0], 15.] }], &[DrawRelation::Shared(0, point)])
            .unwrap();
    }
    let key = s.doc.sketch_constrain(id, Constraint::Distance(a, b, 45.)).unwrap();
    s.doc.sketch_add(id, Outline::Rect { center: [0., -15.], size: [45., 12.] }).unwrap();
    s.doc.sketch_constrain_many(id, &[Constraint::Equal(4, line), Constraint::Length(5, 12.)]).unwrap();
    let body = s.doc.extrude(id, 3.).unwrap();
    s.doc.set_shape(stock, size(100.));
    let mesh = engine.build(&s.doc.sketch_plane_query(id).unwrap()).unwrap();
    let solved = mesh.sketch_geometry.as_ref().unwrap();
    s.part_sketches.entry(id).or_default().remember(
        features::sketch(&s.doc, id).unwrap(),
        &s.doc.item(id).unwrap().pick_names,
        Some(solved),
        false,
    );
    s.enter_editor(id, SketchTool::Pick, vec![]);
    s.editor.as_mut().unwrap().picked = vec![Pick::Curve(line)];
    let measured = |g: &SketchGeometry| g.constraints.iter().find(|r| r.0 == key).unwrap().1;
    assert_eq!(measured(&s.display_pose(id).unwrap()), Constraint::Distance(a, b, 100.));
    assert!(s.delete_sketch_picks().starts_with("Deleted"));
    let after = s.doc.sketch_geometry(id).unwrap();
    assert_eq!(measured(&after), Constraint::Distance(a, b, 100.));
    assert_eq!(after.points, solved.points);
    let m = engine.build(&s.doc.tagged_solid_of(body).unwrap()).unwrap();
    assert!(m.exact);
    s.accept_body(body, Ok(m));
    assert_eq!(s.measure(s.doc.item(body).unwrap()), "100 x 12 x 3 mm, volume 3600 mm3");
}
