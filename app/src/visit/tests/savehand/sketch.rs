use super::*;

pub(super) const ORIGIN: [f64; 2] = [15., 10.];

fn click(cx: &mut Cx, app: &mut App, point: [f64; 2]) {
    let snap = Snap::Grid;
    let reach = 0.1;
    viewport(cx, app, Action::SketchHover { point, snap, reach });
    viewport(
        cx,
        app,
        Action::SketchClick {
            point,
            raw: point,
            snap,
            reach,
            additive: false,
            double: false,
        },
    );
}

fn scene() -> (Cx, App, ItemId) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let id = app.s.doc.add_sketch(Plane::Xy);
    app.s
        .doc
        .try_sketch_add(
            id,
            Outline::Circle {
                center: ORIGIN,
                radius: 2.,
            },
        )
        .unwrap();
    app.s
        .doc
        .sketch_add_path(id, [-20., -10.], &[Segment::Line { to: [-5., -10.] }], &[])
        .unwrap();
    app.command(&mut cx, Command::Pick(Some(id), false));
    app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    (cx, app, id)
}

pub(super) fn point_drag() -> Start {
    let (mut cx, mut app, _) = scene();
    viewport(&mut cx, &mut app, Action::SketchDragBegin { index: 0 });
    viewport(
        &mut cx,
        &mut app,
        Action::SketchDrag {
            point: [22., 18.],
            snap: Snap::Free,
            reach: 0.1,
        },
    );
    assert!(app.s.editor.as_ref().unwrap().drag.is_some());
    (cx, app, None)
}

pub(super) fn draw(tool: SketchTool, step: &str) -> Start {
    let (mut cx, mut app) = if matches!(tool, SketchTool::Pick | SketchTool::Dimension) {
        let (cx, app, _) = scene();
        (cx, app)
    } else {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xy)));
        (cx, app)
    };
    if matches!(step, "busy" | "held") {
        let path: Vec<_> = (1..=64).map(|i| Segment::Line { to: [i as f64, 65.] }).collect();
        app.s.doc.sketch_add_path(1, [0., 65.], &path, &[]).unwrap();
        assert!(dimension_edit::large(features::sketch(&app.s.doc, 1).unwrap()));
    }
    if step == "refused" {
        let json = app
            .s
            .doc
            .to_json()
            .replace(r#""next_ids": [1, 1, 1]"#, r#""next_ids": [1, 1, 4294967296]"#);
        assert_ne!(json, app.s.doc.to_json());
        app.s.doc = Document::from_json(&json).unwrap();
    }
    app.command(&mut cx, Command::Sketch(SketchCommand::Tool(tool)));
    let mut focus = None;
    let a = [10., 10.];
    let b = [30., 10.];
    let c = [30., 25.];
    let arc = |cx: &mut Cx, app: &mut App| {
        key(cx, app, KeyCode::KeyA, false);
        assert!(app.s.editor.as_ref().unwrap().drawing.arc_armed());
    };
    if step.starts_with("arc") {
        arc(&mut cx, &mut app);
    }
    if !matches!(step, "empty" | "size" | "size-first" | "arc") {
        if tool == SketchTool::Dimension {
            app.s.dimension_click(None, None, Some(Pick::Point(1)), false);
            app.document_changed(&mut cx);
        } else if step == "selected" {
            click(&mut cx, &mut app, [17., 10.]);
        } else {
            click(&mut cx, &mut app, a);
        }
    }
    if matches!(
        step,
        "segment"
            | "closable"
            | "typed-close"
            | "tangent"
            | "arc-through"
            | "arc-made"
            | "centres"
            | "partial-arc"
            | "busy"
            | "held"
            | "refused"
    ) || tool == SketchTool::Slot && step == "typed"
    {
        click(&mut cx, &mut app, b);
    }
    if step == "tangent" || step == "partial-arc" {
        arc(&mut cx, &mut app);
    }
    if step == "arc-made" {
        click(&mut cx, &mut app, [20., 15.]);
    }
    if matches!(step, "closable" | "typed-close" | "partial-arc") {
        click(&mut cx, &mut app, c);
    }
    if matches!(step, "typed" | "typed-close" | "invalid" | "size-first" | "size") {
        viewport(
            &mut cx,
            &mut app,
            Action::SketchHover {
                point: [40., 35.],
                snap: Snap::Grid,
                reach: 0.1,
            },
        );
        let value = match tool {
            SketchTool::Rectangle | SketchTool::CentreRectangle => "15 12",
            SketchTool::Line if step == "typed-close" => "25 216.86989764584402",
            SketchTool::Line if step == "invalid" => "-",
            SketchTool::Line => "15 45",
            _ => "6",
        };
        focus = Some(type_text(&mut cx, &mut app, live_id!(sketch_size), value));
    }
    if step == "held" {
        assert!(app.sketch_key(&mut cx, KeyCode::ReturnKey, false));
        assert!(app.input_is_held());
        return (cx, app, None);
    }
    let e = app.s.editor.as_ref().unwrap();
    assert_eq!(e.drawing.tool, tool);
    if !matches!(step, "empty" | "size" | "size-first" | "arc" | "selected") && tool != SketchTool::Dimension {
        assert!(e.drawing.in_progress(), "{tool:?} {step} {}", status(&cx, &app));
    }
    (cx, app, focus)
}

fn support(cmd: SketchCommand, step: &str) -> Start {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new()
        .build(&app.s.doc.tagged_solid_of(body).unwrap())
        .unwrap();
    let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let support = part_sketch::Support::on_face(&mesh, &name, frame).unwrap();
    let id = app.s.doc.add_sketch(plane);
    app.s
        .doc
        .attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation))
        .unwrap();
    let edge = support
        .edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { .. })))
        .unwrap();
    let Some(solid_engine::ProjectedCurve::Line { a, b }) = edge.curve else {
        unreachable!()
    };
    let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    if step == "waiting" {
        app.s.doc.convert_edges(id, std::slice::from_ref(edge), false).unwrap();
    }
    app.s.set_input_rows(vec![id]);
    app.s.part_sketches.insert(id, support);
    app.s.enter_editor(id, SketchTool::Pick, Vec::new());
    if step == "waiting" {
        app.s.select_sketch(Some(Pick::Curve(1)), false);
    }
    app.document_changed(&mut cx);
    if step == "source" {
        app.s.pick_source_at(mid, 0.1, false, false).unwrap();
        app.document_changed(&mut cx);
        assert_eq!(app.s.editor.as_ref().unwrap().source_picks.len(), 1);
    } else {
        // The editor takes Replace once the sketch is checked against the part (N-323).
        if app.s.unchecked_editor().is_some() {
            crate::refresh::tests::round(&mut app, &mut cx);
            assert!(app.s.unchecked_editor().is_none(), "the sketch's check arrives");
        }
        app.command(&mut cx, Command::Sketch(cmd));
        let e = app.s.editor.as_ref().unwrap();
        assert!(e.choosing_reference || e.gathering_picks(), "{}", status(&cx, &app));
    }
    (cx, app, None)
}

pub(super) fn pick(cmd: SketchCommand, step: &str) -> Start {
    if matches!(cmd, SketchCommand::Part(_)) {
        return support(cmd, step);
    }
    let (mut cx, mut app, _) = scene();
    if step == "selected" {
        app.s.select_sketch(Some(Pick::Curve(1)), false);
        if matches!(cmd, SketchCommand::Copy(CopyTool::Ring)) {
            app.s
                .select_sketch(Some(Pick::Datum(solid_model::SketchDatum::Origin)), true);
        }
        app.document_changed(&mut cx);
        app.command(&mut cx, Command::Sketch(cmd));
        let e = app.s.editor.as_ref().unwrap();
        assert!(
            e.pending_copy.is_some() || !e.picked.is_empty(),
            "{}",
            status(&cx, &app)
        );
        return (cx, app, None);
    }
    app.command(&mut cx, Command::Sketch(cmd));
    assert!(
        app.s.editor.as_ref().unwrap().gathering_picks(),
        "{cmd:?} {}",
        status(&cx, &app)
    );
    if step.starts_with("point") {
        click(&mut cx, &mut app, [-20., -10.]);
    }
    if step == "centre" {
        click(&mut cx, &mut app, [0., 0.]);
    }
    if !matches!(step, "empty" | "point" | "size" | "count-first" | "centre") {
        let line = step != "round" && matches!(cmd, SketchCommand::Constrain(_));
        click(&mut cx, &mut app, if line { [-10., -10.] } else { [17., 10.] });
        if step != "one" {
            match cmd {
                SketchCommand::Copy(CopyTool::Ring) => click(&mut cx, &mut app, [0., 0.]),
                SketchCommand::Copy(CopyTool::Mirror) => click(&mut cx, &mut app, [-10., -10.]),
                _ => {}
            }
        }
        assert!(
            !app.s.editor.as_ref().unwrap().picked.is_empty(),
            "{}",
            status(&cx, &app)
        );
    }
    if step == "reopen" || step == "edit" {
        key(&mut cx, &mut app, KeyCode::ReturnKey, false);
        app.s.select_sketch(Some(Pick::Curve(1)), false);
        app.document_changed(&mut cx);
        assert!(
            app.s.editor.as_ref().unwrap().shown_pattern.is_some(),
            "{}",
            status(&cx, &app)
        );
    }
    if step.starts_with("grid") {
        app.ui
            .check_box(&cx, ids!(copy_grid))
            .set_active(&mut cx, true, Animate::No);
        app.sync_pattern_fields(&mut cx);
    }
    let edit = match step {
        "size" | "typed" => Some((live_id!(sketch_size), "3")),
        "count-first" | "count" => Some((live_id!(copy_count), "5")),
        "direction" => Some((live_id!(copy_direction), "Y")),
        "grid-count" => Some((live_id!(copy_second_count), "4")),
        "spacing" => Some((live_id!(copy_spacing), "25")),
        "grid" => Some((live_id!(copy_second_spacing), "14")),
        "edit" if matches!(cmd, SketchCommand::Copy(CopyTool::Row)) => Some((live_id!(copy_spacing), "15")),
        "edit" => Some((live_id!(copy_count), "6")),
        _ => None,
    };
    let focus = edit.map(|(id, text)| type_text(&mut cx, &mut app, id, text));
    (cx, app, focus)
}
