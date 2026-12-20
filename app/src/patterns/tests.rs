use super::*;
use crate::{apply_field, sketch_ui, tests::widget_tree_without_a_window, App, Command, Field};
use solid_engine::{Built, Engine, MeshEngine};
use solid_model::{CombineMode, Kind, Shape, ShapeKind};

const TOOLS: [PatternTool; 3] = PatternTool::ALL;

fn world_for_test(tool: PatternTool) -> Option<WorldPattern> {
    match tool {
        PatternTool::Mirror => Some(WorldPattern::Mirror(Plane3::Yz)),
        PatternTool::Circular => Some(WorldPattern::Circular(Axis::Y)),
        PatternTool::Linear => None,
    }
}

fn evaluate(engine: &mut MeshEngine, job: Job) -> Built {
    Built {
        revision: job.revision,
        bodies: job.bodies.into_iter().map(|(id, solid)| (id, engine.build(&solid))).collect(),
    }
}

fn create(s: &mut State, tool: PatternTool) -> (ItemId, String) {
    let mut engine = MeshEngine::new();
    let mut job = s.pattern_job(tool, world_for_test(tool)).unwrap();
    let revision = s.doc.revision();
    loop {
        assert_eq!(s.doc.revision(), revision, "only validation success may mutate the document");
        let preview = job.bodies[0].1.clone();
        let reply = evaluate(&mut engine, job);
        assert!(reply.bodies[0].1.is_ok(), "{:?}", reply.bodies[0].1.as_ref().err());
        match s.advance_pattern(reply.into()).unwrap() {
            Progress::Build(next) => job = next,
            Progress::Status(message) => {
                let [id] = s.inputs().rows()[..] else { panic!("expected one selected feature") };
                assert_eq!(s.doc.tagged_solid_of(id), Some(preview));
                crate::tests::status::check(&message);
                return (id, message);
            }
        }
    }
}

fn check_close_circular_copy(angle: f64, radius: f64, name: &str, distance: &str) {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width: 300., height: 100., depth: 300. });
    s.doc.set_position(plate, [0.; 3]);
    let hole = s.doc.hole(plate, 10., None, solid_engine::FacePick {
        point: [0., 50., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let row = s.doc.pattern(hole, PatternKind::Circular {
        axis: Axis::Y, center: [-radius, 0., 0.], angle, count: 2,
    }).unwrap();
    let body = MeshEngine::new().build_within(&s.doc.tagged_solid_of(row).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    assert!((body.volume - 8992146.018).abs() < 0.001);
    s.accept_measure(row, Ok(body));
    assert_eq!(s.copies_cut(row), Some(("1 of 2 cut".into(),
        format!("1 of 2 holes cut. {name} is {distance} mm from Hole 1, closer than two bores can be told apart: it is left out"))));
}

#[test]
fn circular_copy_whose_written_angle_is_zero_has_a_number() {
    check_close_circular_copy(2. * (0.0001_f64 / 200.).asin().to_degrees(), 100., "Copy 2", "0.0001");
}

#[test]
fn circular_copy_whose_written_angle_is_a_full_turn_has_a_number() {
    check_close_circular_copy(360. - 2. * (0.0001_f64 / 200.).asin().to_degrees(), 100., "Copy 2", "0.0001");
}

/// A copy is named by the number the panel counts, whatever its turn (copysay1: it was "The
/// copy turned 0.0005°"); the distance keeps its figures.
#[test]
fn the_written_turn_keeps_the_half_thousandth_of_a_degree() {
    check_close_circular_copy(0.0005, 5., "Copy 2", "0.000043633");
}

#[test]
fn each_command_requires_exactly_one_root_body_and_blocks_sketch_mode() {
    let mut s = State::default();
    let a = s.doc.add(ShapeKind::Box);
    let b = s.doc.add(ShapeKind::Cylinder);
    let input = s.doc.add(ShapeKind::Sphere);
    s.doc.mirror(input, Plane3::Yz, 0., true).unwrap();
    let sketch = s.doc.add_sketch(solid_engine::Plane::Xy);
    let rev = s.doc.revision();
    for (tool, name) in TOOLS.into_iter().zip(["Linear Pattern", "Circular Pattern", "Mirror"]) {
        for selection in [vec![], vec![a, b], vec![sketch], vec![input]] {
            s.set_input_rows(selection);
            assert_eq!(s.pattern_job(tool, world_for_test(tool)).unwrap_err(), format!("For {name}, select a part of its own"));
            assert_eq!(s.doc.revision(), rev);
            assert!(s.pending_pattern.is_none());
        }
    }
    s.new_sketch(solid_engine::Plane::Xy);
    for tool in TOOLS {
        assert!(s.blocks_in_sketch(Command::Pattern(tool)));
    }
}

#[test]
fn each_command_selects_its_new_feature_in_one_undo_step_and_keeps_the_source_placement() {
    for tool in TOOLS {
        let mut s = State::default();
        let body = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_shape(body, Shape::Cylinder { radius: 10., height: 20. });
        s.doc.set_position(body, [35., 10., 1.]);
        s.doc.set_color(body, [25, 75, 125]);
        s.set_input_rows(vec![body]);
        let before = s.doc.items().to_vec();
        let (id, message) = create(&mut s, tool);
        let (kind, expected) = match tool {
            PatternTool::Linear => (
                Kind::Pattern {
                    whole_body: true,
                    source: body,
                    pattern: PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 },
                },
                "Linear Pattern 1: 3 of Cylinder 1 along X, 30 mm apart",
            ),
            PatternTool::Circular => (
                Kind::Pattern {
                    whole_body: true,
                    source: body,
                    pattern: PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 6 },
                },
                "Circular Pattern 1: 6 of Cylinder 1 about Y through the world origin, over 360 degrees (full circle)",
            ),
            PatternTool::Mirror => (
                Kind::Mirror { whole_body: true, source: body, plane: Plane3::Yz, offset: 0., keep: true },
                "Mirror 1: Cylinder 1 across the world Right plane (YZ), offset 0 mm, keeping the original",
            ),
        };
        assert_eq!(message, expected);
        let item = s.doc.item(id).unwrap();
        assert_eq!(item.kind, kind);
        assert_eq!(item.position, [0.; 3]);
        assert_eq!(item.rotation, [0.; 3]);
        assert_eq!(item.color, [25, 75, 125]);
        assert_eq!(s.doc.item(body), Some(&before[0]));
        assert_eq!(
            s.tree_rows().iter().map(|row| (row.id, row.depth)).collect::<Vec<_>>(),
            [(id, 0), (body, 1), (id, 1)]
        );
        let after = s.doc.items().to_vec();
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        assert!(s.doc.redo());
        assert_eq!(s.doc.items(), after);
    }
}

#[test]
fn the_linear_gap_uses_the_rounded_up_world_width_of_a_rotated_body() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(body, Shape::Box { width: 20., height: 5., depth: 7.25 });
    s.doc.set_position(body, [120., 6., -50.]);
    s.doc.set_rotation(body, [0., 90., 0.]);
    s.set_input_rows(vec![body]);
    let (id, message) = create(&mut s, PatternTool::Linear);
    assert_eq!(message, "Linear Pattern 1: 3 of Box 1 along X, 18 mm apart");
    assert_eq!(s.doc.item(body).unwrap().rotation, [0., 90., 0.]);
    assert_eq!(s.bodies[&id].mesh.min[0], 116.375);
    assert_eq!(s.bodies[&id].mesh.max[0], 159.625);
}

#[test]
fn a_cylinder_centered_on_the_axis_gets_a_pattern_and_a_notice_about_the_copies() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_position(body, [0., 43., 0.]);
    s.set_input_rows(vec![body]);
    let (id, message) = create(&mut s, PatternTool::Circular);
    assert_eq!(s.doc.inputs_of(id)[0].id, body);
    assert_eq!(message, "Circular Pattern 1: 6 of Cylinder 1 about Y through the world origin, over 360 degrees (full circle). Copies turn in place about the middle of Cylinder 1. Move the body off the axis, or move the centre in the properties");
}

#[test]
fn a_centered_rectangular_box_still_rotates_about_y_and_gets_the_on_axis_notice() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Box);
    s.set_input_rows(vec![body]);
    let (id, message) = create(&mut s, PatternTool::Circular);
    assert!(message.contains("Copies turn in place about the middle of Box 1. Move"));
    assert!(s.bodies[&id].mesh.volume > 40. * 20. * 30.);
}

#[test]
fn failed_creation_returns_the_engine_error_without_changing_history_or_selection() {
    for tool in TOOLS {
        let mut s = State::default();
        let first = s.doc.add(ShapeKind::Box);
        let second = s.doc.add(ShapeKind::Box);
        s.doc.set_position(second, [200., 10., 0.]);
        let body = s.doc.combine(CombineMode::Intersect, &[first, second]).unwrap();
        s.set_input_rows(vec![body]);
        let rev = s.doc.revision();
        let job = s.pattern_job(tool, world_for_test(tool)).unwrap();
        let reply = evaluate(&mut MeshEngine::new(), job);
        let error = reply.bodies[0].1.as_ref().unwrap_err();
        let Some(Progress::Status(message)) = s.advance_pattern(reply.clone().into()) else {
            panic!("expected a refusal")
        };
        assert_eq!(&message, &error.message);
        assert_eq!(s.doc.revision(), rev);
        assert_eq!(s.inputs().rows(), [body]);
        assert!(s.doc.undo());
        assert!(s.doc.item(body).is_none());
    }
}

#[test]
fn older_jobs_or_jobs_for_a_changed_document_or_selection_cannot_create_a_feature() {
    let mut s = State::default();
    let a = s.doc.add(ShapeKind::Box);
    let b = s.doc.add(ShapeKind::Box);
    s.set_input_rows(vec![a]);
    let first = s.pattern_job(PatternTool::Linear, None).unwrap();
    let second = s.pattern_job(PatternTool::Mirror, Some(WorldPattern::Mirror(Plane3::Yz))).unwrap();
    let mut engine = MeshEngine::new();
    assert!(s.advance_pattern(evaluate(&mut engine, first).into()).is_none());
    s.set_input_rows(vec![b]);
    assert!(s.advance_pattern(evaluate(&mut engine, second).into()).is_none());
    let third = s.pattern_job(PatternTool::Circular, Some(WorldPattern::Circular(Axis::Y))).unwrap();
    s.doc.set_position(b, [10., 0., 0.]);
    assert!(s.advance_pattern(evaluate(&mut engine, third).into()).is_none());
    assert_eq!(s.doc.items().len(), 2);
}

#[test]
fn refusal_at_the_feature_build_stage_leaves_no_pattern_after_a_successful_source_build() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Box);
    s.set_input_rows(vec![body]);
    let rev = s.doc.revision();
    let job = s.pattern_job(PatternTool::Linear, None).unwrap();
    let reply = evaluate(&mut MeshEngine::new(), job);
    let Some(Progress::Build(preview)) = s.advance_pattern(reply.into()) else {
        panic!("expected the feature build")
    };
    let error = solid_engine::BuildError::new("The union is empty.");
    let reply = Built { revision: preview.revision, bodies: vec![(body, Err(error.clone()))] };
    let Some(Progress::Status(message)) = s.advance_pattern(reply.into()) else { panic!("expected the error") };
    assert_eq!(message, error.message);
    assert_eq!(s.doc.revision(), rev);
    assert_eq!(s.inputs().rows(), [body]);
    assert_eq!(s.doc.items().len(), 1);
    assert!(s.doc.undo());
    assert!(s.doc.items().is_empty());
}

fn edit(s: &mut State, id: ItemId, index: usize, text: &str) -> String {
    apply_field(&mut s.doc, id, Field::Size(index), text)
}

#[test]
fn the_axis_and_plane_names_round_trip_in_either_case() {
    for (axis, name) in [(Axis::X, "X"), (Axis::Y, "Y"), (Axis::Z, "Z")] {
        assert_eq!(axis_name(axis), name);
        assert_eq!(read_axis(name), Some(axis));
        assert_eq!(read_axis(&name.to_ascii_lowercase()), Some(axis));
    }
    assert_eq!(read_axis("Q"), None);
    for (plane, name) in [(Plane3::Xy, "Front"), (Plane3::Xz, "Top"), (Plane3::Yz, "Right")] {
        assert_eq!(plane_name(plane), name);
        assert_eq!(read_plane(name), Some(plane));
        assert_eq!(read_plane(&name.to_ascii_lowercase()), Some(plane));
    }
    assert_eq!(read_plane("Left"), None);
}

#[test]
fn every_pattern_and_mirror_field_shows_the_applied_value_and_explains_refusals() {
    for tool in TOOLS {
        let mut s = State::default();
        let body = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_position(body, [35., 10., 0.]);
        s.set_input_rows(vec![body]);
        let (id, _) = create(&mut s, tool);
        let edits: &[(usize, &str, &str, &str, &str)] = match tool {
            PatternTool::Linear => &[
                (0, " z ", "Axis Z", "Axis", "Z"),
                (1, "-12,5", "Spacing -12.5 mm", "Spacing", "-12.5"),
                (2, "4", "Count 4", "Count", "4"),
            ],
            PatternTool::Circular => &[
                (0, "x", "Axis X", "Axis", "X"),
                (1, "-6", "Centre X -6 mm", "Centre X", "-6"),
                (2, "9.5", "Centre Y 9.5 mm", "Centre Y", "9.5"),
                (3, "12,5", "Centre Z 12.5 mm", "Centre Z", "12.5"),
                (4, "270", "Angle 270 degrees", "Angle", "270"),
                (5, "200", "Count 200", "Count", "200"),
            ],
            PatternTool::Mirror => &[
                (0, "fRoNt", "Plane Front", "Plane", "Front"),
                (1, "-8,5", "Offset -8.5 mm", "Offset", "-8.5"),
            ],
        };
        for &(index, text, message, label, shown) in edits {
            let before = s.doc.items().to_vec();
            assert_eq!(edit(&mut s, id, index, text), message);
            assert_eq!(sketch_ui::params(s.doc.item(id).unwrap(), None)[index], (label, shown.into()));
            let after = s.doc.items().to_vec();
            assert_ne!(after, before);
            assert!(s.doc.undo());
            assert_eq!(s.doc.items(), before);
            assert!(s.doc.redo());
            assert_eq!(s.doc.items(), after);
        }
        let kind = &s.doc.item(id).unwrap().kind;
        match tool {
            PatternTool::Linear => assert_eq!(
                *kind,
                Kind::Pattern {
                    whole_body: true,
                    source: body,
                    pattern: PatternKind::Linear { axis: Axis::Z, spacing: -12.5, count: 4 },
                }
            ),
            PatternTool::Circular => assert_eq!(
                *kind,
                Kind::Pattern {
                    whole_body: true,
                    source: body,
                    pattern: PatternKind::Circular {
                        axis: Axis::X,
                        center: [-6., 9.5, 12.5],
                        angle: 270.,
                        count: 200
                    },
                }
            ),
            PatternTool::Mirror => {
                assert_eq!(*kind, Kind::Mirror { whole_body: true, source: body, plane: Plane3::Xy, offset: -8.5, keep: true });
                s.doc.undo();
                let before = s.doc.items().to_vec();
                assert_eq!(
                    set_keep_original(&mut s.doc, id, false).as_deref(),
                    Some("Only the mirrored body")
                );
                assert!(matches!(s.doc.item(id).unwrap().kind, Kind::Mirror { keep: false, .. }));
                assert_eq!(
                    set_keep_original(&mut s.doc, id, true).as_deref(),
                    Some("Keep the original body")
                );
                assert!(matches!(s.doc.item(id).unwrap().kind, Kind::Mirror { keep: true, .. }));
                assert!(s.doc.undo());
                assert!(matches!(s.doc.item(id).unwrap().kind, Kind::Mirror { keep: false, .. }));
                assert!(s.doc.undo());
                assert_eq!(s.doc.items(), before);
            }
        }
        let refusals: &[(usize, &str, &str)] = match tool {
            PatternTool::Linear => &[
                (0, "Q", "Axis must be X, Y or Z"),
                (1, "0", "Spacing must be a finite, nonzero number"),
                (1, "NaN", "Spacing must be a finite, nonzero number"),
                // Review E, S5: too small to tell the copies apart is refused like 0.
                (1, "1e-300", "Spacing must be at least 0.000001 mm so the copies do not lie on one another"),
                (1, "-0.0000005", "Spacing must be at least 0.000001 mm so the copies do not lie on one another"),
            ],
            PatternTool::Circular => &[
                (0, "Q", "Axis must be X, Y or Z"),
                (1, "NaN", "Centre X must be a finite number"),
                (2, "Infinity", "Centre Y must be a finite number"),
                (3, "", "Centre Z must be a finite number"),
                (4, "400", "Angle must be greater than zero and at most 360 degrees"),
                (4, "0", "Angle must be greater than zero and at most 360 degrees"),
                (4, "NaN", "Angle must be greater than zero and at most 360 degrees"),
                (4, "1e-300", "The angle between copies must be at least 0.000001 degrees so they do not lie on one another"),
            ],
            PatternTool::Mirror => &[
                (0, "Left", "Plane must be Front, Top or Right"),
                (1, "NaN", "Offset must be a finite number"),
            ],
        };
        let before = s.doc.items().to_vec();
        let rev = s.doc.revision();
        for &(index, text, message) in refusals {
            assert_eq!(edit(&mut s, id, index, text), message);
        }
        let count = match tool {
            PatternTool::Linear => Some(2),
            PatternTool::Circular => Some(5),
            PatternTool::Mirror => None,
        };
        if let Some(index) = count {
            for text in ["1", "300", "2.5", "-4", "five", ""] {
                assert_eq!(edit(&mut s, id, index, text), "Count must be a whole number from 2 to 200");
            }
        }
        assert_eq!(s.doc.revision(), rev);
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn each_feature_can_be_suppressed_enabled_and_removed_with_the_same_history_as_finishing() {
    for tool in TOOLS {
        let mut s = State::default();
        let body = s.doc.add(ShapeKind::Box);
        s.doc.set_position(body, [40., 10., 0.]);
        s.set_input_rows(vec![body]);
        let (id, _) = create(&mut s, tool);
        assert_eq!(apply_field(&mut s.doc, id, Field::Position(0), "10"), "Position X 10 mm");
        assert_eq!(apply_field(&mut s.doc, id, Field::Rotation(1), "90"), "Rotation Y 90 degrees");
        assert_eq!(
            s.set_colour(id, [0, 16, 255]),
            format!("Recoloured {} to #0010FF", s.doc.item(id).unwrap().name)
        );
        let name = s.doc.item(id).unwrap().name.clone();
        let before = s.doc.items().to_vec();
        assert_eq!(s.suppress_selected(true), format!("{name} suppressed"));
        assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == id).unwrap().name, format!("{name} (suppressed)"));
        assert!(
            (MeshEngine::new().build(&s.doc.solid_of(id).unwrap()).unwrap().volume - 24_000.).abs() < 1e-6
        );
        assert_eq!(s.suppress_selected(false), format!("{name} enabled"));
        assert!(s.doc.undo());
        assert!(s.doc.item(id).unwrap().suppressed);
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        let (position, rotation) =
            solid_engine::compose_placements(([10., 0., 0.], [0., 90., 0.]), ([40., 10., 0.], [0.; 3]));
        assert_eq!(s.remove_feature(), format!("{name} removed. Box 1 is back"));
        assert_eq!(s.inputs().rows(), [body]);
        let item = s.doc.item(body).unwrap();
        assert_eq!((item.position, item.rotation, item.color), (position, rotation, [0, 16, 255]));
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn a_valid_spacing_that_the_engine_cannot_build_marks_the_pattern_failed_and_keeps_the_last_good_body() {
    for nested in [false, true] {
        let mut s = State::default();
        let source = s.doc.add(ShapeKind::Box);
        s.set_input_rows(vec![source]);
        let (id, _) = create(&mut s, PatternTool::Linear);
        let root = if nested {
            let other = s.doc.add(ShapeKind::Box);
            s.doc.combine(CombineMode::Union, &[id, other]).unwrap()
        } else {
            id
        };
        let mut engine = MeshEngine::new();
        let built = evaluate(&mut engine, s.next_job().unwrap());
        let good = built.bodies[0].1.as_ref().unwrap().clone();
        s.accept_body(root, Ok(good.clone()));
        s.nested_job();

        let before = s.doc.revision();
        edit(&mut s, id, 1, "1e308");
        assert_ne!(s.doc.revision(), before);
        let job = s.next_job().unwrap();
        assert_eq!(s.measure(s.doc.item(root).unwrap()), "updating...");
        let built = evaluate(&mut engine, job);
        let (built_id, err) = built.bodies.into_iter().next().unwrap();
        assert_eq!(root, built_id);
        let reason = err.as_ref().unwrap_err().message.clone();
        assert_eq!(
            s.accept_body(root, err),
            Some(format!("{} could not be built: {reason}", s.doc.item(root).unwrap().name)),
        );
        if nested {
            let built = evaluate(&mut engine, s.nested_job().unwrap());
            let (built_id, result) = built.bodies.into_iter().next().unwrap();
            assert_eq!(built_id, id);
            assert_eq!(s.accept_measure(id, result), Some(format!("Linear Pattern 1 could not be built: {reason}")));
        }
        // The exact build of 1e308 runs out of its allowance, and the row says so (N-088).
        let failed = if reason.contains("timed out") { "Linear Pattern 1 (failed: out of CPU time)" } else { "Linear Pattern 1 (failed)" };
        assert!(s.tree_rows().iter().any(|row| row.id == id && row.name == failed), "{reason} {:?}", s.tree_rows().iter().map(|r| r.name.clone()).collect::<Vec<_>>());
        assert!(!s.bodies[&root].current);
        assert!(std::sync::Arc::ptr_eq(&s.bodies[&root].mesh, &good));
        assert!(s.doc.undo());
        let built = evaluate(&mut engine, s.next_job().unwrap());
        s.accept_body(root, built.bodies.into_iter().next().unwrap().1);
        assert!(s.bodies[&root].current);
        if nested {
            let built = evaluate(&mut engine, s.nested_job().unwrap());
            s.accept_measure(id, built.bodies.into_iter().next().unwrap().1);
        }
        assert!(s.tree_rows().iter().any(|row| row.id == id && row.name == "Linear Pattern 1"));
    }
}

#[test]
fn the_demo_cuts_four_then_five_holes_and_six_bolt_holes_and_mirrors_half_an_l() {
    use solid_engine::{Outline, Plane, Segment};
    use std::f64::consts::PI;

    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 40. });
    s.doc.set_position(plate, [0., 5., 0.]);
    let cutter = add_cylinder(&mut s, 4., 20., [-40., 5., 0.]);
    let (row, _) = create(&mut s, PatternTool::Linear);
    assert_eq!(edit(&mut s, row, 1, "20"), "Spacing 20 mm");
    assert_eq!(edit(&mut s, row, 2, "4"), "Count 4");
    s.set_input_rows(vec![plate, row]);
    assert_eq!(s.combine_selected(CombineMode::Cut), "Cut 1: Box 1 minus 1 body");
    let plate_cut = s.inputs().rows()[0];
    let mut engine = MeshEngine::new();
    let mut volume = |doc: &Document, id| engine.build(&doc.solid_of(id).unwrap()).unwrap().volume;
    let four = volume(&s.doc, plate_cut);
    let one_hole = PI * 4. * 4. * 10.;
    near(four, 40_000. - 4. * one_hole, 4.);
    assert_eq!(s.doc.inputs_of(row)[0].id, cutter);

    let flange = add_cylinder(&mut s, 40., 10., [0., 5., 0.]);
    add_cylinder(&mut s, 3., 20., [28., 5., 0.]);
    let (bolt_circle, _) = create(&mut s, PatternTool::Circular);
    s.set_input_rows(vec![flange, bolt_circle]);
    s.combine_selected(CombineMode::Cut);
    let flange_cut = volume(&s.doc, s.inputs().rows()[0]);
    let bolt_holes = 6. * PI * 3. * 3. * 10.;
    // The disc and cutters are tessellated, so compare the cut and the removed volume.
    near(flange_cut, PI * 40. * 40. * 10. - bolt_holes, 65.);
    near(volume(&s.doc, flange) - flange_cut, bolt_holes, 3.);

    let sketch = s.doc.add_sketch(Plane::Xz);
    s.doc
        .sketch_add(
            sketch,
            Outline::Path {
                start: [0., 0.],
                segments: [[20., 0.], [20., 8.], [8., 8.], [8., 16.], [0., 16.]]
                    .map(|to| Segment::Line { to })
                    .to_vec(),
            },
        )
        .unwrap();
    let half = s.doc.extrude(sketch, 6.).unwrap();
    s.set_input_rows(vec![half]);
    let (bracket, _) = create(&mut s, PatternTool::Mirror);
    // Each half has a 20 × 8 leg and an 8 × 8 extension, both 6 mm thick.
    near(volume(&s.doc, bracket), 2. * (20. * 8. + 8. * 8.) * 6., 1e-6);

    s.set_input_rows(vec![row]);
    assert_eq!(edit(&mut s, row, 2, "5"), "Count 5");
    let five = volume(&s.doc, plate_cut);
    near(five, 40_000. - 5. * one_hole, 4.);
    near(four - five, one_hole, 1.);
    assert!(s.doc.undo());
    near(volume(&s.doc, plate_cut), four, 1e-6);
    assert!(s.doc.redo());
    near(volume(&s.doc, plate_cut), five, 1e-6);
}

fn add_cylinder(s: &mut State, radius: f64, height: f64, position: [f64; 3]) -> ItemId {
    let body = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(body, Shape::Cylinder { radius, height });
    s.doc.set_position(body, position);
    s.set_input_rows(vec![body]);
    body
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} vs {expected} (within {tolerance})");
}

#[test]
fn the_toolbar_and_property_widgets_dispatch_all_three_commands_and_their_new_controls() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
        let button = app.ui.button(cx, path);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(cx, &actions);
    };
    let field = |cx: &mut Cx, app: &mut App, path: &[LiveId], text: &str| {
        let input = app.ui.text_input(cx, path);
        app.type_into_field(&input, cx, text);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default()))
        });
        app.handle_actions(cx, &actions);
    };
    let buttons = [
        (ids!(linear_pattern), "Linear Pattern"),
        (ids!(circular_pattern), "Circular Pattern"),
        (ids!(mirror), "Mirror"),
    ];
    for (button, label) in buttons {
        assert_eq!(app.ui.button(&cx, button).text(), label);
        let before = app.s.doc.revision();
        press(&mut cx, &mut app, button);
        let prompt = match label {
            "Linear Pattern" => "Pick the body or feature to copy and, optionally, a direction edge. Press Return or Apply.",
            "Circular Pattern" => "Pick the body or feature to copy. Press Return or Apply to choose its axis.",
            _ => "Pick the body or feature to mirror, then a plane or flat face. Press Return or Apply.",
        };
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), prompt);
        assert!(app.ui.widget(&cx, ids!(feature_pick_panel)).visible());
        assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
        assert_eq!(app.s.doc.revision(), before);
    }
    press(&mut cx, &mut app, ids!(sketch_top));
    for (button, _) in buttons {
        press(&mut cx, &mut app, button);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
    }
    press(&mut cx, &mut app, ids!(finish_sketch));
    let source = add_cylinder(&mut app.s, 4., 20., [28., 5., 0.]);
    app.document_changed(&mut cx);
    for (button, label) in buttons {
        press(&mut cx, &mut app, button);
        if label == "Circular Pattern" { press(&mut cx, &mut app, ids!(axis_y)); }
        if label == "Mirror" { press(&mut cx, &mut app, ids!(mirror_right)); }
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.pending_pattern.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        let id = app.s.inputs().rows()[0];
        assert_eq!(app.s.doc.parent_of(source), Some(id));
        assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), if label == "Circular Pattern" { "Circular Pattern (full circle)" } else { label });
        assert!(app.ui.widget(&cx, ids!(suppressed)).visible());
        assert!(app.ui.widget(&cx, ids!(remove_feature)).visible());
        assert!(app.ui.widget(&cx, ids!(colour_row)).visible());
        assert!(app.ui.label(&cx, ids!(measure)).text().contains("mm3"));
        assert_eq!(app.ui.widget(&cx, ids!(keep_original)).visible(), label == "Mirror");
        assert_eq!(app.ui.widget(&cx, ids!(param4_row)).visible(), label == "Circular Pattern");
        assert_eq!(app.ui.widget(&cx, ids!(param5_row)).visible(), label == "Circular Pattern");
        if label == "Circular Pattern" {
            assert_eq!(app.ui.label(&cx, ids!(param4_label)).text(), "Angle");
            assert_eq!(app.ui.label(&cx, ids!(param5_label)).text(), "Count");
            field(&mut cx, &mut app, ids!(param4), "180");
            field(&mut cx, &mut app, ids!(param5), "4");
            assert_eq!(app.ui.text_input(&cx, ids!(param4)).text(), "180");
            assert_eq!(app.ui.text_input(&cx, ids!(param5)).text(), "4");
            field(&mut cx, &mut app, ids!(param5), "300");
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Count must be a whole number from 2 to 200");
            assert_eq!(app.ui.text_input(&cx, ids!(param5)).text(), "4");
        }
        if label == "Mirror" {
            let checkbox = app.ui.check_box(&cx, ids!(keep_original));
            assert_eq!(checkbox.text(), "Keep Original");
            assert!(checkbox.active(&cx));
            let actions = cx
                .capture_actions(|cx| cx.widget_action(checkbox.widget_uid(), CheckBoxAction::Change(false)));
            app.handle_actions(&mut cx, &actions);
            assert!(matches!(app.s.doc.item(id).unwrap().kind, Kind::Mirror { keep: false, .. }));
            assert!(!checkbox.active(&cx));
        }
        press(&mut cx, &mut app, ids!(remove_feature));
        assert_eq!(app.s.inputs().rows(), [source]);
        assert!(!app.ui.widget(&cx, ids!(keep_original)).visible());
        assert!(!app.ui.widget(&cx, ids!(param4_row)).visible());
        assert!(!app.ui.widget(&cx, ids!(param5_row)).visible());
    }
}

#[test]
fn patterns_and_mirrors_reopen_duplicate_and_export_through_the_existing_app_paths() {
    use std::{
        fs,
        time::{Instant, SystemTime, UNIX_EPOCH},
    };

    let (mut cx, mut app) = widget_tree_without_a_window();
    for (tool, x) in TOOLS.into_iter().zip([150., 28., 300.]) {
        add_cylinder(&mut app.s, 4., 20., [x, 10., 0.]);
        create(&mut app.s, tool);
    }
    let saved = app.s.doc.items().to_vec();
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = crate::tests::temp_place::TempPlace::new(&format!("patterns-{unique}"));
    let file = dir.join("patterns.solid");
    app.save_to(&mut cx, file.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    assert!(!app.s.doc.is_modified());
    app.new_document(&mut cx);
    app.open_from(&mut cx, file);
    crate::tests::wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.doc.items(), saved);
    app.s.select_all();
    assert_eq!(app.s.duplicate_selection(), "Duplicated");
    assert_eq!(app.s.inputs().rows().len(), 3);
    assert!(app.s.inputs().rows().iter().all(|id| app.s.doc.inputs_of(*id).len() == 1));
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), saved);
    assert!(app.s.doc.redo());
    assert_eq!(app.s.doc.roots().len(), 6);

    let job = app.s.next_job().unwrap();
    let built = evaluate(&mut MeshEngine::new(), job);
    for (id, result) in built.bodies {
        assert!(app.s.accept_body(id, result).is_none());
    }
    app.s.prepare_stl().unwrap();
    let deadline = Instant::now() + crate::worker_failures::GATE_WAIT;
    let stl = loop {
        if let Some(result) = app.s.prepared_stl() {
            break result.unwrap();
        }
        assert!(Instant::now() < deadline, "the STL encoder did not finish");
        std::thread::yield_now();
    };
    assert_eq!(stl.body_count(), "6 bodies");
    let path = dir.join("patterns.stl");
    app.export_to(&mut cx, path.clone(), stl);
    crate::tests::wait_for_file(&mut cx, &mut app);
    let bytes = fs::read(path).unwrap();
    let triangles = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert!(triangles > 0);
    assert_eq!(bytes.len(), 84 + 50 * triangles);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_hole_row_names_the_plate_and_explains_the_whole_body_switch() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let hole = s.doc.hole(plate, 3., None, solid_engine::FacePick {
        point: [-10., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    s.set_input_rows(vec![hole]);
    let (_, message) = create(&mut s, PatternTool::Linear);
    assert_eq!(message, "Linear Pattern 1: 2 copies of Hole 1. Tick Whole body to copy the part. 3 of 3 holes cut");
}

#[test]
fn a_partial_first_row_keeps_the_placed_seed_and_explains_the_mode_switch() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let hole = s.doc.hole(plate, 3., None, solid_engine::FacePick {
        point: [19., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    s.set_input_rows(vec![hole]);
    let mut engine = MeshEngine::new();
    let source = s.pattern_job(PatternTool::Linear, None).unwrap();
    let seed = evaluate(&mut engine, source);
    let mesh = seed.bodies[0].1.as_ref().unwrap().clone();
    let Some(Progress::Build(job)) = s.advance_pattern(seed.into()) else { panic!() };
    let Some(Progress::Status(message)) = s.advance_pattern(evaluate(&mut engine, job).into()) else { panic!() };
    let id = s.inputs().rows()[0];
    assert_eq!(message, "Linear Pattern 1: 2 copies of Hole 1. Tick Whole body to copy the part. 1 of 3 holes cut. Copy 2 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane");
    assert_eq!(s.doc.parent_of(hole), Some(id));
    assert!(s.bodies[&id].current);
    assert!((s.bodies[&id].mesh.volume - mesh.volume).abs() < 0.001);
}

#[test]
fn removing_a_repeated_feature_is_refused_by_name_without_retargeting_the_row() {
    for nested in [false, true] {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        let at = solid_engine::FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] };
        let input = if nested {
            s.doc.hole(stock, 2., Some(2.), solid_engine::FacePick { point: [-10., 10., -8.], ..at }).unwrap()
        } else { stock };
        let seed = s.doc.hole(input, 4., Some(3.), at).unwrap();
        let row = s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }).unwrap();
        let name = &s.doc.item(seed).unwrap().name;
        let expected = format!("{name} was not removed: Linear Pattern 1 repeats it. Remove Linear Pattern 1 first");
        let before = s.doc.to_json();
        let revision = s.doc.revision();
        s.set_input_rows(vec![seed]);
        assert_eq!(s.remove_feature(), expected);
        assert!(!s.doc.release(seed));
        assert_eq!(s.doc.to_json(), before);
        assert_eq!(s.doc.revision(), revision);
        s.doc.set_suppressed(seed, true);
        let mut engine = MeshEngine::new();
        let volume = |engine: &mut MeshEngine, id| engine.build(&s.doc.solid_of(id).unwrap()).unwrap().volume;
        assert!((volume(&mut engine, row) - volume(&mut engine, input)).abs() < 1e-6);
    }
}

#[test]
fn a_file_with_a_feature_mode_pattern_of_an_ordinary_body_builds_a_named_failure() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Box);
    let row = s.doc.pattern(body, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }).unwrap();
    let old = s.doc.to_json().replace(r#""type": "linear""#, r#""whole_body": false, "type": "linear""#);
    s.doc = Document::from_json(&old).unwrap();
    assert_eq!(s.doc.item(row).unwrap().kind.whole_body(), Some(false));
    let job = s.next_job().unwrap();
    let err = MeshEngine::new().build(&job.bodies[0].1).err().expect("invalid input must fail");
    assert!(err.message.contains("Box 1"), "{}", err.message);
    s.accept_body(row, Err(err));
    assert!(s.failures.contains_key(&row));
}

#[test]
fn repeated_cuts_and_unions_can_be_suppressed_and_their_removal_names_the_pattern() {
    for mode in [CombineMode::Cut, CombineMode::Union] {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        let tool = s.doc.add(ShapeKind::Cylinder);
        let seed = s.doc.combine(mode, &[stock, tool]).unwrap();
        let row = s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }).unwrap();
        s.doc.set_whole_body(row, false);
        s.set_input_rows(vec![seed]);
        assert!(s.remove_feature().contains("was not removed: Linear Pattern 1 repeats it"));
        assert!(s.doc.set_suppressed(seed, true));
        let opened = Document::from_json(&s.doc.to_json()).unwrap();
        assert!(opened.item(seed).unwrap().suppressed);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&opened.solid_of(row).unwrap()).unwrap();
        assert!((mesh.volume - engine.build(&opened.solid_of(stock).unwrap()).unwrap().volume).abs() < 1e-6);
    }
}

#[test]
fn a_partial_feature_row_keeps_the_placed_seed_on_redo_and_reopen() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let seed = s.doc.hole(plate, 3., Some(2.), solid_engine::FacePick {
        point: [16., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    s.doc.set_position(seed, [3., 1., 2.]);
    let row = s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, count: 3, spacing: 10. }).unwrap();
    let json = s.doc.to_json();
    let mut engine = MeshEngine::new();
    let rebuild = |s: &mut State, engine: &mut MeshEngine| {
        let job = s.next_job().unwrap();
        for (id, result) in evaluate(engine, job).bodies { s.accept_body(id, result); }
        if s.failures.contains_key(&row) {
            let mesh = crate::combine::surviving_body(&s.doc, row, engine, &|| false).unwrap();
            s.accept_failed_preview(row, mesh);
        }
    };
    let expected = engine.build(&Solid::Placed { solid: Box::new(s.doc.solid_of(seed).unwrap()),
        position: [3., 1., 2.], rotation: [0.; 3] }).unwrap();
    for transition in 0..3 {
        if transition == 1 {
            assert!(s.doc.undo());
            rebuild(&mut s, &mut engine);
            assert!(s.bodies[&seed].current);
            assert!(s.doc.redo());
        } else if transition == 2 {
            s = State::default();
            s.doc = Document::from_json(&json).unwrap();
        }
        rebuild(&mut s, &mut engine);
        assert!(!s.failures.contains_key(&row));
        assert_eq!(s.copies_cut(row).unwrap().0, "1 of 3 cut");
        let preview = s.bodies.get(&row).expect("partial row has its own body");
        assert!(preview.current);
        assert_eq!(preview.mesh.min, expected.min);
        assert_eq!(preview.mesh.max, expected.max);
        assert_eq!(preview.mesh.volume, expected.volume);
    }
    // Undoing a later repair restores the original failed state, whose last good body was its seed.
    assert!(s.doc.set_pattern(row, PatternKind::Linear { axis: Axis::X, count: 2, spacing: -5. }));
    rebuild(&mut s, &mut engine);
    assert!(s.bodies[&row].current);
    assert!(s.doc.undo());
    rebuild(&mut s, &mut engine);
    assert_eq!(s.bodies[&row].mesh.volume, expected.volume);
}

#[test]
fn coincident_circular_feature_copies_explain_why_they_add_no_bores() {
    for on_axis in [true, false] {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let seed = s.doc.hole(plate, 3., Some(2.), solid_engine::FacePick {
            point: [if on_axis { 0. } else { 6. }, 10., 0.], normal: [0., 1., 0.],
        }).unwrap();
        s.set_input_rows(vec![seed]);
        if on_axis {
            // Every copy drills the seed's hole again, so none removes anything more and the
            // pattern has made nothing (review K of hole3, finding 2): it says so, and the part
            // keeps the Hole's body.
            let mut engine = MeshEngine::new();
            let job = s.pattern_job(PatternTool::Circular, Some(WorldPattern::Circular(Axis::Y))).unwrap();
            let Some(Progress::Build(next)) = s.advance_pattern(evaluate(&mut engine, job).into()) else { panic!() };
            let Some(Progress::Status(message)) = s.advance_pattern(evaluate(&mut engine, next).into()) else { panic!() };
            // Each copy by the number the panel counts (copysay1), the original as copy 1.
            let omissions = (2..7).map(|n| format!("Copy {n} lands where Hole 1 has already cut, and its drill fits entirely within that cut")).collect::<Vec<_>>();
            assert_eq!(message, format!("Circular Pattern 1: 5 copies of Hole 1 (full circle). Tick Whole body to copy the part. 1 of 6 holes cut. {}", omissions.join(". ")));
        } else {
            let (_, message) = create(&mut s, PatternTool::Circular);
            assert!(message.contains("5 copies of"), "{message}");
        }
    }
}

#[test]
fn circular_copies_of_a_centred_cut_explain_that_no_more_material_is_removed() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let tool = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(tool, Shape::Cylinder { radius: 2., height: 40. });
    s.doc.set_position(tool, [0.; 3]);
    let seed = s.doc.combine(CombineMode::Cut, &[plate, tool]).unwrap();
    s.set_input_rows(vec![seed]);
    let (_, message) = create(&mut s, PatternTool::Circular);
    assert!(message.contains("remove no additional material"), "{message}");
}

#[test]
fn reopening_an_edited_partial_row_restores_its_seed_and_count() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let seed = s.doc.hole(stock, 4., Some(3.), solid_engine::FacePick {
        point: [-10., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let pattern = |count| PatternKind::Linear { axis: Axis::X, count, spacing: 10. };
    let row = s.doc.pattern(seed, pattern(3)).unwrap();
    let mut engine = MeshEngine::mesh_only();
    let rebuild = |s: &mut State, engine: &mut MeshEngine| {
        for (id, result) in evaluate(engine, s.next_job().unwrap()).bodies { s.accept_body(id, result); }
        if s.failures.contains_key(&row) {
            let mesh = crate::combine::surviving_body(&s.doc, row, engine, &|| false).unwrap();
            s.accept_failed_preview(row, mesh);
        }
    };
    rebuild(&mut s, &mut engine);
    let good = engine.build(&s.doc.solid_of(seed).unwrap()).unwrap().volume;
    assert!(s.bodies[&row].mesh.volume < good);
    assert!(s.doc.set_pattern(row, pattern(10)));
    rebuild(&mut s, &mut engine);
    assert_eq!(s.copies_cut(row).unwrap().0, "4 of 10 cut");
    assert!(s.doc.set_pattern(row, PatternKind::Linear { axis: Axis::X, count:10, spacing:50. }));
    rebuild(&mut s, &mut engine);
    assert_eq!(s.bodies[&row].mesh.volume, good);
    let json = s.doc.to_json();
    s = State::default();
    s.doc = Document::from_json(&json).unwrap();
    rebuild(&mut s, &mut engine);
    assert!(!s.failures.contains_key(&row));
    assert_eq!(s.copies_cut(row).unwrap().0, "1 of 10 cut");
    assert!(s.bodies[&row].current);
    assert_eq!(s.bodies[&row].mesh.volume, good, "only the seed bore survives");
    assert_eq!(engine.build(&s.doc.solid_of(row).unwrap()).unwrap().volume, good);
    assert!(s.doc.set_pattern(row, pattern(2)));
    rebuild(&mut s, &mut engine);
    assert!(s.doc.undo());
    rebuild(&mut s, &mut engine);
    assert_eq!(s.bodies[&row].mesh.volume, good, "undo restores the same failed state and preview");
}

#[test]
fn mirror_repeats_every_hole_of_a_selected_row_even_when_its_plate_sits_to_one_side() {
    use solid_engine::FacePick;
    for x in [0., 50.] {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let hole = s.doc.hole(plate, 2., None, FacePick { point: [-9.,10.,3.], normal: [0.,1.,0.] }).unwrap();
        let row = s.doc.pattern(hole, PatternKind::Linear { axis: Axis::Z, spacing: 4., count: 2 }).unwrap();
        s.doc.set_position(row, [x, 0., 0.]);
        s.set_input_rows(vec![row]);
        let (mirror, message) = if x != 0. {
            let mut engine = MeshEngine::new();
            let job = s.pattern_job(PatternTool::Mirror, Some(WorldPattern::Mirror(Plane3::Yz))).unwrap();
            let Some(Progress::Build(next)) = s.advance_pattern(evaluate(&mut engine, job).into()) else { panic!() };
            let Some(Progress::Status(message)) = s.advance_pattern(evaluate(&mut engine, next).into()) else { panic!() };
            assert!(message.contains("Tick Whole body"), "{message}");
            (s.inputs().rows()[0], message)
        } else { create(&mut s, PatternTool::Mirror) };
        assert_eq!(s.doc.item(mirror).unwrap().kind.whole_body(), Some(false), "{message}");
        assert!(message.contains("Whole body"), "{message}");
        if x != 0. {
            assert!(s.doc.set_whole_body(mirror, true));
            assert!(MeshEngine::new().build(&s.doc.solid_of(mirror).unwrap()).is_ok());
        } else {
            let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(mirror).unwrap()).unwrap();
            assert_eq!(s.copies_cut(mirror).unwrap().0, "4 of 4 cut");
            for x in [-9., 9.] { for z in [3., 7.] {
                assert!(mesh.face_info.iter().enumerate().any(|(i,_)| mesh.round_face(i).is_some_and(|r|
                    (r.center[0]-x).abs()<1e-6 && (r.center[2]-z).abs()<1e-6 && (r.diameter-2.).abs()<1e-6)),
                    "missing bore at ({x}, {z})");
            }}
            assert!(s.doc.set_whole_body(mirror, true));
            assert!(s.doc.undo());
            assert!(s.doc.set_suppressed(hole, true));
            assert!(MeshEngine::new().build(&s.doc.solid_of(mirror).unwrap()).is_ok());
        }
    }
}

#[test]
fn a_nested_repeat_names_the_root_and_its_source_without_naming_an_internal_body() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let hole = s.doc.hole(plate, 2., None, solid_engine::FacePick { point: [-9.,10.,3.], normal: [0.,1.,0.] }).unwrap();
    let row = s.doc.pattern(hole, PatternKind::Linear { axis: Axis::Z, spacing: 4., count: 2 }).unwrap();
    s.set_input_rows(vec![row]);
    let (mirror, msg) = create(&mut s, PatternTool::Mirror);
    assert_eq!(s.doc.roots()[0].id, mirror);
    assert_eq!(msg, "Mirror 1: 1 copy of Linear Pattern 1. Tick Whole body to copy the part. 4 of 4 holes cut");
}

#[test]
fn mirrored_and_linear_feature_copies_that_miss_the_stock_or_add_nothing_say_so() {
    for (tool, mode) in [(PatternTool::Mirror, CombineMode::Cut), (PatternTool::Linear, CombineMode::Cut),
                         (PatternTool::Mirror, CombineMode::Union)] {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        s.doc.set_position(plate, [14., 10., 0.]);
        let cutter = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_shape(cutter, Shape::Cylinder { radius: 2., height: if mode == CombineMode::Cut { 40. } else { 6. } });
        s.doc.set_position(cutter, [if mode == CombineMode::Cut { 32. } else { 0. }, 10., 0.]);
        let seed = s.doc.combine(mode, &[plate, cutter]).unwrap();
        s.set_input_rows(vec![seed]);
        let (row, message) = create(&mut s, tool);
        assert_eq!(s.doc.item(row).unwrap().kind.whole_body(), Some(mode == CombineMode::Union));
        if mode == CombineMode::Union {
            assert!(message.contains("Copied the whole body"));
            continue;
        }
        let verb = if mode == CombineMode::Cut { "remove" } else { "add" };
        assert!(message.contains(&format!("copies {verb} no additional material")), "{message}");
        assert!(!message.contains("repeated"), "{message}");
    }
}

#[test]
fn building_a_clean_row_cannot_change_the_bytes_that_save_will_write() {
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/pattern-checkpoint.solid")).unwrap();
    let before = s.doc.to_json();
    let revision = s.doc.revision();
    let row = s.doc.roots()[0].id;
    let mesh = MeshEngine::new().build(&s.doc.solid_of(row).unwrap()).unwrap();
    s.accept_body(row, Ok(mesh));
    assert_eq!(s.doc.revision(), revision);
    assert!(!s.doc.is_modified());
    assert_eq!(s.doc.to_json(), before);
}

#[test]
fn a_circular_hole_notice_follows_the_resolved_bores_in_both_directions() {
    for (plate_x, click_x, bores) in [(6., 0., 6.), (0., 6., 1.)] {
        let mut s = State::default();
        s.doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/coincident-label.solid")).unwrap();
        let hole = s.doc.roots()[0].id;
        let plate = s.doc.inputs_of(hole)[0].id;
        s.doc.set_position(plate, [plate_x, 0., 0.]);
        let mut at = match s.doc.item(hole).unwrap().kind { Kind::Hole { at, .. } => at, _ => unreachable!() };
        at.point[0] = click_x;
        s.doc.set_hole_pick(hole, at);
        s.set_input_rows(vec![hole]);
        let mut engine = MeshEngine::new();
        let job = s.pattern_job(PatternTool::Circular, Some(WorldPattern::Circular(Axis::Y))).unwrap();
        let Some(Progress::Build(next)) = s.advance_pattern(evaluate(&mut engine, job).into()) else { panic!() };
        let Some(Progress::Status(message)) = s.advance_pattern(evaluate(&mut engine, next).into()) else { panic!() };
        let row = s.inputs().rows()[0];
        let expected = 24000. - bores * std::f64::consts::PI * 2.5_f64.powi(2) * 10.;
        assert!((s.bodies[&row].mesh.volume - expected).abs() < 0.001);
        // One bore: every copy drills the seed's hole again, and the pattern has made nothing
        // (review K of hole3, finding 2); the part keeps the Hole's body.
        assert_eq!(message.contains("lands where Hole 1 has already cut, and can remove less than 0.0005 mm3, by the bound on its cutter"), bores == 1., "{message}");
        assert!(message.contains("5 copies of"), "{message}");
        assert!(message.contains(&format!("{bores} of 6 holes cut")), "{message}");
    }
}

#[test]
fn a_hole_starts_as_a_feature_after_quarter_turns_and_on_either_side_of_the_plane() {
    let mut doc = Document::from_json(include_str!("../../../crates/model/tests/fixtures/mirror-touch.solid")).unwrap();
    let hole = doc.roots()[0].id;
    let mut engine = MeshEngine::new();
    for (axis, degrees) in [1, 0, 2].into_iter().flat_map(|a| [90., 180., 270.].map(move |d| (a, d))) {
        let mut rotation = [0.; 3];
        rotation[axis] = degrees;
        let half = if degrees == 180. || axis == 0 { 30. } else if axis == 1 { 20. } else { 5. };
        for (side, overlap) in [(1., 0.), (-1., 0.), (1., 0.001), (-1., -0.001)] {
            let position = [half * side - overlap, 0., 0.];
            doc.set_rotation(hole, rotation);
            doc.set_position(hole, position);
            let mesh = engine.build(&Solid::Placed { solid: Box::new(doc.solid_of(hole).unwrap()), position, rotation }).unwrap();
            let choice = Creation::from_source(WorldPattern::Mirror(Plane3::Yz), doc.item(hole).unwrap(), &mesh, doc.default_whole_repeat(hole));
            assert!(matches!(choice, Creation::Mirror { plane: Plane3::Yz, whole_body: false }),
                "axis {axis}, angle {degrees}, side {side}, overlap {overlap}, X bounds {}..{}", mesh.min[0], mesh.max[0]);
        }
    }
}

#[test]
fn a_hole_near_either_end_starts_a_row_inward_even_on_a_side_face() {
    for (at,normal,expected_axis,sign) in [
        ([18.,10.,0.],[0.,1.,0.],Axis::X,-1.),
        ([-18.,10.,0.],[0.,1.,0.],Axis::X,1.),
        ([20.,0.,13.],[1.,0.,0.],Axis::Z,-1.),
    ] {
        let mut s=State::default();
        let b=s.doc.add(ShapeKind::Box);
        let h=s.doc.hole(b,2.,None,solid_engine::FacePick {point:at,normal}).unwrap();
        s.set_input_rows(vec![h]);
        s.start_pattern(PatternTool::Linear);
        let end=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        let message=loop {
            assert!(std::time::Instant::now()<end);
            if let Some(reply)=s.modifier_worker.as_ref().unwrap().poll() {
                if let Some(message)=s.modifier_reply(reply) { break message; }
            }
            std::thread::yield_now();
        };
        assert!(message.contains("2 copies of"),"{message}");
        let Kind::Pattern {pattern:PatternKind::Linear{axis,spacing,..},..}=s.doc.item(s.inputs().rows()[0]).unwrap().kind else { panic!() };
        assert_eq!(axis,expected_axis);
        assert_eq!(spacing.signum(),sign);
    }
}

#[test]
fn a_linear_row_of_a_reopened_named_hole_can_start_before_panel_coordinates_arrive() {
    let mut s=State::default();
    s.doc=Document::from_json(include_str!("../../../crates/model/tests/fixtures/coincident-label.solid")).unwrap();
    let hole=s.doc.roots()[0].id;
    s.set_input_rows(vec![hole]);
    assert!(s.hole_inputs.is_empty());
    s.start_pattern(PatternTool::Linear);
    let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    loop {
        assert!(std::time::Instant::now()<until);
        if let Some(reply)=s.modifier_worker.as_ref().unwrap().poll() {
            if let Some(msg)=s.modifier_reply(reply) { assert!(msg.contains("2 copies of"),"{msg}"); break; }
        }
        std::thread::yield_now();
    }
}

#[test]
fn both_delete_commands_name_the_repeating_mirror_even_after_it_is_renamed() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let h = s.doc.hole(stock, 2., None, solid_engine::FacePick {
        point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    let row = s.doc.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 5., count: 3 }).unwrap();
    let mirror = s.doc.mirror_with_mode(row, Plane3::Yz, 0., true, false).unwrap();
    s.doc.rename(mirror, "Far side");
    s.set_input_rows(vec![row]);
    let revision = s.doc.revision();
    // v0.34: Delete names the repeating mirror and asks (N-091); Remove Feature still refuses.
    assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
    assert_eq!(s.delete_question.take().unwrap().question(), "Delete Linear Pattern 1 and what is built on it: Far side? Linear Pattern 1 cannot go alone: Far side repeats it");
    assert_eq!(s.remove_feature(), "Linear Pattern 1 was not removed: Far side repeats it. Remove Far side first");
    assert_eq!(s.doc.revision(), revision);
}

#[test]
fn all_three_repetitions_insert_below_the_anchor_and_keep_their_world_axes() {
    for tool in TOOLS {
        let mut s = State::default();
        let base = s.doc.add(ShapeKind::Box);
        let hole = s
            .doc
            .hole(
                base,
                2.,
                None,
                // Off the Front plane, so that no tool's copy drills the Hole again (a copy that
                // does removes nothing more, and the repeat would make nothing).
                solid_engine::FacePick {
                    point: [-5., 10., 3.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap();
        let upper = s.doc.fillet(hole, 1., vec![]).unwrap();
        s.doc.set_rotation(upper, [0., 90., 0.]);
        s.set_input_rows(vec![upper]);
        s.roll_back();
        let before = s.doc.items().to_vec();
        let (id, _) = create(&mut s, tool);
        assert_eq!(s.doc.item(id).unwrap().kind.whole_body(), Some(false));
        assert_eq!(s.rollback_body(), Some(id));
        assert_eq!(s.doc.inputs_of(id)[0].id, hole);
        let m = s.doc.world_matrix(id);
        for (x, y) in m
            .iter()
            .flatten()
            .zip(solid_viewport::math::IDENTITY.iter().flatten())
        {
            assert!((x - y).abs() < 1e-8);
        }
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn picked_mirrors_and_circular_axes_use_the_recovered_body_visible_at_rollback() {
    for tool in [PatternTool::Mirror, PatternTool::Circular] {
        let mut s = State::default();
        let circular = tool == PatternTool::Circular;
        let stock = s.doc.add(if circular { ShapeKind::Cylinder } else { ShapeKind::Box });
        if circular { s.doc.set_shape(stock, Shape::Cylinder { radius: 20., height: 20. }); }
        s.doc.set_position(stock, [0.; 3]);
        // A whole cylinder is invariant about its rim. An eccentric bore makes
        // the recovered body a real pattern seed: the rotated copies fill the bore.
        let stock = if circular {
            s.doc.hole(stock, 3., None, solid_engine::FacePick {
                point: [8., 10., 0.], normal: [0., 1., 0.],
            }).unwrap()
        } else { stock };
        let finish = s.doc.fillet(stock, 2., vec![if circular { [20., 10., 0.] } else { [20., 0., 15.] }]).unwrap();
        let upper = s
            .doc
            .hole(
                finish,
                3.,
                None,
                solid_engine::FacePick {
                    point: [0., 10., 0.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap();
        s.doc.set_fillet(finish, 800.);
        s.set_input_rows(vec![upper]);
        s.roll_back();
        let mut engine = MeshEngine::new();
        let history = s.doc.build_history(finish, &mut engine, &|| false).unwrap();
        let stock_mesh = history.rows[&finish].mesh.clone().unwrap();
        s.install_history(crate::history::EvaluatedPart {
            root: finish,
            revision: 0,
            document: s.doc.revision(),
            history,
            view: Some(Arc::new(crate::view_mesh(&stock_mesh))),
        });
        let (point, normal, part) = if matches!(tool, PatternTool::Mirror) {
            let p = [20., 0., 0.];
            let n = [1., 0., 0.];
            (p, n, Part::Face(stock_mesh.face_at(p, n).unwrap()))
        } else {
            let p = [20., 10., 0.];
            (p, [0.; 3], Part::Edge(stock_mesh.edge_at(p).unwrap()))
        };
        s.pick_part(
            Some(crate::PickedPart {
                body: finish,
                point,
                normal,
                part,
            }),
            false,
        );
        assert!(s.start_pattern(tool).starts_with("Building"));
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        let message = loop {
            assert!(std::time::Instant::now() < deadline);
            if let Some(reply) = s.modifier_worker.as_ref().unwrap().poll() {
                if let Some(message) = s.modifier_reply(reply) {
                    break message;
                }
            }
            std::thread::yield_now();
        };
        let wrap = s.rollback_body().unwrap();
        assert_ne!(wrap, finish, "{message}");
        assert_eq!(s.doc.inputs_of(wrap)[0].id, finish);
        assert!(s.doc.item(wrap).unwrap().pick_names[0].is_some());
        s.roll_forward();
        let result = s.doc.build_history(upper, &mut engine, &|| false).unwrap();
        assert!(result.omitted.contains(&finish));
        assert!(result.rows[&wrap].reason().is_none());
        let volume = result.rows[&wrap].mesh.as_ref().unwrap().volume;
        if circular {
            let full_cylinder = std::f64::consts::PI * 20_f64.powi(2) * 20.;
            assert!((volume - full_cylinder).abs() < 0.001, "{volume}");
        }
        assert!(s.doc.set_suppressed(finish, true));
        assert!(
            (volume
                - engine
                    .build(&s.doc.tagged_solid_of(wrap).unwrap())
                    .unwrap()
                    .volume)
                .abs()
                < 1e-6
        );
    }
}

#[test]
fn mirroring_the_rolled_stock_on_a_construction_plane_uses_its_surviving_body() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    s.doc.set_position(stock, [0.; 3]);
    let finish = s.doc.fillet(stock, 1., vec![[20., 0., 15.]]).unwrap();
    let upper = s.doc.hole(finish, 3., None, solid_engine::FacePick {
        point: [0., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let plane = s.doc.add_reference_plane(solid_model::ReferencePlane {
        support: solid_model::PlaneSupport::Base(solid_engine::Plane::Yz), offset: 20.,
    }, Vec::new()).unwrap();
    s.doc.set_fillet(finish, 800.);
    s.set_input_rows(vec![upper]);
    s.roll_back();
    s.set_input_rows(vec![finish, plane]);
    s.check_rollback_selection();
    assert_eq!(s.rollback_body(), Some(finish));
    let mut engine = MeshEngine::new();
    let history = s.doc.build_history(finish, &mut engine, &|| false).unwrap();
    let view = Some(Arc::new(crate::view_mesh(history.rows[&finish].mesh.as_ref().unwrap())));
    s.install_history(crate::history::EvaluatedPart {
        root: finish, revision: 0, document: s.doc.revision(), history, view,
    });
    let started = s.start_pattern(PatternTool::Mirror);
    assert!(started.starts_with("Building"), "{started}");
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    let message = loop {
        assert!(std::time::Instant::now() < deadline);
        if let Some(reply) = s.modifier_worker.as_ref().unwrap().poll() {
            if let Some(text) = s.modifier_reply(reply) { break text; }
        }
        std::thread::yield_now();
    };
    let mirrored = s.rollback_body().unwrap();
    assert_ne!(mirrored, finish, "{message}");
    assert_eq!(s.doc.item(mirrored).unwrap().plane_link.unwrap().plane, plane);
    s.roll_forward();
    let rebuilt = s.doc.build_history(upper, &mut engine, &|| false).unwrap();
    assert_eq!(rebuilt.omitted, [finish].into());
    assert!((rebuilt.rows[&mirrored].mesh.as_ref().unwrap().volume - 48000.).abs() < 1e-6);
}

#[test]
fn converted_angles_and_fractional_lengths_use_the_field_precision_in_status() {
    let mut doc = Document::new();
    let box_id = doc.add(ShapeKind::Box);
    let row = doc.pattern(box_id,PatternKind::Circular { axis:Axis::Y,center:[0.;3],angle:180.,count:3 }).unwrap();
    assert_eq!(apply_field(&mut doc,row,Field::Size(4),"1rad"),"Angle 57.29578 degrees");
    // The field shows the stored number to six decimals, and the status says it as the field
    // shows it (review AS, 6; smalls1 item 4 had the status keep three).
    assert_eq!(params(doc.item(row).unwrap())[4].1,"57.29578");
    assert!(matches!(doc.item(row).unwrap().kind, Kind::Pattern {pattern: PatternKind::Circular {angle,..},..}
        if (angle-1f64.to_degrees()).abs()<1e-12));
    assert_eq!(apply_field(&mut doc,box_id,Field::Rotation(1),"-1rad"),"Rotation Y -57.29578 degrees");
    assert_eq!(apply_field(&mut doc,box_id,Field::Position(0),"-1in/3"),"Position X -8.466667 mm");
    assert_eq!(apply_field(&mut doc,box_id,Field::Size(0),"1in/3"),"Width 8.466667 mm");
    assert_eq!(apply_field(&mut doc,row,Field::Size(2),"1in/3"),"Centre Y 8.466667 mm");
}

#[test]
fn a_face_waits_for_its_feature_owner_while_the_extrude_row_can_repeat_at_once() {
    use crate::PickedPart;
    use solid_engine::{FaceGrid, Outline, Plane};
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(stock, Shape::Box { width: 90., height: 40., depth: 10. });
    let mut engine = MeshEngine::new();
    let base = engine.build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = base.face_at([0., 0., 5.], [0., 0., 1.]).unwrap() as usize;
    let sketch = s.doc.add_sketch(Plane::Xy);
    let grid = FaceGrid { origin: [0., 0., 5.], u: [1., 0., 0.], normal: [0., 0., 1.] };
    s.doc.attach_sketch(sketch, stock, base.face_name(face).unwrap().clone(), grid, Plane::Xy, (grid.origin, [0.; 3])).unwrap();
    s.doc.try_sketch_add(sketch, Outline::Circle { center: [-25., 0.], radius: 3. }).unwrap();
    let (root, tool) = s.doc.extrude_on_body(CombineMode::Union, stock, sketch, 7.).unwrap();
    let mesh = engine.build(&s.doc.tagged_solid_of(root).unwrap()).unwrap();
    assert!(mesh.exact);
    let (face, cap) = mesh.face_info.iter().enumerate()
        .find(|(i, cap)| mesh.face_owner(*i) == Some(tool) && cap.normal == Some([0., 0., 1.])).unwrap();
    let pick = PickedPart { body: root, part: Part::Face(face as u32), point: cap.middle, normal: cap.normal.unwrap() };

    s.set_input_rows(vec![root]);
    s.set_input_parts(vec![pick]);
    assert_eq!(s.pattern_job(PatternTool::Linear, None).unwrap_err(), "Wait for exact faces, or select the feature’s row");
    s.set_input_rows(vec![tool]);
    s.set_input_parts(Vec::new());
    assert_eq!(s.pattern_job(PatternTool::Linear, None).unwrap().bodies[0].0, root);

    s.accept_body(root, Ok(mesh));
    s.set_input_rows(vec![root]);
    s.set_input_parts(vec![pick]);
    assert_eq!(s.attached_repeat_seed(root).unwrap(), (root, Some(pick)));
}

#[test]
fn the_first_published_pattern_can_name_a_copy_before_another_build_arrives() {
    let mut s=State::default();
    let seed=s.doc.add(ShapeKind::Box);
    s.set_input_rows(vec![seed]);
    let mut engine=MeshEngine::new();
    let job=s.pattern_job(PatternTool::Linear, None).unwrap();
    let Progress::Build(job)=s.advance_pattern(evaluate(&mut engine,job).into()).unwrap() else {panic!("expected the row")};
    let Progress::Status(_)=s.advance_pattern(evaluate(&mut engine,job).into()).unwrap() else {panic!("expected a published mesh")};
    let row=s.inputs().rows()[0];
    let body=&s.bodies[&row].mesh;
    let copy=body.edge_info.iter().position(|e|e.middle[0]>60.).unwrap();
    let name=body.edge_name(copy).expect("the command must publish the copy's own name");
    let rebuilt=engine.build(&s.doc.tagged_solid_of(row).unwrap()).unwrap();
    assert_eq!(rebuilt.named_edge_index(&name).unwrap(),rebuilt.edge_at(body.edge_info[copy].middle).unwrap() as usize);
    assert!(engine.build(&s.doc.tagged_solid_of(seed).unwrap()).unwrap().named_edge_index(&name).is_err());
}

#[test]
fn mirror_without_a_plane_waits_without_changing_the_document() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let box_id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![box_id]);
    let prior = app.s.doc.to_json();
    assert!(app.command(&mut cx, Command::Pattern(PatternTool::Mirror)));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Pick a flat face or a reference plane"));
    assert!(app.s.pending_pattern.is_none());
    assert_eq!(app.s.doc.to_json(), prior);
    assert!(app.ui.view(&cx, ids!(mirror_choice)).visible());
    app.command(&mut cx, Command::View(crate::StandardView::Top));
    assert!(app.s.mirror_waiting());
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
    }));
    assert!(!app.s.mirror_waiting());
    assert!(!app.ui.view(&cx, ids!(mirror_choice)).visible());
    assert_eq!(app.s.doc.to_json(), prior);
    app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
    app.mirror_chosen(&mut cx, Some(Plane3::Xz));
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
        Kind::Mirror { plane: Plane3::Xz, .. }));
}

#[test]
fn a_boss_mirror_warns_about_a_redundant_or_loose_copy_and_keeps_the_part_geometry() {
    use solid_engine::{FaceGrid, Outline, Plane};
    for x in [0., 80.] {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        s.doc.set_position(stock, [x, 0., 0.]);
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
        let grid = FaceGrid { origin: [0., 10., 0.], u: [1., 0., 0.], normal: [0., 1., 0.] };
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.doc.attach_sketch(sketch, stock, mesh.face_name(face).unwrap().clone(),
            grid, Plane::Xz, (grid.origin, [0.; 3])).unwrap();
        s.doc.try_sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
        let (seed, _) = s.doc.extrude_on_body(CombineMode::Union, stock, sketch, 5.).unwrap();
        assert!(!s.doc.default_whole_repeat(seed));
        s.set_input_rows(vec![seed]);
        let mut engine = MeshEngine::new();
        let job = s.pattern_job(PatternTool::Mirror, Some(WorldPattern::Mirror(Plane3::Yz))).unwrap();
        let Progress::Build(job) = s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() else { panic!("expected validation") };
        let Progress::Status(message) = s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() else { panic!("expected a mirror") };
        let id = s.inputs().rows()[0];
        let expected = if x == 0. { "add no additional material" } else { "pieces that do not touch" };
        assert!(message.contains(expected), "{message}");
        assert!(s.combination_notice(id).is_some());
        let body = &s.bodies[&id].mesh;
        assert!(body.exact);
        assert!((body.volume - if x == 0. { 24080. } else { 24160. }).abs() < 1e-5);
    }
}

/// A Revolve Cut under a Linear Pattern with a copy past the shaft's end: the row says how many
/// of its grooves change the part (review L of hole3, second round), and the volume is the
/// shaft less two grooves.
#[test]
fn a_row_of_revolve_cuts_says_how_many_grooves_cut() {
    use solid_engine::{Outline, Plane};
    use solid_model::RevolveAxis;
    let mut s = State::default();
    let mut engine = MeshEngine::new();
    let sketch = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(sketch, Outline::Rect { center: [2.5, 5.], size: [105., 10.] }).unwrap();
    s.doc.revolve_on(sketch, RevolveAxis::Horizontal, 360.).unwrap();
    let groove = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(groove, Outline::Rect { center: [0., 9.5], size: [1.5, 1.] }).unwrap();
    let draft = s.doc.draft_automatic_cut(groove, None).unwrap().with_turn(RevolveAxis::Horizontal, 360.).unwrap();
    let edit = draft.build(&mut engine, &|| false).map_err(|e| e.message).unwrap();
    let (cut, _) = s.doc.commit_extrusion(edit).unwrap();
    // Grooves at x = 0, 40 and 80; the shaft ends at 55.
    let row = s.doc.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 40., count: 3 }).unwrap();
    let built = engine.build(&s.doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!(built.exact);
    let hand = std::f64::consts::PI * (100. * 105. - 2. * 19. * 1.5);
    assert!((built.volume - hand).abs() < 1e-3, "{} against {hand}", built.volume);
    s.accept_body(row, Ok(built));
    assert!(s.combination_notice(row).is_some_and(|s| s.contains("2 of 3 copies change the part")), "{:?}", s.combination_notice(row));
    assert!(s.tree_rows().iter().any(|r| r.id == row && r.name.ends_with("(2 of 3 cut)")));
}

#[test]
fn a_row_of_cuts_reports_a_copy_that_misses_even_if_another_copy_cuts() {
    use solid_engine::{Outline, Plane};
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let sketch = s.doc.add_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3]).unwrap();
    s.doc.try_sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
    let (seed, _) = s.doc.extrude_on_body(CombineMode::Cut, stock, sketch, -5.).unwrap();
    let row = s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 3 }).unwrap();
    let recipe = s.doc.tagged_solid_of(row).unwrap();
    let mut counted = false;
    for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
        let built = engine.build(&recipe).unwrap();
        assert!((built.volume - 23840.).abs() < 1e-5, "original and one copy remove material");
        let exact = built.exact;
        s.accept_body(row, Ok(built));
        assert!(s.combination_notice(row).is_some_and(|s| s.contains("A copy removes no additional material")));
        // On the exact body the row says how many of its cuts change the part (review L,
        // finding 4): the seed and one copy of three.
        if exact {
            assert!(s.combination_notice(row).is_some_and(|s| s.contains("2 of 3 copies change the part")), "{:?}", s.combination_notice(row));
            assert!(s.tree_rows().iter().any(|r| r.id == row && r.name.ends_with("(2 of 3 cut)")));
            counted = true;
        }
    }
    assert!(counted, "the exact body was counted");
}

// The third by-hand session: a rib mirrored across Right by default became a loose
// triangle inside the part, without a word (decision N-076).
#[test]
fn a_mirrored_rib_says_when_its_copy_stands_loose_or_adds_nothing() {
    use solid_engine::{Plane, Segment};
    let line = |to| Segment::Line { to };
    for (plane, z, warning, volume) in [
        (Plane3::Yz, 30., Some("pieces that do not touch"), 54720. + 5400.),
        (Plane3::Xy, 0., Some("no additional material"), 54720. + 2700.),
        (Plane3::Xy, 30., None, 54720. + 5400.),
    ] {
        let mut s = State::default();
        let profile = s.doc.add_sketch(Plane::Xy);
        let shape = [[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.], [0., 0.]].map(line);
        s.doc.sketch_add_path(profile, [0., 0.], &shape, &[]).unwrap();
        let stock = s.doc.extrude(profile, 80.).unwrap();
        s.doc.set_extrude(stock, 80., true);
        let sketch = s.doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
        s.doc.sketch_add_path(sketch, [6., 36.], &[line([36., 6.])], &[]).unwrap();
        let rib = s.doc.commit_built_section(s.doc.revision(),
            &Kind::Rib { source: stock, sketch, thickness: 6., flipped: false }).unwrap();
        s.set_input_rows(vec![rib]);
        let mut engine = MeshEngine::new();
        let job = s.pattern_job(PatternTool::Mirror, Some(WorldPattern::Mirror(plane))).unwrap();
        let Progress::Build(job) = s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() else { panic!("expected validation") };
        let Progress::Status(message) = s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() else { panic!("expected a mirror") };
        let mirror = s.inputs().rows()[0];
        assert!(matches!(s.doc.item(mirror).unwrap().kind, Kind::Mirror { plane: p, .. } if p == plane));
        let body = &s.bodies[&mirror].mesh;
        assert!(body.exact && (body.volume - volume).abs() < 1e-3, "{plane:?} at {z}: {}", body.volume);
        match warning {
            Some(warning) => {
                assert!(message.contains(warning), "{plane:?} at {z}: {message}");
                assert!(s.combination_notice(mirror).is_some_and(|n| n.contains(warning)),
                    "{plane:?} at {z}: {:?} {:?} {:?}", s.combination_notice(mirror), body.combination, s.doc.item(mirror).unwrap().kind.whole_body());
            }
            None => {
                assert!(!message.contains("do not touch") && !message.contains("no additional"), "{message}");
                assert!(s.combination_notice(mirror).is_none());
            }
        }
    }
}

// Review E, S1: a part that was already two solids apart gets no "pieces that do not touch"
// from a repeat whose copies are all attached; a copy left in the air between them still does.
#[test]
fn a_repeat_on_a_part_already_in_two_pieces_warns_only_of_a_piece_it_adds() {
    use solid_engine::{FaceGrid, Outline, Plane};
    for (repeat, loose) in [("linear", false), ("mirror", false), ("linear", true), ("mirror", true)] {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        s.doc.set_position(a, [0., 0., 0.]);
        s.doc.set_position(b, [100., 0., 0.]);
        let stock = s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        assert!(mesh.exact && mesh.combination.unwrap().separate_pieces);
        let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
        let grid = FaceGrid { origin: [0., 10., 0.], u: [1., 0., 0.], normal: [0., 1., 0.] };
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.doc.attach_sketch(sketch, stock, mesh.face_name(face).unwrap().clone(),
            grid, Plane::Xz, (grid.origin, [0.; 3])).unwrap();
        s.doc.try_sketch_add(sketch, Outline::Rect { center: [-8., 0.], size: [4., 4.] }).unwrap();
        let (seed, _) = s.doc.extrude_on_body(CombineMode::Union, stock, sketch, 5.).unwrap();
        // A copy 50 mm along, or mirrored about x = 25, stands in the air between the boxes.
        let row = match (repeat, loose) {
            ("linear", false) => s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }),
            ("linear", true) => s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 50., count: 2 }),
            (_, false) => s.doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false),
            (_, true) => s.doc.mirror_with_mode(seed, Plane3::Yz, 25., true, false),
        }.unwrap();
        assert_eq!(s.doc.item(row).unwrap().kind.whole_body(), Some(false));
        let built = MeshEngine::new().build(&s.doc.tagged_solid_of(row).unwrap()).unwrap();
        assert!(built.exact, "{repeat} {loose}");
        s.accept_body(row, Ok(built));
        let notice = s.combination_notice(row).unwrap_or_default();
        assert_eq!(notice.contains("pieces that do not touch"), loose, "{repeat}, loose {loose}: {notice:?}");
    }
}

#[test]
fn a_second_press_while_a_mirror_is_built_waits_and_does_not_cancel_it() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let box_id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![box_id]);
    app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
    app.mirror_chosen(&mut cx, Some(Plane3::Xz));
    assert!(app.s.pending_pattern.is_some(), "the mirror is being built");
    // The same button, another pattern and a finish all wait for it.
    for again in [Command::Pattern(PatternTool::Mirror), Command::Pattern(PatternTool::Linear), Command::Finish(crate::Finish::Fillet)] {
        assert!(app.command(&mut cx, again));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(),
            "Mirror is still being built. Wait for it to finish, then press the next feature", "{again:?}");
        assert!(app.s.pending_pattern.is_some(), "{again:?} cancelled the mirror");
        assert!(!app.ui.view(&cx, ids!(mirror_choice)).visible());
    }
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < until, "{}", app.ui.label(&cx, ids!(status)).text());
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert!(!app.ui.label(&cx, ids!(status)).text().contains("cancelled"));
    let mirrors = app.s.doc.items().iter().filter(|i| matches!(i.kind, Kind::Mirror { .. })).count();
    assert_eq!(mirrors, 1);
    // Once it is built, the next press is a new feature.
    assert!(app.command(&mut cx, Command::Pattern(PatternTool::Linear)));
    assert!(!app.ui.label(&cx, ids!(status)).text().contains("still being built"));
}

#[test]
fn a_repeat_inserted_inside_a_part_leaves_no_preview_standing_for_its_body() {
    // The README's reader: a Linear Pattern of a pocket below a boss read its mass and area
    // from the preview of when it was made, "about", beside an exact volume.
    use solid_engine::{FaceGrid, Outline, Plane};
    for tool in TOOLS {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(stock, Shape::Box { width: 90., height: 40., depth: 10. });
        let mut engine = MeshEngine::new();
        let base = engine.build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = base.face_at([0., 0., 5.], [0., 0., 1.]).unwrap() as usize;
        let grid = FaceGrid { origin: [0., 0., 5.], u: [1., 0., 0.], normal: [0., 0., 1.] };
        let pocket = s.doc.add_sketch(Plane::Xy);
        s.doc.attach_sketch(pocket, stock, base.face_name(face).unwrap().clone(), grid, Plane::Xy, (grid.origin, [0.; 3])).unwrap();
        s.doc.try_sketch_add(pocket, Outline::Circle { center: [-25., 6.], radius: 3. }).unwrap();
        let (cut, _) = s.doc.extrude_on_body(CombineMode::Cut, stock, pocket, 4.).unwrap();
        let boss = s.doc.add_sketch(Plane::Xy);
        s.doc.attach_sketch(boss, stock, base.face_name(face).unwrap().clone(), grid, Plane::Xy, (grid.origin, [0.; 3])).unwrap();
        s.doc.try_sketch_add(boss, Outline::Circle { center: [30., 0.], radius: 5. }).unwrap();
        let (root, _) = s.doc.extrude_on_body(CombineMode::Union, cut, boss, 6.).unwrap();
        assert_eq!(s.doc.parent_of(cut), Some(root));
        s.set_input_rows(vec![cut]);
        let mut job = s.pattern_job(tool, world_for_test(tool)).unwrap();
        let id = loop {
            match s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() {
                Progress::Build(next) => job = next,
                Progress::Status(_) => break s.inputs().rows()[0],
            }
        };
        assert!(s.doc.parent_of(id).is_some(), "{tool:?}");
        assert!(!s.bodies.contains_key(&id), "{tool:?}: a preview stands for the repeat");
        let exact = s.nested_measures.get(&id).expect("the repeat is measured as a feature").exact;
        let item = s.doc.item(id).unwrap().clone();
        let about = |text: &str| text.contains("about");
        let mass = s.body_mass(&item).unwrap();
        assert_eq!(about(&s.measure(&item)), !exact, "{tool:?}");
        assert_eq!(about(&mass), !exact, "{tool:?}: {mass}");
    }
}

#[test]
fn a_hole_with_a_fillet_after_it_is_repeated_where_it_stands_and_the_fillet_stays() {
    // The README's reader: with Fillet 1 after Hole 1, Linear Pattern, Circular Pattern and
    // Mirror of the Hole said "For Linear Pattern, select a part of its own".
    for tool in TOOLS {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let hole = s.doc.hole(plate, 4., None, solid_engine::FacePick { point: [-8., 10., 2.], normal: [0., 1., 0.] }).unwrap();
        let mut engine = MeshEngine::new();
        let drilled = engine.build(&s.doc.solid_of(hole).unwrap()).unwrap();
        let edge = drilled.edge_info.iter().position(|e| (e.middle[1] - 10.).abs() < 1e-6 && (e.middle[2] + 15.).abs() < 1e-6).unwrap();
        let fillet = s.doc.fillet(hole, 1., vec![drilled.edge_info[edge].middle]).unwrap();
        let filleted = engine.build(&s.doc.solid_of(fillet).unwrap()).unwrap();
        assert!(filleted.exact);
        s.set_input_rows(vec![hole]);
        let mut job = s.pattern_job(tool, world_for_test(tool))
            .unwrap_or_else(|e| panic!("{tool:?}: {e}"));
        let row = loop {
            match s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() {
                Progress::Build(next) => job = next,
                Progress::Status(message) => { assert!(!message.contains("of its own"), "{message}"); break s.inputs().rows()[0] }
            }
        };
        assert_eq!(s.doc.inputs_of(row)[0].id, hole, "{tool:?}: the repeat stands right after the Hole");
        assert_eq!(s.doc.parent_of(row), Some(fillet), "{tool:?}: the Fillet still follows");
        let copies = match tool { PatternTool::Linear => 2., PatternTool::Circular => 5., PatternTool::Mirror => 1. };
        let part = engine.build(&s.doc.solid_of(fillet).unwrap()).unwrap();
        let bore = std::f64::consts::PI * 4. * 20.;
        assert!(part.exact, "{tool:?}");
        if tool != PatternTool::Circular {
            assert!((filleted.volume - part.volume - copies * bore).abs() < 1e-3, "{tool:?}: {} then {}", filleted.volume, part.volume);
        } else {
            assert!(part.volume < filleted.volume - bore, "{tool:?}");
        }
    }
}

#[test]
fn a_repeat_of_a_hole_with_a_feature_after_it_can_itself_be_repeated() {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let hole = s.doc.hole(plate, 2., None, solid_engine::FacePick { point: [-9., 10., 3.], normal: [0., 1., 0.] }).unwrap();
    let row = s.doc.pattern(hole, PatternKind::Linear { axis: Axis::Z, spacing: 4., count: 2 }).unwrap();
    s.doc.set_whole_body(row, false);
    let last = s.doc.fillet(row, 1., vec![]).unwrap();
    assert!(s.doc.repeats_in_place(row) && s.doc.repeats_in_place(hole));
    s.set_input_rows(vec![row]);
    let mut engine = MeshEngine::new();
    let mut job = s.pattern_job(PatternTool::Mirror, Some(WorldPattern::Mirror(Plane3::Yz))).unwrap();
    let mirror = loop {
        match s.advance_pattern(evaluate(&mut engine, job).into()).unwrap() {
            Progress::Build(next) => job = next,
            Progress::Status(_) => break s.inputs().rows()[0],
        }
    };
    assert_eq!(s.doc.inputs_of(mirror)[0].id, row);
    assert_eq!(s.doc.parent_of(mirror), Some(last));
    // Rolled back to Mirror 1, the row it repeats is shown; a second repeat of it there is
    // refused in words that say why and what to do. Rolled back to the Fillet, Mirror 1 is shown
    // and is repeated.
    s.set_input_rows(vec![mirror]);
    s.roll_back();
    s.set_input_rows(vec![row]);
    assert_eq!(s.pattern_job(PatternTool::Linear, None).err().as_deref(), Some("Mirror 1 repeats this feature. Insert before its seed or after Mirror 1"));
    s.roll_forward();
    s.set_input_rows(vec![last]);
    s.roll_back();
    s.set_input_rows(vec![mirror]);
    let rolled = s.pattern_job(PatternTool::Linear, None);
    assert!(rolled.is_ok(), "{:?}", rolled.err());
}

/// Review H, finding 2: a plate (100 x 10 x 60) with a boss (20 x 10 x 20) on it, a 4 mm
/// through Hole at x 25, then a 2 mm Fillet and a 1 mm Chamfer. Returns the row to repeat, the
/// part's last row, the bore of one hole and how many holes the row makes.
fn plate_with_a_hole_and_features_after(s: &mut State, counterbore: bool, repeated: bool, round_boss: bool) -> (ItemId, ItemId, f64) {
    use std::f64::consts::PI;
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    s.doc.set_position(plate, [0.; 3]);
    let boss = s.doc.add(if round_boss { ShapeKind::Cylinder } else { ShapeKind::Box });
    s.doc.set_shape(boss, if round_boss { Shape::Cylinder { radius: 10., height: 10. } }
        else { Shape::Box { width: 20., height: 10., depth: 20. } });
    s.doc.set_position(boss, [0., 10., 0.]);
    let part = s.doc.combine(CombineMode::Union, &[plate, boss]).unwrap();
    let hole = s.doc.hole(part, 4., None, solid_engine::FacePick { point: [25., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    let mut bore = PI * 4. * 10.;
    if counterbore {
        let spec = solid_model::HoleSpec { size: None, tapped: false, shape: solid_engine::HoleShape::Counterbore { diameter: 8., depth: 3. } };
        assert!(s.doc.set_hole_spec(hole, spec, 4., None));
        bore = PI * 4. * 7. + PI * 16. * 3.;
    }
    let row = if repeated {
        // A repeat of a repeat: two holes 12 mm apart along X, repeated again below.
        bore *= 2.;
        s.doc.pattern(hole, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 12., count: 2 }).unwrap()
    } else { hole };
    let fillet = s.doc.fillet(row, 2., vec![[0., 5., 30.]]).unwrap();
    let last = s.doc.chamfer(fillet, 1., vec![[0., -5., -30.]]).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(last).unwrap()).unwrap();
    assert!(mesh.exact);
    let stock = 60000. + if round_boss { 1000. * PI } else { 4000. };
    let hand = stock - bore - (1. - PI / 4.) * 4. * 100. - 100. * 0.5;
    assert!((mesh.volume - hand).abs() < 1e-3, "{} against {hand}", mesh.volume);
    s.accept_body(last, Ok(mesh));
    (row, last, bore)
}

fn finish_pattern(s: &mut State, started: String) -> String {
    assert!(started.starts_with("Building"), "{started}");
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        assert!(std::time::Instant::now() < until, "waiting for the pattern after {started}");
        if let Some(reply) = s.modifier_worker.as_ref().unwrap().poll() {
            if let Some(message) = s.modifier_reply(reply) {
                crate::tests::status::check(&message);
                return message;
            }
        }
        std::thread::yield_now();
    }
}

fn pick_on(s: &mut State, body: ItemId, point: [f64; 3], normal: Option<[f64; 3]>) {
    let mesh = s.bodies[&body].mesh.clone();
    let part = match normal {
        Some(normal) => Part::Face(mesh.face_at(point, normal).unwrap()),
        None => Part::Edge(mesh.edge_at(point).unwrap()),
    };
    s.pick_part(Some(crate::PickedPart { body, part, point, normal: normal.unwrap_or([0.; 3]) }), true);
}

#[test]
fn a_hole_with_features_after_it_repeats_along_a_picked_edge_axis_or_face() {
    // (what, counterbore, a repeat of a repeat, the copies the new row adds)
    for (case, counterbore, repeated, added) in [
        ("linear along the plate's right top edge", false, false, 2.),
        ("linear, a counterbore", true, false, 2.),
        ("linear, a repeat of a repeat", false, true, 2.),
        ("circular about a round rim", false, false, 1.),
        ("mirror across the boss's left face", false, false, 1.),
        ("mirror across a plane's row", false, false, 1.),
    ] {
        let mut s = State::default();
        let (row, last, bore) = plate_with_a_hole_and_features_after(&mut s, counterbore, repeated, case.starts_with("circular"));
        let before = s.bodies[&last].mesh.volume;
        let after_row = s.doc.items().iter().find(|i| s.doc.inputs_of(i.id).first().is_some_and(|input| input.id == row)).unwrap().id;
        s.set_input_rows(vec![row]);
        let started = match case {
            c if c.starts_with("linear") => {
                pick_on(&mut s, last, [50., 5., 0.], None);
                s.start_pattern(PatternTool::Linear)
            }
            c if c.starts_with("circular") => {
                pick_on(&mut s, last, [10., 15., 0.], None);
                s.start_configured_pattern(PatternTool::Circular, PatternStart { count: 2, step: Some(360.) }, None)
            }
            c if c.ends_with("left face") => {
                pick_on(&mut s, last, [-10., 10., 0.], Some([-1., 0., 0.]));
                s.start_mirror_on(None)
            }
            _ => {
                let plane = s.doc.add_reference_plane(
                    solid_model::ReferencePlane { support: solid_model::PlaneSupport::Base(solid_engine::Plane::Yz), offset: 0. }, vec![]).unwrap();
                s.set_input_rows(vec![row, plane]);
                s.start_mirror_on(None)
            }
        };
        if !case.ends_with("row") { assert_eq!(s.inputs().rows().len(), 2, "{case}: the part comes with the reference"); }
        let message = finish_pattern(&mut s, started);
        let made = s.doc.items().iter().find(|i| matches!(i.kind, Kind::Pattern { .. } | Kind::Mirror { .. })
            && s.doc.inputs_of(i.id).first().is_some_and(|input| input.id == row)).unwrap_or_else(|| panic!("{case}: {message}")).id;
        // It goes in right after the row it repeats; the features after it follow it.
        assert_eq!(s.doc.inputs_of(after_row)[0].id, made, "{case}");
        let volume = MeshEngine::new().build(&s.doc.tagged_solid_of(last).unwrap()).unwrap().volume;
        assert!((volume - (before - added * bore)).abs() < 1e-3, "{case}: {volume} against {} ({message})", before - added * bore);
    }
}

#[test]
fn every_row_that_repeats_in_place_is_taken_with_its_part_and_a_picked_reference() {
    let mut s = State::default();
    let (hole, last, _) = plate_with_a_hole_and_features_after(&mut s, false, false, false);
    let fillet = s.doc.inputs_of(last)[0].id;
    pick_on(&mut s, last, [50., 5., 0.], None);
    // The rows the document repeats where they stand (a Hole of each kind, an Extrude Cut and
    // a Rib from a sketch on the part, a repeat of these) are taken; any other row in the part
    // is refused with its own name.
    s.set_input_rows(vec![hole, last]);
    assert_eq!(s.repeat_selection(), Some(hole));
    s.set_input_rows(vec![last, hole]);
    assert_eq!(s.repeat_selection(), Some(hole));
    s.set_input_rows(vec![fillet, last]);
    assert_eq!(s.repeat_selection(), None);
    let refusal = s.repeat_refusal(PatternTool::Linear).unwrap();
    assert!(refusal.starts_with("Fillet 1 cannot be repeated where it stands"), "{refusal}");
    assert_eq!(s.start_pattern(PatternTool::Linear), refusal);
    // With no reference picked on the part, two rows are not a repeat's input.
    s.set_input_parts(Vec::new());
    s.set_input_rows(vec![hole, last]);
    assert_eq!(s.repeat_selection(), None);
}

/// Review I2, finding 10: the status counts copies of the row in the terms the person set, not
/// the holes drilled. A Hole at two sketch points with a Fillet after it, repeated with count 2,
/// makes one copy (four holes in all) and says "1 copy of Hole 1"; count 3 says "2 copies" (smalls2
/// D.2: copies, so the number is not read as the Count); a mirror
/// and a repeat of a repeat say the same of their own rows.
#[test]
fn the_status_counts_copies_of_the_row_not_holes() {
    use std::f64::consts::PI;
    let bore = PI * 4. * 10.;
    for (tool, count, words, copies) in [
        (PatternTool::Linear, 2, ": 1 copy of Hole 1.", 1.),
        (PatternTool::Linear, 3, ": 2 copies of Hole 1.", 2.),
        (PatternTool::Circular, 2, ": 1 copy of Hole 1 (full circle).", 1.),
        (PatternTool::Mirror, 2, ": 1 copy of Hole 1.", 1.),
    ] {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
        s.doc.set_position(plate, [0.; 3]);
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(plate).unwrap()).unwrap();
        let top = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(top as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = s.doc.add_sketch(plane);
        s.doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        s.doc.sketch_add_point(sketch, [-40., 10.], &[]).unwrap();
        s.doc.sketch_add_point(sketch, [-40., -10.], &[]).unwrap();
        let hole = s.doc.hole_at_sketch_points(plate, sketch, solid_model::HoleSpec::default(), 4., None).unwrap();
        let last = s.doc.fillet(hole, 2., vec![[0., 5., 30.]]).unwrap();
        let before = MeshEngine::new().build(&s.doc.tagged_solid_of(last).unwrap()).unwrap().volume;
        s.set_input_rows(vec![hole]);
        let started = match tool {
            PatternTool::Mirror => s.start_mirror_on(Some(Plane3::Yz)),
            PatternTool::Linear => s.start_configured_pattern(tool, PatternStart { count, step: Some(30.) }, None),
            PatternTool::Circular => s.build_pattern(tool, world_for_test(tool), Some(PatternStart { count, step: Some(360.) }), None),
        };
        let message = finish_pattern(&mut s, started);
        assert!(message.contains(words), "{tool:?} {count}: {message}");
        let after = MeshEngine::new().build(&s.doc.tagged_solid_of(last).unwrap()).unwrap().volume;
        assert!((before - after - copies * 2. * bore).abs() < 1e-3, "{tool:?} {count}: {before} to {after}");
    }
}

/// Review K of hole3, finding 2: a grid whose second row lands on its first. The row reads
/// "3 of 6 cut", and the panel names each copy of the second row and the entry under it whose
/// cut it lands in, as the window names them (the seed by its own name).
#[test]
fn copies_that_land_where_an_earlier_one_has_cut_are_named_in_the_panel() {
    use solid_model::PatternDirection;
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    let hole = s.doc.hole(plate, 4., None, solid_engine::FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    let row = s.doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 14., count: 3,
        second: PatternDirection { axis: Axis::Y, spacing: 12., count: 2 } }).unwrap();
    let mut engine = MeshEngine::new();
    let job = s.next_job().unwrap();
    for (id, result) in evaluate(&mut engine, job).bodies { s.accept_body(id, result); }
    let volume = s.bodies[&row].mesh.volume;
    assert!((volume - (60000. - 3. * std::f64::consts::PI * 4. * 10.)).abs() < 1e-3, "{volume}");
    let (suffix, words) = s.copies_cut(row).unwrap();
    assert_eq!(suffix, "3 of 6 cut");
    assert_eq!(words, "3 of 6 holes cut. \
        The copy in row 2, column 1, lands where Hole 1 has already cut, and its drill fits entirely within that cut. \
        The copy in row 2, column 2, lands where the copy in row 1, column 2 has already cut, and its drill fits entirely within that cut. \
        The copy in row 2, column 3, lands where the copy in row 1, column 3 has already cut, and its drill fits entirely within that cut");
    assert!(s.change_notice(row).is_some_and(|n| n.starts_with(&words)), "{:?}", s.change_notice(row));
}
mod source_timing;

mod copysay;

mod circular_axis;

/// N-162: a row whose stored edge its build found with an end it was picked at no longer at
/// it says so by the path a row's count takes: its row's suffix, and its panel's and the
/// status's words; a sketch's row, from the body built on it (review AG's G1 and G2 parts).
/// N-180 (2): where no face of that end is made any more (the hole deleted), the suffix is
/// "end face gone" and the words claim only that, with the same door.
#[test]
fn a_row_whose_edge_ends_elsewhere_says_so_on_its_row_and_in_its_notice() {
    let notes = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/notes");
    for (file, caption, rows) in [
        ("2026-12-07/review-ag-2-parts/s1-h0-left-line-dragged-to-6.solid", "ends elsewhere", vec![("Fillet 1", "The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to end, 44 mm. Open Edges and press Return to keep it as it is now")]),
        ("2026-12-07/review-ag-2-parts/b1-bracket-circle-60.solid", "ends elsewhere", vec![
            ("Sketch 4", "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now"),
            ("Fillet 1", "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; it is rounded from end to end, 100 mm. Open Edges and press Return to keep it as it is now")]),
        ("2026-12-07/review-ag-2-parts/b0-bracket-circle-50.solid", "ends elsewhere", vec![]),
        ("2026-12-06/review-ag-parts/h4-hole-deleted.solid", "end face gone", vec![("Fillet 1", "The edge Extrude 1 edge (Line 1 / end) ended at Extrude 2 (removed) where it was picked, and that face is gone; it is rounded from end to end, 100 mm now. Open Edges and press Return to keep it as it is now")]),
    ] {
        let mut s = State::default();
        s.doc = solid_model::Document::open(&notes.join(file)).unwrap();
        let root = s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
        let built = MeshEngine::new().build(&s.doc.tagged_solid_of(root).unwrap()).unwrap();
        assert!(built.exact, "{file}");
        s.accept_body(root, Ok(built));
        let named = |name: &str| s.doc.items().iter().find(|i| i.name == name).unwrap().id;
        // In the tree's order: the slot's sketch comes before the Fillet.
        let suffixed: Vec<String> = s.tree_rows().iter().filter(|r| r.name.ends_with("(ends elsewhere)") || r.name.ends_with("(end face gone)")).map(|r| r.name.clone()).collect();
        let expected: Vec<String> = rows.iter().map(|(row, _)| format!("{row} ({caption})")).collect();
        assert_eq!(suffixed, expected, "{file}");
        for (row, words) in &rows {
            assert_eq!(s.change_notice(named(row)).as_deref(), Some(*words), "{file}: {row}");
        }
    }
}

mod copy_sequences;

impl Pending {
    /// The cylinder's creation words, before the Hole's copy report replaces them.
    pub(crate) fn cylinder_spacing_words(&self) -> String {
        let Stage::Feature(creation @ Creation::AlongCylinder { .. }, _) = &self.stage else {
            panic!("expected a row of holes along the cylinder");
        };
        creation.status("Linear Pattern 1", "Hole 1")
    }
}

// N-428. Use the actual creation sentences and the worker's alternative
// for an array of holes. Only the source can be renamed before insertion.
impl State {
    pub(crate) fn sweep_receipts(
        name: &str,
        source: &str,
        angle: f64,
    ) -> Vec<(&'static str, String)> {
        let mut rows = Vec::new();
        for (route, creation) in [
            (
                "world",
                Creation::Circular {
                    axis: Axis::Y,
                    on_axis: false,
                    angle,
                    count: 3,
                },
            ),
            (
                "centred",
                Creation::Circular {
                    axis: Axis::Y,
                    on_axis: true,
                    angle,
                    count: 3,
                },
            ),
            (
                "picked",
                Creation::AboutPick {
                    name: PickName::new(vec![], "axis".into()),
                    angle,
                    count: 3,
                },
            ),
        ] {
            rows.push((route, creation.status(name, source)));
        }
        for (route, mut pattern, index) in [
            (
                "world edit",
                PatternKind::Circular {
                    axis: Axis::Y,
                    center: [0.; 3],
                    angle,
                    count: 3,
                },
                4,
            ),
            (
                "picked edit",
                PatternKind::CircularPick { angle, count: 3 },
                1,
            ),
        ] {
            rows.push((
                route,
                edit_pattern(&mut pattern, index, &angle.to_string()).unwrap(),
            ));
        }
        let mut state = State::default();
        let plate = state.doc.add(ShapeKind::Box);
        state.doc.set_shape(
            plate,
            Shape::Box {
                width: 100.,
                height: 10.,
                depth: 80.,
            },
        );
        let hole = state
            .doc
            .hole(
                plate,
                4.,
                None,
                solid_engine::FacePick {
                    point: [25., 5., 0.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap();
        state.doc.rename(hole, source);
        state.set_input_rows(vec![hole]);
        // Two copies means one repeat. A near-full sweep puts it back
        // on the seed, so use three for the partial sweep.
        let tool = PatternTool::Circular;
        let started = state.build_pattern(
            tool,
            world_for_test(tool),
            Some(PatternStart {
                count: if angle == 360. { 2 } else { 3 },
                step: Some(angle),
            }),
            None,
        );
        rows.push(("repeat", finish_pattern(&mut state, started)));
        rows
    }
}
