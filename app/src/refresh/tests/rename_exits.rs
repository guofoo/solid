//! Review AS, ruling 4: a rename says the rename. Every kind of row whose caption carries a
//! count (a Hole of several, a Linear or a Circular Pattern), renamed through each of
//! the Name field's real exits (Return, Tab, a click on another row): the receipt is the rename,
//! and the row's count is not appended to it.
use super::*;

const TWOFAIL: &str = include_str!("../../../../docs/notes/2026-12-11/by-hand-13-parts/s4-twofail.solid.unchecked");
const FLANGE: &str = include_str!("../../../../docs/notes/2026-12-11/by-hand-13-parts/b-flange.solid.unchecked");

/// The rows that carry a count, one of each kind met in the sessions' parts (a Mirror of holes
/// is not among them: the link's Mirror 1 repeats an Extrude Cut and its row has no count).
const COUNTED: [(&str, &str); 3] = [(BRACKET, "Hole 1"), (TWOFAIL, "Linear Pattern 1"), (FLANGE, "Circular Pattern 1")];

#[derive(Clone, Copy, Debug)]
enum Exit { Return, Tab, ClickAway }

fn id_of(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no row {name}")).id
}

#[test]
fn a_rename_through_every_exit_of_the_name_field_says_only_the_rename() {
    let mut wrong = Vec::new();
    for (part, row) in COUNTED {
        for exit in [Exit::Return, Exit::Tab, Exit::ClickAway] {
            let (mut cx, mut app) = super::orders::opened_as_saved(part);
            let cx = &mut cx;
            round(&mut app, cx);
            let id = id_of(&app, row);
            // The row has a count to append: its caption shows it.
            let caption = app.s.tree_rows().into_iter().find(|r| r.id == id && !r.heading).map(|r| r.name).unwrap_or_default();
            if !caption.contains(" of ") { wrong.push(format!("{row}: no count on its row ({caption})")); continue; }
            app.pick_tree_row(cx, id, false, false, false);
            app.refresh_panels(cx);
            let name = app.ui.text_input(cx, ids!(name));
            name.set_key_focus(cx);
            app.type_into_field(&name, cx, "Corner holes");
            let uid = name.widget_uid();
            crate::tests::status::written();
            match exit {
                Exit::Return => {
                    let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::Returned("Corner holes".into(), Default::default())));
                    app.handle_actions(cx, &actions);
                }
                Exit::Tab => {
                    app.ui.text_input(cx, ids!(param0)).set_key_focus(cx);
                    let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::KeyFocusLost));
                    app.handle_actions(cx, &actions);
                }
                Exit::ClickAway => {
                    let other = app.s.doc.items().iter().find(|i| i.id != id && i.is_body()).unwrap().id;
                    let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::KeyFocusLost));
                    app.apply_action_batch(cx, &actions, false, Some(vec![crate::actions::TreeInput::Pick(other, false, false, false)]));
                }
            }
            round(&mut app, cx);
            if app.s.doc.item(id).unwrap().name != "Corner holes" { wrong.push(format!("{row} by {exit:?}: not renamed")); continue; }
            // The rename's words as written, before a click's selection writes its own.
            let said = crate::tests::status::written().into_iter().find(|s| s.starts_with("Renamed to Corner holes"));
            match said {
                Some(said) if !said.contains(" cut") && !said.contains(" copies") => {}
                said => wrong.push(format!("{row} by {exit:?}: {said:?}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
