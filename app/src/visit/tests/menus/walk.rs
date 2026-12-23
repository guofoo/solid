use super::*;

/// Capture both what was drawn and what can be saved at each side of the keystroke.
#[derive(Debug, PartialEq)]
pub(super) struct Outcome {
    pub(super) bytes: Vec<u8>,
    selection: crate::selection::Selection,
    operands: Option<crate::selection::Selection>,
    question: Option<String>,
    editing: Option<ItemId>,
    rollback: Option<ItemId>,
    edge_edit: Option<ItemId>,
    pending: Option<String>,
    pub(super) status: String,
    tool: crate::measurement::Tool,
    renaming: bool,
}

fn outcome(cx: &Cx, app: &mut App, notice: &str) -> Outcome {
    let text = app.ui.label(cx, ids!(status)).text();
    Outcome {
        bytes: saved(app), selection: app.s.selected_value(),
        operands: app.s.visit.as_ref().map(|_| app.s.inputs().clone()),
        question: app.s.delete_question.as_ref().map(|q| q.question().to_string()),
        editing: app.s.editor.as_ref().map(|e| e.id), rollback: app.s.rollback,
        edge_edit: app.s.edge_edit.as_ref().map(|e| e.id), pending: app.s.pending_feature_name(),
        // The tool's cancellation stands after the receipt and before the health (a short
        // notice is health, N-165): it is taken out where it stands, once.
        status: if notice.is_empty() { text.clone() } else { text.replacen(&format!(". {notice}"), "", 1) }.trim_end_matches('.').to_owned(),
        tool: app.s.tool, renaming: cx.has_key_focus(app.ui.widget(cx, ids!(name)).area()),
    }
}

#[derive(Clone, Copy)]
pub(super) enum Choice<'a> { Command(&'a str), View(&'a str, Command), List, Alternative(usize) }

pub(super) fn intersections(app: &App) -> Vec<PickedPart> {
    let (id, mesh) = app.s.displayed_items().into_iter().find_map(|item| {
        let body = app.s.bodies.get(&item.id)?;
        (item.visible && !body.mesh.edge_info.is_empty() && !body.mesh.face_info.is_empty())
            .then_some((item.id, &body.mesh))
    }).expect("the tool has a displayed solid to point at");
    let face = &mesh.face_info[0];
    vec![PickedPart { body: id, part: Part::Face(0), point: face.middle, normal: face.normal.unwrap_or([0.;3]) },
        PickedPart { body: id, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.;3] }]
}

pub(super) fn walk(from: From, index: usize, choice: Choice, next: KeyCode, actual: bool) -> Result<(Outcome, Outcome), String> {
    let command = matches!(choice, Choice::Command(_));
    let (mut cx, mut app, targets) = setup(from, actual || !command);
    let left = app.s.visit_cancellation().unwrap_or_default();
    match choice {
        Choice::Command(label) => {
            app.choose_menu_entry(&mut cx, targets[index], label);
            if actual && !left.is_empty() && !app.ui.label(&cx, ids!(status)).text().contains(&left) {
                return Err(format!("missing {left}: {}", app.ui.label(&cx, ids!(status)).text()));
            }
        }
        Choice::View(label, cmd) => {
            let before = app.s.inputs().clone();
            // The menu opened on the view takes the place of a list that was open (Revolve's
            // axes): the command runs with no list open, as in the window (N-656 round 3).
            if actual { app.choose_menu_entry(&mut cx, targets[index], label); } else { app.close_tree_menu(&mut cx); app.command(&mut cx, cmd); }
            if app.s.visit.is_none() || app.s.inputs() != &before { return Err(format!("{label} changed the open tool")); }
        }
        Choice::List | Choice::Alternative(_) => {
            let before = app.s.inputs().clone();
            let hits = intersections(&app);
            if actual {
                app.select_other_hits(&mut cx, targets[index], &hits);
                if app.s.visit.is_none() || app.s.inputs() != &before { return Err("Select Other dropped the visit or its picks".into()); }
            } else {
                let labels = app.other_list(&mut cx, &hits);
                assert_eq!(labels.len(), hits.len(), "{from:?}: {labels:?}");
            }
            if let Choice::Alternative(i) = choice {
                if actual { app.choose_popup_index(&mut cx, i); }
                else { app.close_tree_menu(&mut cx); app.accept_pointer_part(&mut cx, hits[i], false); }
            }
        }
    }
    agree(&cx, &app)?;
    let receipt = app.ui.label(&cx, ids!(status)).text();
    let first = outcome(&cx, &mut app, &left);
    let named = app.ui.text_input(&cx, ids!(name)).text();
    key(&mut cx, &mut app, next, false);
    agree(&cx, &app)?;
    if matches!(choice, Choice::Command("Rename")) {
        // Rename gives the name the keys with its text selected (N-633): Delete empties the
        // draft and nothing else, Return and Escape end the rename with the row's name kept.
        let draft = app.ui.text_input(&cx, ids!(name)).text();
        let renaming = cx.has_key_focus(app.ui.widget(&cx, ids!(name)).area());
        let held = first.renaming && match next {
            KeyCode::Delete => renaming && draft.is_empty() && saved(&mut app) == first.bytes,
            _ => !renaming && draft == named,
        };
        if !held { return Err(format!("Rename then {next:?}: renaming {}/{renaming}, the name {named:?} then {draft:?}", first.renaming)); }
    }
    let unchanged = app.ui.label(&cx, ids!(status)).text() == receipt;
    Ok((first, outcome(&cx, &mut app, if unchanged { &left } else { "" })))
}
