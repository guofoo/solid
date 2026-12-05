use super::*;

#[test]
fn escape_cancels_a_question_at_its_origin_and_leaves_an_open_sketch_in_edit() {
    let mut cells = 0;
    for tool in TOOLS.into_iter().filter(|tool| stages(*tool).contains(&Stage::Question) || matches!(tool, Tool::Sweep | Tool::Loft | Tool::Hole)) {
        for edit in [false, true] {
            let (mut cx, mut app, f) = fixture();
            let sketch = if tool == Tool::Hole { f.points } else { f.profile };
            let turn = matches!(tool, Tool::Revolve | Tool::RevolveCut);
            if edit || turn {
                app.pick_tree_row(&mut cx, sketch, false, false, false);
                if edit { app.command(&mut cx, Command::Sketch(SketchCommand::Edit)); }
            }
            let before = saved(&mut app);
            let selected = app.s.selected_value();
            let operand_question = matches!(tool, Tool::Sweep | Tool::Loft | Tool::Hole);
            if operand_question {
                open(&mut cx, &mut app, tool);
                if !edit { reach(&mut cx, &mut app, &f, tool, Stage::FirstPick); }
                assert!(app.s.feature_pick.is_some(), "{tool:?} from editor={edit}");
            } else if turn { open(&mut cx, &mut app, tool); }
            else if edit {
                // The toolbar refuses these tools during editing. Exercise the question
                // controller too, so its Escape is checked with the editor still open.
                open(&mut cx, &mut app, tool);
                assert!(app.s.visit.is_none() && app.s.editor.as_ref().is_some_and(|e| e.id == sketch));
                assert_eq!(saved(&mut app), before);
                match tool {
                    Tool::Plane => {
                        app.start_plane(&mut cx, None);
                        app.plane_face(&mut cx, top_face(&f), true);
                        assert!(app.s.plane_waiting());
                    }
                    Tool::Mirror | Tool::Circular => {
                        app.s.visit_for_row(f.body, false);
                        let prompt = app.s.start_pattern(if tool == Tool::Mirror { PatternTool::Mirror } else { PatternTool::Circular });
                        assert!(app.s.pattern_waiting(), "{prompt}");
                    }
                    _ => unreachable!(),
                }
            } else {
                open(&mut cx, &mut app, tool);
                reach(&mut cx, &mut app, &f, tool, Stage::Question);
            }
            assert!(app.s.visit.is_some());
            key(&mut cx, &mut app, KeyCode::Escape, false);
            assert!(app.s.visit.is_none());
            assert_eq!(app.s.editor.as_ref().map(|e| e.id), edit.then_some(sketch));
            let name = if tool == Tool::Circular { "Circular Pattern".into() } else if tool == Tool::RevolveCut { "Revolve Cut".to_owned() } else { format!("{tool:?}") };
            let cancelled = if tool == Tool::Hole { "Hole tool closed. Click a part or sketch to select it.".into() } else { format!("{name} cancelled") };
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), cancelled, "{tool:?}/editor={edit}");
            assert_eq!(app.s.selected_value(), selected);
            assert_eq!(saved(&mut app), before);
            cells += 1;
        }
    }
    eprintln!("question Escape table: {cells} cells");
}
