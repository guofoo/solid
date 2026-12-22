//! N-450. The origin of a worker edit follows the submitted field.
use super::*;

fn two_labels(m: &Made) -> Win {
    let mut w = distance(m);
    w.key(KeyCode::Escape, false);
    point(&mut w, ROUND);
    w.key(KeyCode::Escape, false);
    hit(&mut w, ids!(sketch_pick));
    assert_eq!(now(&w), [(4, 42.059482), (5, 2.)]);
    w.press_label(4, false);
    w.press_label(4, true);
    assert!(w.app.ask().is_some());
    w
}

#[test]
fn bn_seven_save() {
    let m = fixed(64);
    let mut red = vec![];
    for field in fields() {
        for route in [Save, Shortcut] {
            for second in [false, true] {
                catch(
                    format!("{field:?} {route:?} second={second}"),
                    &mut red,
                    || {
                        let mut faults = vec![];
                        let mut run = |during| {
                            let mut w = two_labels(&m);
                            // A harness draw has no host to publish the Size node.
                            let window = w
                                .app
                                .ui
                                .window(&w.cx, ids!(main_window))
                                .window_id()
                                .unwrap();
                            let input = w.app.ui.text_input(&w.cx, ids!(sketch_size));
                            let size = input.widget_uid();
                            let tree = &mut w.cx.a11y;
                            tree.set_consumers(a11y_tree::consumer::HOST);
                            tree.begin_frame();
                            let root = tree.begin_node(size.0, None);
                            tree.begin_window(window);
                            tree.end_window();
                            tree.end_node(
                                root,
                                a11y_tree::Node {
                                    actions: Act::SET_VALUE,
                                    ..Default::default()
                                },
                                input.area(),
                            );
                            tree.finish_frame(Area::Empty, |_| None, |_| None, |_| None, |_, _| {});
                            ask::ENDS.with(|e| e.borrow_mut().clear());
                            edit(&mut w, field, "44");
                            assert_eq!(w.value_text().as_deref(), Some("44"));
                            assert_eq!(w.size_text(), "44");
                            w.withhold = true;
                            follow(&mut w, route);
                            assert!(w.app.dimension_edit.is_some());
                            if during {
                                w.press_label(5, false);
                                w.press_label(5, true);
                                assert!(
                                    w.cx.a11y.node_window(NodeId::widget(size.0)).is_some(),
                                    "Size needs a live node"
                                );
                                w.event(Event::A11yAction(ActionRequest {
                                    req: 1,
                                    node: NodeId::widget(size.0),
                                    action: Act::SET_VALUE,
                                    arg: ActionArg::Text("16".into()),
                                }));
                                if second {
                                    follow(&mut w, Shortcut);
                                }
                                check(&mut faults, "wait", w.bar(), WAIT_BOTH.to_string());
                            }
                            release(&mut w);
                            let first = std::fs::read(&w.path).unwrap();
                            check(
                                &mut faults,
                                "first file",
                                saved(&w),
                                vec![(4, 44.), (5, 2.)],
                            );
                            check(&mut faults, "second ask", w.app.ask().is_some(), false);
                            let trial = finish(&mut w, false);
                            check(&mut faults, "first write kept", first == trial.1, true);
                            trial
                        };
                        let control = run(false);
                        let waited = run(true);
                        faults.extend(compare(
                            control,
                            waited,
                            Some(KEYS),
                            vec![(4, 44.), (5, 2.)],
                        ));
                        faults
                    },
                )
            }
        }
    }
    report("BN seven Save", 8, red);
}

#[test]
fn held_digit_across_answer() {
    for field in fields() {
        let mut w = distance(&fixed(64));
        send(&mut w, field, "12", true, false);
        let mut key = KeyEvent {
            key_code: KeyCode::Key5,
            ..Default::default()
        };
        let text = || {
            Event::TextInput(TextInputEvent {
                input: "5".into(),
                ..Default::default()
            })
        };
        w.event(Event::KeyDown(key.clone()));
        w.event(text());
        assert_eq!(w.bar(), WAIT_TYPE);
        release(&mut w);
        assert!(w.bar().starts_with(TYPING));
        key.is_repeat = true;
        for (before, after) in [("12", "5"), ("5", "55")] {
            w.event(Event::KeyDown(key.clone()));
            assert_eq!(w.bar(), refused("12", 64));
            assert_eq!(w.size_text(), before);
            w.event(text());
            assert_eq!(w.value_text().as_deref(), Some(after));
            assert_eq!(w.size_text(), after);
        }
        w.event(Event::KeyUp(key));
        assert_eq!(finish(&mut w, false).0.disk, [(4, 55.)]);
    }
}

use crate::tests::sources::senders::{Sender, SENDERS};

fn held_exit(w: &mut Win, sent: &str) {
    // An ordinary edit, followed by a queued double click and the
    // field exit behind it. Stop as soon as that exit starts its edit.
    w.key(KeyCode::Escape, false);
    hit(w, ids!(sketch_pick));
    w.press_label(4, false);
    edit(w, Typed::Value, "13");
    let key = w.value_key().unwrap();
    w.withhold = true;
    w.key(KeyCode::ReturnKey, false);
    assert!(w.app.dimension_edit.is_some() && !w.app.waiting_for_ask());
    hit(w, ids!(sketch_pick));
    w.press_label(4, false);
    w.press_label(4, true);
    assert!(w.app.hold_input(crate::deferred_input::After::Field(
        w.sketch,
        key,
        crate::fields::Field::Dimension(4),
        crate::fields::FieldExit::Return(sent.into())
    )));
    let (release, gate) = std::sync::mpsc::channel();
    w.app.dimension_gate = Some(gate);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while w.app.dimension_gate.is_some() && w.app.input_is_held() {
        assert!(
            std::time::Instant::now() < end,
            "ordinary edit before held exit"
        );
        if w.app.field_keys_waiting() { w.draw(); }
        w.event(Event::Signal);
        std::thread::yield_now();
    }
    release.send(()).unwrap();
    assert!(w.app.ask().is_some(), "no ask on replay: {:?}", observe(w));
}

fn start(m: &Made, route: Sender, sent: &str) -> Win {
    let mut w = distance(m);
    ask::ENDS.with(|e| e.borrow_mut().clear());
    if route == Sender::Held {
        held_exit(&mut w, sent);
    } else {
        edit(&mut w, Typed::Value, sent);
        assert_eq!(w.value_text().as_deref(), Some(sent));
        w.withhold = true;
        match route {
            Sender::Return => follow(&mut w, Return),
            Sender::Tab => follow(&mut w, Tab),
            Sender::Blur => hit(&mut w, ids!(view_fit)),
            Sender::Button => follow(&mut w, Save),
            Sender::Shortcut => follow(&mut w, Shortcut),
            Sender::Menu => {
                assert!(w.app.command(&mut w.cx, crate::Command::Save));
            }
            Sender::Close => {
                let window_id = w
                    .app
                    .ui
                    .window(&w.cx, ids!(main_window))
                    .window_id()
                    .unwrap();
                w.event(Event::WindowCloseRequested(WindowCloseRequestedEvent {
                    window_id,
                    accept_close: Default::default(),
                }));
                assert!(w.app.close_prompt.is_none());
            }
            Sender::Reply => assert_eq!(w.app.commit_reply_field(&mut w.cx), Some(false)),
            Sender::Held | Sender::Choice | Sender::PromptSave => unreachable!(),
        }
    }
    w.draw();
    assert_eq!(
        w.app
            .dimension_edit
            .as_ref()
            .and_then(|p| p.submitted.as_ref())
            .map(|s| s.2.as_str()),
        Some(sent),
        "{route:?} {:?}",
        observe(&w)
    );
    w
}

fn delivered(mut w: Win, route: Sender) -> Trial {
    release(&mut w);
    if route == Sender::Close && w.app.close_prompt.is_some() {
        let answer = observe(&w);
        let pos = carets(&w);
        hit(&mut w, ids!(close_cancel));
        w.save();
        return Trial(
            expected(answer, saved(&w)),
            std::fs::read(&w.path).unwrap(),
            vec![pos],
        );
    }
    finish(
        &mut w,
        matches!(route, Sender::Button | Sender::Shortcut | Sender::Menu),
    )
}

#[test]
fn exits_without_a_new_ask_edit() {
    let m = fixed(64);
    for field in fields() {
        for sent in ["12", "44"] {
            let mut w = distance(&m);
            edit(&mut w, field, sent);
            w.withhold = true;
            let key = w.value_key().unwrap();
            let ask = w.app.ask();
            // No choice control exists for a driving dimension.
            let dimension = w.app.s.shown_fields.iter().find(|f| f.0 == key).unwrap().1;
            assert!(w.app.ask_owns(dimension));
            assert!(crate::field_choices::Choices::for_field(
                &w.app.s.doc.item(w.sketch).unwrap().kind,
                dimension
            )
            .is_none());
            w.app
                .choose_field_value(&mut w.cx, w.sketch, key, "33".into());
            // Only the Save command is wired, not a raw macOS save ID.
            w.event(Event::MacosMenuCommand(live_id!(save)));
            assert!(w.app.dimension_edit.is_none());
            assert_eq!(w.app.ask(), ask);
            assert_eq!(w.value_text().as_deref(), Some(sent));
            assert!(!w.path.exists());

            // The Close request takes the text before it can show Save.
            assert!(!w.app.request_window_close(&mut w.cx));
            assert!(w.app.waiting_for_ask() && w.app.close_prompt.is_none());
            release(&mut w);
            assert!(w.app.ask().is_none());
            if w.app.close_prompt.is_some() {
                w.worker_seen = 0;
                w.withhold = true;
                hit(&mut w, ids!(close_save));
                assert!(w.app.dimension_edit.is_none() && w.worker_seen == 0);
                crate::tests::wait_for_file(&mut w.cx, &mut w.app);
                assert_eq!(saved(&w), kept(sent));
            } else {
                assert_eq!(sent, "12");
            }
        }
    }
}

fn sender_table(site: &str) {
    let m = fixed(64);
    let mut red = vec![];
    let mut made = 0;
    let routes = SENDERS.iter().find(|r| r.0 == site).unwrap().3;
    for &route in routes {
        match route {
            Sender::Choice | Sender::PromptSave => continue,
            Sender::Return
            | Sender::Tab
            | Sender::Blur
            | Sender::Close
            | Sender::Button
            | Sender::Shortcut
            | Sender::Menu
            | Sender::Held
            | Sender::Reply => {}
        }
        for sent in ["12", "44"] {
            let control = delivered(start(&m, route, sent), route);
            assert_eq!(control.0.disk, kept(sent));
            let inputs = Input::EVENTS
                .iter()
                .map(|&e| (e, format!("{e:?}")))
                .chain(ACCESS.iter().map(|&(a, n)| (Input::Access(a), n.into())));
            for (input, label) in inputs {
                for fit in [false, true] {
                    made += 1;
                    catch(
                        format!("{route:?} {sent} {label} fit={fit}"),
                        &mut red,
                        || {
                            let mut faults = vec![];
                            let mut w = start(&m, route, sent);
                            let ask = w.app.ask();
                            let mut during = observe(&w);
                            let selection = carets(&w);
                            let backlog = w.app.deferred_input.backlog();
                            let (wait, note) = match (input.typing(), fit) {
                                (false, _) => (WAIT, CLICK),
                                (true, false) => (WAIT_TYPE, TYPING),
                                (true, true) => (WAIT_BOTH, KEYS),
                            };
                            if fit {
                                press(&mut w, Fit);
                            }
                            input.send(&mut w);
                            during.bar = wait.into();
                            check(&mut faults, "during", observe(&w), during);
                            check(&mut faults, "selection", carets(&w), selection);
                            check(
                                &mut faults,
                                "queue",
                                w.app.deferred_input.backlog(),
                                backlog,
                            );
                            check(&mut faults, "ask", w.app.ask(), ask);
                            check(&mut faults, "protected", w.app.waiting_for_ask(), true);
                            // No later exit from this input may start another edit.
                            let (sender, gate) = std::sync::mpsc::channel();
                            sender.send(()).unwrap();
                            w.app.dimension_gate = Some(gate);
                            release(&mut w);
                            check(
                                &mut faults,
                                "second worker",
                                w.app.dimension_gate.take().is_none(),
                                false,
                            );
                            let trial = delivered(w, route);
                            let mut expected = control.clone();
                            expected.0.screen[0].bar =
                                format!("{note} {}", expected.0.screen[0].bar);
                            check(&mut faults, "file numbers", &trial.0.disk, &kept(sent));
                            check(&mut faults, "file bytes", trial.1 == expected.1, true);
                            check(&mut faults, "answer", trial.0, expected.0);
                            check(&mut faults, "carets", trial.2, expected.2);
                            faults
                        },
                    );
                }
            }
        }
    }
    report(site, made, red)
}

#[test]
fn field_exits() {
    sender_table("commands.rs")
}
#[test]
fn saves() {
    sender_table("save_hand.rs")
}
#[test]
fn held() {
    sender_table("deferred_input.rs")
}
#[test]
fn replies() {
    sender_table("replies.rs")
}
