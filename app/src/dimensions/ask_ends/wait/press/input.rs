//! N-434. Input from the send to the answer never starts a second edit.
use super::*;
use a11y_tree::{ActionArg, ActionRequest, Actions as Act, NodeId};

fn replace(w: &mut Win) {
    let input = w.app.ui.text_input(&w.cx, &[w.value_key().unwrap()]);
    w.event(Event::A11yAction(ActionRequest {
        req: 0,
        node: NodeId::widget(input.widget_uid().0),
        action: Act::REPLACE_TEXT,
        arg: ActionArg::Replace(0, 2, "34".into()),
    }));
}

#[test]
fn bn_six_without_a_solve() {
    let mut w = distance(&fixed(64));
    edit(&mut w, Typed::Value, "12");
    assert!(!w.app.input_is_held());
    replace(&mut w);
    eprintln!("REPLACED {:?}", observe(&w));
    w.type_text("5");
    assert!(!w.app.input_is_held());
    let a = finish(&mut w, false).0;
    eprintln!("NO SOLVE {a:?}");
    assert_eq!(a.screen[0].value.as_deref(), Some("345"));
    assert_eq!(a.screen[0].size, "345");
    assert_eq!(a.disk, [(4, 345.)]);
}

#[test]
fn bn_six_replacement() {
    let mut red = vec![];
    for click in [true, false] {
        catch(format!("click={click}"), &mut red, || {
            let run = |held| {
                let mut w = distance(&fixed(64));
                send(&mut w, Typed::Value, "12", held, false);
                if held {
                    if click {
                        press(&mut w, Fit);
                    }
                    replace(&mut w);
                    w.type_text("5");
                }
                finish(&mut w, false)
            };
            compare(
                run(false),
                run(true),
                Some(if click { KEYS } else { TYPING }),
                kept("12"),
            )
        });
    }
    report("BN mixed", 2, red)
}

#[test]
fn bn_six_later_wait() {
    let mut red = vec![];
    for field in [Typed::Value, Typed::Size] {
        for click in [true, false] {
            catch(format!("{field:?} click={click}"), &mut red, || {
                let mut second = false;
                let mut run = |held| {
                    let mut w = distance(&fixed(64));
                    send(&mut w, field, "12", held, false);
                    if held {
                        // BN 6. If Tab launches another solve, type the
                        // prefix while that worker is still blocked.
                        let (give, gate) = std::sync::mpsc::channel();
                        w.app.dimension_gate = Some(gate);
                        w.type_text("13");
                        follow(&mut w, Tab);
                        if click {
                            press(&mut w, Fit);
                        }
                        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
                        while w.app.dimension_gate.is_some() && w.app.waiting_for_ask() {
                            assert!(std::time::Instant::now() < end, "first sketch answer");
                            w.event(Event::Signal);
                            std::thread::yield_now();
                        }
                        second = w.app.dimension_gate.take().is_none();
                        if second {
                            assert!(w.app.waiting_for_ask());
                            w.type_text("1");
                            give.send(()).unwrap();
                        }
                    }
                    release(&mut w);
                    let answer = observe(&w);
                    let pos = carets(&w);
                    w.type_text("40");
                    let mut a = finish(&mut w, false);
                    a.0.screen.insert(0, answer);
                    a.2.insert(0, pos);
                    a
                };
                let mut f = compare(
                    run(false),
                    run(true),
                    Some(if click { KEYS } else { TYPING }),
                    vec![(4, 40.)],
                );
                check(&mut f, "second solve", second, false);
                f
            });
        }
    }
    report("BN later", 4, red)
}

use makepad_widgets::makepad_platform::{
    clipboard_read::ClipboardEvent,
    event::{
        DragEvent, DragResponse, DropEvent, ImeAction, ImeActionEvent, LongPressEvent, PinchEvent,
        PinchPhase, QuitReason, QuitRequestedEvent, ScrollEvent, ScrollPhase,
        SelectionHandleDragEvent, SelectionHandleKind, SelectionHandlePhase, TextRangeReplaceEvent,
    },
};

fn action(w: &Win, action: Act, arg: ActionArg) -> Event {
    let text = matches!(
        action,
        Act::SET_VALUE | Act::SET_TEXT_SELECTION | Act::REPLACE_TEXT
    );
    let uid = if text {
        w.app
            .ui
            .text_input(&w.cx, &[w.value_key().unwrap()])
            .widget_uid()
    } else {
        w.app.ui.widget(&w.cx, ids!(view_fit)).widget_uid()
    };
    Event::A11yAction(ActionRequest {
        req: 1,
        node: NodeId::widget(uid.0),
        action,
        arg,
    })
}

// Every non-scroll accessibility action, including the ones which would
// otherwise fall back to a synthetic click or focus in Makepad.
const ACCESS: &[(Act, &str)] = &[
    (Act::FOCUS, "focus"),
    (Act::PRESS, "press"),
    (Act::TOGGLE, "toggle"),
    (Act::EXPAND, "expand"),
    (Act::COLLAPSE, "collapse"),
    (Act::INCREMENT, "increment"),
    (Act::DECREMENT, "decrement"),
    (Act::SET_VALUE, "set value"),
    (Act::SELECT, "select"),
    (Act::ADD_SELECTION, "add selection"),
    (Act::REMOVE_SELECTION, "remove selection"),
    (Act::SHOW_MENU, "show menu"),
    (Act::DISMISS, "dismiss"),
    (Act::SET_TEXT_SELECTION, "text selection"),
    (Act::REPLACE_TEXT, "replace"),
    (Act::CUSTOM, "custom"),
];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Input {
    Mouse,
    Touch,
    LongPress,
    Pinch,
    Key,
    Tab,
    Save,
    Text,
    Paste,
    Composition,
    Range,
    Ime,
    Selection,
    Copy,
    Cut,
    Clipboard,
    Menu,
    Drag,
    Drop,
    Access(Act),
}
impl Input {
    pub(crate) const EVENTS: &[Input] = &[
        Self::Mouse,
        Self::Touch,
        Self::LongPress,
        Self::Pinch,
        Self::Key,
        Self::Tab,
        Self::Save,
        Self::Text,
        Self::Paste,
        Self::Composition,
        Self::Range,
        Self::Ime,
        Self::Selection,
        Self::Copy,
        Self::Cut,
        Self::Clipboard,
        Self::Menu,
        Self::Drag,
        Self::Drop,
    ];
    fn typing(self) -> bool {
        use Input::*;
        matches!(
            self,
            Key | Tab
                | Save
                | Text
                | Paste
                | Composition
                | Range
                | Ime
                | Selection
                | Copy
                | Cut
                | Clipboard
                | Access(Act::REPLACE_TEXT | Act::SET_VALUE | Act::SET_TEXT_SELECTION)
        )
    }
    pub(crate) fn send(self, w: &mut Win) {
        use Input::*;
        let window_id = w
            .app
            .ui
            .window(&w.cx, ids!(main_window))
            .window_id()
            .unwrap();
        let abs = bn_field(w, Typed::Value);
        let event = match self {
            Mouse => return press(w, Fit),
            Touch => return w.touch(abs, false),
            LongPress => Event::LongPress(LongPressEvent {
                window_id,
                abs,
                uid: 3,
                time: 100.,
            }),
            Pinch => Event::Pinch(PinchEvent {
                window_id,
                abs,
                scale: 1.,
                phase: PinchPhase::Begin,
                time: 100.,
                modifiers: Default::default(),
            }),
            Key => return w.key(KeyCode::Escape, false),
            Tab => return follow(w, Then::Tab),
            Save => return follow(w, Shortcut),
            Text | Paste | Composition => {
                if matches!(self, Composition) {
                    for input in ["4", "40"] {
                        w.event(Event::TextInput(TextInputEvent {
                            input: input.into(),
                            replace_last: true,
                            ..Default::default()
                        }));
                    }
                }
                Event::TextInput(TextInputEvent {
                    input: "40".into(),
                    was_paste: matches!(self, Paste),
                    ..Default::default()
                })
            }
            Range => Event::TextRangeReplace(TextRangeReplaceEvent {
                start: 0,
                end: 2,
                text: "40".into(),
                replaced_text: None,
                fallback_to_insert: false,
            }),
            Ime => Event::ImeAction(ImeActionEvent {
                action: ImeAction::Done,
            }),
            Selection => Event::SelectionHandleDrag(SelectionHandleDragEvent {
                handle: SelectionHandleKind::Start,
                phase: SelectionHandlePhase::Begin,
                abs,
                time: 100.,
            }),
            Copy => Event::TextCopy(Default::default()),
            Cut => Event::TextCut(Default::default()),
            Clipboard => Event::Clipboard(ClipboardEvent {
                request: 1,
                content: Default::default(),
            }),
            Menu => Event::MacosMenuCommand(live_id!(save)),
            Drag => Event::Drag(DragEvent {
                window_id,
                abs,
                modifiers: Default::default(),
                items: Default::default(),
                handled: Default::default(),
                response: std::sync::Arc::new(std::sync::Mutex::new(DragResponse::Copy)),
            }),
            Drop => Event::Drop(DropEvent {
                window_id,
                abs,
                modifiers: Default::default(),
                handled: Default::default(),
                items: Default::default(),
            }),
            Access(a) => action(
                w,
                a,
                match a {
                    Act::SET_VALUE => ActionArg::Text("34".into()),
                    Act::SET_TEXT_SELECTION => ActionArg::Range(0, 1),
                    Act::REPLACE_TEXT => ActionArg::Replace(0, 2, "34".into()),
                    _ => ActionArg::None,
                },
            ),
        };
        w.event(event)
    }
}

fn input_table(kinds: impl Iterator<Item = (Input, String)>, name: &str) {
    let mut red = vec![];
    let mut made = 0;
    let m = fixed(64);
    for (kind, label) in kinds {
        for &sender in Typed::ALL {
            for sent in ["12", "44"] {
                for click in [false, true] {
                    made += 1;
                    catch(
                        format!("{label} {sender:?} {sent} click={click}"),
                        &mut red,
                        || {
                            let mut faults = vec![];
                            let mut run = |held| {
                                let mut w = distance(&m);
                                send(&mut w, sender, sent, held, false);
                                if held {
                                    let mut before = observe(&w);
                                    let pos = carets(&w);
                                    if click {
                                        press(&mut w, Fit);
                                    }
                                    kind.send(&mut w);
                                    before.bar = if kind.typing() {
                                        if click {
                                            WAIT_BOTH
                                        } else {
                                            WAIT_TYPE
                                        }
                                    } else {
                                        WAIT
                                    }
                                    .into();
                                    check(&mut faults, "during", observe(&w), before);
                                    check(&mut faults, "selection", carets(&w), pos);
                                    check(
                                        &mut faults,
                                        "queued",
                                        w.app.deferred_input.queued_inputs(),
                                        0,
                                    );
                                    assert!(w.app.waiting_for_ask());
                                    release(&mut w);
                                    check(&mut faults, "wrote early", w.path.exists(), false);
                                }
                                finish(&mut w, false)
                            };
                            let note = if kind.typing() {
                                if click {
                                    KEYS
                                } else {
                                    TYPING
                                }
                            } else {
                                CLICK
                            };
                            let a = run(false);
                            let b = run(true);
                            faults.extend(compare(a, b, Some(note), kept(sent)));
                            faults
                        },
                    );
                }
            }
        }
    }
    report(name, made, red)
}
#[test]
fn window_events() {
    input_table(
        Input::EVENTS.iter().map(|&e| (e, format!("{e:?}"))),
        "events",
    )
}
#[test]
fn accessibility_actions() {
    input_table(
        ACCESS.iter().map(|&(a, n)| (Input::Access(a), n.into())),
        "accessibility",
    )
}

#[test]
fn held_return_repeats_and_release_are_quiet() {
    let mut w = distance(&fixed(64));
    edit(&mut w, Typed::Value, "12");
    w.withhold = true;
    let mut key = KeyEvent {
        key_code: KeyCode::ReturnKey,
        ..Default::default()
    };
    w.event(Event::KeyDown(key.clone()));
    assert!(w.app.waiting_for_ask());
    key.is_repeat = true;
    w.event(Event::KeyDown(key.clone()));
    assert_eq!(w.bar(), "Solving sketch");
    assert_eq!(
        w.app.deferred_input.queued_inputs(),
        0,
        "held Return repeated"
    );
    key.is_repeat = false;
    w.event(Event::KeyUp(key));
    assert_eq!(w.app.deferred_input.queued_inputs(), 0);
    release(&mut w);
    assert_eq!(w.bar(), refused("12", 64));
    assert_eq!(finish(&mut w, false).0.disk, kept("12"));
}

#[test]
fn live_and_quiet_inputs() {
    let m = fixed(64);
    let mut red = vec![];
    let rows = [
        "hover",
        "wheel",
        "scroll",
        "into view",
        "window",
        "draw",
        "shift",
        "control",
        "alt",
        "logo",
        "caps",
        "up",
    ];
    for kind in rows {
        catch(kind.into(), &mut red, || {
            let mut w = distance(&m);
            send(&mut w, Typed::Size, "12", true, false);
            let window_id = w
                .app
                .ui
                .window(&w.cx, ids!(main_window))
                .window_id()
                .unwrap();
            let abs = w
                .app
                .ui
                .widget(&w.cx, ids!(viewport))
                .area()
                .rect(&w.cx)
                .center();
            let camera = bn_camera(&w);
            let queued = w.app.deferred_input.queued_inputs();
            match kind {
                "hover" => bn_motion(&mut w, "move", abs, 100., false),
                "wheel" => w.event(Event::Scroll(ScrollEvent {
                    window_id,
                    abs,
                    time: 100.,
                    is_mouse: true,
                    phase: ScrollPhase::None,
                    scroll: dvec2(0., 120.),
                    handled_x: Default::default(),
                    handled_y: Default::default(),
                    modifiers: Default::default(),
                })),
                "scroll" | "into view" => {
                    let a = if kind == "scroll" {
                        Act::SCROLL
                    } else {
                        Act::SCROLL_INTO_VIEW
                    };
                    let e = action(&w, a, ActionArg::Scroll(0., 120.));
                    assert!(matches!(w.app.filter_ask_input(&mut w.cx, &e), Ok(None)));
                    assert!(!w.app.hold_window_event(&mut w.cx, &e));
                    w.event(e)
                }
                "window" => bn_motion(&mut w, "got", abs, 100., false),
                "draw" => w.draw(),
                "up" => w.event(Event::KeyUp(KeyEvent {
                    key_code: KeyCode::ReturnKey,
                    ..Default::default()
                })),
                _ => w.key(
                    match kind {
                        "shift" => KeyCode::Shift,
                        "alt" => KeyCode::Alt,
                        "control" => KeyCode::Control,
                        "logo" => KeyCode::Logo,
                        _ => KeyCode::Capslock,
                    },
                    false,
                ),
            }
            assert!(w.app.waiting_for_ask());
            if kind == "wheel" {
                assert_ne!(bn_camera(&w), camera);
            }
            assert_eq!(w.app.deferred_input.queued_inputs(), queued);
            assert_eq!(w.bar(), "Solving sketch");
            release(&mut w);
            assert_eq!(w.bar(), refused("12", 64));
            assert_eq!(finish(&mut w, false).0.disk, kept("12"));
            vec![]
        })
    }
    report("live", rows.len(), red);
}

#[test]
fn close_and_quit_wait_for_the_answer() {
    let m = fixed(64);
    for quit in [false, true] {
        for value in ["12", "44"] {
            let run = |held| {
                let mut w = distance(&m);
                let (give, gate) = std::sync::mpsc::channel();
                if held {
                    w.app.dimension_gate = Some(gate);
                }
                send(&mut w, Typed::Size, value, held, false);
                if quit {
                    w.event(Event::QuitRequested(QuitRequestedEvent::new(
                        QuitReason::App,
                    )));
                } else {
                    let window_id = w
                        .app
                        .ui
                        .window(&w.cx, ids!(main_window))
                        .window_id()
                        .unwrap();
                    let accept_close = std::rc::Rc::new(std::cell::Cell::new(true));
                    w.event(Event::WindowCloseRequested(WindowCloseRequestedEvent {
                        window_id,
                        accept_close: accept_close.clone(),
                    }));
                    assert!(!accept_close.get());
                }
                if held {
                    w.event(Event::Signal);
                    assert!(w.app.waiting_for_ask() && w.app.close_prompt.is_none());
                    assert!(w.app.deferred_input.close_pending());
                    assert_eq!(w.bar(), "Solving sketch");
                    give.send(()).unwrap();
                }
                release(&mut w);
                let prompt = w.app.close_prompt.is_some();
                if prompt {
                    hit(&mut w, ids!(close_cancel));
                }
                let trial = finish(&mut w, false);
                assert_eq!(trial.0.disk, kept(value));
                (prompt, trial.0, trial.1, trial.2)
            };
            assert_eq!(run(true), run(false), "quit={quit} sent={value}");
        }
    }
}

mod senders;
