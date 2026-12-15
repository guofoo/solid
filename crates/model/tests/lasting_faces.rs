use solid_engine::{Engine, MeshEngine};
use solid_model::Document;

const FINS: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-6/fins-v1.solid");
const CLEVIS: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-6/clevis-v1.solid");

#[test]
fn the_cross_slot_leaves_the_named_base_top_at_the_bottom_of_the_fins() {
    let doc = Document::from_json(FINS).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(8).unwrap()).unwrap();
    assert!(mesh.exact);
    let top = mesh.face_at([28., 5., 18.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(top).expect("base top after the slot");
    assert_eq!(name.description, "the top of Extrude 1");
    assert!(
        (mesh
            .resolve_sketch_plane(&name, &grid, plane)
            .unwrap()
            .position[1]
            - 5.)
            .abs()
            < 1e-8
    );
}

#[test]
fn the_mirrored_ear_and_its_pin_rim_have_names() {
    let doc = Document::from_json(CLEVIS).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(6).unwrap()).unwrap();
    assert!(mesh.exact);
    let i = mesh.face_at([-20., 32., 1.], [-1., 0., 0.]).unwrap() as usize;
    assert!(mesh.sketch_support(i).is_some(), "mirrored outer face");
    let mesh = engine.build(&doc.tagged_solid_of(13).unwrap()).unwrap();
    assert!(mesh.exact);
    let i = mesh.edge_at([-20., 38., 0.]).unwrap() as usize;
    assert!(mesh.edge_name(i).is_some(), "pin hole's outer rim");
}

#[test]
fn the_v35_clevis_pin_follows_the_mirrored_ear_and_its_chamfer_follows_the_pin() {
    use solid_engine::{Constraint, ProjectedCurve};
    let mut doc = Document::from_json(CLEVIS).unwrap();
    let mut engine = MeshEngine::new();
    let original = engine.build(&doc.tagged_solid_of(14).unwrap()).unwrap();
    assert!((original.volume - 26185.357).abs() < 0.001);
    // Replace the designer's absolute pin dimension with the centre of the ear arc.
    let ears = engine.build(&doc.tagged_solid_of(6).unwrap()).unwrap();
    let face = ears.face_at([-20., 32., 1.], [-1., 0., 0.]).unwrap() as usize;
    let (name, grid, plane) = ears.sketch_support(face).unwrap();
    let frame = ears.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let arc = ears
        .project_edges(&name, frame)
        .unwrap()
        .into_iter()
        .find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Arc { .. })))
        .unwrap();
    doc.attach_sketch(8, 6, name, grid, plane, (frame.position, frame.rotation))
        .unwrap();
    assert!(doc.sketch_unconstrain(8, 3));
    assert!(doc.sketch_unconstrain(8, 5));
    let guide = doc.convert_edges(8, &[arc], true).unwrap()[0];
    let center = doc
        .sketch_geometry(8)
        .unwrap()
        .curves
        .iter()
        .find(|c| c.0 == guide)
        .unwrap()
        .1
        .center()
        .unwrap();
    doc.sketch_constrain(8, Constraint::Coincident(1, center))
        .unwrap();

    let blend = engine.build(&doc.tagged_solid_of(13).unwrap()).unwrap();
    let names = [[12., 38., 0.], [-20., 38., 0.]].map(|at| {
        let edge = blend.edge_at(at).unwrap() as usize;
        Some(
            blend
                .edge_name(edge)
                .expect("pin rim after filleting the roots"),
        )
    });
    doc.set_pick_names(14, names.to_vec());
    doc.sketch_set_dimension(1, 5, 46.).unwrap();
    // On the original part the semicircle rises another 15 mm above a 20 mm straight.
    doc.sketch_set_dimension(3, 7, 30.).unwrap();
    for d in [&doc, &Document::from_json(&doc.to_json()).unwrap()] {
        let support = engine.build(&d.sketch_plane_query(8).unwrap()).unwrap();
        assert!((support.sketch_frame.unwrap().position[0] + 23.).abs() < 1e-7);
        let pin = engine.build(&d.tagged_solid_of(9).unwrap()).unwrap();
        let round = (0..pin.edge_info.len())
            .filter_map(|i| pin.round_edge(i))
            .find(|r| (r.center[0] + 23.).abs() < 1e-7 && (r.diameter - 12.).abs() < 1e-7)
            .unwrap();
        // The saved ear has only one tangent constraint. Compare against the actual
        // curved top; its evaluated centre can differ slightly from the nominal height.
        let ear = engine.build(&d.tagged_solid_of(6).unwrap()).unwrap();
        let outer_arc = (0..ear.edge_info.len())
            .filter_map(|i| ear.round_edge(i))
            .find(|r| (r.center[0] + 23.).abs() < 1e-7 && (r.diameter - 30.).abs() < 1e-6)
            .unwrap();
        for axis in 0..3 {
            assert!((round.center[axis] - outer_arc.center[axis]).abs() < 1e-7);
        }
        assert!((round.center[1] - 42.).abs() < 0.001);
        let rounded = engine.build(&d.tagged_solid_of(13).unwrap()).unwrap();
        for (n, x) in names.iter().zip([15., -23.]) {
            let edge = rounded.named_edge_index(n.as_ref().unwrap()).unwrap();
            assert_eq!(
                Some(edge as u32),
                rounded.edge_at([x, round.center[1] + 6., round.center[2]])
            );
        }
        let machined = engine.build(&d.tagged_solid_of(14).unwrap()).unwrap();
        assert!(machined.exact && machined.volume < rounded.volume);
    }
}

#[test]
fn both_a_boss_and_a_bore_on_the_slotted_base_keep_their_plane_when_it_grows() {
    use solid_engine::Outline;
    use solid_model::CombineMode;
    for (mode, height) in [(CombineMode::Union, 3.), (CombineMode::Cut, -3.)] {
        let mut doc = Document::from_json(FINS).unwrap();
        let mut engine = MeshEngine::new();
        let source = engine.build(&doc.tagged_solid_of(12).unwrap()).unwrap();
        let i = source.face_at([0., 5., 17.], [0., 1., 0.]).unwrap() as usize;
        let (name, grid, plane) = source.sketch_support(i).unwrap();
        let frame = source.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, 12, name, grid, plane, (frame.position, frame.rotation))
            .unwrap();
        doc.sketch_add(
            sk,
            Outline::Circle {
                center: [0., -17.],
                radius: 1.,
            },
        )
        .unwrap();
        let (body, _) = doc.extrude_on_body(mode, 12, sk, height).unwrap();
        doc.sketch_set_dimension(1, 5, 80.).unwrap();
        for (step, width) in [80., 60., 80.].into_iter().enumerate() {
            let stock = engine.build(&doc.tagged_solid_of(12).unwrap()).unwrap();
            let finished = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
            assert!(
                finished.exact
                    && (finished.volume - stock.volume - height * std::f64::consts::PI).abs()
                        < 1e-5
            );
            assert!(
                ((stock.exact_bounds.unwrap()[1][0] - stock.exact_bounds.unwrap()[0][0]) - width)
                    .abs()
                    < 1e-6
            );
            match step {
                0 => assert!(doc.undo()),
                1 => assert!(doc.redo()),
                _ => {}
            }
        }
    }
}

#[test]
fn a_second_copy_of_the_mirrored_ear_keeps_both_repeat_names_through_a_resize() {
    use solid_engine::{NodeTag, PatternStep, RepeatKind, Solid};
    let mut doc = Document::from_json(CLEVIS).unwrap();
    let mut engine = MeshEngine::new();
    // A tag made here, not by the document: it says what kind of repeat it stands for, as the
    // document's one maker would (`Kind::repeat_kind`, N-367); without it, its copy is said
    // with no number.
    let mut tag = NodeTag::new(80, "Linear Pattern 1");
    tag.repeat = RepeatKind::LinearRow;
    let row = |doc: &Document| {
        Solid::Pattern {
            solid: doc.tagged_solid_of(6).unwrap().into(),
            step: PatternStep::Linear([70., 0., 0.]),
            count: 2,
        }
        .tagged(tag.clone())
    };
    let start = engine.build(&row(&doc)).unwrap();
    let i = start.face_at([58., 25., 0.], [1., 0., 0.]).unwrap() as usize;
    let (name, grid, plane) = start.sketch_support(i).unwrap();
    assert_eq!(
        name.description,
        "the end of Extrude 2, the copy of Mirror 1, copy 2 of Linear Pattern 1"
    );
    doc.sketch_set_dimension(1, 5, 46.).unwrap();
    let after = engine.build(&row(&doc)).unwrap();
    let face = after.named_face_index(&name).unwrap();
    assert_eq!(
        Some(face as u32),
        after.face_at([55., 25., 0.], [1., 0., 0.])
    );
    assert!(
        (after
            .resolve_sketch_plane(&name, &grid, plane)
            .unwrap()
            .position[0]
            - 55.)
            .abs()
            < 1e-7
    );
}

#[test]
fn two_edges_on_the_mirrored_inner_cheek_locate_a_hole_when_the_clevis_widens() {
    use solid_engine::{FacePick, HolePlacement};
    let mut doc = Document::from_json(CLEVIS).unwrap();
    let mut engine = MeshEngine::new();
    let cheek = engine.build(&doc.tagged_solid_of(6).unwrap()).unwrap();
    let entry = FacePick {
        point: [-12., 20., 8.],
        normal: [1., 0., 0.],
    };
    let index = cheek.face_at(entry.point, entry.normal).unwrap() as usize;
    let placement = HolePlacement::new(
        &cheek,
        solid_engine::placement_matrix([0.; 3], [0.; 3]),
        entry,
        cheek.face_name(index),
    )
    .unwrap();
    let edges = [[-12., 12., 0.], [-12., 18., 15.]].map(|point| {
        cheek
            .edge_name(cheek.edge_at(point).unwrap() as usize)
            .unwrap()
    });
    let (hit, picks) = placement.from_edges(&edges).unwrap();
    let bore = doc.wrap_body(6, |d| d.hole(6, 3., Some(2.), hit)).unwrap();
    doc.set_pick_names(bore, picks);
    doc.sketch_set_dimension(1, 5, 46.).unwrap();
    let mesh = engine.build(&doc.tagged_solid_of(bore).unwrap()).unwrap();
    assert!(mesh.exact);
    let rim = (0..mesh.edge_info.len())
        .filter_map(|i| mesh.round_edge(i))
        .find(|r| (r.diameter - 3.).abs() < 1e-7 && (r.center[0] + 15.).abs() < 1e-7)
        .unwrap();
    assert!((rim.center[1] - 20.).abs() < 1e-7 && (rim.center[2] - 8.).abs() < 1e-7);
}

#[test]
fn each_flat_face_on_the_three_saved_parts_resolves_to_itself() {
    let changed = include_str!("../../../docs/notes/2026-12-03/by-hand-6/clevis.solid");
    for (file, id) in [(FINS, 12), (CLEVIS, 14), (changed, 14)] {
        let doc = Document::from_json(file).unwrap();
        let mesh = MeshEngine::new()
            .build(&doc.tagged_solid_of(id).unwrap())
            .unwrap();
        assert!(mesh.exact);
        for (i, f) in mesh
            .face_info
            .iter()
            .enumerate()
            .filter(|(_, f)| f.normal.is_some())
        {
            let name = mesh.face_name(i).unwrap_or_else(|| {
                panic!(
                    "flat face at {:?} on {}",
                    f.middle,
                    doc.item(id).unwrap().name
                )
            });
            assert_eq!(mesh.named_face_index(name).unwrap(), i);
            assert!(mesh.sketch_support(i).is_some(), "{}", name.description);
        }
    }
}

#[test]
fn sketches_on_either_piece_of_a_cut_round_trip_with_their_separate_borders() {
    use solid_model::{CombineMode, Shape, ShapeKind};
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let slot = doc.add(ShapeKind::Box);
    doc.set_shape(
        stock,
        Shape::Box {
            width: 60.,
            height: 10.,
            depth: 40.,
        },
    );
    doc.set_shape(
        slot,
        Shape::Box {
            width: 6.,
            height: 20.,
            depth: 80.,
        },
    );
    doc.set_position(stock, [0.; 3]);
    doc.set_position(slot, [0.; 3]);
    let cut = doc.combine(CombineMode::Cut, &[stock, slot]).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(cut).unwrap()).unwrap();
    let sketches = [-20., 20.].map(|x| {
        let i = mesh.face_at([x, 5., 0.], [0., 1., 0.]).unwrap() as usize;
        let (name, grid, plane) = mesh.sketch_support(i).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, cut, name, grid, plane, (frame.position, frame.rotation))
            .unwrap();
        sk
    });
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 40"));
    assert!(bytes.contains("\"beside\":"));
    let opened = Document::from_json(&bytes).unwrap();
    assert_eq!(opened.to_json(), bytes);
    assert_ne!(
        opened.item(sketches[0]).unwrap().pick_names,
        opened.item(sketches[1]).unwrap().pick_names
    );
    // Version 37 stored the complete border, without a preferred side for its label.
    let mut legacy = bytes.replace("\"version\": 40", "\"version\": 37");
    for index in 0..16 { legacy = legacy.replace(&format!(",\"beside\":{index}"), ""); }
    let legacy = Document::from_json(&legacy).unwrap();
    for sk in sketches {
        let old_plane = engine.build(&legacy.sketch_plane_query(sk).unwrap()).unwrap();
        assert_eq!(old_plane.sketch_edges.iter().filter(|edge| edge.boundary).count(), 4);
    }
    for sk in sketches {
        let evaluated = engine
            .build(&opened.sketch_plane_query(sk).unwrap())
            .unwrap();
        assert!((evaluated.sketch_frame.unwrap().position[1] - 5.).abs() < 1e-8);
        assert_eq!(
            evaluated.sketch_edges.iter().filter(|e| e.boundary).count(),
            4
        );
    }
}

#[test]
fn the_designers_fin_sketch_follows_the_rejoined_top_through_save_undo_and_suppression() {
    let source = include_str!("../../../docs/notes/2026-12-03/by-hand-7/fins-v1.solid");
    let mut doc = Document::from_json(source).unwrap();
    let mut engine = MeshEngine::new();
    assert!(doc.set_extrude(2, 8., false));
    let cut = engine.build(&doc.tagged_solid_of(8).unwrap()).unwrap();
    let at = [28.,8.,18.];
    let face = cut.face_at(at, [0.,1.,0.]).unwrap() as usize;
    let (name, grid, plane) = cut.sketch_support(face).unwrap();
    assert!(!name.ends.is_empty());
    let frame = cut.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, 8, name.clone(), grid, plane, (frame.position,frame.rotation)).unwrap();
    let mut check = |doc:&Document, y:f64| {
        let saved = doc.to_json();
        let reopened = Document::from_json(&saved).unwrap();
        assert_eq!(reopened.to_json(), saved);
        let mesh = engine.build(&reopened.sketch_plane_query(sk).unwrap()).unwrap();
        assert!((mesh.sketch_frame.unwrap().position[1] - y).abs()<1e-7);
        assert_eq!(reopened.item(sk).unwrap().pick_names[0].as_ref().unwrap().ends, name.ends);
    };
    for y in [6.,5.] { assert!(doc.set_extrude(2,y,false)); check(&doc,y); }
    assert!(doc.undo()); check(&doc,6.);
    assert!(doc.redo()); check(&doc,5.);
    assert!(doc.set_extrude(2,8.,false));
    assert!(doc.set_suppressed(8,true)); check(&doc,8.);
    assert!(doc.set_suppressed(8,false)); check(&doc,8.);
}

#[test]
fn the_old_clevis_rim_acquires_its_unique_name_on_the_next_edit_only() {
    let mut doc = Document::from_json(CLEVIS).unwrap();
    let saved = doc.to_json();
    assert!(doc.item(14).unwrap().pick_names[1].is_none());
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.build_snapshot().tagged_solid_of(14).unwrap()).unwrap();
    assert!(mesh.exact);
    assert_eq!(doc.to_json(), saved);
    assert!(!doc.is_modified() && !doc.can_undo());
    doc.sketch_set_dimension(1, 5, 46.).unwrap();
    assert!(doc.item(14).unwrap().pick_names.iter().all(Option::is_some));
    let edited = doc.to_json();
    let opened = Document::from_json(&edited).unwrap();
    let changed = engine.build(&opened.tagged_solid_of(14).unwrap()).unwrap();
    assert!(changed.exact);
    assert!(doc.undo());
    assert_eq!(doc.to_json(), saved);
    assert!(doc.redo());
    assert_eq!(doc.to_json(), edited);
    assert!(doc.undo());
    doc.sketch_set_dimension(1,5,44.).unwrap();
    assert!(doc.item(14).unwrap().pick_names.iter().all(Option::is_some));
}

#[test]
fn reopening_a_slot_on_the_other_side_of_a_sketch_exposes_the_border_under_its_outline() {
    use solid_engine::Outline;
    use solid_model::{CombineMode,Shape,ShapeKind};
    let mut doc = Document::new();
    let base = doc.add(ShapeKind::Box);
    let tool = doc.add(ShapeKind::Box);
    for (id,w,h,d,x) in [(base,80.,10.,40.,0.), (tool,4.,20.,60.,0.)] {
        doc.set_shape(id, Shape::Box {width:w,height:h,depth:d});
        doc.set_position(id,[x,0.,0.]);
    }
    let cut = doc.combine(CombineMode::Cut,&[base,tool]).unwrap();
    let mut engine = MeshEngine::new();
    let stock = engine.build(&doc.tagged_solid_of(cut).unwrap()).unwrap();
    let i = stock.face_at([10.,5.,0.],[0.,1.,0.]).unwrap() as usize;
    let (name,grid,plane) = stock.sketch_support(i).unwrap();
    let frame = stock.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk,cut,name,grid,plane,(frame.position,frame.rotation)).unwrap();
    doc.sketch_add(sk,Outline::Circle {center:[10.,0.],radius:4.}).unwrap();
    for (x, count) in [(80.,4), (20.,4), (10.,8)] {
        doc.set_position(tool,[x,0.,0.]);
        let shown = engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
        let edges:Vec<_> = shown.sketch_edges.iter().filter(|e| e.boundary).collect();
        assert_eq!(edges.len(),count, "slot at {x}");
        if x == 20. {
            assert!(edges.iter().all(|e| e.trace.iter().all(|p| p[0] <= 18.001)));
        }
        assert!((shown.sketch_frame.unwrap().position[1]-5.).abs()<1e-8);
    }
}
