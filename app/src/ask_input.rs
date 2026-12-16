//! N-422, N-423. A press that starts while an ask waits ends here.
//! Makepad has already counted the tap. Remember only which releases to
//! refuse, independently of whether the worker has answered since.
use super::*;

const WAIT: &str = "Solving sketch. Click not taken. Please click again.";
const CLICK: &str = "Your click while the sketch was solving was not taken.";
const KEYS: &str =
    "Your click while the sketch was solving was not taken, nor was what you typed after it.";

#[derive(Default)]
pub(super) struct Presses {
    refused: MouseButton,
    cancelled: MouseButton,
    refused_touches: Vec<u64>,
    // A gesture already in a field at Return keeps its drag selection.
    mouse_field: bool,
    touches: Vec<(u64, bool)>,
    pub(super) field_moved: bool,
    note: Option<&'static str>,
}

impl App {
    pub(super) fn waiting_for_ask(&self) -> bool {
        self.dimension_edit
            .as_ref()
            .is_some_and(|edit| edit.ask.is_some())
    }

    // Only a mouse press already given to the window owns mouse moves.
    // Touch moves are filtered separately by ID.
    fn pointer_down(&self) -> bool {
        !self.buttons_down.is_empty()
    }

    pub(super) fn field_down(&self) -> bool {
        self.presses.mouse_field || self.presses.touches.iter().any(|&(_, field)| field)
    }

    pub(super) fn press_note(&self) -> Option<&'static str> {
        self.presses
            .note
            .map(|note| if self.waiting_for_ask() { WAIT } else { note })
    }

    fn refuse_press(&mut self, cx: &mut Cx) {
        self.presses.note.get_or_insert(CLICK);
        self.show_status(cx, WAIT);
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
                self.refuse_press(cx);
                return Err(());
            }
            Event::MouseDown(e) => {
                self.presses.refused.remove(e.button);
                self.presses.cancelled.remove(e.button);
                if e.button.is_primary() {
                    self.presses.mouse_field = self.on_ask_field(cx, e.abs);
                }
            }
            Event::MouseMove(_)
                if !self.presses.refused.is_empty() && !self.pointer_down() =>
            {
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
                            self.refuse_press(cx);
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
            Event::KeyDown(_)
            | Event::TextInput(_)
            | Event::TextRangeReplace(_)
            | Event::ImeAction(_)
                if waiting && self.presses.note.is_some() =>
            {
                self.presses.note = Some(KEYS);
                return Err(());
            }
            Event::KeyUp(_) if waiting && self.presses.note.is_some() => return Err(()),
            _ => {}
        }
        // Only fresh physical input dismisses the note. A draw, a hover,
        // a release or the delivery of keys typed before the press cannot.
        if !waiting && self.presses.note.is_some() {
            let action = match filtered.as_ref().unwrap_or(event) {
                Event::TouchUpdate(t) => t.touches.iter().any(|p| p.state == TouchState::Start),
                Event::MouseUp(_) => false,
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
