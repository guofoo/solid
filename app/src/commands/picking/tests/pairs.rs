use super::*;

#[test]
fn a_command_pressed_in_another_tool_starts_with_nothing_picked_for_every_pair() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    let before = app.s.doc.to_json();
    for (first, refused) in PRESSED_FIRST.into_iter().flat_map(|c| [(c, false), (c, true)]) {
        for next in PRESSED_FIRST {
            if format!("{first:?}") == format!("{next:?}") { continue; }
            if refused { open_with_a_refused_pick(&mut cx, &mut app, &f, first); }
            else { open_with_one_pick(&mut cx, &mut app, &f, first); }
            let left = app.s.visit_cancellation();
            let prompt = |text: &str| left.as_ref().map_or_else(|| text.to_owned(), |left| format!("{}. {left}", text.trim_end_matches('.')));
            let handled = app.command(&mut cx, next);
            assert!(handled || matches!(next, Command::Sketch(SketchCommand::Sections(_))));
            let pair = format!("{first:?} then {next:?}");
            assert_eq!(app.s.doc.to_json(), before, "{pair} built something");
            assert!(nothing_staged(&app), "{pair} started a build");
            assert!(app.s.inputs().parts().is_empty() && app.s.inputs().rows().is_empty(), "{pair} kept {:?}", app.s.inputs().rows());
            let status = app.ui.label(&cx, ids!(status)).text();
            match next {
                Command::Plane => {
                    assert!(app.s.plane_waiting(), "{pair}");
                    assert_eq!(status, prompt(crate::planes::CHOOSE_PLANE), "{pair}");
                    assert!(app.plane_pick_key(&mut cx, KeyCode::Escape));
                }
                _ => {
                    let tool = FeaturePicker::from_command(next).unwrap();
                    assert!(app.s.feature_pick.is_some_and(|pick| pick.tool == tool), "{pair}: its tool is not open");
                    assert_eq!(status, prompt(tool.next_pick(&app.s)), "{pair}");
                    assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
                }
            }
            assert!(app.s.feature_pick.is_none() && !app.s.plane_waiting());
            assert_eq!(app.s.doc.to_json(), before);
        }
    }
}
