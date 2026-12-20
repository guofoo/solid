//! N-633: the one way the window gives a text field the keys.
//!
//! While the window shows a field for typing and means the next keys for it, the field holds
//! them: the key focus is on it, it takes text, and a key does nothing but what the field does
//! with it. A field takes the focus only where it is drawn: the platform tells a field that it
//! has the focus (and so that it takes text) by its drawn area, and a field shown in the same
//! event that asks for its focus has no area yet (it was never drawn) or a stale one (it was
//! hidden since). So every place that gives a field the keys asks here (`give_field_keys`): a
//! field drawn where it stands takes them at once; any other takes them at the frame that draws
//! it, and until then the window holds the keys (`deferred_input::hold_for_field_keys`) and gives
//! them to the field after. A new field shown and focused in one step is right without its
//! author knowing why; `tests::sources` holds that no other place sets a text field's focus.
use crate::*;

/// Where the caret goes when the field takes the keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Caret {
    /// The whole text selected, for a value to be typed over.
    All,
    /// After the text, for a value being typed.
    End,
    /// Where the field had it.
    Keep,
}

/// A field waiting for the frame that draws it.
#[derive(Clone, Copy)]
pub(crate) struct FieldKeys {
    pub(crate) key: LiveId,
    caret: Caret,
    /// Whether the request is still meant when the frame comes (the ask's dimension still
    /// selected alone, for its Value).
    meant: fn(&App) -> bool,
    /// The focus is the person's (their press or Return moved it), not the window's own.
    user: bool,
    /// The second frame of a field whose focus followed it through a redraw untold
    /// (`land_field_keys`).
    again: bool,
}

fn always(_: &App) -> bool { true }

impl App {
    /// Gives the field `key` the keys: now if it is drawn where it stands, else at the frame that
    /// draws it, the keys held until then.
    pub(crate) fn give_field_keys(&mut self, cx: &mut Cx, key: LiveId, caret: Caret) {
        self.ask_field_keys(cx, FieldKeys { key, caret, meant: always, user: false, again: false });
    }

    /// As `give_field_keys`, where the person's own move gives the field the keys (a press
    /// elsewhere that means this field, a Return that goes on to it).
    pub(crate) fn give_field_keys_from_user(&mut self, cx: &mut Cx, key: LiveId, caret: Caret) {
        self.ask_field_keys(cx, FieldKeys { key, caret, meant: always, user: true, again: false });
    }

    /// As `give_field_keys`, always at the next frame, and only if `meant` still holds then (the
    /// dimension's Value: the click that placed its label takes the focus to the view after the
    /// window's handler, so the Value takes it after).
    pub(crate) fn give_field_keys_next_frame(&mut self, cx: &mut Cx, key: LiveId, caret: Caret, meant: fn(&App) -> bool) {
        self.wait_for_frame(cx, FieldKeys { key, caret, meant, user: true, again: false });
    }

    fn wait_for_frame(&mut self, cx: &mut Cx, waiting: FieldKeys) {
        self.field_keys = Some(waiting);
        self.ui.redraw(cx);
    }

    fn ask_field_keys(&mut self, cx: &mut Cx, request: FieldKeys) {
        if self.field_drawn(cx, request.key) {
            // A later request takes the place of one still waiting.
            self.field_keys = None;
            self.land_field_keys(cx, request);
        } else {
            self.wait_for_frame(cx, request);
        }
    }

    /// A field is drawn where it stands when its area is the one the last frame drew.
    fn field_drawn(&self, cx: &Cx, key: LiveId) -> bool {
        self.ui.text_input(cx, &[key]).area().is_valid(cx)
    }

    /// A field waits for its frame: for tests that draw only when the window needs a frame.
    #[cfg(test)]
    pub(crate) fn field_keys_waiting(&self) -> bool {
        self.field_keys.is_some()
    }

    /// The dimension's Value waits for its frame (`open_ask`): for the ask's tests.
    #[cfg(test)]
    pub(crate) fn value_awaited(&self) -> bool {
        self.field_keys.is_some_and(|f| f.key == live_id!(param0))
    }

    /// After each frame: a key focus on a widget the frame did not draw (a field hidden since)
    /// goes, so that the field is told of its focus again when it is shown and given the keys;
    /// then a field waiting for its frame takes the keys if it is drawn and still meant, and the
    /// keys held for it are given back.
    pub(crate) fn field_keys_frame(&mut self, cx: &mut Cx) {
        let focus = cx.key_focus();
        if !focus.is_empty() && cx.next_key_focus() == focus && !focus.is_valid(cx) {
            cx.set_key_focus(Area::Empty);
        }
        let Some(waiting) = self.field_keys.take() else { return };
        if (waiting.meant)(self) && self.field_drawn(cx, waiting.key) {
            self.land_field_keys(cx, waiting);
        }
        self.replay_deferred_input(cx);
    }

    fn land_field_keys(&mut self, cx: &mut Cx, waiting: FieldKeys) {
        let input = self.ui.text_input(cx, &[waiting.key]);
        let area = input.area();
        // A field hidden and shown again before a frame keeps a focus it was never told of: the
        // platform moves the focus with the field's redraw. It is let go and taken afresh at the
        // next frame, so that the field is told (it takes text, and its visit begins).
        if !waiting.again && cx.key_focus() == area && cx.next_key_focus() == area && !cx.key_focus_takes_text() {
            cx.set_key_focus(Area::Empty);
            self.wait_for_frame(cx, FieldKeys { again: true, ..waiting });
            return;
        }
        // The caret and the selection shown, also on a field that held the focus already.
        if waiting.user { input.take_key_focus_from_user(cx); } else { input.take_key_focus(cx); }
        if let Some(mut field) = input.borrow_mut() {
            match waiting.caret {
                Caret::All => field.select_all(cx),
                Caret::End => { field.move_cursor_text_end(cx, false); }
                Caret::Keep => {}
            }
        };
    }
}
