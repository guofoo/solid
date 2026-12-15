use super::{App, Asked, Discard, Interaction};
use makepad_widgets::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ClosePrompt {
    Asking,
    Saving,
    /// The person answered; the window's own close request must now pass.
    Closing,
}

impl App {
    pub(super) fn request_window_close(&mut self, cx: &mut Cx) -> bool {
        if self.hold_input(crate::deferred_input::After::Close(Discard::Close)) { return false; }
        // A click on the caption disarms any unrelated discard confirmation.
        if self.s.begin_interaction(Interaction::Request(Discard::Close)) { self.sync_section(cx); }
        self.s.confirm_discard = None;
        if self.close_prompt == Some(ClosePrompt::Closing) { return true; }
        if let Some(file) = &self.s.file {
            // A close during a Save waits for the write and says so; asking again
            // ends at once and keeps the recovery copy (N-078).
            if file.operation == super::FileOperation::Save { return self.allow_close(cx, Discard::Close); }
            self.status(cx, file.operation.message());
            return false;
        }
        if self.close_prompt.is_some() || self.s.asked.is_some()
            || self.s.open_elsewhere.is_some() || !self.s.accepts_commands()
        {
            return false;
        }
        // N-360: a field's typed text refused while the sketch is checked stops the close: the
        // window stays, with no prompt, the text and its focus kept and the bar saying why. A
        // field in hand is asked whatever the platform says of the focus.
        if (cx.key_focus_takes_text() || self.field_in_hand(cx).is_some())
            && self.commit_fields(cx, None) == crate::commands::FieldCommit::Refused { return false; }
        if self.hold_input(crate::deferred_input::After::Close(Discard::Close)) { return false; }
        if !self.s.is_modified() {
            self.clean_close = true;
            return true;
        }
        self.clean_close = false;
        self.close_prompt = Some(ClosePrompt::Asking);
        self.ui.view(cx, ids!(close_prompt)).set_visible(cx, true);
        self.ui.button(cx, ids!(close_cancel)).set_key_focus(cx);
        false
    }

    pub(super) fn cancel_close_prompt(&mut self, cx: &mut Cx) {
        self.close_prompt = None;
        self.ui.view(cx, ids!(close_prompt)).set_visible(cx, false);
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
    }

    pub(super) fn close_prompt_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if self.close_prompt != Some(ClosePrompt::Asking) { return false; }
        if self.ui.button(cx, ids!(close_save)).clicked(actions) || self.ui.button(cx, ids!(save_doc)).clicked(actions) {
            self.cancel_close_prompt(cx);
            self.save(cx);
            if self.s.file.is_some() || matches!(self.s.asked, Some(Asked::Save)) {
                self.close_prompt = Some(ClosePrompt::Saving);
            }
        } else if self.ui.button(cx, ids!(close_discard)).clicked(actions) {
            self.cancel_close_prompt(cx);
            self.close_main_window(cx);
        } else if self.ui.button(cx, ids!(close_cancel)).clicked(actions) {
            self.cancel_close_prompt(cx);
            self.status(cx, "Close cancelled");
        }
        true
    }

    pub(super) fn finish_close_save(&mut self, cx: &mut Cx) {
        if self.close_prompt.take() == Some(ClosePrompt::Saving) && !self.s.is_modified() {
            self.close_main_window(cx);
        }
    }

    fn close_main_window(&mut self, cx: &mut Cx) {
        self.clean_close = true;
        self.close_prompt = Some(ClosePrompt::Closing);
        self.ui.window(cx, ids!(main_window)).close(cx);
    }
}
