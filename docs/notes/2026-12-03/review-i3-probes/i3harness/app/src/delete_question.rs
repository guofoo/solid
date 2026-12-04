//! Delete on rows that others are built on asks once, in a bar, before anything goes (N-091).
//! The document says what goes and in which words; the window shows it and passes the answer
//! through the input queue as a command.
use super::{App, Command};

/// The answers to Delete's question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeleteAnswer {
    /// Every row the question named.
    All,
    /// The selected rows only; what is built on them stays and fails with its reason.
    Alone,
    No,
}
use makepad_widgets::*;

impl App {
    /// Show or hide the bar for the question the state holds.
    pub(super) fn sync_delete_question(&mut self, cx: &mut Cx) {
        let plan = self.s.delete_question.as_ref();
        self.ui.view(cx, ids!(delete_prompt)).set_visible(cx, plan.is_some());
        if let Some(plan) = plan {
            self.ui.label(cx, ids!(delete_question)).set_text(cx, plan.question());
            self.ui.button(cx, ids!(delete_confirm)).set_text(cx, &plan.confirm_label());
            let alone = plan.alone_label().map(str::to_owned);
            self.ui.widget(cx, ids!(delete_alone)).set_visible(cx, alone.is_some());
            if let Some(alone) = alone { self.ui.button(cx, ids!(delete_alone)).set_text(cx, &alone); }
        }
    }

    /// Withdraw the question; true when one was asked.
    pub(super) fn cancel_delete_question(&mut self, cx: &mut Cx) -> bool {
        if self.s.delete_question.take().is_none() { return false; }
        self.sync_delete_question(cx);
        self.refresh_selection_panels(cx);
        true
    }

    pub(super) fn delete_question_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if self.s.delete_question.is_none() { return false; }
        for (button, answer) in [(ids!(delete_confirm), DeleteAnswer::All), (ids!(delete_alone), DeleteAnswer::Alone), (ids!(delete_cancel), DeleteAnswer::No)] {
            if self.ui.button(cx, button).clicked(actions) {
                self.command(cx, Command::AnswerDelete(answer));
                return true;
            }
        }
        false
    }

    pub(super) fn answer_delete(&mut self, cx: &mut Cx, answer: DeleteAnswer) {
        let Some(plan) = self.s.delete_question.take() else {
            self.status(cx, "Delete is not asking anything now. Nothing was deleted");
            return;
        };
        self.sync_delete_question(cx);
        let message = match answer {
            DeleteAnswer::No => {
                self.refresh_selection_panels(cx);
                self.status(cx, "Delete cancelled. Nothing was deleted");
                return;
            }
            DeleteAnswer::All => self.s.delete_planned(&plan),
            DeleteAnswer::Alone => self.s.delete_alone(&plan),
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::widget_tree_without_a_window;
    use solid_model::{CombineMode, ShapeKind};

    fn choose(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
        let button = app.ui.button(cx, path);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(cx, &actions);
    }

    fn escape(app: &mut App, cx: &mut Cx) {
        app.handle_event(cx, &Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
        }));
    }

    /// A block with a keyway cut by a tool and a Chamfer named on the tool's faces.
    fn keyway(app: &mut App) -> (u64, u64, u64) {
        let block = app.s.doc.add(ShapeKind::Box);
        let tool = app.s.doc.add(ShapeKind::Box);
        let cut = app.s.doc.combine(CombineMode::Cut, &[block, tool]).unwrap();
        let chamfer = app.s.doc.chamfer(cut, 0.5, vec![[1., 2., 3.]]).unwrap();
        let face = |item| solid_engine::SurfaceName { item, role: "side".into(), curve: None, parents: vec![] };
        app.s.doc.set_pick_names(chamfer, vec![Some(solid_engine::PickName::new(vec![face(tool), face(block)], "an edge".into()))]);
        (block, cut, chamfer)
    }

    #[test]
    fn delete_asks_in_a_bar_and_yes_removes_every_named_row_in_one_undo_step() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (block, cut, chamfer) = keyway(&mut app);
        let before = app.s.doc.items().to_vec();
        app.s.selection = vec![cut];
        app.command(&mut cx, Command::Delete);
        assert!(app.ui.view(&cx, ids!(delete_prompt)).visible());
        assert_eq!(app.ui.label(&cx, ids!(delete_question)).text(), "Delete Cut 1 and what is built on it: Chamfer 1? Box 2 goes with them");
        assert_eq!(app.ui.button(&cx, ids!(delete_confirm)).text(), "Delete 3");
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Nothing is deleted yet: answer Delete 3 or Cancel above");
        assert_eq!(app.s.doc.items(), before.as_slice());
        // The tree marks every row that would go.
        let marked: Vec<_> = app.s.tree_rows().into_iter().filter(|r| r.selected).map(|r| r.id).collect();
        assert_eq!(marked.len(), 3);
        // A way of looking leaves the question; yes takes all three rows in one step.
        app.command(&mut cx, Command::Fit);
        assert!(app.s.delete_question.is_some());
        choose(&mut app, &mut cx, ids!(delete_confirm));
        assert!(!app.ui.view(&cx, ids!(delete_prompt)).visible());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Deleted 3 rows: Cut 1, Box 2 and Chamfer 1");
        assert!(app.s.doc.item(chamfer).is_none());
        assert_eq!(app.s.selection, [block]);
        app.command(&mut cx, Command::Undo);
        assert_eq!(app.s.doc.items(), before.as_slice());
        app.command(&mut cx, Command::Redo);
        assert!(app.s.doc.item(cut).is_none() && app.s.doc.item(chamfer).is_none());
    }

    #[test]
    fn cancel_escape_or_another_command_while_asked_deletes_nothing() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (_, cut, _) = keyway(&mut app);
        let before = app.s.doc.items().to_vec();
        for answer in 0..3 {
            app.s.selection = vec![cut];
            app.command(&mut cx, Command::Delete);
            assert!(app.s.delete_question.is_some());
            match answer {
                0 => choose(&mut app, &mut cx, ids!(delete_cancel)),
                1 => escape(&mut app, &mut cx),
                _ => { app.command(&mut cx, Command::Add(ShapeKind::Sphere)); }
            }
            assert!(app.s.delete_question.is_none(), "answer {answer}");
            assert!(!app.ui.view(&cx, ids!(delete_prompt)).visible());
            if answer < 2 {
                assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Delete cancelled. Nothing was deleted");
                assert_eq!(app.s.doc.items(), before.as_slice());
            }
        }
        // The Sphere came; the keyway and its Chamfer stayed.
        assert_eq!(app.s.doc.items().len(), before.len() + 1);
        // A yes that arrives after the question was withdrawn deletes nothing.
        app.command(&mut cx, Command::AnswerDelete(DeleteAnswer::All));
        assert_eq!(app.s.doc.items().len(), before.len() + 1);
    }

    #[test]
    fn delete_only_the_selected_row_leaves_what_names_its_faces_to_fail() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (block, cut, chamfer) = keyway(&mut app);
        app.s.selection = vec![cut];
        app.command(&mut cx, Command::Delete);
        assert!(app.ui.widget(&cx, ids!(delete_alone)).visible());
        assert_eq!(app.ui.button(&cx, ids!(delete_alone)).text(), "Delete Cut 1 only");
        choose(&mut app, &mut cx, ids!(delete_alone));
        assert!(app.s.doc.item(cut).is_none());
        assert_eq!(app.s.doc.inputs_of(chamfer)[0].id, block, "the Chamfer stays, on the block");
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Removed Cut 1"));
    }

    #[test]
    fn delete_with_nothing_built_on_it_does_not_ask() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (_, cut, chamfer) = keyway(&mut app);
        app.s.selection = vec![chamfer];
        app.command(&mut cx, Command::Delete);
        assert!(app.s.delete_question.is_none());
        assert!(app.s.doc.item(chamfer).is_none());
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Removed Chamfer 1"));
        // Shift+Delete still removes the whole part without a question.
        app.s.selection = vec![cut];
        app.command(&mut cx, Command::DeletePart);
        assert!(app.s.delete_question.is_none() && app.s.doc.items().is_empty());
    }

    #[test]
    fn a_feature_in_a_rolled_back_part_asks_the_same_and_the_rollback_ends_with_its_row() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (_, cut, chamfer) = keyway(&mut app);
        app.s.selection = vec![chamfer];
        app.command(&mut cx, Command::RollBack);
        app.s.selection = vec![cut];
        app.command(&mut cx, Command::Delete);
        assert!(app.ui.label(&cx, ids!(delete_question)).text().contains(": Chamfer 1?"));
        choose(&mut app, &mut cx, ids!(delete_confirm));
        assert!(app.s.doc.item(chamfer).is_none());
        assert!(app.s.rollback.is_none_or(|id| app.s.doc.item(id).is_some()));
    }

include!(concat!(env!("I2_PROBES"),"/question2.rs"));
}
