//! N-422, N-423, N-434. New input during an ask solve ends here.
//! Makepad has already counted the tap. Remember only which releases to
//! refuse, independently of whether the worker has answered since.
use super::*;

// This describes the message only. The pending edit, never the message,
// decides whether to take an input.
#[derive(Clone, Copy, PartialEq)]
enum Refused {
    Click,
    Typing,
    Both,
}
use Refused::*;

impl Refused {
    fn message(self, waiting: bool) -> &'static str {
        match (self, waiting) {
            (Click, true) => "Solving sketch — click not taken, please click again.",
            (Typing, true) => "Solving sketch — typing not taken, please type again.",
            (Both, true) => "Solving sketch — click and typing not taken, please try again.",
            (Click, false) => "Your click while the sketch was solving was not taken.",
            (Typing, false) => "What you typed while the sketch was solving was not taken.",
            (Both, false) => "Your click and typing while the sketch was solving were not taken.",
        }
    }
}

fn modifier(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Control | KeyCode::Shift | KeyCode::Alt | KeyCode::Logo | KeyCode::Capslock
    )
}

#[derive(Default)]
pub(super) struct Presses {
    refused: MouseButton,
    cancelled: MouseButton,
    refused_touches: Vec<u64>,
    // A gesture already in a field at Return keeps its drag selection.
    mouse_field: bool,
    touches: Vec<(u64, bool)>,
    pub(super) field_moved: bool,
    note: Option<Refused>,
}

impl App {
    pub(super) fn waiting_for_ask(&self) -> bool {
        self.dimension_edit
            .as_ref()
            .is_some_and(|edit| edit.ask().is_some())
    }

    // Only a mouse press already given to the window owns mouse moves.
    // Touch moves are filtered separately by ID.
    fn pointer_down(&self) -> bool {
        !self.buttons_down.is_empty()
    }

    pub(super) fn field_down(&self) -> bool {
        self.presses.mouse_field || self.presses.touches.iter().any(|&(_, field)| field)
    }

    pub(super) fn wait_note(&self) -> Option<&'static str> {
        self.presses
            .note
            .map(|note| note.message(self.waiting_for_ask()))
    }

    fn refuse_input(&mut self, cx: &mut Cx, kind: Refused) {
        let note = match self.presses.note {
            Some(old) if old != kind => Both,
            _ => kind,
        };
        self.presses.note = Some(note);
        // A display reply can refresh the status before the sketch answers.
        // Keep the full waiting sentence as the receipt through that refresh.
        self.replace_receipt(cx, note.message(true).into());
    }

    // Only a mixed touch update needs a replacement event. Pass old
    // gestures on immediately, even when another finger starts beside them.
    pub(super) fn filter_ask_input(
        &mut self,
        cx: &mut Cx,
        event: &Event,
    ) -> Result<Option<Event>, ()> {
        let waiting = self.waiting_for_ask();
        let mut filtered = None;
        match event {
            Event::MouseDown(e) if waiting => {
                self.presses.cancelled.remove(e.button);
                self.presses.refused |= e.button;
                self.refuse_input(cx, Click);
                return Err(());
            }
            Event::MouseDown(e) => {
                self.presses.refused.remove(e.button);
                self.presses.cancelled.remove(e.button);
                if e.button.is_primary() {
                    self.presses.mouse_field = self.on_ask_field(cx, e.abs);
                }
            }
            Event::MouseMove(_) if !self.presses.refused.is_empty() && !self.pointer_down() => {
                return Err(())
            }
            Event::MouseMove(_) if waiting && self.presses.mouse_field => {
                self.presses.field_moved = true
            }
            Event::MouseUp(e)
                if (self.presses.refused | self.presses.cancelled).intersects(e.button) =>
            {
                self.presses.cancelled.remove(e.button);
                self.presses.refused.remove(e.button);
                return Err(());
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                self.presses.field_moved |= waiting && self.presses.mouse_field;
                self.presses.mouse_field = false;
            }
            Event::TouchUpdate(t) => {
                for (i, p) in t.touches.iter().enumerate() {
                    if p.state == TouchState::Start {
                        self.presses.refused_touches.retain(|&id| id != p.uid);
                        if waiting {
                            self.presses.refused_touches.push(p.uid);
                            self.refuse_input(cx, Click);
                        }
                    }
                    let end = matches!(p.state, TouchState::Stop | TouchState::Cancel);
                    if self.presses.refused_touches.contains(&p.uid) {
                        if end {
                            self.presses.refused_touches.retain(|&id| id != p.uid);
                        }
                        if t.touches.len() == 1 {
                            return Err(());
                        }
                        if filtered.is_none() {
                            let mut live = t.clone();
                            live.touches.truncate(i);
                            filtered = Some(Event::TouchUpdate(live));
                        }
                        continue;
                    }
                    if let Some(Event::TouchUpdate(live)) = &mut filtered {
                        live.touches.push(p.clone());
                    }
                    if p.state == TouchState::Start {
                        let field = self.on_ask_field(cx, p.abs);
                        self.presses.touches.push((p.uid, field));
                    } else if waiting
                        && p.state != TouchState::Stable
                        && self.presses.touches.contains(&(p.uid, true))
                    {
                        self.presses.field_moved = true;
                    }
                    if end {
                        self.presses.touches.retain(|&(id, _)| id != p.uid);
                    }
                }
                if matches!(&filtered,Some(Event::TouchUpdate(live)) if live.touches.is_empty()) {
                    return Err(());
                }
            }
            Event::WindowLostFocus(_) => {
                self.presses.mouse_field = false;
                self.presses.cancelled |= self.presses.refused;
                self.presses.refused = MouseButton::empty();
                self.presses.touches.clear();
                self.presses.refused_touches.clear();
            }
            Event::FingerCancel(e) => match e.device {
                DigitDevice::Touch { uid } => {
                    self.presses.touches.retain(|&(id, _)| id != uid);
                    self.presses.refused_touches.retain(|&id| id != uid);
                }
                DigitDevice::Mouse { button } => {
                    self.presses.mouse_field = false;
                    self.presses.refused.remove(button);
                }
                _ => {}
            },
            Event::KeyUp(_) if waiting => return Err(()),
            Event::KeyDown(key) if waiting && (key.is_repeat || modifier(key.key_code)) => {
                return Err(())
            }
            Event::KeyDown(_) if waiting => {
                self.refuse_input(cx, Typing);
                return Err(());
            }
            Event::TextInput(_)
            | Event::TextRangeReplace(_)
            | Event::ImeAction(_)
            | Event::TextCopy(_)
            | Event::TextCut(_)
            | Event::Clipboard(_)
            | Event::SelectionHandleDrag(_)
                if waiting =>
            {
                self.refuse_input(cx, Typing);
                cx.refuse_injected_input(Typing.message(true));
                return Err(());
            }
            Event::A11yAction(request) if waiting => {
                use a11y_tree::Actions as A;
                let kind = match request.action {
                    A::SCROLL | A::SCROLL_INTO_VIEW => return Ok(None),
                    A::SET_VALUE | A::REPLACE_TEXT | A::SET_TEXT_SELECTION => Typing,
                    _ => Click,
                };
                // Unhandled would let Makepad synthesize a click or focus.
                cx.a11y
                    .record_action(request.req, a11y_tree::ActionResult::Disabled);
                cx.refuse_injected_input(kind.message(true));
                self.refuse_input(cx, kind);
                return Err(());
            }
            Event::MacosMenuCommand(id) if waiting && *id != live_id!(quit) => {
                self.refuse_input(cx, Click);
                return Err(());
            }
            Event::LongPress(e) if self.presses.refused_touches.contains(&e.uid) => return Err(()),
            Event::LongPress(e)
                if waiting && !self.presses.touches.iter().any(|&(id, _)| id == e.uid) =>
            {
                self.refuse_input(cx, Click);
                return Err(());
            }
            Event::Pinch(_) | Event::Drag(_) | Event::Drop(_) if waiting => {
                self.refuse_input(cx, Click);
                cx.refuse_injected_input(Click.message(true));
                return Err(());
            }
            _ => {}
        }
        // Redraw, hover and a release leave the answer in place.
        if !waiting && self.presses.note.is_some() {
            let action = match filtered.as_ref().unwrap_or(event) {
                Event::TouchUpdate(t) => t.touches.iter().any(|p| p.state == TouchState::Start),
                Event::MouseUp(_) => false,
                Event::KeyDown(key) if modifier(key.key_code) => false,
                Event::TextCopy(_)
                | Event::TextCut(_)
                | Event::Clipboard(_)
                | Event::SelectionHandleDrag(_)
                | Event::Pinch(_)
                | Event::Drag(_)
                | Event::Drop(_) => true,
                Event::TextRangeReplace(_)
                | Event::ImeAction(_)
                | Event::WindowCloseRequested(_) => true,
                e => self.input_interaction(cx, e).is_some(),
            };
            if action {
                self.presses.note = None;
                self.show_edit_status(cx);
            }
        }
        Ok(filtered)
    }
}
