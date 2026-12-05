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
        self.receipt_status(cx, &message);
        self.document_changed(cx);
    }
}

#[cfg(test)]
mod tests;
