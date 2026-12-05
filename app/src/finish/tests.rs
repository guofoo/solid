use solid_engine::Built;
use super::*;
use solid_engine::{Engine, Solid};
use solid_model::Kind;
use solid_viewport::math::{add, apply, cross, dot, scale, sub};

const MODIFIERS: [Finish; 4] = [Finish::Fillet, Finish::Chamfer, Finish::Shell, Finish::Hole];

fn rebuild(s: &mut State, id: ItemId) -> Arc<Mesh> {
    let mesh = MeshEngine::new().build(&s.doc.solid_of(id).unwrap()).unwrap();
    s.accept_body(id, Ok(mesh.clone()));
    mesh
}

fn box_scene() -> (State, ItemId, Arc<Mesh>) {
    let mut s = State::default();
    s.tool = Tool::Select;
    let b = s.doc.add(ShapeKind::Box);
    s.set_input_rows(vec![b]);
    let mesh = rebuild(&mut s, b);
    (s, b, mesh)
}

fn top(mesh: &Mesh) -> usize {
    mesh.face_info.iter().position(|f| f.normal.is_some_and(|n| n[1] > 0.99999)).unwrap()
}

fn pick_face(s: &mut State, body: ItemId, i: usize, point: P3) {
    let normal = s.bodies[&body].mesh.face_info[i].normal.unwrap_or([0., 1., 0.]);
    s.pick_part(Some(PickedPart { body, part: Part::Face(i as u32), point, normal }), false);
}

fn edge(body: ItemId, i: u32) -> PickedPart {
    PickedPart { body, part: Part::Edge(i), point: [0.; 3], normal: [0.; 3] }
}

fn evaluate(job: Job) -> Built {
    let mut engine = MeshEngine::new();
    Built {
        revision: job.revision,
        bodies: job.bodies.into_iter().map(|(id, solid)| (id, engine.build(&solid))).collect(),
    }
}

fn create(s: &mut State, tool: Finish) -> ItemId {
    let job = s.modifier_job(tool).unwrap();
    let reply = evaluate(job);
    assert!(reply.bodies[0].1.is_ok(), "{:?}", reply.bodies[0].1.as_ref().err());
    assert!(s.finish_modifier(reply.into()).unwrap().contains("Created"));
    s.inputs().rows()[0]
}

#[test]
fn fillet_and_chamfer_use_chain_middles_or_all_edges_and_commit_one_undo_step() {
    for tool in [Finish::Fillet, Finish::Chamfer] {
        for picked in [false, true] {
            let (mut s, b, mesh) = box_scene();
            let expected = if picked {
                s.pick_part(Some(edge(b, 0)), false);
                s.pick_part(Some(edge(b, 1)), true);
                vec![mesh.edge_info[0].middle, mesh.edge_info[1].middle]
            } else {
                vec![]
            };
            let before = s.doc.items().to_vec();
            let id = create(&mut s, tool);
            let kind = if tool == Finish::Fillet {
                Kind::Fillet { source: b, radius: 2., edges: expected }
            } else {
                Kind::Chamfer { source: b, size: 1., edges: expected }
            };
            assert_eq!(s.doc.item(id).unwrap().kind, kind);
            assert!(s.doc.undo());
            assert_eq!(s.doc.items(), before);
        }
    }
}

#[test]
fn shell_and_hole_open_the_clicked_face_and_undo_restores_the_source() {
    for tool in [Finish::Shell, Finish::Hole] {
        let (mut s, b, mesh) = box_scene();
        let point = [1.4, 10., -2.7];
        pick_face(&mut s, b, top(&mesh), point);
        let before = s.doc.items().to_vec();
        let id = create(&mut s, tool);
        let at = FacePick { point, normal: [0., 1., 0.] };
        let kind = if tool == Finish::Shell {
            Kind::Shell { source: b, thickness: 2., open: vec![at] }
        } else {
            Kind::Hole { source: b, spec: Default::default(), diameter: 5., depth: None, at: FacePick { point: [1., 10., -3.], ..at }, sketch: None, reversed: false, to_next: false, side: Default::default(), radial: None }
        };
        assert_eq!(s.doc.item(id).unwrap().kind, kind);
        s.doc.undo();
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn the_finishing_tools_explain_wrong_picks_and_leave_the_document_alone() {
    let (mut s, b, mesh) = box_scene();
    let other = s.doc.add(ShapeKind::Box);
    rebuild(&mut s, other);
    let rev = s.doc.revision();
    for tool in [Finish::Fillet, Finish::Chamfer] {
        pick_face(&mut s, b, top(&mesh), [0., 10., 0.]);
        assert!(s.modifier_job(tool).unwrap_err().contains("edges"));
        s.pick_part(Some(edge(b, 0)), false);
        s.pick_part(Some(edge(other, 0)), true);
        assert!(s.modifier_job(tool).unwrap_err().contains("one"));
    }
    assert_eq!(s.doc.revision(), rev);
    for tool in [Finish::Shell, Finish::Hole, Finish::SketchOnFace] {
        for n in 0..4 {
            s.inputs_mut().parts_mut().clear();
            match n {
                1 => {
                    s.pick_part(Some(edge(b, 0)), false);
                }
                2 => {
                    pick_face(&mut s, b, 0, mesh.face_info[0].middle);
                    s.pick_part(
                        Some(PickedPart {
                            body: b,
                            part: Part::Face(1),
                            point: mesh.face_info[1].middle,
                            normal: mesh.face_info[1].normal.unwrap(),
                        }),
                        true,
                    );
                }
                3 => {
                    let ball = s.doc.add(ShapeKind::Sphere);
                    rebuild(&mut s, ball);
                    pick_face(&mut s, ball, 0, [0.; 3]);
                }
                _ => {}
            }
            let rev = s.doc.revision();
            if tool == Finish::Shell && n == 2 {
                assert!(s.modifier_job(tool).is_ok(), "two flat faces make two shell openings");
                continue;
            }
            let err = if tool == Finish::SketchOnFace {
                s.sketch_on_face().unwrap_err()
            } else {
                s.modifier_job(tool).unwrap_err()
            };
            if tool == Finish::Hole && n == 3 {
                // A round face: Hole tells the way to drill one there (v0.32, N-083).
                assert_eq!(err, super::ROUND_FACE_HOLE);
            } else {
                assert!(err.contains(if tool == Finish::Hole { "flat or cylindrical face" } else { "flat face" }), "{err}");
            }
            assert_eq!(s.doc.revision(), rev);
        }
    }
}

#[test]
fn a_refused_modifier_returns_the_engine_reason_and_preserves_picks_history_and_selection() {
    for tool in MODIFIERS {
        let (mut s, b, _) = box_scene();
        let original = s.doc.items().to_vec();
        s.doc.set_shape(b, Shape::Box { width: 1., height: 1., depth: 1. });
        let mesh = rebuild(&mut s, b);
        if matches!(tool, Finish::Hole | Finish::Shell) {
            pick_face(&mut s, b, top(&mesh), [0., 0.5, 0.]);
        }
        let picks = s.inputs().parts().to_vec();
        let rev = s.doc.revision();
        let job = s.modifier_job(tool).unwrap();
        let reply = evaluate(job);
        let reason = reply.bodies[0].1.as_ref().expect_err("feature consumes the source").message.clone();
        assert_eq!(s.finish_modifier(reply.into()), Some(reason));
        assert_eq!(s.doc.revision(), rev);
        assert_eq!(s.inputs().parts(), picks);
        assert_eq!(s.inputs().rows(), [b]);
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), original);
    }
}

#[test]
fn a_command_check_given_up_for_time_still_makes_its_row_with_the_shown_names() {
    // N-088: time never decides whether a feature exists. Undo takes the row away in one step.
    for tool in MODIFIERS {
        let (mut s, b, mesh) = box_scene();
        if matches!(tool, Finish::Hole | Finish::Shell) { pick_face(&mut s, b, top(&mesh), [1., 10., 2.]); }
        let before = s.doc.items().to_vec();
        let job = s.modifier_job(tool).unwrap();
        let reply = Built { revision: job.revision, bodies: vec![(b, Err(solid_engine::BuildError::out_of_time()))] };
        let message = s.finish_modifier(reply.into()).unwrap();
        assert!(message.starts_with("Created ") && message.ends_with("still being built"), "{message}");
        let id = s.inputs().rows()[0];
        assert_ne!(id, b);
        assert_eq!(s.doc.inputs_of(id)[0].id, b);
        assert!(!s.bodies.contains_key(&id), "the display worker builds the new row");
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn a_timed_out_fillet_keeps_the_entered_radius_and_the_picked_edge_name() {
    let (mut s, body, _) = box_scene();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(body).unwrap()).unwrap();
    s.accept_body(body, Ok(mesh.clone()));
    let point = mesh.edge_info[0].middle;
    let name = mesh.edge_name_at(0, point).unwrap();
    s.pick_part(Some(PickedPart { body, part: Part::Edge(0), point, normal: [0.; 3] }), false);
    let before = s.doc.items().to_vec();
    let job = s.modifier_job_sized(Finish::Fillet, 3.).unwrap();
    let reply = Built {
        revision: job.revision,
        bodies: vec![(body, Err(solid_engine::BuildError::out_of_time()))],
    };
    assert_eq!(s.finish_modifier(reply.into()).as_deref(), Some("Created Fillet 1. Its exact body is still being built"));
    let item = s.doc.item(s.inputs().rows()[0]).unwrap();
    assert!(matches!(item.kind, Kind::Fillet { radius: 3., .. }));
    assert_eq!(item.pick_names, [Some(name)]);
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), before);
}

#[test]
fn a_worker_reply_cannot_finish_an_older_command_or_a_different_pick() {
    let (mut s, b, _) = box_scene();
    let first = s.modifier_job(Finish::Fillet).unwrap();
    let second = s.modifier_job(Finish::Chamfer).unwrap();
    assert!(s.finish_modifier(evaluate(first).into()).is_none());
    s.pick_part(Some(edge(b, 0)), false);
    assert!(s.finish_modifier(evaluate(second).into()).is_none());
    assert_eq!(s.inputs().rows(), [b]);
    assert_eq!(s.doc.items().len(), 1);
}

#[test]
fn all_five_finishing_tools_are_blocked_while_drawing() {
    let (mut s, _, _) = box_scene();
    s.new_sketch(Plane::Xy);
    for tool in MODIFIERS.into_iter().chain([Finish::SketchOnFace]) {
        assert!(s.blocks_in_sketch(Command::Finish(tool)), "{tool:?}");
    }
}

#[test]
fn a_hole_rounds_to_the_face_grid_and_stays_on_a_slanted_plane() {
    let (mut s, b, _) = box_scene();
    // Make a genuinely slanted planar surface in the root mesh.
    s.doc.set_rotation(b, [0., 0., 30.]);
    let other = s.doc.add(ShapeKind::Box);
    let root = s.doc.combine(CombineMode::Union, &[b, other]).unwrap();
    let mesh = rebuild(&mut s, root);
    let (i, face) =
        mesh.face_info.iter().enumerate().find(|(_, f)| f.normal.is_some_and(|n| n[1] > 0.8 && n[0] < -0.4)).unwrap();
    let n = face.normal.unwrap();
    let u = [0., 0., 1.];
    let v = cross(n, u);
    let origin = scale(n, dot(n, face.middle));
    let click = add(origin, add(scale(u, 2.33), scale(v, -1.61)));
    pick_face(&mut s, root, i, click);
    let job = s.modifier_job(Finish::Hole).unwrap();
    let Solid::Tagged {solid,..} = &job.bodies[0].1 else { panic!("expected the hole command") };
    let Solid::Hole { at, .. } = solid.as_ref() else { panic!("expected a hole") };
    let want = add(origin, add(scale(u, 2.), scale(v, -2.)));
    assert!(solid_viewport::math::length(sub(at.point, want)) < 1e-8);
    assert!(dot(sub(at.point, click), n).abs() < 1e-10);
}

#[test]
fn sketching_on_each_side_of_a_moved_rotated_box_places_its_four_corners_in_world_space() {
    for i in 0..6 {
        let (mut s, b, _) = box_scene();
        s.doc.set_rotation(b, [24., 67., -33.]);
        s.doc.set_position(b, [44., -12., 89.]);
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(b).unwrap()).unwrap();
        s.accept_body(b, Ok(mesh.clone()));
        let body = s.doc.world_matrix(b);
        let face = &mesh.face_info[i];
        let normal = face.normal.unwrap();
        pick_face(&mut s, b, i, face.middle);
        let before = s.doc.items().to_vec();
        s.sketch_on_face().unwrap();
        let editor = s.editor.as_ref().unwrap();
        let id = editor.id;
        assert_eq!(s.inputs().rows(), [id]);
        assert!(s.doc.parent_of(id).is_none());
        let matrix = s.doc.world_matrix(id);
        let frame = features::sketch_plane(matrix, features::sketch(&s.doc, id).unwrap().plane);
        let world_normal = sub(apply(&body, normal), apply(&body, [0.; 3]));
        assert!(dot(cross(frame.u, frame.v), world_normal) > 1. - 1e-10);
        assert_eq!(editor.face_snaps.len(), 4);
        for x in [-20., 20.] {
            for y in [-10., 10.] {
                for z in [-15., 15.] {
                    let p = [x, y, z];
                    if dot(sub(p, face.middle), normal).abs() > 1e-8 {
                        continue;
                    }
                    let want = apply(&body, p);
                    assert!(editor.face_snaps.iter().any(|uv| {
                        let corner = add(frame.origin, add(scale(frame.u, uv[0]), scale(frame.v, uv[1])));
                        solid_viewport::math::length(sub(corner, want)) < 1e-8
                    }));
                }
            }
        }
        s.doc.set_position(b, [0.; 3]);
        assert_eq!(s.doc.world_matrix(id), matrix);
        s.doc.undo();
        s.doc.undo();
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn extrude_cut_points_toward_the_body_from_its_top_or_from_the_ground() {
    for (y, h) in [(20., -10.), (0., 10.)] {
        let (mut s, b, _) = box_scene();
        let id = s.doc.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
        s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [0.; 2], radius: 3. }).unwrap();
        s.set_input_rows(vec![b, id]);
        s.build_cut_for_test();
        let cut = s.inputs().rows()[0];
        assert_eq!(s.doc.inputs_of(cut)[1].kind, Kind::Extrude { sketch: id, height: h, both: false, draft: 0. });
        let mesh = rebuild(&mut s, cut);
        assert!((mesh.volume - (24000. - 90. * std::f64::consts::PI)).abs() < 1.);
    }
}

#[test]
fn extruding_a_sketch_with_one_body_adds_material_as_one_undo_step_in_either_order() {
    for reversed in [false, true] {
        let (mut s, b, _) = box_scene();
        let id = s.doc.add_sketch_placed(Plane::Xz, [0., 20., 0.], [0.; 3]).unwrap();
        s.doc.sketch_add(id, solid_engine::Outline::Rect { center: [0.; 2], size: [4., 6.] }).unwrap();
        s.set_input_rows(if reversed { vec![b, id] } else { vec![id, b] });
        let before = s.doc.items().to_vec();
        s.build_extrusion_for_test(Feature::Extrude);
        assert_eq!(s.inputs().rows().len(), 1);
        let tool = s.inputs().rows()[0];
        assert!(matches!(s.doc.item(tool).unwrap().kind, Kind::Extrude { sketch, .. } if sketch == id));
        let union = s.doc.parent_of(tool).unwrap();
        assert!(matches!(s.doc.item(union).unwrap().kind, Kind::Combine { mode: CombineMode::Union, .. }));
        assert_eq!(s.doc.inputs_of(union)[0].id, b);
        assert!((rebuild(&mut s, union).volume - 24240.).abs() < 1e-6);
        s.doc.undo();
        assert_eq!(s.doc.items(), before);
        s.doc.redo();
        assert!(s.doc.item(union).is_some());
    }
}

#[test]
fn the_hole_depth_accepts_numbers_empty_and_through_and_keeps_invalid_edits_out_of_history() {
    let (mut s, b, mesh) = box_scene();
    pick_face(&mut s, b, top(&mesh), [0., 10., 0.]);
    let id = create(&mut s, Finish::Hole);
    for (text, expected) in [("4.5", Some(4.5)), ("", None), (" 6,25 ", Some(6.25)), (" Through ", None), ("Blind", Some(10.)),
        ("Blind", Some(10.)), ("Through All", None), ("3", Some(3.)), ("blind", Some(3.))] {
        apply_field(&mut s.doc, id, Field::Size(1), text);
        let item = s.doc.item(id).unwrap();
        assert!(matches!(item.kind,Kind::Hole {depth,..} if depth==expected));
        let shown = expected.map(show_number).unwrap_or("Through All".into());
        assert_eq!(sketch_ui::params(item, None), [("Diameter", "5".into()), ("Depth", shown)]);
    }
    let rev = s.doc.revision();
    for bad in ["-1", "0", "NaN", "Infinity", "four"] {
        apply_field(&mut s.doc, id, Field::Size(1), bad);
    }
    assert_eq!(s.doc.revision(), rev);
}

#[test]
fn modifier_parameters_suppression_and_removal_edit_the_selected_feature_in_single_steps() {
    for (tool, label, value) in [
        (Finish::Fillet, "Radius", "3"),
        (Finish::Chamfer, "Size", "2"),
        (Finish::Shell, "Thickness", "3"),
        (Finish::Hole, "Diameter", "6"),
    ] {
        let (mut s, b, mesh) = box_scene();
        if matches!(tool, Finish::Shell | Finish::Hole) {
            pick_face(&mut s, b, top(&mesh), [0., 10., 0.]);
        }
        let f = create(&mut s, tool);
        let old = s.doc.items().to_vec();
        assert!(apply_field(&mut s.doc, f, Field::Size(0), value).contains(label));
        assert_eq!(sketch_ui::params(s.doc.item(f).unwrap(), None)[0], (label, value.into()));
        s.doc.undo();
        assert_eq!(s.doc.items(), old);
        s.suppress_selected(true);
        assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == f).unwrap().name, format!("{tool:?} 1 (suppressed)"));
        assert!((rebuild(&mut s, f).volume - 24000.).abs() < 1e-6);
        s.suppress_selected(false);
        assert!(!s.doc.item(f).unwrap().suppressed);
        s.doc.undo();
        assert!(s.doc.item(f).unwrap().suppressed);
        s.doc.undo();
        assert_eq!(s.doc.items(), old);
        assert_eq!(s.remove_feature(), format!("{tool:?} 1 removed. Box 1 is back"));
        assert_eq!(s.inputs().rows(), [b]);
        assert_eq!(s.doc.roots().len(), 1);
        s.doc.undo();
        assert_eq!(s.doc.items(), old);
    }
}

#[test]
fn a_failed_modifier_edit_keeps_the_previous_root_mesh_and_marks_the_failed_row_even_when_nested() {
    for nested in [false, true] {
        let (mut s, _, _) = box_scene();
        let f = create(&mut s, Finish::Fillet);
        let root = if nested {
            let other = s.doc.add(ShapeKind::Box);
            s.doc.combine(CombineMode::Union, &[f, other]).unwrap()
        } else {
            f
        };
        s.next_job();
        let good = rebuild(&mut s, root);
        s.nested_job();
        apply_field(&mut s.doc, f, Field::Size(0), "200");
        let job = s.next_job().expect("size edit must schedule a rebuild");
        let reply = evaluate(job);
        let (id, result) = reply.bodies.into_iter().find(|(id, _)| *id == root).unwrap();
        let reason = result.as_ref().unwrap_err().message.clone();
        assert!(s.accept_body(id, result).unwrap().contains(&reason));
        if let Some(job) = s.nested_job() {
            for (id, result) in evaluate(job).bodies {
                s.accept_measure(id, result);
            }
        }
        assert!(s.tree_rows().iter().any(|row| row.id == f && row.name.ends_with("(failed)")));
        assert!(Arc::ptr_eq(&s.bodies[&root].mesh, &good));
        assert!(!s.bodies[&root].current);
        assert!(s.prepare_stl().unwrap_err().contains(&reason));
    }
}

#[test]
fn the_finished_bracket_rebuilds_its_pocket_and_through_holes_after_a_radius_edit() {
    use std::f64::consts::PI;
    let mut s = State::default();
    s.tool = Tool::Select;
    let profile = s.doc.add_sketch(Plane::Xz);
    s.doc.sketch_add(profile, sketch_tools::parse_path("0,0; 80,0; 80,20; 20,20; 20,40; 0,40").unwrap()).unwrap();
    s.set_input_rows(vec![profile]);
    s.make_feature(Feature::Extrude);
    let plate = s.inputs().rows()[0];
    let circle = s.doc.add_sketch(Plane::Xz);
    s.doc.sketch_add(circle, solid_engine::Outline::Circle { center: [10., 10.], radius: 4. }).unwrap();
    s.set_input_rows(vec![plate, circle]);
    s.build_cut_for_test();
    let bracket = s.inputs().rows()[0];
    let mesh = rebuild(&mut s, bracket);
    let bracket_volume = (80. * 20. + 20. * 20. - PI * 16.) * 10.;
    let close = |actual: f64, want: f64| assert!((actual - want).abs() < 2., "{actual} mm3, expected {want} mm3");
    close(mesh.volume, bracket_volume);
    let i =
        mesh.edge_info.iter().position(|e| solid_viewport::math::length(sub(e.middle, [80., 5., 0.])) < 1e-6).unwrap();
    s.pick_part(Some(edge(bracket, i as u32)), false);
    let fillet = create(&mut s, Finish::Fillet);
    apply_field(&mut s.doc, fillet, Field::Size(0), "5");
    let mesh = rebuild(&mut s, fillet);
    let rounded = |r: f64| bracket_volume - (1. - PI / 4.) * r * r * 10.;
    close(mesh.volume, rounded(5.));
    pick_face(&mut s, fillet, top(&mesh), [40., 10., -10.]);
    s.sketch_on_face().unwrap();
    let pocket = s.inputs().rows()[0];
    s.doc.sketch_add(pocket, solid_engine::Outline::Rect { center: [40., 10.], size: [20., 10.] }).unwrap();
    let hint = s.finish_sketch();
    assert!(hint.contains("Extrude adds to the support body") && hint.contains("Separate body"), "{hint}");
    s.edit_sketch();
    assert_eq!(s.finish_sketch(), hint, "an edited face sketch has the same extrusion choices");
    // With Separate body ticked the status no longer says that Extrude adds to the support.
    assert!(s.doc.set_separate_body(pocket, true));
    s.edit_sketch();
    let separate = s.finish_sketch();
    assert!(separate.ends_with(crate::features::separate_body_note(true)) && !separate.contains("adds to the support"), "{separate}");
    assert!(s.doc.set_separate_body(pocket, false));
    s.set_input_rows(vec![pocket, fillet]);
    s.build_cut_for_test();
    let cut = s.inputs().rows()[0];
    let extrude = s.doc.inputs_of(cut)[1].id;
    assert_eq!(apply_field(&mut s.doc, extrude, Field::Size(0), "4"), "Depth 4 mm");
    let mesh = rebuild(&mut s, cut);
    close(mesh.volume, rounded(5.) - 20. * 10. * 4.);
    // The pocket floor is also upward-facing. Choose the plane at y = 10.
    let top_face = mesh
        .face_info
        .iter()
        .position(|f| f.normal.is_some_and(|n| n[1] > 0.99999) && (f.middle[1] - 10.).abs() < 1e-6)
        .unwrap();
    pick_face(&mut s, cut, top_face, [65., 10., -10.]);
    let hole = create(&mut s, Finish::Hole);
    apply_field(&mut s.doc, hole, Field::Size(0), "6");
    let finished = |r| rounded(r) - 800. - PI * 3. * 3. * 10.;
    close(rebuild(&mut s, hole).volume, finished(5.));
    let box_id = s.doc.add(ShapeKind::Box);
    let box_mesh = rebuild(&mut s, box_id);
    pick_face(&mut s, box_id, top(&box_mesh), [0., 10., 0.]);
    let shell = create(&mut s, Finish::Shell);
    assert!((s.bodies[&shell].mesh.volume - (24000. - 36. * 18. * 26.)).abs() < 140.);
    apply_field(&mut s.doc, fillet, Field::Size(0), "3");
    let rebuilt = rebuild(&mut s, hole);
    close(rebuilt.volume, finished(3.));
    solid_engine::write_stl(&[(&rebuilt, solid_engine::placement_matrix([0.; 3], [0.; 3]))], &mut Vec::new()).unwrap();
    assert_eq!(s.doc.roots().len(), 2);
}

#[test]
fn the_worker_validates_the_exact_solid_the_document_will_rebuild() {
    for tool in MODIFIERS {
        let (mut s, b, mesh) = box_scene();
        s.doc.set_position(b, [37., 9., 41.]);
        s.doc.set_rotation(b, [80., 42., 12.]);
        if matches!(tool, Finish::Shell | Finish::Hole) {
            pick_face(&mut s, b, top(&mesh), [2., 10., 3.]);
        }
        let job = s.modifier_job(tool).unwrap();
        let mut preview = job.bodies[0].1.clone();
        let reply = evaluate(job);
        let mesh = reply.bodies[0].1.as_ref().unwrap().clone();
        let Solid::Tagged {tag,..} = &mut preview else { panic!("expected a tagged command") };
        tag.capture=false;
        tag.set_face_hit(None);
        tag.picks=mesh.captured.clone();
        s.finish_modifier(reply.into()).unwrap();
        let saved=s.doc.tagged_solid_of(s.inputs().rows()[0]).unwrap();
        assert_eq!(saved, preview);
        assert_eq!(MeshEngine::new().build(&saved).unwrap().volume,mesh.volume);
    }
}

#[test]
fn hole_fields_move_the_stored_pick_on_its_face_and_refuse_a_point_outside() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, body, mesh) = box_scene();
    pick_face(&mut s, body, top(&mesh), [-8., 10., -3.]);
    let id = create(&mut s, Finish::Hole);
    s.accept_measure(body, Ok(mesh));
    app.s = s;
    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "-8");
    assert_eq!(app.ui.text_input(&cx, ids!(param3)).text(), "3");
    let before = app.s.doc.items().to_vec();
    let set_x = |app: &mut App, cx: &mut Cx, text: &str| {
        app.ui.text_input(cx, ids!(param2)).set_text(cx, text);
        app.commit_fields(cx, None);
    };
    set_x(&mut app, &mut cx, "21");
    assert_eq!(app.s.doc.items(), before);
    set_x(&mut app, &mut cx, "7");
    let Kind::Hole { at, .. } = app.s.doc.item(id).unwrap().kind else { panic!() };
    assert_eq!(at.point, [7., 10., -3.]);
    app.s.doc.undo();
    assert_eq!(app.s.doc.items(), before);
}

#[test]
fn centre_uses_just_the_picked_boss_even_with_another_top_in_the_same_plane() {
    let mut s = State::default();
    let base = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(base, Shape::Box { width: 80., height: 8., depth: 30. });
    s.doc.set_position(base, [0., 4., 0.]);
    let mut inputs = vec![base];
    for x in [-20., 20.] {
        let boss = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_shape(boss, Shape::Cylinder { radius: 8., height: 12. });
        s.doc.set_position(boss, [x, 10., 0.]);
        inputs.push(boss);
    }
    let pair = s.doc.combine(CombineMode::Union, &inputs).unwrap();
    let hole = s.doc.hole(pair, 3., None, FacePick { point: [22., 16., 3.], normal: [0., 1., 0.] }).unwrap();
    // Use the ordinary nested request. A point-only legacy Hole acquires its first
    // durable name when Centre is pressed on this input.
    let job = s.nested_job().unwrap();
    let recipe = &job.bodies.iter().find(|(id,_)|*id==pair).unwrap().1;
    s.accept_measure(pair,MeshEngine::new().build(recipe));
    let face = s.hole_face(hole).unwrap();
    let before = s.doc.items().to_vec();
    // Also outside the circle but inside its rectangular extent.
    face.place(&mut s.doc, hole, Some((0, "7.9")));
    assert_eq!(s.doc.items(), before);
    face.place(&mut s.doc, hole, None);
    let Kind::Hole { at, .. } = s.doc.item(hole).unwrap().kind else { panic!() };
    // The centre now comes from the boss's own axis, which its turned frame rounds by 1e-16.
    assert!((0..3).all(|i| (at.point[i] - [20., 16., 0.][i]).abs() < 1e-12), "{:?}", at.point);
    assert!(s.doc.item(hole).unwrap().pick_names[0].as_ref().unwrap().is_centred());
    s.doc.undo();
    assert_eq!(s.doc.items(), before);
}

#[test]
fn a_command_on_a_preview_saves_the_exact_edge_in_its_single_undo_step() {
    let (mut s, body, _) = box_scene();
    let preview = MeshEngine::mesh_only().build(&s.doc.solid_of(body).unwrap());
    s.accept_body(body, preview);
    s.pick_part(Some(edge(body, 0)), false);
    let before = s.doc.items().to_vec();
    let job = s.modifier_job(Finish::Fillet).unwrap();
    let mut worker = MeshEngine::for_command();
    let mesh = worker.build(&job.bodies[0].1).unwrap();
    s.finish_modifier(Built {revision:job.revision,bodies:vec![(body,Ok(mesh))]}.into()).unwrap();
    let id=s.inputs().rows()[0];
    assert!(s.doc.item(id).unwrap().pick_names.first().is_some_and(Option::is_some));
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(),before);
    assert!(s.doc.redo());
    assert!(s.doc.item(id).unwrap().pick_names[0].is_some());
}

#[test]
fn typing_on_a_thin_distant_face_rejects_its_extension_before_editing() {
    let mut s = State::default();
    let mut boxes = Vec::new();
    for (height, depth) in [(10., 20.), (5., 5.)] {
        let id = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(id, Shape::Box { width: 0.25, height, depth });
        s.doc.set_position(id, [1e7, 0., 0.]);
        boxes.push(id);
    }
    let stock = s.doc.combine(CombineMode::Union, &boxes).unwrap();
    let at = FacePick { point: [1e7, 5., 0.], normal: [0., 1., 0.] };
    let hole = s.doc.hole(stock, 0.1, Some(1.), at).unwrap();
    let mesh = MeshEngine::mesh_only().build(&s.doc.solid_of(stock).unwrap()).unwrap();
    s.accept_measure(stock, Ok(mesh));
    let face = s.hole_face(hole).unwrap();
    let before = s.doc.revision();
    assert_eq!(face.place(&mut s.doc, hole, Some((1, "100"))), "The hole centre must lie on its picked face");
    assert_eq!(s.doc.revision(), before);
    face.place(&mut s.doc, hole, Some((0, "10000000.08")));
    assert!(s.doc.revision() > before);
}

#[test]
fn centring_and_typing_keep_the_drill_on_the_inclined_upper_plate() {
    let mut s = State::default();
    let mut inputs = Vec::new();
    for (width, height, position, tilt) in [
        (40., 4., [0.; 3], 0.), (24., 4., [0., 14., 0.], 1.), (3., 14., [-9., 7., 0.], 0.),
    ] {
        let id = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(id, Shape::Box { width, height, depth: 30. });
        s.doc.set_position(id, position);
        s.doc.set_rotation(id, [0., 0., tilt]);
        inputs.push(id);
    }
    let stock = s.doc.combine(CombineMode::Union, &inputs).unwrap();
    let mesh = rebuild(&mut s, stock);
    let at = FacePick { point: [5., 16., 0.], normal: [0., 1., 0.] };
    let hole = s.doc.hole(stock, 3., Some(2.), at).unwrap();
    s.accept_measure(stock, Ok(mesh));
    for edit in [Some((0, "3")), None] {
        s.hole_face(hole).unwrap().place(&mut s.doc, hole, edit);
        let Kind::Hole { at: placed, .. } = s.doc.item(hole).unwrap().kind else { panic!() };
        let expected = 14. + 2. / 1f64.to_radians().cos() + placed.point[0] * 1f64.to_radians().tan();
        assert!((placed.point[1] - expected).abs() < 1e-7, "{placed:?}");
        assert_eq!(placed.normal, at.normal);
    }
}

#[test]
fn empty_hole_coordinates_answer_as_sizes_do_and_signed_zero_reads_zero() {
    let (mut s, b, mesh) = box_scene();
    pick_face(&mut s, b, top(&mesh), [2., 10., 1.]);
    let hole = create(&mut s, Finish::Hole);
    s.accept_measure(b, Ok(mesh));
    let face = s.hole_face(hole).unwrap();
    let rev = s.doc.revision();
    for axis in 0..2 {
        assert_eq!(face.place(&mut s.doc, hole, Some((axis, "  "))),
                   apply_field(&mut s.doc, hole, Field::Size(0), "  "));
    }
    assert_eq!(s.doc.revision(), rev);
    assert_eq!(face.place(&mut s.doc, hole, Some((0, "-0"))), "X 0 mm");
}

#[test]
fn a_hole_command_retires_the_previous_panel_before_another_keystroke() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, b, mesh) = box_scene();
    pick_face(&mut s, b, top(&mesh), [0., 10., 0.]);
    let first = create(&mut s, Finish::Hole);
    let mesh = rebuild(&mut s, first);
    pick_face(&mut s, first, top(&mesh), [8., 10., 0.]);
    app.s = s;
    app.refresh_panels(&mut cx);
    assert!(app.command(&mut cx, Command::Finish(Finish::Hole)));
    let revision = app.s.doc.revision();
    app.ui.text_input(&cx, ids!(param0)).set_text(&mut cx, "8");
    app.commit_fields(&mut cx, None);
    assert_eq!(app.s.doc.revision(), revision, "the previous Diameter accepted typing");
    assert!(app.ui.label(&cx, ids!(selection_note)).text().contains("Building Hole"));
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.inputs().rows() == [first] {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
    }
    assert_eq!(app.ui.text_input(&cx, ids!(name)).text(), "Hole 2");
    assert!(matches!(app.s.doc.item(first).unwrap().kind, Kind::Hole { diameter: 5., .. }));
}

#[test]
fn hole_offsets_have_no_editable_field_until_the_source_face_is_available() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, body, mesh) = box_scene();
    pick_face(&mut s, body, top(&mesh), [3., 10., 0.]);
    let hole = create(&mut s, Finish::Hole);
    app.s = s;
    app.refresh_panels(&mut cx);
    let before = app.s.doc.revision();
    for path in [ids!(param2), ids!(param3)] {
        assert!(!app.ui.widget(&cx, path).visible());
        app.ui.text_input(&cx, path).set_text(&mut cx, "8");
    }
    app.commit_fields(&mut cx, None);
    assert_eq!(app.s.doc.revision(), before);
    app.s.nested_builds.pending.insert(body);
    let preview = MeshEngine::mesh_only().build(&app.s.doc.solid_of(body).unwrap()).unwrap();
    app.s.accept_measure(body, Ok(preview));
    app.refresh_panels(&mut cx);
    assert!(!app.ui.widget(&cx, ids!(param2)).visible(), "the input face is still being refined");
    app.s.nested_builds.finish(body);
    app.s.accept_measure(body, Ok(mesh));
    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert!(app.ui.widget(&cx, ids!(param2)).visible());
    assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "3");
    assert_eq!(app.s.props_item, Some(hole));
}

#[test]
fn drilling_a_finished_body_keeps_its_face_ready_for_the_new_hole() {
    let (mut s, body, mesh) = box_scene();
    s.root_builds.finish(body);
    pick_face(&mut s, body, top(&mesh), [3., 10., 0.]);
    let hole = create(&mut s, Finish::Hole);
    s.next_job();
    s.nested_job();
    let face = s.hole_face(hole).expect("the picked source face was already final");
    let Kind::Hole { at, .. } = s.doc.item(hole).unwrap().kind else { unreachable!() };
    assert_eq!(face.coordinates(at), [3., 0.]);
}

#[test]
fn a_pending_hole_commits_its_requested_recipe_when_refinement_renumbers_its_face() {
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    let solid = s.doc.solid_of(id).unwrap();
    let preview = MeshEngine::mesh_only().build(&solid).unwrap();
    let exact = MeshEngine::new().build(&solid).unwrap();
    let point = [0., 10., 0.];
    let normal = [0., 1., 0.];
    let old = preview.face_at(point, normal).unwrap();
    assert_ne!(Some(old), exact.face_at(point, normal));
    s.accept_body(id, Ok(preview));
    s.pick_part(Some(PickedPart { body: id, part: Part::Face(old), point, normal }), false);
    let reply = evaluate(s.modifier_job(Finish::Hole).unwrap());
    s.accept_body(id, Ok(exact));
    assert_eq!(s.finish_modifier(reply.into()).as_deref(), Some("Created Hole 1"));
    assert!(s.doc.undo());
    assert_eq!(s.doc.items().len(), 1);
}

#[test]
fn a_delivered_hole_input_prepares_its_missing_face_fields_off_the_ui_thread() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    let at = FacePick { point: [-8., 10., -3.], normal: [0., 1., 0.] };
    let hole = app.s.doc.hole(id, 3., None, at).unwrap();
    app.s.set_input_rows(vec![hole]);
    app.document_changed(&mut cx);
    let before = hole_position::FACE_BUILDS.with(|n| n.get());
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.shown_hole_face.is_none() {
        assert!(std::time::Instant::now() < deadline);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "-8");
    assert_eq!(hole_position::FACE_BUILDS.with(|n| n.get()), before, "triangulated input scanned on the UI thread");
}

#[test]
fn snapping_a_preview_hole_across_a_gap_cannot_name_the_other_plates_face() {
    let mut s = State::default();
    let mut plates = Vec::new();
    for x in [-5.4, 5.8] {
        let plate = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(plate, solid_model::Shape::Box { width:11., height:10., depth:40. });
        s.doc.set_position(plate, [x,0.,0.]);
        plates.push(plate);
    }
    let id = s.doc.combine(CombineMode::Union, &plates).unwrap();
    let preview = MeshEngine::mesh_only().build(&s.doc.solid_of(id).unwrap()).unwrap();
    let point = [0.4,5.,0.];
    let face = preview.face_at(point,[0.,1.,0.]).unwrap();
    s.accept_body(id, Ok(preview));
    pick_face(&mut s,id,face as usize,point);
    let before = s.doc.revision();
    let reply = evaluate(s.modifier_job(Finish::Hole).unwrap());
    let status = s.finish_modifier(reply.into()).unwrap();
    assert!(status.contains("outside its named face"), "{status}");
    assert_eq!(s.doc.revision(), before);
}

#[test]
fn the_first_radius_edit_can_preview_with_the_commands_verified_edge() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, id, _) = box_scene();
    s.pick_part(Some(edge(id,0)), false);
    let finish = create(&mut s, Finish::Fillet);
    s.next_job().unwrap();
    s.doc.set_fillet(finish, 3.);
    let (wake, ready) = std::sync::mpsc::channel();
    s.worker = Some(DisplayWorker::new(move || { let _ = wake.send(()); }));
    app.s = s;
    app.document_changed(&mut cx);
    ready.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    let (preview, final_answer) = app.s.worker.as_ref().unwrap().poll().unwrap();
    assert!(!final_answer);
    assert!(preview.bodies.iter().any(|(id,result)| *id == finish && result.as_ref().is_ok_and(|m| !m.exact)));
}

#[test]
fn a_named_holes_xy_fields_and_centre_edit_its_current_rotated_face() {
    let (mut s, plate, mesh) = box_scene();
    pick_face(&mut s,plate,top(&mesh),[12.,10.,0.]);
    let hole = create(&mut s, Finish::Hole);
    s.doc.set_rotation(plate, [0.,90.,0.]);
    let mut engine = MeshEngine::new();
    s.hole_inputs.insert(plate, MeshEngine::mesh_only().build(&s.doc.solid_of(plate).unwrap()).unwrap());
    assert!(s.hole_face(hole).is_none(), "a preview cannot verify the named entry");
    s.hole_inputs.insert(plate, engine.build(&s.doc.tagged_solid_of(plate).unwrap()).unwrap());
    let face = s.hole_face(hole).unwrap();
    let Kind::Hole { at,.. } = s.doc.item(hole).unwrap().kind else { panic!("expected a hole") };
    let xy = face.coordinates(at);
    assert!((xy[0]-12.).abs()<1e-8 && xy[1].abs()<1e-8, "{xy:?}");
    let original = s.doc.items().to_vec();
    face.place(&mut s.doc,hole,Some((0,"3")));
    let drilled = engine.build(&s.doc.solid_of(hole).unwrap()).unwrap();
    let removed = std::f64::consts::PI*2.5_f64.powi(2)*20.;
    assert!(drilled.centre[0].abs()<1e-7);
    assert!((drilled.centre[2]-3.*removed/drilled.volume).abs()<1e-7);
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(),original);
    face.place(&mut s.doc,hole,None);
    let centred = engine.build(&s.doc.solid_of(hole).unwrap()).unwrap();
    assert!(centred.centre[0].abs()<1e-7 && centred.centre[2].abs()<1e-7);
}

#[test]
fn the_created_hole_notice_waits_for_editable_coordinates_and_preserves_newer_feedback() {
    for other_status in [false, true] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let (mut s, b, mesh) = box_scene();
        pick_face(&mut s, b, top(&mesh), [3., 10., 0.]);
        let reply = evaluate(s.modifier_job(Finish::Hole).unwrap());
        app.s = s;
        app.apply_feature_reply(&mut cx, ModifierReply::Finish(reply.into()), State::modifier_reply);
        assert!(!app.ui.widget(&cx, ids!(param2)).visible());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Preparing Hole 1 coordinates");
        if other_status { app.status(&mut cx, "Edit cancelled"); }
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.shown_hole_face.is_none() {
            assert!(std::time::Instant::now() < deadline);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        assert!(app.ui.widget(&cx, ids!(param3)).visible());
        assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "3");
        assert_eq!(app.ui.label(&cx, ids!(status)).text(),
                   if other_status { "Edit cancelled" } else { "Created Hole 1" });
    }
}

#[test]
fn a_named_hole_edited_and_saved_in_mesh_mode_reopens_on_the_same_drill_axis() {
    const CHILD: &str = "SOLID_HOLE_EDIT_FILE";
    if let Some(file) = std::env::var_os(CHILD) {
        let mut s=State::default();
        s.doc=Document::open(file.as_ref()).unwrap();
        let source=MeshEngine::new().build(&s.doc.tagged_solid_of(1).unwrap()).unwrap();
        assert!(!source.exact);
        s.hole_inputs.insert(1,source);
        let face=s.hole_face(2).unwrap();
        face.place(&mut s.doc,2,None);
        face.place(&mut s.doc,2,Some((0,"10")));
        s.doc.save(file.as_ref()).unwrap();
        return;
    }
    let (mut s,id,mesh)=box_scene();
    pick_face(&mut s,id,top(&mesh),[0.,10.,0.]);
    let hole=create(&mut s,Finish::Hole);
    s.doc.set_rotation(id,[0.,90.,0.]);
    let place = crate::tests::temp_place::TempPlace::new("hole-grid"); let file = place.join("hole-grid.solid");
    s.doc.save(&file).unwrap();
    crate::tests::run_test_in_child("finish::tests::a_named_hole_edited_and_saved_in_mesh_mode_reopens_on_the_same_drill_axis",
        std::process::Command::new(std::env::current_exe().unwrap()).env(CHILD,&file).env("SOLID_ENGINE","mesh"));
    s.doc=Document::open(&file).unwrap();
    std::fs::remove_file(file).unwrap();
    s.hole_inputs.insert(id,MeshEngine::new().build(&s.doc.tagged_solid_of(id).unwrap()).unwrap());
    let Kind::Hole{at,..}=s.doc.item(hole).unwrap().kind else {unreachable!()};
    let xy=s.hole_face(hole).unwrap().coordinates(at);
    assert!((xy[0]-10.).abs()<1e-7 && xy[1].abs()<1e-7,"{xy:?}");
    let drilled=MeshEngine::new().build(&s.doc.solid_of(hole).unwrap()).unwrap();
    assert!(drilled.exact && drilled.centre[2] > 0.1 && drilled.centre[0].abs()<1e-7);
}

#[test]
fn an_entry_outside_a_resized_named_face_keeps_its_coordinates_and_can_be_centred() {
    let (mut s,id,mesh)=box_scene();
    pick_face(&mut s,id,top(&mesh),[15.,10.,0.]);
    let hole=create(&mut s,Finish::Hole);
    s.doc.set_shape(id,Shape::Box{width:10.,height:20.,depth:30.});
    let mut engine=MeshEngine::new();
    assert!(engine.build(&s.doc.solid_of(hole).unwrap()).unwrap_err().message.contains("outside"));
    s.hole_inputs.insert(id,engine.build(&s.doc.tagged_solid_of(id).unwrap()).unwrap());
    let face=s.hole_face(hole).expect("the surviving named face can still be edited");
    face.place(&mut s.doc,hole,None);
    assert!(engine.build(&s.doc.solid_of(hole).unwrap()).unwrap().exact);
}

#[test]
fn suppressing_a_finish_exposes_the_control_to_replace_its_pick_in_place() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, b, mesh) = box_scene();
    pick_face(&mut s,b,top(&mesh),[0.,10.,0.]);
    let id = create(&mut s,Finish::Hole);
    s.doc.set_suppressed(id,true);
    app.s = s;
    app.refresh_panels(&mut cx);
    assert_eq!(app.ui.button(&cx,ids!(use_pick)).text(),"Use Pick");
    assert!(app.ui.widget(&cx,ids!(use_pick)).visible());
}

#[test]
fn choosing_a_split_cap_repairs_the_same_blind_hole_and_reopens_on_that_half() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width:60.,height:10.,depth:40. });
    s.doc.set_position(plate,[0.;3]);
    let mut engine = MeshEngine::new();
    let uncut = engine.build(&s.doc.tagged_solid_of(plate).unwrap()).unwrap();
    let original = uncut.face_name(top(&uncut)).unwrap().clone();
    let tool = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(tool,Shape::Box { width:5.,height:20.,depth:60. });
    s.doc.set_position(tool,[0.;3]);
    let cut = s.doc.combine(CombineMode::Cut,&[plate,tool]).unwrap();
    let at = FacePick {point:[20.,5.,0.],normal:[0.,1.,0.]};
    let h = s.doc.hole(cut,4.,Some(3.),at).unwrap();
    s.doc.set_pick_names(h,vec![Some(original)]);
    assert!(engine.build(&s.doc.tagged_solid_of(h).unwrap()).unwrap_err().message.contains("has split"));
    s.doc.set_suppressed(h,true);
    let input = engine.build(&s.doc.tagged_solid_of(h).unwrap()).unwrap();
    let p=[-20.,5.,0.];
    let face=input.face_at(p,at.normal).unwrap();
    s.accept_body(h,Ok(input.clone()));
    pick_face(&mut s,h,face as usize,p);
    let before=s.doc.items().to_vec();
    let work=s.repick_job().unwrap();
    assert_eq!(s.finish_modifier(evaluate(work).into()).as_deref(),Some("Updated Hole 1. Placed the hole centre at your click."));
    assert_eq!(s.doc.items().len(),before.len());
    let restored=Document::from_json(&s.doc.to_json()).unwrap();
    assert!(restored.open_notes().is_empty());
    assert!(matches!(restored.item(h).unwrap().kind,Kind::Hole {diameter:4.,depth:Some(3.),at:FacePick {point,..},..} if point==p));
    let rebuilt=engine.build(&restored.tagged_solid_of(h).unwrap()).unwrap();
    assert!(rebuilt.exact && rebuilt.centre[0]>0.);
    assert!((input.volume-rebuilt.volume-12.*std::f64::consts::PI).abs()<1e-6);
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(),before);
}

#[test]
fn choosing_the_piece_that_contains_a_hole_keeps_its_place_after_reopening() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width:60.,height:10.,depth:40. });
    s.doc.set_position(plate,[0.;3]);
    let mut engine = MeshEngine::new();
    let uncut = engine.build(&s.doc.tagged_solid_of(plate).unwrap()).unwrap();
    let original = uncut.face_name(top(&uncut)).unwrap().clone();
    let tool = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(tool,Shape::Box { width:5.,height:20.,depth:60. });
    s.doc.set_position(tool,[0.;3]);
    let cut = s.doc.combine(CombineMode::Cut,&[plate,tool]).unwrap();
    let at = FacePick {point:[20.,5.,0.],normal:[0.,1.,0.]};
    let h = s.doc.hole(cut,4.,Some(3.),at).unwrap();
    s.doc.set_pick_names(h,vec![Some(original)]);
    assert!(engine.build(&s.doc.tagged_solid_of(h).unwrap()).unwrap_err().message.contains("has split"));
    s.doc.set_suppressed(h,true);
    let input = engine.build(&s.doc.tagged_solid_of(h).unwrap()).unwrap();
    let p=[10.,5.,3.];
    let face=input.face_at(p,at.normal).unwrap();
    s.accept_body(h,Ok(input.clone()));
    pick_face(&mut s,h,face as usize,p);
    let before=s.doc.items().to_vec();
    let work=s.repick_job().unwrap();
    assert_eq!(s.finish_modifier(evaluate(work).into()).as_deref(),Some("Updated Hole 1. Kept the hole centre on the new face."));
    assert_eq!(s.doc.items().len(),before.len());
    let restored=Document::from_json(&s.doc.to_json()).unwrap();
    assert!(restored.open_notes().is_empty());
    assert!(matches!(restored.item(h).unwrap().kind,Kind::Hole {diameter:4.,depth:Some(3.),at:FacePick {point,..},..} if point==at.point));
    let rebuilt=engine.build(&restored.tagged_solid_of(h).unwrap()).unwrap();
    assert!(rebuilt.exact && rebuilt.centre[0]<0.);
    assert!((input.volume-rebuilt.volume-12.*std::f64::consts::PI).abs()<1e-6);
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(),before);
}

#[test]
fn a_nested_suppressed_finish_can_expose_its_own_input_even_when_the_parent_hides_it() {
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let (mut s,b,mesh)=box_scene();
    pick_face(&mut s,b,top(&mesh),[2.,10.,3.]);
    let hole=create(&mut s,Finish::Hole);
    let mirror=s.doc.mirror(hole,solid_engine::Plane3::Yz,80.,false).unwrap();
    s.doc.set_suppressed(hole,true);
    s.set_input_rows(vec![hole]); s.inputs_mut().parts_mut().clear();
    app.s=s;
    app.command(&mut cx,Command::UsePick);
    let recipe=app.s.root_builds.submitted.as_ref().and_then(|batch|batch.iter().find(|(id,_)|*id==hole)).expect("the repair view must request the nested input").1.clone();
    let input=MeshEngine::new().build(&recipe).unwrap();
    app.s.accept_body(hole,Ok(input.clone()));
    assert_eq!(app.s.scene_bodies().iter().map(|b|b.id).collect::<Vec<_>>(),[hole]);
    pick_face(&mut app.s,hole,top(&input),[-4.,10.,2.]);
    app.s.retain_visible_selection();
    let work=app.s.repick_job().unwrap();
    assert_eq!(app.s.finish_modifier(evaluate(work).into()).as_deref(),Some("Updated Hole 1. Kept the hole centre on the new face."));
    assert_eq!(app.s.doc.parent_of(hole),Some(mirror));
    assert!(MeshEngine::new().build(&app.s.doc.tagged_solid_of(mirror).unwrap()).unwrap().exact);
}

#[test]
fn escape_cancels_a_pending_hole_by_name_and_its_reply_cannot_replace_the_notice() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, b, mesh) = box_scene();
    pick_face(&mut s, b, top(&mesh), [3., 10., 0.]);
    app.s = s;
    let (send, ready) = std::sync::mpsc::channel();
    app.s.modifier_worker = Some(solid_engine::TaskWorker::new(Box::new(MeshEngine::for_command()),
        Box::new(move || { let _ = send.send(()); })).unwrap());
    assert!(app.command(&mut cx, Command::Finish(Finish::Hole)));
    ready.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    let revision = app.s.doc.revision();
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
    }));
    app.take_built(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Hole cancelled");
    assert!(app.s.pending_modifier.is_none());
    assert_eq!(app.s.doc.revision(), revision);
}

#[test]
fn reopening_a_fillet_with_a_deleted_edge_shows_the_surviving_extrusion() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/review-missing-line.solid")).unwrap();
    let root = app.s.doc.roots()[0].id;
    app.s.worker = Some(crate::display_worker());
    app.document_changed(&mut cx);
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        app.take_built(&mut cx);
        if app.s.failures.contains_key(&root) && app.s.bodies.get(&root).is_some_and(|b| b.current && (b.mesh.volume-24000.).abs()<1e-6) { break; }
        assert!(std::time::Instant::now() < deadline, "failed Fillet has no surviving 24000 mm3 extrusion: {:?}", app.s.failures);
        std::thread::yield_now();
    }
    let source = app.s.doc.inputs_of(root)[0];
    let fresh = MeshEngine::new().build(&app.s.doc.solid_of(source.id).unwrap()).unwrap();
    assert_eq!(app.s.bodies[&root].mesh.exact, fresh.exact, "use the same evaluator as the fresh surviving body");
    assert_eq!(app.s.scene_bodies()[0].id, root);
}

#[test]
fn a_chamfer_above_a_failed_fillet_builds_on_the_surviving_placed_body() {
    let mut doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/review-missing-line.solid")).unwrap();
    let fillet = doc.roots()[0].id;
    let chamfer = doc.chamfer(fillet, 1., vec![]).unwrap();
    doc.set_position(fillet, [7., 2., 3.]);
    let mut engine = MeshEngine::new();
    let below = crate::combine::surviving_body(&doc, chamfer, &mut engine, &|| false).unwrap();
    doc.set_suppressed(fillet, true);
    let chamfered = engine.build(&doc.tagged_solid_of(chamfer).unwrap()).unwrap();
    assert_eq!(below.volume, chamfered.volume);
    assert!(below.volume < 24000.);
    let extrusion = doc.inputs_of(fillet)[0];
    let stock = engine.build(&doc.solid_of(extrusion.id).unwrap()).unwrap();
    for axis in 0..3 {
        assert!((below.centre[axis] - stock.centre[axis] - [7., 2., 3.][axis]).abs() < 1e-6);
    }
}

#[test]
fn finishing_a_reopened_sketch_on_the_bracket_scans_no_body_triangles_on_the_ui_thread() {
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../samples/bracket.solid")).unwrap();
    let root = s.doc.roots()[0].id;
    let mesh = rebuild(&mut s, root);
    let sketch = s.doc.add_sketch_placed(solid_engine::Plane::Xz, [0., 10., 0.], [0.; 3]).unwrap();
    s.doc.sketch_add(sketch, solid_engine::Outline::Rect { center: [32., 5.], size: [4., 4.] }).unwrap();
    s.set_input_rows(vec![sketch]);
    let mut times = Vec::new();
    HINT_FACE_SCANS.with(|count| count.set(0));
    for _ in 0..21 {
        s.edit_sketch();
        let start = std::time::Instant::now();
        std::hint::black_box(s.finish_sketch());
        times.push(start.elapsed().as_nanos());
    }
    times.sort_unstable();
    let scans = HINT_FACE_SCANS.with(|count| count.get());
    eprintln!("Finish Sketch on bracket: {} triangles, median {} ns, {} UI face scans in 21 finishes", mesh.indices.len()/3, times[10], scans);
    assert_eq!(scans, 0);
}

#[test]
fn the_face_hint_worker_distinguishes_a_surface_from_an_interior_plane_and_preserves_new_status() {
    for (height, interrupted) in [(20., false), (15., false), (20., true)] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let (mut s, _, _) = box_scene();
        let id = s.doc.add_sketch_placed(solid_engine::Plane::Xz, [0., height, 0.], [0.; 3]).unwrap();
        s.doc.sketch_add(id, solid_engine::Outline::Rect { center: [0.; 2], size: [2.; 2] }).unwrap();
        s.set_input_rows(vec![id]);
        s.edit_sketch();
        app.s = s;
        app.sketch_command(&mut cx, SketchCommand::Finish);
        assert!(app.pending_sketch_hint.is_some());
        if interrupted { app.status(&mut cx, "Selected Box 1"); }
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.pending_sketch_hint.is_some() {
            assert!(std::time::Instant::now() < until);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        let message = app.ui.label(&cx, ids!(status)).text();
        if interrupted { assert_eq!(message, "Selected Box 1"); }
        else if height == 20. { assert!(message.ends_with(features::FACE_HINT), "{message}"); }
        else { assert!(message.ends_with(features::BODY_HINT), "{message}"); }
    }
}

#[test]
fn a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, plate, mesh) = box_scene();
    pick_face(&mut s, plate, top(&mesh), [16., 10., 0.]);
    let hole = create(&mut s, Finish::Hole);
    let mut s = State { doc: Document::from_json(&s.doc.to_json()).unwrap(), ..State::default() };
    s.doc.set_shape(plate, Shape::Box { width: 20., height: 20., depth: 30. });
    s.worker = Some(display_worker());
    app.s = s;
    app.document_changed(&mut cx);
    let new = Command::Discard(Discard::New);
    assert!(!app.command(&mut cx, new));
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.s.failures.contains_key(&hole) {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert!(app.ui.label(&cx, ids!(status)).text().contains("outside its named face"));
    assert!(app.command(&mut cx, new), "the worker disarmed the first New");
    assert!(app.s.doc.items().is_empty());
}

#[test]
fn a_feature_reply_and_its_field_retry_preserve_a_newer_discard_request() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (s, plate, _) = box_scene();
    app.s = s;
    app.document_changed(&mut cx);
    let command = Command::Finish(Finish::Fillet);
    assert!(app.command(&mut cx, command));
    let close = Command::Discard(Discard::Close);
    assert!(!app.command(&mut cx, close));
    // The already-rendered field is committed by the reply, which retries the original command.
    app.ui.text_input(&cx, ids!(param0)).set_text(&mut cx, "48");
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.inputs().rows() == [plate] {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert!(app.command(&mut cx, close), "a background retry or revision change disarmed Close");
}

// Queue a fence after the current geometry jobs and read the counter on that worker.
fn drain_hole_worker(cx: &Cx, app: &App) -> usize {
    let (done, ready) = std::sync::mpsc::channel();
    app.ui.solid_viewport(cx, ids!(viewport)).prepare_replacement(move || {
        done.send(hole_position::FACE_BUILDS.with(|n| n.get())).unwrap();
    });
    ready.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap()
}

#[test]
fn selecting_a_hole_on_the_bracket_never_scans_its_cached_input_on_the_ui_thread() {
    use std::time::Instant;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(include_str!("../../../samples/bracket.solid")).unwrap();
    let bracket = app.s.doc.roots()[0].id;
    let hole = app.s.doc.items().iter().find(|i| i.name == "Hole 1").unwrap().id;
    let Kind::Hole { source, .. } = app.s.doc.item(hole).unwrap().kind else { unreachable!() };
    let outer = app.s.doc.hole(bracket, 3., None, FacePick { point: [27., 10., 5.], normal: [0., 1., 0.] }).unwrap();
    let scans = hole_position::FACE_BUILDS.with(|n| n.get());
    for (input, selected) in [(source, hole), (bracket, outer)] {
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(input).unwrap()).unwrap();
        let triangles = mesh.indices.len() / 3;
        app.s.hole_inputs.insert(input, mesh);
        let mut times = Vec::new();
        let mut publish = Vec::new();
        for _ in 0..31 {
            app.s.inputs_mut().rows_mut().clear();
            app.refresh_panels(&mut cx);
            app.s.set_input_rows(vec![selected]);
            let start = Instant::now();
            app.refresh_panels(&mut cx);
            times.push(start.elapsed().as_nanos());
            if app.s.shown_hole_face.is_none() {
                // Drain the serial geometry queue outside both UI measurements.
                drain_hole_worker(&cx, &app);
            }
            let start = Instant::now();
            app.take_built(&mut cx);
            publish.push(start.elapsed().as_nanos());
            assert!(app.s.shown_hole_face.is_some());
            assert!(app.ui.widget(&cx, ids!(centre_hole)).visible());
        }
        times.sort_unstable();
        publish.sort_unstable();
        eprintln!("bracket input {input}, {triangles} triangles, median UI selection {} ns, publication {} ns",
            times[15], publish[15]);
    }
    assert_eq!(hole_position::FACE_BUILDS.with(|n| n.get()) - scans, 0, "face scans on the UI thread");
}

#[test]
fn hole_panel_replies_follow_the_selected_hole_its_input_and_its_revision() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, body, mesh) = box_scene();
    pick_face(&mut s, body, top(&mesh), [-8., 10., -3.]);
    let hole = create(&mut s, Finish::Hole);
    s.accept_measure(body, Ok(mesh));
    app.s = s;
    let initial = drain_hole_worker(&cx, &app);
    app.refresh_panels(&mut cx);
    app.refresh_panels(&mut cx);
    assert_eq!(drain_hole_worker(&cx, &app), initial + 1, "duplicate pending scan");

    // The reply has arrived, but the user has selected the box before it is published.
    app.s.set_input_rows(vec![body]);
    app.refresh_panels(&mut cx);
    app.take_built(&mut cx);
    assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "30");
    assert!(!app.ui.widget(&cx, ids!(centre_hole)).visible());

    app.s.set_input_rows(vec![hole]);
    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx, &app);
    app.s.doc.set_hole_pick(hole, FacePick { point: [6., 10., 1.], normal: [0., 1., 0.] });
    assert!(app.take_hole_fields().is_none(), "accepted coordinates from an earlier document revision");

    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx, &app);
    let good = app.s.hole_inputs[&body].clone();
    app.s.hole_inputs.insert(body, MeshEngine::new().build(&Solid::Sphere { radius: 1. }).unwrap());
    assert!(app.take_hole_fields().is_none(), "accepted coordinates from a replaced input mesh");
    app.refresh_panels(&mut cx);
    let scans = drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert!(!app.ui.widget(&cx, ids!(param2)).visible());
    app.refresh_panels(&mut cx);
    assert_eq!(drain_hole_worker(&cx, &app), scans, "repeated the unavailable-face scan");

    app.s.hole_inputs.insert(body, good);
    app.refresh_panels(&mut cx);
    app.ui.text_input(&cx, ids!(param0)).set_text(&mut cx, "7.5");
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert!(app.s.shown_hole_face.is_some());
    assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "7.5", "overwrote a typed diameter");
    app.refresh_panels(&mut cx);
    assert_eq!(drain_hole_worker(&cx, &app), scans + 1, "repeated the completed scan");
}

#[test]
fn another_delivery_for_a_ready_hole_does_not_replace_an_offset_being_typed() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, body, mesh) = box_scene();
    pick_face(&mut s, body, top(&mesh), [3., 10., 0.]);
    create(&mut s, Finish::Hole);
    s.accept_measure(body, Ok(mesh));
    app.s = s;
    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "3");
    app.ui.text_input(&cx, ids!(param2)).set_text(&mut cx, "7.25");
    let previous = app.s.hole_inputs[&body].clone();
    app.s.nested_worker = Some(display_worker());
    app.s.nested_builds.pending.insert(body);
    app.s.nested_worker.as_ref().unwrap().submit(Job {
        revision: app.s.nested_builds.revision, bodies: vec![(body, app.s.doc.tagged_solid_of(body).unwrap())],
    });
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while Arc::ptr_eq(&app.s.hole_inputs[&body], &previous) {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert!(app.ui.widget(&cx, ids!(param2)).visible());
    assert_eq!(app.ui.text_input(&cx, ids!(param2)).text(), "7.25");

    // The root's exact body can arrive after the nested measurement. That scene update
    // requests the coordinates again using the new input, without an intervening edit.
    app.ui.text_input(&cx, ids!(param2)).set_key_focus(&mut cx);
    app.queue_missing_hole_fields(&cx);
    app.refresh_panels(&mut cx);
    assert!(app.ui.widget(&cx, ids!(param2)).visible(), "keep the field while its coordinates are refreshed");
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert!(app.s.shown_hole_face.is_some());
    let x = app.ui.text_input(&cx, ids!(param2)).text();
    assert_eq!(x, "7.25");
    assert_eq!(app.ui.text_input(&cx, ids!(param3)).text(), "0");
    let hole = app.s.props_item.unwrap();
    let (_, field, committed) = app.s.shown_fields.iter()
        .find(|(key, _, _)| *key == live_id!(param2)).unwrap().clone();
    assert_eq!(committed, "3");
    assert_eq!(FieldExit::Return(x).finish_displayed(&mut app.s, hole, field, &committed).as_deref(), Some("X 7.25 mm"));
}

#[test]
fn suppressing_a_failed_shell_names_it_suppressed_even_while_its_input_fails() {
    let (mut s,b,_)=box_scene();
    let shell=s.doc.shell(b,1.,None).unwrap();
    s.accept_body(shell,Err(solid_engine::BuildError::new("Input failed")));
    assert!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == shell).unwrap().name.contains("(failed)"));
    s.doc.set_suppressed(shell,true);
    assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == shell).unwrap().name,"Shell 1 (suppressed)");
    s.doc.undo();
    assert!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == shell).unwrap().name.contains("(failed)"));
}

#[test]
fn selecting_a_failed_buried_hole_exposes_its_input_and_keeps_the_repair_on_that_row() {
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let (mut s, b, mesh)=box_scene();
    pick_face(&mut s,b,top(&mesh),[15.,10.,0.]);
    let h=create(&mut s,Finish::Hole);
    let parent=s.doc.mirror(h,solid_engine::Plane3::Yz,80.,false).unwrap();
    s.doc.set_shape(b,Shape::Box {width:12.,height:20.,depth:30.});
    let mut engine=MeshEngine::new();
    let err=engine.build(&s.doc.tagged_solid_of(h).unwrap()).unwrap_err();
    s.accept_measure(h,Err(err));
    s.set_input_rows(vec![parent]);
    app.s=s;
    app.pick(&mut cx,Some(h),false);
    let input=app.s.root_builds.submitted.as_ref().unwrap().iter().find(|(id,_)|*id==b)
        .expect("selecting the failed row must request its input").1.clone();
    let mesh=engine.build(&input).unwrap();
    app.s.accept_body(b,Ok(mesh.clone()));
    assert_eq!(app.s.scene_bodies().iter().map(|b|b.id).collect::<Vec<_>>(),[b]);
    pick_face(&mut app.s,b,top(&mesh),[1.,10.,0.]);
    app.s.retain_visible_selection();
    assert_eq!(app.s.inputs().rows(),[h]);
    assert!(app.ui.widget(&cx,ids!(use_pick)).visible());
    let work=app.s.repick_job().unwrap();
    assert_eq!(app.s.finish_modifier(evaluate(work).into()).as_deref(),Some("Updated Hole 1. Placed the hole centre at your click."));
    assert!(engine.build(&app.s.doc.tagged_solid_of(parent).unwrap()).unwrap().exact);
}

#[test]
fn finishes_wait_for_the_failed_mirror_and_recover_when_only_its_offset_is_repaired() {
    let (mut s,b,mesh)=box_scene();
    pick_face(&mut s,b,top(&mesh),[5.,10.,0.]);
    let h=create(&mut s,Finish::Hole);
    let mirror=s.doc.mirror_with_mode(h,solid_engine::Plane3::Yz,0.,true,false).unwrap();
    let mut engine=MeshEngine::new();
    let intact=engine.build(&s.doc.tagged_solid_of(mirror).unwrap()).unwrap();
    let corner=intact.edge_at([20.,0.,15.]).unwrap() as usize;
    let fillet=s.doc.fillet(mirror,1.,vec![intact.edge_info[corner].middle]).unwrap();
    s.doc.set_pick_names(fillet,vec![intact.edge_name(corner)]);
    let shell=s.doc.shell(fillet,1.,None).unwrap();
    s.doc.set_mirror(mirror,solid_engine::Plane3::Yz,100.,true);
    for id in [shell,fillet,mirror] {
        let error=engine.build(&s.doc.tagged_solid_of(id).unwrap()).unwrap_err();
        s.accept_measure(id,Err(error));
    }
    for id in [shell,fillet] {
        let item=s.doc.item(id).unwrap();
        assert!(s.measure(item).contains("waits for Mirror 1, which failed"),"{}",s.measure(item));
        assert!(s.tree_rows().iter().find(|r|!r.heading && r.id==id).unwrap().name.contains("waiting"));
    }
    assert!(s.tree_rows().iter().find(|r|!r.heading && r.id==mirror).unwrap().name.ends_with("(failed, 1 of 2 cut)"));
    s.doc.set_mirror(mirror,solid_engine::Plane3::Yz,0.,true);
    for id in [mirror,fillet] {
        let mesh=engine.build(&s.doc.tagged_solid_of(id).unwrap()).unwrap();
        s.accept_measure(id,Ok(mesh));
    }
    assert!(!s.measure(s.doc.item(fillet).unwrap()).contains("waits"));
}

#[test]
fn centre_and_coordinates_can_use_a_replacement_face_before_the_buried_hole_is_rebuilt() {
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let (mut s,base,mesh)=box_scene();
    pick_face(&mut s,base,top(&mesh),[12.,10.,0.]);
    let hole=create(&mut s,Finish::Hole);
    let parent=s.doc.mirror(hole,solid_engine::Plane3::Yz,80.,false).unwrap();
    let mut lost=s.doc.item(hole).unwrap().pick_names[0].clone().unwrap();
    lost.faces[0].item=997;
    s.doc.set_pick_names(hole,vec![Some(lost)]);
    let mut engine=MeshEngine::new();
    s.accept_measure(hole,Err(engine.build(&s.doc.solid_of(hole).unwrap()).unwrap_err()));
    s.set_input_rows(vec![hole]);
    s.retain_visible_selection();
    let input=engine.build(&s.doc.tagged_solid_of(base).unwrap()).unwrap();
    s.accept_body(base,Ok(input.clone()));
    s.accept_measure(base,Ok(input.clone()));
    pick_face(&mut s,base,top(&input),[1.,10.,0.]);
    app.s=s;
    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx,&app);
    let (_,face)=app.take_hole_fields().unwrap();
    let face=face.unwrap().expect("a replacement pick supplies the Hole grid");
    assert_eq!(face.place(&mut app.s.doc,hole,None),"Hole centred on its face");
    assert!(engine.build(&app.s.doc.solid_of(parent).unwrap()).unwrap().exact);
}

#[test]
fn use_pick_after_hole_coordinates_arrive_reports_the_chosen_face_in_one_undo() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, base, mesh) = box_scene();
    pick_face(&mut s, base, top(&mesh), [8., 10., 3.]);
    let hole = create(&mut s, Finish::Hole);
    s.doc.set_suppressed(hole, true);
    let input = MeshEngine::new().build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    let face = input.face_at([3., 2., 15.], [0., 0., 1.]).unwrap() as usize;
    s.accept_body(hole, Ok(input.clone()));
    s.repair_view = Some(hole);
    pick_face(&mut s, hole, face, [3., 2., 15.]);
    app.s = s;
    app.refresh_panels(&mut cx);
    drain_hole_worker(&cx, &app);
    app.take_built(&mut cx);
    assert!(!app.ui.text_input(&cx, ids!(param2)).text().is_empty());
    let before = app.s.doc.items().to_vec();
    assert!(!app.commit_fields(&mut cx, None), "publishing coordinates is not typing into the fields");
    assert_eq!(app.s.doc.items(), before);
    let job = app.s.repick_job().unwrap();
    app.apply_feature_reply(&mut cx, ModifierReply::Finish(evaluate(job).into()), State::modifier_reply);
    let notice = app.ui.label(&cx, ids!(status)).text();
    assert_eq!(notice, "Updated Hole 1. It moved from the top of Box 1 to the front of Box 1. Kept the hole centre on the new face.");
    app.build_status(&mut cx, "Chamfer 1 failed. 2 features wait for it".into());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("{notice} Chamfer 1 failed. 2 features wait for it"));
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), before);
}

#[test]
fn a_repaired_shell_names_its_new_opening_with_the_current_document_label() {
    let (mut s, base, mesh) = box_scene();
    pick_face(&mut s, base, top(&mesh), [0., 10., 0.]);
    let shell = create(&mut s, Finish::Shell);
    s.doc.rename(base, "Housing");
    s.doc.set_suppressed(shell, true);
    let input = MeshEngine::new().build(&s.doc.tagged_solid_of(shell).unwrap()).unwrap();
    let point = [20., 0., 0.];
    let face = input.face_at(point, [1., 0., 0.]).unwrap();
    s.accept_body(shell, Ok(input));
    pick_face(&mut s, shell, face as usize, point);
    let job = s.repick_job().unwrap();
    assert_eq!(s.finish_modifier(evaluate(job).into()).unwrap(),
        "Updated Shell 1. It moved from the top of Housing to the right of Housing.");
}

#[test]
fn empty_property_and_section_fields_show_no_sample_text() {
    let (cx, app) = crate::tests::widget_tree_without_a_window();
    for path in [ids!(name), ids!(param0), ids!(param1), ids!(param2), ids!(param3), ids!(param4),
        ids!(param5), ids!(pos_x), ids!(pos_y), ids!(pos_z), ids!(rot_x), ids!(rot_y), ids!(rot_z),
        ids!(section_plane), ids!(section_offset)] {
        assert_eq!(app.ui.text_input(&cx, path).empty_text(), "", "{path:?}");
    }
    assert_eq!(app.ui.text_input(&cx, ids!(sketch_size)).empty_text(), "40 20 or 12.5");
}

#[test]
fn selecting_a_buried_repair_keeps_the_picture_until_its_own_input_can_be_picked() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, base, mesh) = box_scene();
    pick_face(&mut s, base, top(&mesh), [15., 10., 0.]);
    let hole = create(&mut s, Finish::Hole);
    let root = s.doc.shell(hole, 1., None).unwrap();
    let mut shown = vec![root];
    s.doc.set_shape(base, Shape::Box { width: 12., height: 20., depth: 30. });
    let mut engine = MeshEngine::new();
    s.accept_measure(hole, Err(engine.build(&s.doc.solid_of(hole).unwrap()).unwrap_err()));
    s.bodies.remove(&base);
    app.s = s;
    app.pick(&mut cx, Some(hole), false);
    let publish = |s: &State, shown: &mut Vec<ItemId>| {
        if let Some(scene) = s.scene_to_publish() { *shown = scene.iter().map(|b| b.id).collect(); }
    };
    publish(&app.s, &mut shown);
    assert_eq!(shown, [root], "an absent input must not publish an empty scene");
    let viewport = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    let click = cx.capture_actions(|cx| cx.widget_action(viewport, ViewportAction::Pick { id: Some(root), additive: false }));
    app.handle_actions(&mut cx, &click);
    assert_eq!(app.s.inputs().rows(), [hole], "the previous picture cannot supply the repair pick");
    app.s.accept_body(base, Ok(engine.build(&app.s.doc.tagged_solid_of(base).unwrap()).unwrap()));
    publish(&app.s, &mut shown);
    assert_eq!(shown, [base]);
    app.s.clear_builds();
    app.s.doc = Document::new();
    publish(&app.s, &mut shown);
    assert!(shown.is_empty(), "an intentionally empty document must clear the viewport");
}

#[test]
fn choosing_another_named_piece_of_the_same_top_reports_the_piece_and_can_be_undone() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 40. });
    let slot = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(slot, Shape::Box { width: 5., height: 20., depth: 60. });
    for id in [plate, slot] { s.doc.set_position(id, [0.; 3]); }
    let cut = s.doc.combine(CombineMode::Cut, &[plate, slot]).unwrap();
    let input = MeshEngine::new().build(&s.doc.tagged_solid_of(cut).unwrap()).unwrap();
    s.accept_body(cut, Ok(input.clone()));
    let at = |x| FacePick { point: [x, 5., 0.], normal: [0., 1., 0.] };
    let face = |p: FacePick| input.face_at(p.point, p.normal).unwrap() as usize;
    let left = at(-20.);
    let right = at(20.);
    s.set_input_rows(vec![cut]);
    pick_face(&mut s, cut, face(left), left.point);
    let hole = create(&mut s, Finish::Hole);
    s.doc.set_suppressed(hole, true);
    s.accept_body(hole, Ok(input.clone()));
    let before = s.doc.items().to_vec();
    pick_face(&mut s, hole, face(right), right.point);
    let job = s.repick_job().unwrap();
    assert_eq!(s.finish_modifier(evaluate(job).into()).unwrap(),
        "Updated Hole 1. It now uses the selected piece of the top of Box 1. Placed the hole centre at your click.");
    assert!(matches!(s.doc.item(hole).unwrap().kind, Kind::Hole { at, .. } if at == right));
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), before);
}

#[test]
fn all_four_finishing_commands_wrap_the_shown_stock_below_the_rollback_anchor() {
    for tool in MODIFIERS {
        let (mut s, base, mesh) = box_scene();
        let anchor = s.doc.chamfer(base, 0.5, vec![]).unwrap();
        s.set_input_rows(vec![anchor]);
        s.roll_back();
        if matches!(tool, Finish::Hole | Finish::Shell) {
            pick_face(&mut s, base, top(&mesh), [4., 10., 0.]);
        }
        let before = s.doc.items().to_vec();
        let id = create(&mut s, tool);
        assert_eq!(s.rollback_body(), Some(id));
        assert_eq!(s.doc.inputs_of(id)[0].id, base);
        assert_eq!(s.doc.roots()[0].id, anchor);
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn a_lost_edge_can_be_repaired_on_a_fillet_that_built_without_an_earlier_hole() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let mut engine = MeshEngine::new();
    let b = app.s.doc.add(ShapeKind::Box);
    let h = app
        .s
        .doc
        .hole(
            b,
            3.,
            None,
            FacePick {
                point: [90., 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let f = app.s.doc.fillet(h, 1., vec![[20., 0., 15.]]).unwrap();
    let c = app.s.doc.chamfer(f, 1., vec![[90., 10., 0.]]).unwrap();
    app.s.worker = Some(crate::display_worker());
    app.document_changed(&mut cx);
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.s.history.parts.contains_key(&c) {
        app.take_built(&mut cx);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(app.s.history.has_body(f) && app.s.failure_text(f).is_none());
    assert!(app.s.failure_text(c).is_some());
    app.pick(&mut cx, Some(c), false);
    while app.s.waiting_for_repair_input() {
        app.take_built(&mut cx);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(app.s.scene_bodies()[0].id, f);
    let hit = [-20., 0., 15.];
    let edge = app.s.bodies[&f].mesh.edge_at(hit).unwrap();
    app.s.pick_part(
        Some(PickedPart {
            body: f,
            part: Part::Edge(edge),
            point: hit,
            normal: [0.; 3],
        }),
        false,
    );
    let job = app.s.repick_job().unwrap();
    assert!(app
        .s
        .finish_modifier(evaluate(job).into())
        .unwrap()
        .contains("Updated Chamfer 1"));
    let history = app.s.doc.build_history(c, &mut engine, &|| false).unwrap();
    assert_eq!(history.omitted, [h].into());
    assert!(history.rows[&c].mesh.is_some());
}

#[test]
fn one_selected_face_sketch_joins_or_cuts_its_support_and_can_still_extrude_separately() {
    for (mode, separate) in [(Feature::Extrude,false),(Feature::Extrude,true),(Feature::Cut,false)] {
        let (mut s,b,_)=box_scene();
        let mesh=MeshEngine::new().build(&s.doc.tagged_solid_of(b).unwrap()).unwrap();
        s.accept_body(b,Ok(mesh.clone()));
        let i=top(&mesh);
        pick_face(&mut s,b,i,mesh.face_info[i].middle);
        s.sketch_on_face().unwrap();
        let sk=s.inputs().rows()[0];
        assert_eq!(s.doc.sketch_attachment(sk).map(|a|a.target),Some(b));
        s.doc.sketch_add(sk,solid_engine::Outline::Circle {center:[0.;2],radius:2.}).unwrap();
        s.finish_sketch();
        s.doc.set_separate_body(sk,separate);
        s.build_extrusion_for_test(mode);
        assert_eq!(s.doc.roots().len(),if separate {2} else {1});
        assert!(!s.doc.roots().iter().any(|i|matches!(i.kind,Kind::Sketch(_))));
        if !separate { assert!(matches!(s.doc.roots()[0].kind,Kind::Combine{..})); }
    }
}

#[test]
fn reading_a_moved_sketch_plane_and_flushing_fields_never_commits_the_workers_placement() {
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let (mut state,stock,_)=box_scene();
    let mut engine=MeshEngine::new();
    let mesh=engine.build(&state.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face=top(&mesh);
    state.accept_body(stock,Ok(mesh.clone()));
    pick_face(&mut state,stock,face,mesh.face_info[face].middle);
    state.sketch_on_face().unwrap();
    let sk=state.inputs().rows()[0];
    state.doc.sketch_add(sk,solid_engine::Outline::Circle{center:[0.;2],radius:2.});
    state.finish_sketch();
    state.doc.set_rotation(stock,[0.,0.,90.]);
    let answer=engine.build(&state.doc.sketch_plane_query(sk).unwrap());
    state.accept_measure(sk,answer);
    state.doc=Document::from_json(&state.doc.to_json()).unwrap();
    let before=state.doc.to_json();
    app.s=state;
    app.refresh_panels(&mut cx);
    app.commit_fields(&mut cx,None);
    assert_eq!(app.s.doc.to_json(),before);
    assert!(!app.s.doc.is_modified());
}

#[test]
fn typing_both_hole_coordinates_can_cross_a_void_in_either_order_with_one_undo() {
    for first in [0, 1] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let mut s = State::default();
        let outer = s.doc.add(ShapeKind::Cylinder);
        let bore = s.doc.add(ShapeKind::Cylinder);
        for (id, radius, height) in [(outer, 10., 10.), (bore, 3., 20.)] {
            s.doc.set_shape(id, Shape::Cylinder { radius, height });
            s.doc.set_position(id, [0.;3]);
        }
        let ring = s.doc.combine(CombineMode::Cut, &[outer, bore]).unwrap();
        let input = rebuild(&mut s, ring);
        let at = FacePick {point: [-8.,5.,0.], normal:[0.,1.,0.]};
        let hole = s.doc.hole(ring, 1., None, at).unwrap();
        s.set_input_rows(vec![hole]);
        s.accept_measure(ring,Ok(input));
        app.s = s;
        app.refresh_panels(&mut cx);
        drain_hole_worker(&cx,&app);
        app.take_built(&mut cx);
        let before = app.s.doc.items().to_vec();
        let fields = [ids!(param2),ids!(param3)];
        let values = ["0","8"];
        for axis in [first,1-first] {
            app.ui.text_input(&cx,fields[axis]).set_text(&mut cx,values[axis]);
            app.commit_fields(&mut cx,None);
            if axis == first {
                assert_eq!(app.s.doc.items(), before);
                assert_eq!(app.ui.text_input(&cx,fields[axis]).text(),values[axis]);
                assert!(app.ui.label(&cx,ids!(status)).text().contains("other coordinate"));
            }
        }
        assert!(matches!(app.s.doc.item(hole).unwrap().kind, Kind::Hole{at,..} if at.point == [0.,5.,-8.]));
        assert!(app.s.doc.undo());
        assert_eq!(app.s.doc.items(),before);
    }
}

#[test]
fn opening_a_face_boss_keeps_the_complete_preview_while_a_cold_open_recovers_the_stock() {
    let (mut s, stock, _) = box_scene();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = top(&mesh);
    s.accept_body(stock, Ok(mesh.clone()));
    pick_face(&mut s, stock, face, mesh.face_info[face].middle);
    s.sketch_on_face().unwrap();
    let sk = s.inputs().rows()[0];
    s.doc.sketch_add(sk, solid_engine::Outline::Rect { center: [0.; 2], size: [12., 8.] }).unwrap();
    s.finish_sketch();
    let (boss, _) = s.doc.extrude_on_body(solid_model::CombineMode::Union, stock, sk, 6.).unwrap();
    let build = |s: &mut State, e: &mut MeshEngine| {
        let job = s.next_job().unwrap();
        s.accept_body(boss, e.build(&job.bodies[0].1))
    };
    build(&mut s, &mut engine);
    let good = s.bodies[&boss].mesh.clone();
    s.doc.sketch_remove_curve(sk, 2).unwrap();
    build(&mut s, &mut engine);
    s.request_failed_previews().unwrap();
    assert!(s.history.request.as_ref().is_some_and(|(_,_,ids)| ids.contains(&boss)));
    assert!(!s.bodies[&boss].current && Arc::ptr_eq(&good, &s.bodies[&boss].mesh));

    let reopened = Document::from_json(&s.doc.to_json()).unwrap();
    let recovered = crate::combine::surviving_body(&reopened, boss, &mut engine, &|| false).unwrap();
    assert_eq!(recovered.volume, mesh.volume);
    assert!((good.volume - recovered.volume - 576.).abs() < 1e-6);
}

#[test]
fn use_pick_keeps_the_last_edge_driven_hole_centre_after_the_wall_grows() {
    let mut state = State::default();
    let stock = state.doc.add(ShapeKind::Box);
    state.doc.set_shape(stock, Shape::Box { width: 60., height: 10., depth: 40. });
    state.doc.set_position(stock, [0.; 3]);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&state.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let original = FacePick { point: [10., 5., -5.], normal: [0., 1., 0.] };
    let face = top(&mesh);
    let grid = solid_engine::HolePlacement::new(&mesh, placement_matrix([0.; 3], [0.; 3]),
        original, mesh.face_name(face)).unwrap();
    let edges = [[30., 5., 0.], [0., 5., -20.]].map(|at|
        grid.edge_at(mesh.edge_at(at).unwrap() as usize, at).unwrap());
    let (entry, names) = grid.from_edges(&edges).unwrap();
    let hole = state.doc.hole(stock, 4., None, entry).unwrap();
    state.doc.set_pick_names(hole, names);
    state.doc.set_shape(stock, Shape::Box { width: 100., height: 10., depth: 60. });
    let mesh = engine.build(&state.doc.tagged_solid_of(hole).unwrap()).unwrap();
    state.accept_body(hole, Ok(mesh));
    let expected = [30., 5., -15.];
    assert_eq!(state.last_hole_entry(hole, entry).point, expected);
    state.doc.set_suppressed(hole, true);
    let stock = engine.build(&state.doc.tagged_solid_of(hole).unwrap()).unwrap();
    let top = top(&stock);
    state.accept_body(hole, Ok(stock));
    pick_face(&mut state, hole, top, [1., 5., 1.]);
    let work = state.repick_job().unwrap();
    assert!(state.finish_modifier(evaluate(work).into()).unwrap().contains("Kept the hole centre"));
    let Kind::Hole { at, .. } = state.doc.item(hole).unwrap().kind else { unreachable!() };
    assert_eq!(at.point, expected, "Use Pick must keep the last axis the two edges placed");
}

#[test]
fn a_stocked_boss_with_an_overlapping_profile_is_not_committed_while_its_preview_is_checked() {
    let (mut s, stock, _) = box_scene();
    let sketch = s.doc.add_sketch_placed(Plane::Xz, [0., 20., 0.], [0.; 3]).unwrap();
    for x in [0., 2.] {
        s.doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [x, 0.], radius: 3. }).unwrap();
    }
    s.set_input_rows(vec![stock, sketch]);
    let before = s.doc.to_json();
    let revision = s.doc.revision();
    let message = s.build_extrusion_for_test(Feature::Extrude);
    assert!(message.contains("overlap") || message.contains("cross"), "{message}");
    assert_eq!(s.doc.revision(), revision, "{message}");
    assert_eq!(s.doc.to_json(), before, "{message}");
    assert_eq!(s.inputs().rows(), [stock, sketch]);
}

#[test]
fn editing_a_legacy_bores_size_anchors_its_resolved_centre_in_the_same_undo_step() {
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/mirror-touch.solid")).unwrap();
    let before = s.doc.to_json();
    let name = s.doc.item(2).unwrap().pick_names[0].as_ref().unwrap();
    assert!(name.offset().is_some());
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(1).unwrap()).unwrap();
    s.hole_inputs.insert(1, mesh);
    s.shown_hole_face = s.hole_face(2);
    assert!(s.shown_hole_face.is_some());
    for (index, shown, text) in [(0, "5", "5.0"), (0, "5", "-1"), (1, "Through All", "through")] {
        FieldExit::Return(text.into()).finish_displayed(&mut s, 2, Field::Size(index), shown);
        assert_eq!(s.doc.to_json(), before);
        assert!(!s.doc.can_undo());
    }
    for (index, shown, text) in [(0, "5", "7"), (1, "Through All", "3"), (4, "Simple", "Counterbore"), (5, "Custom", "M4")] {
        FieldExit::Return(text.into()).finish_displayed(&mut s, 2, Field::Size(index), shown);
        let hole = s.doc.item(2).unwrap();
        let Some(anchor) = hole.pick_names[0].as_ref().unwrap().anchor() else { panic!("edited bore still has a face offset") };
        for (a,b) in anchor.into_iter().zip([6., 5., 2.]) { assert!((a-b).abs() < 1e-8); }
        assert_eq!(s.doc.undo_description().as_deref(), Some("edit to Hole 1"));
        let edited = s.doc.to_json();
        assert!(s.doc.undo());
        assert_eq!(s.doc.to_json(), before);
        assert!(!s.doc.can_undo());
        assert!(s.doc.redo());
        assert_eq!(s.doc.to_json(), edited);
        assert!(s.doc.undo());
    }
}


#[test]
fn a_size_edit_without_a_resolved_face_never_anchors_the_stored_click() {
    let mut state = State::default();
    state.doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/mirror-touch.solid")).unwrap();
    let original = state.doc.to_json();
    assert!(state.shown_hole_face.is_none());
    FieldExit::Return("7".into()).finish_displayed(&mut state, 2, Field::Size(0), "5");
    let item = state.doc.item(2).unwrap();
    assert!(matches!(item.kind, Kind::Hole { diameter: 7., .. }));
    let pick = item.pick_names[0].as_ref().unwrap();
    assert!(pick.anchor().is_none() && pick.offset().is_some());
    assert_eq!(state.doc.undo_description().as_deref(), Some("edit to Hole 1"));
    assert!(state.doc.undo());
    assert_eq!(state.doc.to_json(), original);
}

#[test]
fn a_sketch_on_the_underside_names_the_actual_face_and_a_free_sketch_keeps_its_grid() {
    let mut state=State::default();
    let stock=state.doc.add(ShapeKind::Cylinder);
    let mesh=MeshEngine::new().build(&state.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let bottom=mesh.face_info.iter().position(|f|f.normal == Some([0.,-1.,0.])).unwrap();
    state.set_input_rows(vec![stock]);
    state.accept_body(stock,Ok(mesh.clone()));
    pick_face(&mut state,stock,bottom,mesh.face_info[bottom].middle);
    state.sketch_on_face().unwrap();
    assert_eq!(state.size_heading(state.doc.item(state.inputs().rows()[0]).unwrap()), "Sketch on the bottom of Cylinder 1");
    let free=state.doc.add_sketch(solid_engine::Plane::Xz);
    assert_eq!(state.size_heading(state.doc.item(free).unwrap()),"Top (XZ)");
}

#[test]
fn a_sketch_on_a_turned_copy_uses_the_orientation_of_the_picked_cap() {
    use solid_model::{Axis, PatternKind};
    let mut state = State::default();
    let seed = state.doc.add(ShapeKind::Box);
    state.doc.set_position(seed, [60.,0.,0.]);
    let row = state.doc.pattern(seed, PatternKind::Circular {
        axis: Axis::Z, center: [0.;3], angle: 90., count: 2,
    }).unwrap();
    let mesh = MeshEngine::new().build(&state.doc.tagged_solid_of(row).unwrap()).unwrap();
    let end = mesh.face_names.iter().enumerate().find_map(|(i,n)| {
        let n = n.as_ref()?;
        (n.faces[0].role == "top" && mesh.face_info[i].normal?[1].abs() < 0.001).then_some(i)
    }).unwrap();
    assert_eq!(mesh.face_description(end),Some("the end of Box 1, copy 2 of Circular Pattern 1"), "the turned copy is named as the copy");
    state.set_input_rows(vec![row]);
    state.accept_body(row, Ok(mesh.clone()));
    pick_face(&mut state,row,end,mesh.face_info[end].middle);
    state.sketch_on_face().unwrap();
    assert_eq!(state.size_heading(state.doc.item(state.inputs().rows()[0]).unwrap()), "Sketch on the end of Box 1, copy 2 of Circular Pattern 1");
}

#[test]
fn the_two_edge_hole_can_start_over_after_losing_its_worker() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let hole = app.s.doc.hole(stock, 4., None, FacePick {
        point: [0., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    app.s.set_input_rows(vec![hole]);
    app.s.props_item = Some(hole);
    app.s.accept_body(stock, Ok(mesh.clone()));
    app.toggle_edge_hole(&mut cx);
    app.announce_edge_input(&mut cx);
    let [first, second] = [[20., 10., 0.], [0., 10., -15.]].map(|point| PickedPart {
        body: stock, part: Part::Edge(mesh.edge_at(point).unwrap()), point, normal: [0.; 3],
    });

    let viewport = app.ui.solid_viewport(&cx, ids!(viewport));
    let (release, held) = std::sync::mpsc::channel();
    viewport.prepare_replacement(move || {
        held.recv().unwrap();
        panic!("test: geometry worker loses the queued edge placement");
    });
    app.pick_edge_hole(&mut cx, first);
    app.pick_edge_hole(&mut cx, second);
    app.take_built(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Checking the two hole edges");
    let (send, fence) = std::sync::mpsc::channel::<()>();
    viewport.prepare_replacement(move || { let _ = send.send(()); });
    release.send(()).unwrap();
    assert_eq!(fence.recv_timeout(crate::worker_failures::GATE_WAIT),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected));
    app.take_built(&mut cx);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("worker stopped"));
    assert!(app.s.edge_hole.as_ref().unwrap().first.is_none());
    assert!(app.s.inputs().parts().is_empty());

    app.pick_edge_hole(&mut cx, first);
    assert_eq!(app.s.edge_hole.as_ref().unwrap().first.as_ref().map(|f| f.0), Some(first));
    // A normal solver error also returns to the first pick.
    for (last, succeeds) in [(first, false), (second, true)] {
        app.pick_edge_hole(&mut cx, last);
        let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.ui.label(&cx, ids!(status)).text() == "Checking the two hole edges" {
            assert!(std::time::Instant::now() < limit);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        if !succeeds {
            assert!(app.ui.label(&cx, ids!(status)).text().ends_with("Pick the first edge again."));
            app.pick_edge_hole(&mut cx, first);
        }
    }
    assert!(app.s.edge_hole.is_none());
    assert_eq!(app.s.doc.hole_edge_distances(hole), Some([20., 15.]));
}

#[test]
fn centre_on_a_boss_tracks_its_axis_after_reopening_and_xy_releases_it() {
    use solid_engine::{Outline, Plane};
    let mut s = State::default();
    let sk = s.doc.add_sketch(Plane::Xz);
    let boss = |x| Outline::Circle {center:[x,23.],radius:10.};
    let outline = s.doc.try_sketch_add(sk,boss(38.)).unwrap();
    let source = s.doc.extrude(sk,12.).unwrap();
    let mut engine = MeshEngine::new();
    let stock = engine.build(&s.doc.tagged_solid_of(source).unwrap()).unwrap();
    let face = top(&stock);
    let at = FacePick {point:stock.face_info[face].middle,normal:[0.,1.,0.]};
    let hole = s.doc.hole(source,3.,Some(6.),at).unwrap();
    s.doc.set_pick_names(hole,vec![stock.face_name(face).cloned()]);
    s.hole_inputs.insert(source,stock);
    assert_eq!(s.hole_face(hole).unwrap().place(&mut s.doc,hole,None),"Hole centred on its face");
    let saved = s.doc.to_json();
    assert!(saved.contains(r#""version": 29"#));
    s.doc = Document::from_json(&saved).unwrap();
    assert!(s.doc.unknown_fields().is_none());
    s.doc.try_sketch_set(sk,outline,boss(58.)).unwrap();
    let moved = engine.build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    let (_,_,entry) = moved.resolved_hole_entries().find(|r|r.0==hole).unwrap();
    assert!((entry.point[0]-58.).abs()<1e-6,"{entry:?}");
    s.hole_inputs.insert(source,engine.build(&s.doc.tagged_solid_of(source).unwrap()).unwrap());
    assert_eq!(s.hole_face(hole).unwrap().place(&mut s.doc,hole,Some((0,"59"))),"X 59 mm");
    s.doc.try_sketch_set(sk,outline,boss(61.)).unwrap();
    let anchored = engine.build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    assert!((anchored.resolved_hole_entries().find(|r|r.0==hole).unwrap().2.point[0]-59.).abs()<1e-6);
}

#[test]
fn a_centred_hole_and_its_two_kinds_of_repeat_follow_the_middle_of_a_widened_face() {
    use solid_engine::{Outline, Plane, Plane3};
    let mut s = State::default();
    let sk = s.doc.add_sketch(Plane::Xz);
    let plate = |width| Outline::Rect {center:[width/2.,0.],size:[width,40.]};
    let outline = s.doc.try_sketch_add(sk,plate(80.)).unwrap();
    let source = s.doc.extrude(sk,10.).unwrap();
    let mut engine = MeshEngine::new();
    let stock = engine.build(&s.doc.tagged_solid_of(source).unwrap()).unwrap();
    let face = top(&stock);
    let at = FacePick {point:stock.face_info[face].middle,normal:[0.,1.,0.]};
    let hole = s.doc.hole(source,4.,Some(5.),at).unwrap();
    s.doc.set_pick_names(hole,vec![stock.face_name(face).cloned()]);
    s.hole_inputs.insert(source,stock);
    s.hole_face(hole).unwrap().place(&mut s.doc,hole,None);
    let mirror = s.doc.mirror_with_mode(hole,Plane3::Yz,32.,true,false).unwrap();
    let row = s.doc.pattern(mirror,solid_model::PatternKind::Linear {axis:solid_model::Axis::Z,count:2,spacing:10.}).unwrap();
    s.doc.set_whole_body(row,false);
    for width in [80.,100.,88.] {
        s.doc.try_sketch_set(sk,outline,plate(width)).unwrap();
        let mesh = engine.build(&s.doc.tagged_solid_of(row).unwrap()).unwrap();
        let mut locations = vec![];
        for i in 0..mesh.face_info.len() {
            if let Some(axis) = mesh.round_face(i) {
                locations.push([axis.center[0],axis.center[2]]);
            }
        }
        for x in [width/2.,64.-width/2.] {
            for z in [0.,10.] {
                assert!(locations.iter().any(|p|(p[0]-x).hypot(p[1]-z)<1e-5),"{width}: {locations:?}");
            }
        }
    }
}

#[test]
fn hole_on_a_round_face_says_how_a_hole_is_drilled_there() {
    // v0.32 (N-083): a person who clicks a round face and presses Hole is told the way.
    let mut s = State::default();
    s.tool = Tool::Select;
    let c = s.doc.add(ShapeKind::Cylinder);
    s.set_input_rows(vec![c]);
    let mesh = rebuild(&mut s, c);
    let round = mesh.face_info.iter().position(|f| f.normal.is_none()).unwrap();
    pick_face(&mut s, c, round, mesh.face_info[round].middle);
    let err = s.modifier_job(Finish::Hole).err().unwrap();
    assert_eq!(err, super::ROUND_FACE_HOLE);
    for button in ["Plane", "Sketch on Face", "Point", "Hole"] {
        assert!(err.contains(button), "{button}: {err}");
    }
    // A flat face of the same part still makes a Hole.
    let flat = mesh.face_info.iter().position(|f| f.normal.is_some_and(|n| n[1] > 0.99999)).unwrap();
    s.inputs_mut().parts_mut().clear();
    pick_face(&mut s, c, flat, mesh.face_info[flat].middle);
    assert!(s.modifier_job(Finish::Hole).is_ok());
}

#[test]
fn a_hole_depth_is_chosen_from_blind_and_through_all() {
    use solid_model::Kind;
    let (mut s, b, mesh) = box_scene();
    pick_face(&mut s, b, top(&mesh), [0., 10., 0.]);
    let id = create(&mut s, Finish::Hole);
    let kind = &s.doc.item(id).unwrap().kind;
    assert!(matches!(crate::field_choices::Choices::for_field(kind, Field::Size(1)), Some(crate::field_choices::Choices::HoleDepth)));
    assert_eq!(apply_field(&mut s.doc, id, Field::Size(1), "Blind"), "Depth Blind 10 mm. Type a number to change it");
    assert_eq!(apply_field(&mut s.doc, id, Field::Size(1), "Through All"), "Depth Through All");
    assert!(matches!(s.doc.item(id).unwrap().kind, Kind::Hole { depth: None, .. }));
}

#[test]
fn sketch_points_takes_the_face_its_placement_resolved_on_the_worker() {
    // Review F (UI thread): Sketch points used to search every display triangle in the
    // command handler. It now takes the face the hole's placement resolved.
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/mirror-touch.solid")).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(1).unwrap()).unwrap();
    s.hole_inputs.insert(1, mesh);
    s.shown_hole_face = s.hole_face(2);
    let face = s.shown_hole_face.as_ref().unwrap().0.face();
    s.set_input_rows(vec![2]);
    s.props_item = Some(2);
    let message = s.hole_points();
    assert!(message.contains("now drills at the points of"), "{message}");
    let sketch = s.doc.hole_sketch(2).unwrap();
    assert_eq!(s.doc.sketch_hole_points(sketch).len(), 1);
    // Without a resolved placement and without a saved name it waits, and searches nothing.
    let _ = face;
    assert!(s.doc.undo());
    s.shown_hole_face = None;
    s.set_input_rows(vec![2]);
    s.doc.set_pick_names(2, vec![None]);
    assert_eq!(s.hole_points(), "Wait until the hole's face is measured, then press Sketch points again");
}

#[test]
fn the_exact_from_end_readout_updates_an_old_value_without_replacing_typed_text() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let cylinder = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_shape(cylinder, Shape::Cylinder { radius: 10., height: 40. });
    app.s.doc.set_position(cylinder, [0.;3]);
    let stock = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cylinder).unwrap()).unwrap();
    let point = [10., -10., 0.];
    let normal = [1., 0., 0.];
    let face = stock.face_at(point, normal).unwrap();
    let pick = stock.cylinder_hole_pick(solid_engine::MeshHit {
        part: solid_engine::MeshPart::Face(face), point, normal,
    }).unwrap().unwrap();
    let hole = app.s.doc.hole_on_cylinder(cylinder, pick, 2.).unwrap();
    app.s.set_input_rows(vec![hole]);
    app.document_changed(&mut cx);
    app.s.accept_measure(cylinder, Ok(stock));
    for text in ["9.999", "12+3"] {
        app.show_field(&mut cx, ids!(param2), crate::fields::Field::Size(2), "9.999".into());
        let field = app.ui.text_input(&cx, ids!(param2));
        field.set_key_focus(&mut cx);
        field.set_text(&mut cx, text);
        app.refresh_measure(&mut cx);
        assert_eq!(field.text(), if text == "9.999" { "10" } else { text });
    }
}

#[test]
fn other_end_pressed_before_the_resized_input_arrives_uses_the_new_span() {
    for times in [1, 2] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Cylinder);
        let size = |height| Shape::Cylinder { radius: 10., height };
        app.s.doc.set_shape(id, size(40.));
        app.s.doc.set_position(id, [0.;3]);
        let stock = MeshEngine::new().build(&app.s.doc.tagged_solid_of(id).unwrap()).unwrap();
        let point = [10., -10., 0.];
        let normal = [1., 0., 0.];
        let face = stock.face_at(point, normal).unwrap();
        let pick = stock.cylinder_hole_pick(solid_engine::MeshHit {
            part: solid_engine::MeshPart::Face(face), point, normal
        }).unwrap().unwrap();
        let h = app.s.doc.hole_on_cylinder(id, pick, 2.).unwrap();
        app.s.set_input_rows(vec![h]);
        app.document_changed(&mut cx);
        app.s.accept_measure(id, Ok(stock));
        app.s.doc.set_shape(id, size(60.));
        app.document_changed(&mut cx);
        // The answer exists only in the worker's queue until we give that queue back.
        let held = app.s.nested_worker.take().unwrap();
        assert!(app.ui.widget(&cx, ids!(cylinder_other_end)).visible());
        let button = app.ui.widget(&cx, ids!(cylinder_other_end)).widget_uid();
        for _ in 0..times {
            let click = cx.capture_actions(|cx| cx.widget_action(button, ButtonAction::Clicked(Default::default())));
            app.apply_actions(&mut cx, &click);
        }
        app.s.nested_worker = Some(held);
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.nested_builds.pending.contains(&id) || app.input_is_held() {
            assert!(std::time::Instant::now() < until, "waiting for the resized cylinder");
            app.handle_signal(&mut cx);
            std::thread::yield_now();
        }
        let location = app.s.doc.cylinder_hole(h).unwrap();
        assert_eq!(location.upper, times == 1, "the queued Other end presses must apply");
        assert_eq!(location.from_end, if times == 1 { 50. } else { 10. });
        let y = app.s.cylinder_hole_guide(h).unwrap().rays[1][1][1];
        assert!((y + 20.).abs() < 1e-6, "the Hole moved to {y}");
    }
}

#[test]
fn typed_radial_coordinates_survive_an_input_rebuild_and_the_next_return() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let cylinder = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_shape(cylinder, Shape::Cylinder {radius: 10., height: 40.});
    app.s.doc.set_position(cylinder, [0.; 3]);
    let stock = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cylinder).unwrap()).unwrap();
    let point = [10.,-10.,0.];
    let normal = [1.,0.,0.];
    let face = stock.face_at(point,normal).unwrap();
    let pick = stock.cylinder_hole_pick(solid_engine::MeshHit {
        part: solid_engine::MeshPart::Face(face), point, normal,
    }).unwrap().unwrap();
    let hole = app.s.doc.hole_on_cylinder(cylinder,pick,2.).unwrap();
    app.s.set_input_rows(vec![hole]);
    app.document_changed(&mut cx);
    let held = app.s.nested_worker.take().unwrap();
    for (key, text) in [(live_id!(param2),"15"),(live_id!(param3),"90")] {
        let input = app.ui.text_input(&cx, &[key]);
        input.set_key_focus(&mut cx);
        input.set_text(&mut cx, text);
        let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(),
            TextInputAction::Returned(text.into(), Default::default())));
        app.handle_actions(&mut cx, &actions);
    }
    assert!(app.input_is_held(), "typed coordinates must wait for their cylindrical input");
    app.s.nested_worker = Some(held);
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.input_is_held() {
        assert!(std::time::Instant::now() < until, "waiting for both radial coordinates");
        app.handle_signal(&mut cx);
        std::thread::yield_now();
    }
    let position = app.s.doc.cylinder_hole(hole).unwrap();
    assert_eq!([position.from_end, position.angle], [15.,90.]);
}

#[test]
fn a_planar_hole_offset_return_and_save_wait_for_the_refined_coordinates() {
    for replay_save in [false, true] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let (mut s, body, mesh) = box_scene();
        pick_face(&mut s, body, top(&mesh), [3., 10., 0.]);
        create(&mut s, Finish::Hole);
        s.accept_measure(body, Ok(mesh));
        app.s = s;
        let folder = crate::tests::temp_place::TempPlace::new("hole-offset-return");
        let path = folder.join("hole.solid");
        app.s.path = Some(path.clone());
        app.refresh_panels(&mut cx);
        drain_hole_worker(&cx, &app);
        app.take_built(&mut cx);
        let hole = app.s.props_item.unwrap();
        let field = app.ui.text_input(&cx, ids!(param2));
        assert_eq!(field.text(), "3");
        field.set_key_focus(&mut cx);
        field.set_text(&mut cx, "7.25");
        app.pending_hole_fields = None;
        app.refresh_panels(&mut cx);
        assert!(app.hole_coordinate_pending(hole, Field::Size(2)));
        if replay_save {
            // Save itself commits a focused field. While replaying it must put its
            // write behind the coordinate edit that needs the worker's answer.
            app.deferred_input = deferred_input::DeferredInput::with_item(deferred_input::After::Command(Command::Save));
            assert_eq!(app.replay_deferred_input(&mut cx), 1);
        } else {
            let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
                TextInputAction::Returned(field.text(), Default::default())));
            app.handle_actions(&mut cx, &actions);
            app.command(&mut cx, Command::Save);
        }
        assert!(app.input_is_held());
        assert!(app.s.file.is_none());
        drain_hole_worker(&cx, &app);
        let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.input_is_held() || app.s.file.is_some() {
            assert!(std::time::Instant::now() < limit, "waiting for the offset followed by Save");
            app.handle_signal(&mut cx);
            std::thread::yield_now();
        }
        let disk = Document::open(&path).unwrap();
        assert_eq!(app.s.doc.item(hole).unwrap(), disk.item(hole).unwrap());
        let solid_model::Kind::Hole { at, .. } = disk.item(hole).unwrap().kind else { panic!() };
        assert_eq!(at.point[0], 7.25);
    }
}

/// What a worker answers when its engine carries no names: the mesh-only engine.
fn evaluate_without_names(job: Job) -> Built {
    let mut engine = MeshEngine::mesh_only();
    Built {
        revision: job.revision,
        bodies: job.bodies.into_iter().map(|(id, solid)| (id, engine.build(&solid))).collect(),
    }
}

/// A 40 x 28 x 38 box less a straight round of radius 1 along an edge 40 long, for row `f`
/// read back from its file with its box resized.
fn resized_volume_is_the_hand_figure(doc: &Document, body: ItemId, f: ItemId, row: &str) {
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    doc.set_shape(body, solid_model::Shape::Box { width: 40., height: 28., depth: 38. });
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(f).unwrap()).unwrap_or_else(|e| panic!("{row}: {}", e.message));
    let hand = 40. * 28. * 38. - 40. * (1. - std::f64::consts::PI / 4.);
    assert!(mesh.exact && (mesh.volume - hand).abs() < 1e-3, "{row}: {} against {hand}", mesh.volume);
}

/// An edge of `body` picked at `at`, and the lasting name the exact drawing gives it.
fn pick_named_edge(s: &mut State, body: ItemId, at: P3) -> Option<solid_engine::PickName> {
    let mesh = s.bodies[&body].mesh.clone();
    let i = mesh.edge_at(at).unwrap();
    s.pick_part(Some(PickedPart { body, part: Part::Edge(i), point: at, normal: [0.; 3] }), false);
    mesh.edge_name_at(i as usize, at)
}

/// Review L, second round: a place a worker's answer replaces a feature's names keeps the
/// names it sent where the answer carries none (here, a new Fillet; `edge_edit`'s tests hold
/// Edges' Finish), and the feature, read back and resized, builds. Without `kept_names` it fails.
#[test]
fn a_new_fillet_answered_without_names_keeps_the_picked_name() {
    let (mut s, body, _) = box_scene();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(body).unwrap()).unwrap();
    s.accept_body(body, Ok(mesh));
    let sent = pick_named_edge(&mut s, body, [0., 10., 15.]);
    assert!(sent.is_some());
    let reply = evaluate_without_names(s.modifier_job_sized(Finish::Fillet, 1.).unwrap());
    assert!(reply.bodies[0].1.as_ref().unwrap().captured_picks().iter().all(Option::is_none), "the answer carries no names");
    assert!(s.finish_modifier(reply.into()).unwrap().contains("Created"));
    let f = s.inputs().rows()[0];
    assert_eq!(s.doc.item(f).unwrap().pick_names, [sent], "a new Fillet");
    resized_volume_is_the_hand_figure(&s.doc, body, f, "a new Fillet");
}

/// The same for a repair by Use Pick: the Fillet suppressed, its edge picked again on its input.
#[test]
fn a_repair_answered_without_names_keeps_the_picked_name() {
    let (mut s, body, _) = box_scene();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(body).unwrap()).unwrap();
    s.accept_body(body, Ok(mesh));
    pick_named_edge(&mut s, body, [0., 10., 15.]);
    let reply = evaluate(s.modifier_job_sized(Finish::Fillet, 1.).unwrap());
    assert!(s.finish_modifier(reply.into()).unwrap().contains("Created"));
    let f = s.inputs().rows()[0];
    s.doc.set_suppressed(f, true);
    s.set_input_rows(vec![f]);
    s.inputs_mut().parts_mut().clear();
    let input = MeshEngine::new().build(&s.doc.tagged_solid_of(f).unwrap()).unwrap();
    s.accept_body(f, Ok(input));
    s.retain_visible_selection();
    let sent = pick_named_edge(&mut s, f, [0., 10., -15.]);
    assert!(sent.is_some());
    let reply = evaluate_without_names(s.repick_job().unwrap());
    assert!(reply.bodies[0].1.as_ref().unwrap().captured_picks().iter().all(Option::is_none), "the answer carries no names");
    assert!(s.finish_modifier(reply.into()).is_some());
    assert_eq!(s.doc.item(f).unwrap().pick_names, [sent], "a repair by Use Pick");
    resized_volume_is_the_hand_figure(&s.doc, body, f, "a repair by Use Pick");
}
