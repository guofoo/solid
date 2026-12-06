//! Ruling 5 of trim2's fourth round: while a sketch tool is armed the next click is the tool's,
//! or the tool has ended and the status says so. A table generated from the lists: every sketch
//! tool (`SketchTool`, by an exhaustive match) and every relation command that gathers picks
//! (`dimensions::Command`, likewise), by every way out the person has (Escape, another tool,
//! Delete by its key and by its button, Undo, Redo, the sketch's own row, another row, Finish
//! Sketch). After the exit the status is read; then a real click lands on a line between two
//! cutters. Each cell asserts that the status names the tool's prompt exactly when the tool is
//! still armed, and, for Trim and Tangent, that the click did the tool's work exactly then.
use super::*;
use crate::dimensions::{Command as Relation, Pick};

use solid_viewport::{Snap, ViewportAction};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Armed {
    Tool(SketchTool),
    Relation(Relation),
}

/// Every sketch tool. A new one does not build without a row here.
fn tool_row(t: SketchTool) -> Armed {
    match t {
        SketchTool::Line | SketchTool::Rectangle | SketchTool::Circle | SketchTool::Centreline | SketchTool::Slot
        | SketchTool::Path | SketchTool::Pick | SketchTool::Dimension | SketchTool::CentreRectangle | SketchTool::Trim
        | SketchTool::Point => Armed::Tool(t),
    }
}

/// Every relation command; Dimension is the tool of that name.
fn relation_row(r: Relation) -> Option<Armed> {
    match r {
        Relation::Horizontal | Relation::Vertical | Relation::Parallel | Relation::Perpendicular | Relation::Tangent
        | Relation::Equal | Relation::Coincident | Relation::Fix | Relation::Midpoint => Some(Armed::Relation(r)),
        Relation::Dimension => None,
    }
}

fn armed_list() -> Vec<Armed> {
    use SketchTool::*;
    let tools = [Line, Rectangle, Circle, Centreline, Slot, Path, Pick, Dimension, CentreRectangle, Trim, Point];
    let relations = [Relation::Horizontal, Relation::Vertical, Relation::Parallel, Relation::Perpendicular, Relation::Tangent,
        Relation::Equal, Relation::Coincident, Relation::Fix, Relation::Midpoint, Relation::Dimension];
    tools.into_iter().map(tool_row).chain(relations.into_iter().filter_map(relation_row)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Exit {
    Escape,
    OtherTool,
    DeleteKey,
    DeleteButton,
    Undo,
    Redo,
    OwnRow,
    OtherRow,
    Finish,
    /// An entry of the open sketch's own row menu, by its label.
    Menu(&'static str),
}

const EXITS: [Exit; 9] =
    [Exit::Escape, Exit::OtherTool, Exit::DeleteKey, Exit::DeleteButton, Exit::Undo, Exit::Redo, Exit::OwnRow, Exit::OtherRow, Exit::Finish];

/// The fixed exits and every entry of the open sketch's row menu, as the menu lists them.
fn exits() -> Vec<Exit> {
    let (_cx, app, id, _, _) = scene(Exit::Escape);
    let menu = app.menu_labels(crate::tree_menu::Target::Row(id, false));
    EXITS.into_iter().chain(menu.into_iter().map(Exit::Menu)).collect()
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

fn command_for(armed: Armed) -> SketchCommand {
    match armed {
        Armed::Tool(t) => SketchCommand::Tool(t),
        Armed::Relation(r) => SketchCommand::Constrain(r),
    }
}

/// Whether the editor still has the tool armed.
fn still_armed(app: &App, armed: Armed) -> bool {
    let Some(e) = &app.s.editor else { return false };
    let session = e.pick_session.as_ref().map(|s| s.command());
    match armed {
        Armed::Tool(t) => e.drawing.tool == t && session.is_none(),
        Armed::Relation(r) => session == Some(crate::sketch_ui::picking::PickCommand::Relation(r)),
    }
}

/// Whether the status names the armed tool's prompt.
fn names_prompt(said: &str, app: &App, armed: Armed, arming: &str) -> bool {
    match armed {
        Armed::Tool(SketchTool::Trim) => said.contains("piece to trim") || said.contains("Trim: click"),
        Armed::Tool(_) => !arming.is_empty() && said.contains(arming.split(':').next().unwrap_or(arming)),
        Armed::Relation(_) => app.sketch_pick_prompt().is_some_and(|p| said.contains(p)),
    }
}

fn click(cx: &mut Cx, app: &mut App, at: [f64; 2]) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let action = ViewportAction::SketchClick { point: at, raw: at, reach: 0.5, snap: Snap::Free, additive: false, double: false };
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

fn length(app: &App, sketch: ItemId, k: u32) -> Option<f64> {
    let g = app.s.doc.sketch_geometry(sketch)?;
    let (p, q) = g.curves.iter().find(|c| c.0 == k)?.1.ends()?;
    let at = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
    Some((at(q)[0] - at(p)[0]).hypot(at(q)[1] - at(p)[1]))
}

/// A sketch open on XY with a line from (-20, 0) to (20, 0) between two cutters at x = -5 and 5,
/// a free point to undo, and a second sketch's row.
fn scene(exit: Exit) -> (Cx, App, ItemId, ItemId, u32) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let other = app.s.doc.add_sketch(Plane::Xz);
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    let line = |app: &mut App, a: [f64; 2], b: [f64; 2]| app.s.doc.sketch_add_path(id, a, &[solid_engine::Segment::Line { to: b }], &[]).unwrap()[0];
    let l = line(&mut app, [-20., 0.], [20., 0.]);
    line(&mut app, [-5., -5.], [-5., 5.]);
    line(&mut app, [5., -5.], [5., 5.]);
    app.refresh_panels(&mut cx);
    // One edit to undo, made in the window as a person makes it, and for Redo one undone.
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Point))));
    click(&mut cx, &mut app, [30., 30.]);
    assert!(status(&cx, &app).contains("Point"), "{}", status(&cx, &app));
    if exit == Exit::Redo {
        app.command(&mut cx, Command::Undo);
    }
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    assert!(app.s.editor.is_some(), "{}", status(&cx, &app));
    (cx, app, id, other, l)
}

fn cell(armed: Armed, exit: Exit) -> Result<(), String> {
    let (mut cx, mut app, id, other, l) = scene(exit);
    assert!(app.command(&mut cx, Command::Sketch(command_for(armed))));
    let arming = status(&cx, &app);
    let other_tool = if armed == Armed::Tool(SketchTool::Circle) { SketchTool::Line } else { SketchTool::Circle };
    match exit {
        Exit::Escape => { app.sketch_key(&mut cx, KeyCode::Escape, false); }
        Exit::OtherTool => { app.command(&mut cx, Command::Sketch(SketchCommand::Tool(other_tool))); }
        Exit::DeleteKey => { app.sketch_key(&mut cx, KeyCode::Delete, false); }
        Exit::DeleteButton => { app.command(&mut cx, Command::Delete); }
        Exit::Undo => { app.command(&mut cx, Command::Undo); }
        Exit::Redo => { app.command(&mut cx, Command::Redo); }
        Exit::OwnRow => app.pick_tree_row(&mut cx, id, false, false, false),
        Exit::OtherRow => app.pick_tree_row(&mut cx, other, false, false, false),
        Exit::Finish => { app.command(&mut cx, Command::Sketch(SketchCommand::Finish)); }
        Exit::Menu(label) => app.choose_menu_entry(&mut cx, crate::tree_menu::Target::Row(id, false), label),
    }
    let said = status(&cx, &app);
    let armed_now = still_armed(&app, armed);
    let says = names_prompt(&said, &app, armed, &arming);
    if armed_now != says {
        let tool = app.s.editor.as_ref().map(|e| (e.drawing.tool, e.pick_session.as_ref().map(|s| s.command())));
        return Err(format!("armed {armed_now} (editor {tool:?}), but the status reads {said:?}"));
    }
    // The next click, on the line between the two cutters.
    let before = length(&app, id, l);
    click(&mut cx, &mut app, [2., 0.]);
    let acted = match armed {
        Armed::Tool(SketchTool::Trim) => Some(length(&app, id, l) != before),
        Armed::Relation(Relation::Tangent) => Some(app.s.editor.as_ref().is_some_and(|e| e.picked.contains(&Pick::Curve(l)))
            && app.sketch_pick_prompt().is_some_and(|p| p.to_lowercase().contains("tangent"))),
        _ => None,
    };
    if let Some(acted) = acted {
        if acted != armed_now {
            return Err(format!("armed {armed_now} (status {said:?}), but the click acted: {acted} ({})", status(&cx, &app)));
        }
    }
    Ok(())
}

#[test]
fn while_trim_or_tangent_is_armed_the_next_click_is_theirs_or_the_status_says_they_ended() {
    let mut failed = Vec::new();
    let mut others = Vec::new();
    let mut count = 0;
    for armed in armed_list() {
        for exit in exits() {
            count += 1;
            if let Err(why) = cell(armed, exit) {
                let line = format!("{armed:?} / {exit:?}: {why}");
                if matches!(armed, Armed::Tool(SketchTool::Trim) | Armed::Relation(Relation::Tangent)) {
                    failed.push(line);
                } else {
                    others.push(line);
                }
            }
        }
    }
    // Other sketch tools that fail the same cells are listed, not repaired here (the brief).
    eprintln!("sketch exit table: {count} cells; other tools failing: {}\n{}", others.len(), others.join("\n"));
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}
