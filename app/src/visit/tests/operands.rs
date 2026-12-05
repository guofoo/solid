use super::*;

#[test]
fn a_face_and_a_row_on_the_same_body_remain_distinct_in_pick_order() {
    for last in [End::Delete, End::DeletePart] {
        let (mut cx, mut app, f) = fixture();
        let before = app.s.selected_value();
        let bytes = app.s.doc.to_json();
        open(&mut cx, &mut app, Tool::Shell);
        let hit = top_face(&f);
        app.command(&mut cx, Command::Part(Some(hit), false));
        app.command(&mut cx, Command::Pick(Some(f.body), false));
        assert_eq!(app.s.tool_rows(), [(f.block, false), (f.body, false)]);
        assert_eq!(app.s.inputs().parts(), [hit]);
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Picked: 2 objects"));
        app.command(&mut cx, Command::Pick(Some(f.body), false));
        assert_eq!(app.s.tool_rows(), [(f.block, false)]);
        assert_eq!(app.s.inputs().parts(), [hit]);
        assert_eq!(app.s.selected_value(), before);
        agree(&cx, &app).unwrap();
        end(&mut cx, &mut app, last).unwrap();
        assert_eq!(saved(&mut app), bytes.as_bytes());
    }
}

#[test]
fn a_second_sketch_or_a_drilling_body_can_be_picked_from_an_open_sketch() {
    for tool in [Tool::Sweep, Tool::Loft, Tool::Hole] {
        let (mut cx, mut app, f) = fixture();
        let section = if tool == Tool::Hole { f.points } else { f.profile };
        let second = if tool == Tool::Sweep {
            let path = app.s.doc.add_sketch(Plane::Yz);
            app.s.doc.sketch_add_path(path, [0.; 2], &[solid_engine::Segment::Line { to: [0.,10.] }], &[]).unwrap();
            path
        } else if tool == Tool::Loft {
            let id = app.s.doc.add_sketch(Plane::Xy);
            app.s.doc.try_sketch_add(id, solid_engine::Outline::Rect { center: [-60.,40.], size: [11.,11.] }).unwrap();
            app.s.doc.set_position(id, [0.,0.,10.]);
            id
        } else { f.body };
        app.pick_tree_row(&mut cx, section, false, false, false);
        app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
        open(&mut cx, &mut app, tool);
        assert!(app.s.editor.is_some());
        app.pick_tree_row(&mut cx, second, false, true, false);
        if tool != Tool::Hole {
            assert_eq!(app.s.editor.as_ref().unwrap().id, section);
            assert_eq!(app.s.inputs().rows(), [section, second]);
            assert_eq!(app.s.properties_row(), Some((section, false)));
            key(&mut cx, &mut app, KeyCode::ReturnKey, false);
            drain(&mut cx, &mut app);
        }
        let named = app.s.doc.parent_of(section).expect("the feature took the sketch");
        assert!(app.s.editor.is_none());
        assert_eq!(app.s.properties_row(), Some((named, false)));
    }
}
