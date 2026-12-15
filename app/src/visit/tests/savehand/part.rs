use super::*;

pub(super) fn visit(tool: Tool, stage: Stage) -> Start {
    let (mut cx, mut app, f) = fixture();
    select_control(&mut cx, &mut app, &f, controls(tool)[0]);
    open(&mut cx, &mut app, tool);
    assert!(app.s.visit.is_some(), "{tool:?} {}", status(&cx, &app));
    reach(&mut cx, &mut app, &f, tool, stage);
    (cx, app, None)
}

pub(super) fn face(stage: Stage) -> Start {
    let (mut cx, mut app, f) = fixture();
    app.command(&mut cx, Command::Finish(Finish::SketchOnFace));
    match stage {
        Stage::Nothing => {}
        Stage::Building | Stage::Refused => {
            let hit = if stage == Stage::Building { top_face(&f) } else { edge(&f) };
            app.command(&mut cx, Command::Part(Some(hit), false));
        }
        _ => unreachable!(),
    }
    assert_eq!(app.s.picking_sketch_support(), stage != Stage::Building);
    assert_eq!(app.pending_face_sketch.is_some(), stage == Stage::Building);
    (cx, app, None)
}

fn circle(doc: &mut Document, plane: Plane) -> ItemId {
    let id = doc.add_sketch(plane);
    doc.try_sketch_add(
        id,
        Outline::Circle {
            center: [0., 0.],
            radius: 3.,
        },
    )
    .unwrap();
    id
}

fn line(doc: &mut Document, a: [f64; 2], b: [f64; 2]) -> ItemId {
    let path = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(path, a, &[Segment::Line { to: b }], &[]).unwrap();
    path
}

fn pair(doc: &mut Document, tool: Tool) -> (ItemId, ItemId) {
    match tool {
        Tool::Rib => {
            let section = doc.add_sketch(Plane::Xy);
            let corners = [[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.], [0., 0.]];
            doc.sketch_add_path(section, [0.; 2], &corners.map(|to| Segment::Line { to }), &[])
                .unwrap();
            let body = doc.extrude(section, 80.).unwrap();
            doc.set_extrude(body, 80., true);
            (body, line(doc, [6., 36.], [36., 6.]))
        }
        Tool::Sweep => (circle(doc, Plane::Yz), line(doc, [0., 0.], [20., 0.])),
        Tool::Loft => {
            let a = circle(doc, Plane::Xy);
            let b = circle(doc, Plane::Xy);
            doc.set_position(b, [0., 0., 20.]);
            (a, b)
        }
        Tool::Cut => (doc.add(ShapeKind::Box), circle(doc, Plane::Xz)),
        _ => unreachable!(),
    }
}

fn built(app: &mut App, id: ItemId) -> Arc<Mesh> {
    let mesh = MeshEngine::new()
        .build(&app.s.doc.tagged_solid_of(id).unwrap())
        .unwrap();
    app.s.accept_body(id, Ok(mesh.clone()));
    mesh
}

fn edge_at(app: &App, body: ItemId, point: [f64; 3]) -> Command {
    let i = app.s.bodies[&body].mesh.edge_at(point).unwrap();
    Command::Part(
        Some(PickedPart {
            body,
            part: Part::Edge(i),
            point,
            normal: [0., 1., 0.],
        }),
        false,
    )
}

pub(super) fn form(tool: Tool, step: &str) -> Start {
    use Tool::*;
    if step == "control" {
        let (mut cx, mut app, f) = fixture();
        select_control(&mut cx, &mut app, &f, controls(tool)[1]);
        open(&mut cx, &mut app, tool);
        assert!(app.s.visit.is_some());
        return (cx, app, None);
    }
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (body, second) = match tool {
        Cut | Rib | Sweep | Loft => pair(&mut app.s.doc, tool),
        _ => (app.s.doc.add(ShapeKind::Box), 0),
    };
    if !matches!(tool, Sweep | Loft) {
        built(&mut app, body);
    }
    if step.ends_with("in-sketch") {
        let id = if tool == Hole {
            app.s.doc.add(ShapeKind::Box);
            let s = app.s.doc.add_sketch(solid_engine::Plane::Xz);
            app.s.doc.sketch_add_point(s, [0., 0.], &[]).unwrap();
            s
        } else {
            body
        };
        app.command(&mut cx, Command::Pick(Some(id), false));
        app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    }
    if step == "body" && !matches!(tool, Cut | Rib) {
        app.command(&mut cx, Command::Pick(Some(body), false));
    }
    open(&mut cx, &mut app, tool);
    if step == "ready-in-sketch" {
        app.command(&mut cx, Command::Pick(Some(second), false));
        assert_eq!(app.s.inputs().rows().len(), 2);
    } else if step == "placing" {
        app.s.hole_inputs.insert(body, app.s.bodies[&body].mesh.clone());
        let mesh = &app.s.bodies[&body].mesh;
        let point = [5., 10., 0.];
        let normal = [0., 1., 0.];
        let part = Part::Face(mesh.face_at(point, normal).unwrap());
        app.command(
            &mut cx,
            Command::Part(
                Some(PickedPart {
                    body,
                    point,
                    part,
                    normal,
                }),
                false,
            ),
        );
        assert!(app.s.pending_modifier.is_some());
    } else if step != "value-first" && step != "in-sketch" {
        match tool {
            Fillet | Chamfer if step != "body" => {
                app.command(&mut cx, edge_at(&app, body, [0., 10., 15.]));
                if step == "two" {
                    app.command(&mut cx, edge_at(&app, body, [0., 10., -15.]));
                }
            }
            Shell if step != "body" => {
                for y in [10_f64, -10.] {
                    let point = [0., y, 0.];
                    let normal = [0., y.signum(), 0.];
                    let part = Part::Face(app.s.bodies[&body].mesh.face_at(point, normal).unwrap());
                    app.command(
                        &mut cx,
                        Command::Part(
                            Some(PickedPart {
                                body,
                                point,
                                part,
                                normal,
                            }),
                            false,
                        ),
                    );
                    if step != "two" {
                        break;
                    }
                }
            }
            Rib | Cut | Sweep | Loft => {
                app.command(&mut cx, Command::Pick(Some(body), false));
                if step != "body" {
                    app.command(&mut cx, Command::Pick(Some(second), false));
                }
            }
            Linear | Circular | Mirror => {
                app.command(&mut cx, Command::Pick(Some(body), false));
                if step == "axis-count" && tool == Circular {
                    type_text(&mut cx, &mut app, live_id!(feature_pick_count), "4");
                }
                if step.starts_with("axis") {
                    app.command(&mut cx, edge_at(&app, body, [0., 10., 15.]));
                }
                if step == "plane" {
                    let point = [0., 10., 0.];
                    let normal = [0., 1., 0.];
                    let part = Part::Face(app.s.bodies[&body].mesh.face_at(point, normal).unwrap());
                    app.command(
                        &mut cx,
                        Command::Part(
                            Some(PickedPart {
                                body,
                                part,
                                point,
                                normal,
                            }),
                            false,
                        ),
                    );
                }
            }
            _ => {}
        }
    }
    let focus = match step {
        "value-first" | "value" | "invalid" => {
            let value = match tool {
                Mirror => "Right",
                Linear => "65",
                Circular => "120",
                _ if step == "invalid" => "-",
                _ => "3",
            };
            Some(type_text(&mut cx, &mut app, live_id!(feature_pick_value), value))
        }
        "axis-count" if tool == Circular => None,
        "count" | "axis-count" => Some(type_text(&mut cx, &mut app, live_id!(feature_pick_count), "4")),
        _ => None,
    };
    assert!(
        app.s.feature_pick.is_some() || app.s.pending_feature_name().is_some(),
        "{tool:?} {step} {}",
        status(&cx, &app)
    );
    (cx, app, focus)
}

pub(super) fn drag(mode: Mode) -> Start {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let id = app.s.props_item.unwrap();
    built(&mut app, id);
    let old = app.s.doc.to_json();
    app.command(&mut cx, Command::Tool(mode));
    viewport(&mut cx, &mut app, Action::DragBegin);
    viewport(
        &mut cx,
        &mut app,
        if mode == Mode::Move {
            Action::MoveBy { delta: [5., 0., 0.] }
        } else {
            Action::RotateBy { axis: 1, degrees: 32. }
        },
    );
    assert!(app.s.drag.is_some());
    assert_ne!(old, app.s.doc.to_json(), "body must actually move");
    (cx, app, None)
}

fn split(take_away: bool) -> Start {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/notes/2026-12-13/by-hand-15-parts/a-split.solid.unchecked");
    app.s.doc = Document::open(&path).unwrap();
    let id = app.s.doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
    let stock = app.s.doc.inputs_of(id)[0].id;
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    settle(&mut cx, &mut app);
    assert!(app.s.failure_text(id).is_some());
    app.pick_tree_row(&mut cx, id, false, false, false);
    open(&mut cx, &mut app, Tool::Edges);
    assert!(built(&mut app, stock).exact);
    app.s.seed_edge_edit();
    let at = if take_away { [20., 5., 0.] } else { [-16., 10., 0.] };
    app.command(&mut cx, edge_at(&app, stock, at));
    if take_away {
        app.command(&mut cx, Command::TakeAwayLostEdge);
    }
    assert_eq!(app.s.inputs().parts().len(), 1, "{}", status(&cx, &app));
    (cx, app, None)
}

pub(super) fn panel(step: &str) -> Start {
    if step == "split" || step == "take-away" {
        return split(step == "take-away");
    }
    if step == "hole-draft" {
        return field(step);
    }
    let (mut cx, mut app, f) = fixture();
    let mut focus = None;
    match step {
        "discard" => {
            app.command(&mut cx, Command::Discard(Discard::New));
            assert!(app.s.confirm_discard.is_some());
        }
        "remove-edge" => {
            app.pick_tree_row(&mut cx, f.fillet, false, false, false);
            open(&mut cx, &mut app, Tool::Edges);
            built(&mut app, f.other);
            app.s.seed_edge_edit();
            let hit = app.s.inputs().parts()[0];
            reach(&mut cx, &mut app, &f, Tool::Edges, Stage::FirstPick);
            app.command(&mut cx, Command::Part(Some(hit), false));
            assert_eq!(app.s.inputs().parts().len(), 1);
        }
        "preselected-axis" | "preselected-plane" => {
            app.command(&mut cx, Command::Pick(Some(f.body), false));
            open(
                &mut cx,
                &mut app,
                if step == "preselected-axis" {
                    Tool::Circular
                } else {
                    Tool::Mirror
                },
            );
            assert!(app.s.pattern_waiting(), "{}", status(&cx, &app));
        }
        "up-to-face" => {
            let (id, _, _) = face_fields::stocked(&mut app, CombineMode::Union);
            app.pick_tree_row(&mut cx, id, false, false, false);
            app.choose_field_value(&mut cx, id, live_id!(param0), "Up to Face".into());
            assert_eq!(app.s.end_face_target(), Some(id));
        }
        "use-edges" => {
            app.s.doc.set_suppressed(f.fillet, true);
            app.pick_tree_row(&mut cx, f.fillet, false, false, false);
            open(&mut cx, &mut app, Tool::UsePick);
            let input = app.s.repair_input().unwrap_or(f.other);
            let mesh = built(&mut app, f.other);
            app.s.accept_body(input, Ok(mesh));
            let Command::Part(Some(hit), _) = edge_at(&app, input, [0., 10., 15.]) else {
                unreachable!()
            };
            app.accept_pointer_part(&mut cx, hit, false);
            assert_eq!(app.s.inputs().parts().len(), 1);
        }
        "inspect" => {
            app.pick_tree_row(&mut cx, f.fillet, false, false, true);
            assert!(app.inspector.is_some());
        }
        "delete" => {
            app.pick_tree_row(&mut cx, f.block, false, false, false);
            app.command(&mut cx, Command::Delete);
            assert!(app.s.delete_question.is_some());
        }
        "select" | "move" | "rotate" => {
            app.command(&mut cx, Command::Pick(Some(f.body), false));
            app.command(
                &mut cx,
                Command::Tool(match step {
                    "move" => Mode::Move,
                    "rotate" => Mode::Rotate,
                    _ => Mode::Select,
                }),
            );
        }
        "measure" | "measure-one" | "measure-two" => {
            app.command(&mut cx, Command::Tool(Mode::Measure));
            if step != "measure" {
                for hit in [top_face(&f), side_face(&f)] {
                    app.measure_click(
                        &mut cx,
                        measurement::Hit {
                            body: hit.body,
                            point: hit.point,
                            part: Some(hit.part),
                        },
                    );
                    if step == "measure-one" {
                        break;
                    }
                }
            }
        }
        "section" | "section-face" | "section-value" | "section-drag" => {
            app.command(&mut cx, Command::Section);
            if step == "section-face" {
                let uid = app.ui.button(&cx, ids!(section_on_face)).widget_uid();
                let batch = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
                app.handle_actions(&mut cx, &batch);
                assert!(app.s.section_face_pending());
            } else if step == "section-value" {
                focus = Some(type_text(&mut cx, &mut app, live_id!(section_offset), "7"));
            } else if step == "section-drag" {
                viewport(&mut cx, &mut app, Action::SectionDragBegin);
                viewport(&mut cx, &mut app, Action::SectionMoved { by: 4. });
            }
        }
        _ => unreachable!(),
    }
    (cx, app, focus)
}

pub(super) fn field(step: &str) -> Start {
    let (mut cx, mut app, f) = fixture();
    let (field, text) = match step {
        "axis" | "axis-place" => {
            use solid_model::{LooseCurve, SketchPoint::At};
            app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xy)));
            let id = app.s.editor.as_ref().unwrap().id;
            let line = app
                .s
                .doc
                .sketch_add_curve(
                    id,
                    LooseCurve::Line {
                        a: At([0., -10.]),
                        b: At([0., 20.]),
                    },
                )
                .unwrap();
            app.s
                .doc
                .sketch_constrain(id, solid_engine::Constraint::Vertical(line))
                .unwrap();
            let p = app.s.doc.sketch_add_point(id, [12., 3.], &[]).unwrap();
            app.s.editor.as_mut().unwrap().drawing.choose(SketchTool::Dimension);
            app.s.dimension_click(Some(Pick::Point(p)), None, None, false);
            let msg = app.s.dimension_click(Some(Pick::Curve(line)), None, None, false);
            assert!(msg.contains("Click to place"), "{msg}");
            if step == "axis-place" {
                app.document_changed(&mut cx);
                return (cx, app, None);
            }
            app.s.dimension_click(None, Some(([8., 5.], 0.1)), None, false);
            let [Pick::Label(k)] = app.s.editor.as_ref().unwrap().picked[..] else {
                panic!("missing axis dimension")
            };
            app.document_changed(&mut cx);
            (Field::AxisMeasure(k), "Diameter")
        }
        "round" => {
            let stock = app.s.doc.add(ShapeKind::Box);
            app.s.doc.set_shape(
                stock,
                solid_model::Shape::Box {
                    width: 80.,
                    height: 10.,
                    depth: 60.,
                },
            );
            let body = app
                .s
                .doc
                .hole(
                    stock,
                    10.,
                    None,
                    solid_engine::FacePick {
                        point: [6., 5., 0.],
                        normal: [0., 1., 0.],
                    },
                )
                .unwrap();
            let mesh = built(&mut app, body);
            let face = mesh.face_at([0., 5., 10.], [0., 1., 0.]).unwrap();
            let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
            let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let id = app.s.doc.add_sketch(plane);
            app.s
                .doc
                .attach_sketch(id, body, name.clone(), grid, plane, (frame.position, frame.rotation))
                .unwrap();
            app.s
                .part_sketches
                .insert(id, part_sketch::Support::on_face(&mesh, &name, frame).unwrap());
            app.s.set_input_rows(vec![id]);
            app.s.enter_editor(id, SketchTool::Dimension, Vec::new());
            let p = app.s.doc.sketch_add_point(id, [14., 0.], &[]).unwrap();
            app.s
                .dimension_click(Some(Pick::Point(p)), Some(([14., 0.], 0.1)), None, false);
            let msg = app.s.dimension_click(None, Some(([11., 0.], 0.1)), None, false);
            let [Pick::Label(k)] = app.s.editor.as_ref().unwrap().picked[..] else {
                panic!("{msg}")
            };
            app.document_changed(&mut cx);
            // The field is taken once the sketch is checked against the part (N-323).
            if app.s.unchecked_editor().is_some() {
                crate::refresh::tests::round(&mut app, &mut cx);
                assert!(app.s.unchecked_editor().is_none(), "the sketch's check arrives");
            }
            (Field::RoundMeasure(k), "Nearest side")
        }
        "outline" | "point" | "dimension" | "bad-dimension" | "large-dimension" => {
            let id = circle(&mut app.s.doc, Plane::Xy);
            app.pick_tree_row(&mut cx, id, false, false, false);
            app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
            if step == "large-dimension" {
                let path: Vec<_> = (1..=64).map(|i| Segment::Line { to: [i as f64, 65.] }).collect();
                app.s.doc.sketch_add_path(id, [0., 65.], &path, &[]).unwrap();
                assert!(dimension_edit::large(features::sketch(&app.s.doc, id).unwrap()));
            }
            let pick = if step == "point" {
                Pick::Point(1)
            } else {
                Pick::Curve(1)
            };
            app.s.select_sketch(Some(pick), false);
            if step.ends_with("dimension") {
                app.s.constrain_picked(Relation::Dimension);
            }
            app.document_changed(&mut cx);
            if step == "point" {
                (Field::Point(1, 0), "7")
            } else if step == "outline" {
                (
                    Field::Outline(features::sketch(&app.s.doc, id).unwrap().outlines[0].0, 0),
                    "9",
                )
            } else {
                (Field::Dimension(1), if step == "bad-dimension" { "-" } else { "12" })
            }
        }
        "sphere" => {
            app.command(&mut cx, Command::Add(ShapeKind::Sphere));
            let id = app.s.props_item.unwrap();
            app.s.doc.set_shape(id, solid_model::Shape::Sphere { radius: 2. });
            app.document_changed(&mut cx);
            (Field::Size(0), "25")
        }
        "through" => {
            let (id, _, _) = face_fields::stocked(&mut app, CombineMode::Cut);
            app.pick_tree_row(&mut cx, id, false, false, false);
            (Field::ExtrusionEnd, "Through All")
        }
        "end" => {
            let (id, _, _) = face_fields::stocked(&mut app, CombineMode::Union);
            app.pick_tree_row(&mut cx, id, false, false, false);
            (Field::ExtrusionEnd, "Through All")
        }
        "hole-x" | "hole-draft" => {
            let mesh = built(&mut app, f.block);
            app.s.accept_measure(f.block, Ok(mesh));
            app.pick_tree_row(&mut cx, f.body, false, false, false);
            let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
            while app.s.shown_hole_face.is_none() {
                assert!(std::time::Instant::now() < until, "waiting for the Hole face");
                app.take_built(&mut cx);
                std::thread::yield_now();
            }
            (Field::Size(2), if step == "hole-x" { "7" } else { "45" })
        }
        _ => {
            app.pick_tree_row(&mut cx, f.fillet, step == "part-name", false, step == "driving");
            match step {
                "name" | "edges-name" => {
                    if step == "edges-name" {
                        open(&mut cx, &mut app, Tool::Edges);
                        reach(&mut cx, &mut app, &f, Tool::Edges, Stage::FirstPick);
                    }
                    (Field::Name, "Round")
                }
                "part-name" => (Field::PartName, "Carrier"),
                "radius" | "bad-radius" => (Field::Size(0), if step == "radius" { "25" } else { "-" }),
                "position" => (Field::Position(0), "4"),
                "rotation" => (Field::Rotation(0), "20"),
                "density" => (Field::Density, "2"),
                "driving" => {
                    assert!(app.pick_driving_dimension(&mut cx, 1 << 60));
                    (Field::Driving(f.fillet, feature_dimensions::Driver::Size(0)), "3")
                }
                _ => unreachable!(),
            }
        }
    };
    let key = app
        .s
        .shown_fields
        .iter()
        .find(|(_, f, _)| *f == field)
        .unwrap_or_else(|| panic!("field {step} absent: {}", status(&cx, &app)))
        .0;
    match field {
        Field::Name
        | Field::PartName
        | Field::Size(_)
        | Field::Driving(..)
        | Field::Position(_)
        | Field::Rotation(_)
        | Field::Point(..)
        | Field::Outline(..)
        | Field::Dimension(_)
        | Field::Density
        | Field::AxisMeasure(_)
        | Field::RoundMeasure(_)
        | Field::ExtrusionEnd => {}
    }
    if step == "sphere" {
        assert_eq!(app.ui.text_input(&cx, &[key]).text(), "2");
    }
    type_text(&mut cx, &mut app, key, text);
    if step == "hole-draft" {
        field_action(
            &mut cx,
            &mut app,
            key,
            TextInputAction::Returned(text.into(), Default::default()),
        );
        assert!(app.s.hole_draft.is_some(), "{}", status(&cx, &app));
        return (cx, app, None);
    }
    (cx, app, Some(key))
}

pub(super) fn submitted(step: &str) -> Start {
    let (mut cx, mut app, _) = match step {
        "fillet" => visit(Tool::Fillet, Stage::FirstPick),
        "edges" => visit(Tool::Edges, Stage::FirstPick),
        "sweep" => form(Tool::Sweep, "ready"),
        "revolve" => visit(Tool::Revolve, Stage::Question),
        "cut" => form(Tool::Cut, "ready"),
        "plane" | "face" => {
            let (mut cx, mut app, f) = fixture();
            app.command(&mut cx, Command::Part(Some(top_face(&f)), false));
            app.command(
                &mut cx,
                if step == "plane" {
                    Command::Plane
                } else {
                    Command::Finish(Finish::SketchOnFace)
                },
            );
            (cx, app, None)
        }
        _ => unreachable!(),
    };
    match step {
        "revolve" => {
            let axis = app.s.revolve_ask.as_ref().unwrap().choices[0].1;
            app.revolve_axis_chosen(&mut cx, axis);
        }
        "fillet" | "sweep" | "cut" => assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey)),
        "edges" => {
            app.command(&mut cx, Command::FinishEdges);
        }
        _ => {}
    }
    assert!(
        app.s.pending_feature_name().is_some() || app.pending_plane.is_some() || app.pending_face_sketch.is_some(),
        "{step} {}",
        status(&cx, &app)
    );
    (cx, app, None)
}
