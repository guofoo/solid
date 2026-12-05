use super::*;
use crate::tree_menu::Target;

#[derive(Clone, Copy, Debug)]
enum From { Tool(Tool), End }

fn setup(from: From, open_tool: bool) -> (Cx, App, Vec<Target>) {
    let (mut cx, mut app, f) = fixture();
    let hidden = app.s.doc.add(ShapeKind::Sphere);
    app.s.doc.set_visible(hidden, false);
    let part = app.s.doc.add(ShapeKind::Box);
    let suppressed = app.s.doc.fillet(part, 1., vec![]).unwrap();
    app.s.doc.set_suppressed(suppressed, true);
    match from {
        From::Tool(tool) => {
            select_control(&mut cx, &mut app, &f, controls(tool)[0]);
            if open_tool {
                open(&mut cx, &mut app, tool);
                if stages(tool).contains(&Stage::FirstPick) {
                    reach(&mut cx, &mut app, &f, tool, Stage::FirstPick);
                } else {
                    reach(&mut cx, &mut app, &f, tool, Stage::Question);
                }
            }
        }
        From::End => {
            let (id, _, _) = face_fields::stocked(&mut app, solid_model::CombineMode::Union);
            app.pick_tree_row(&mut cx, id, false, false, false);
            if open_tool { app.choose_field_value(&mut cx, id, live_id!(param0), "Up to Face".into()); }
        }
    }
    let targets = vec![Target::Row(f.fillet, false), Target::Row(f.fillet, true), Target::Row(f.profile, false),
        Target::Row(hidden, false), Target::Row(suppressed, false), Target::Part(top_face(&f)), Target::Part(edge(&f))];
    (cx, app, targets)
}

#[test]
fn every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool() {
    let mut failures = Vec::new();
    let mut cells = 0;
    for from in TOOLS.map(From::Tool).into_iter().chain([From::End]) {
        let (_, menu, targets) = setup(from, false);
        let mut seen = std::collections::HashSet::new();
        for (index, target) in targets.into_iter().enumerate() {
            let kind = match target { Target::Row(_, h) => if h { "heading" } else { "row" }, Target::Part(p) =>
                if matches!(p.part, Part::Face(_)) { "face" } else { "edge" }, _ => unreachable!() };
            for label in menu.menu_labels(target).into_iter().filter(|&label| seen.insert((kind, label))) {
                cells += 1;
                let run = |open_tool| {
                    let (mut cx, mut app, targets) = setup(from, open_tool);
                    if open_tool { assert!(app.s.visit.is_some(), "{from:?} should be waiting"); }
                    app.choose_menu_entry(&mut cx, targets[index], label);
                    (saved(&mut app), app.s.selected_value(), app.s.visit.as_ref().map(|v| v.tool),
                        app.s.delete_question.as_ref().map(|q| q.question().to_string()), app.s.editor.as_ref().map(|e| e.id),
                        app.s.rollback, app.s.edge_edit.as_ref().map(|e| e.id), app.s.pending_feature_name(), app.s.tool,
                        cx.has_key_focus(app.ui.widget(&cx, ids!(name)).area()))
                };
                let ordinary = run(false);
                let from_tool = run(true);
                if from_tool != ordinary { failures.push(format!("{from:?}/{kind}/{label}")); }
            }
        }
    }
    eprintln!("menu table: {cells} cells");
    assert!(failures.is_empty(), "menu actions differed from the idle window:\n{}", failures.join("\n"));
}
