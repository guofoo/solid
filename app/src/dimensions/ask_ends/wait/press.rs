//! N-423. Each press is made at the same place and time in a settled
//! control that takes nothing and in the window waiting for an answer.
//! Keep the old settled actions too, with their original hand figures.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    Field(Typed, usize),
    Name,
    Row,
    Chip,
    List,
    Relation,
    Dimension,
    Fit,
    SaveButton,
    RollBack,
    Status,
    Blank,
    Point,
    Asking,
    Other,
    Curve,
    Menu,
}
use Place::*;

// Walk the live hierarchy, including PortalList's instantiated rows.
// The same Button class is used for controls with and without focus,
// tree names, and dynamically generated constraint rows.
fn places(w: &Win) -> Vec<Place> {
    let mut out = vec![];
    fn walk(w: &Win, key: LiveId, v: WidgetRef, out: &mut Vec<Place>) {
        if !v.visible() {
            return;
        }
        if v.borrow::<TextInput>().is_some() {
            if key == live_id!(name) {
                out.push(Name)
            } else {
                let field = if key == live_id!(sketch_size) {
                    Typed::Size
                } else {
                    assert_eq!(Some(key), w.value_key());
                    Typed::Value
                };
                out.extend((0..3).map(|pos| Field(field, pos)));
            }
        } else if v.borrow::<Button>().is_some() {
            if key == live_id!(name) {
                out.push(Row)
            }
            if key == live_id!(roll_back) {
                out.push(RollBack)
            }
            if key == live_id!(view_fit) {
                out.push(Fit)
            }
            if key == live_id!(save_doc) {
                out.push(SaveButton)
            }
            if v.text() == "Vertical: Line 1" {
                out.push(Relation)
            }
            if v.text().starts_with("Distance 1 =") {
                out.push(Dimension)
            }
        } else if v.borrow::<Label>().is_some() && key == live_id!(status) {
            out.push(Status)
        } else if v.borrow::<PortalList>().is_some() {
            out.extend([Chip, List, Menu])
        } else if v.borrow::<solid_viewport::SolidViewport>().is_some() {
            out.extend([Blank, Point, Asking, Other, Curve])
        }
        v.children(&mut |k, c| walk(w, k, c, out));
    }
    walk(
        w,
        live_id!(main_window),
        w.app.ui.widget(&w.cx, ids!(main_window)),
        &mut out,
    );
    assert_eq!(out.len(), 22, "{out:?}");
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Next {
    Stop,
    Digits,
    Replace,
    Erase,
    RightFive,
    Enter,
    Write,
}
use Next::*;
const NEXT: [Next; 7] = [Stop, Digits, Replace, Erase, RightFive, Enter, Write];

fn mouse(w: &mut Win, abs: DVec2, button: MouseButton) {
    mouse_at(w, abs, button, 100., false)
}

pub(super) fn mouse_at(w: &mut Win, abs: DVec2, button: MouseButton, time: f64, split: bool) {
    use makepad_widgets::makepad_platform::studio::{RemoteMouseDown, RemoteMouseUp, StudioToApp};
    let window_id = w
        .app
        .ui
        .window(&w.cx, ids!(main_window))
        .window_id()
        .unwrap();
    // As in Makepad's Button tests. The test Cx has an empty handler.
    // Let the platform count taps before giving the event to the window,
    // then retire its captures after the window has handled the release.
    w.cx.dispatch_studio_msg(
        StudioToApp::MouseDown(RemoteMouseDown {
            x: abs.x,
            y: abs.y,
            time,
            button_raw_bits: button.bits(),
            ..Default::default()
        }),
        window_id,
        DVec2::default(),
    );
    w.event(Event::MouseDown(MouseDownEvent {
        abs,
        button,
        window_id,
        modifiers: Default::default(),
        handled: Default::default(),
        time,
    }));
    if split {
        release(w);
    }
    w.event(Event::MouseUp(MouseUpEvent {
        abs,
        button,
        window_id,
        modifiers: Default::default(),
        time: time + 0.01,
    }));
    w.cx.dispatch_studio_msg(
        StudioToApp::MouseUp(RemoteMouseUp {
            x: abs.x,
            y: abs.y,
            time: time + 0.01,
            button_raw_bits: button.bits(),
            ..Default::default()
        }),
        window_id,
        DVec2::default(),
    );
}
fn press(w: &mut Win, place: Place) {
    let ui = &w.app.ui;
    let rect = |path: &[LiveId]| ui.widget(&w.cx, path).area().rect(&w.cx);
    let view = ui.solid_viewport(&w.cx, ids!(viewport));
    let projected = |p| {
        let [x, y] = view.project_sketch_point(p).unwrap();
        dvec2(x, y)
    };
    let at = match place {
        Field(which, pos) => {
            let key = if which == Typed::Size {
                live_id!(sketch_size)
            } else {
                w.value_key().unwrap()
            };
            let r = rect(&[key]);
            dvec2(r.pos.x + [6., 12., 24.][pos], r.center().y)
        }
        Name => ui.text_input(&w.cx, ids!(name)).area().rect(&w.cx).center(),
        Row => name_area(w).rect(&w.cx).center(),
        Chip | Menu => {
            let row = name_area(w).rect(&w.cx);
            dvec2(row.pos.x - 10., row.center().y)
        }
        List => ui
            .object_list(&w.cx, ids!(object_list))
            .portal_list(&w.cx, ids!(list))
            .area()
            .rect(&w.cx)
            .center(),
        Relation | Dimension => ui
            .widget(&w.cx, ids!(constraint_rows))
            .child(LiveId(if place == Relation { 1 } else { 4 }))
            .area()
            .rect(&w.cx)
            .center(),
        Fit => rect(ids!(view_fit)).center(),
        SaveButton => rect(ids!(save_doc)).center(),
        RollBack => rect(ids!(roll_back)).center(),
        Status => rect(ids!(status_bar)).center(),
        Blank => projected(BLANK),
        Point => projected([20., 20.]),
        Asking | Other => view
            .label_plate(if place == Asking { 4 } else { 3 })
            .unwrap()
            .center(),
        Curve => projected(ROUND),
    };
    assert!(
        at.x > 0. && at.y > 0. && at.x < 1400. && at.y < 900.,
        "{place:?} {at:?}"
    );
    if place == Menu {
        mouse(w, at, MouseButton::SECONDARY);
        if !w.withhold && !w.ignore_input {
            assert!(w.app.open_menu_target(&w.cx).is_some(), "menu did not open")
        }
        w.key(KeyCode::Escape, false);
    } else {
        mouse(w, at, MouseButton::PRIMARY)
    }
}

fn run(m: &Made, source: Typed, text: &str, place: Place, next: Next, order: Order) -> Trial {
    let mut w = distance(m);
    send(&mut w, source, text, order == Waiting, false);
    w.ignore_input = order == Ignored;
    press(&mut w, place);
    if order == Settled {
        release(&mut w)
    }
    match next {
        Stop => (),
        Digits => w.type_text("40"),
        Replace => {
            w.key(KeyCode::KeyA, true);
            w.type_text("40")
        }
        Erase => w.key(KeyCode::Backspace, false),
        RightFive => {
            w.key(KeyCode::ArrowRight, false);
            w.type_text("5")
        }
        Enter => follow(&mut w, Return),
        Write => follow(&mut w, Save),
    }
    release(&mut w);
    assert!(w.app.open_menu_target(&w.cx).is_none());
    finish(&mut w, order == Settled && next == Write)
}

fn another() -> Made {
    let mut m = fixed(64);
    let mut doc = Document::from_json(&m.json).unwrap();
    doc.sketch_constrain_dimension(m.sketch, Constraint::Diameter(2, 2.), None)
        .unwrap();
    m.json = doc.to_json();
    m
}

// Hand figures. With the foot fixed at (20,20), a distance shorter
// than 20 cannot be reached. Backspace outside a field can delete a
// picked dimension. After a successful send Size is for drawing.
fn disk(source: Typed, sent: &str, place: Place, next: Next) -> Vec<(u32, f64)> {
    let refused = sent == "12";
    let kept = if refused { 42.059482 } else { 44. };
    let mut distance = kept;
    match place {
        Field(Typed::Size, _) if !refused => (),
        Field(field, i) => {
            let selected = field == Typed::Size && source != Typed::Size;
            distance = match next {
                Replace => 40.,
                Digits if selected => 40.,
                Digits if refused => [4012., 1402., 1240.][i],
                Digits => [4044., 4404., 4440.][i],
                RightFive if selected => 125.,
                RightFive if refused => [152., 125., 125.][i],
                RightFive => [454., 445., 445.][i],
                _ => kept,
            }
        }
        Menu if refused => {
            distance = match next {
                Digits | Replace => 40.,
                RightFive => 125.,
                _ => kept,
            }
        }
        Other => return vec![(3, 2.), (5, kept)],
        Curve => {
            return vec![
                (4, kept),
                (
                    5,
                    match next {
                        Digits | Replace => 40.,
                        RightFive => 25.,
                        _ => 2.,
                    },
                ),
            ]
        }
        Fit | Row | Chip | List | Dimension | Menu | RollBack | Status | SaveButton
            if next == Erase =>
        {
            return vec![]
        }
        _ => (),
    }
    vec![(4, distance)]
}

fn table(group: usize) {
    let m = fixed(64);
    let other = another();
    let mut red = vec![];
    let mut made = 0;
    for (i, target) in places(&distance(&m)).into_iter().enumerate() {
        if i % 3 != group {
            continue;
        }
        for &source in Typed::ALL {
            for text in ["12", "44"] {
                for next in NEXT {
                    made += 1;
                    catch(
                        format!("{source:?} {text} {target:?} {next:?}"),
                        &mut red,
                        || {
                            let doc = if target == Other { &other } else { &m };
                            let mut f = vec![];
                            let a = run(doc, source, text, target, next, Settled).0;
                            check(
                                &mut f,
                                "settled disk",
                                &a.disk,
                                &disk(source, text, target, next),
                            );
                            if target == Relation && text == "12" && next == Stop {
                                check(
                                    &mut f,
                                    "relation",
                                    &a.screen[0].bar,
                                    &format!("{}. Vertical: Line 1", refused("12", 64)),
                                );
                            }
                            let mut want = kept(text);
                            if target == Other {
                                want = vec![(3, 2.), (5, want[0].1)];
                            }
                            let note = if target == Menu || !matches!(next, Stop | Write) {
                                KEYS
                            } else {
                                CLICK
                            };
                            f.extend(compare(
                                run(doc, source, text, target, next, Ignored),
                                run(doc, source, text, target, next, Waiting),
                                Some(note),
                                want,
                            ));
                            f
                        },
                    );
                }
            }
        }
    }
    report(&format!("press {group}"), made, red)
}
#[test]
fn first() {
    table(0)
}
#[test]
fn second() {
    table(1)
}
#[test]
fn third() {
    table(2)
}

fn bn_field(w: &Win, source: Typed) -> DVec2 {
    let key = if source == Typed::Size {
        live_id!(sketch_size)
    } else {
        w.value_key().unwrap()
    };
    w.app
        .ui
        .text_input(&w.cx, &[key])
        .area()
        .rect(&w.cx)
        .center()
}

fn bn_motion(w: &mut Win, kind: &str, p: DVec2, time: f64, pan: bool) {
    use makepad_widgets::makepad_platform::studio::{RemoteMouseDown, RemoteMouseUp, StudioToApp};
    let window_id = w
        .app
        .ui
        .window(&w.cx, ids!(main_window))
        .window_id()
        .unwrap();
    let button = MouseButton::PRIMARY;
    let modifiers = KeyModifiers {
        shift: pan,
        ..Default::default()
    };
    match kind {
        "down" => {
            w.cx.dispatch_studio_msg(
                StudioToApp::MouseDown(RemoteMouseDown {
                    x: p.x,
                    y: p.y,
                    time,
                    button_raw_bits: button.bits(),
                    ..Default::default()
                }),
                window_id,
                DVec2::default(),
            );
            w.event(Event::MouseDown(MouseDownEvent {
                abs: p,
                button,
                window_id,
                modifiers,
                handled: Default::default(),
                time,
            }));
        }
        "move" => w.event(Event::MouseMove(MouseMoveEvent {
            abs: p,
            window_id,
            modifiers,
            handled: Default::default(),
            time,
            lock_delta: Default::default(),
        })),
        "lost" => w.event(Event::WindowLostFocus(window_id)),
        "got" => w.event(Event::WindowGotFocus(window_id)),
        "up" => {
            w.event(Event::MouseUp(MouseUpEvent {
                abs: p,
                button,
                window_id,
                modifiers,
                time,
            }));
            w.cx.dispatch_studio_msg(
                StudioToApp::MouseUp(RemoteMouseUp {
                    x: p.x,
                    y: p.y,
                    time,
                    button_raw_bits: button.bits(),
                    ..Default::default()
                }),
                window_id,
                DVec2::default(),
            );
        }
        _ => unreachable!(),
    }
}
fn bn_camera(w: &Win) -> Vec<Option<[f64; 2]>> {
    let view = w.app.ui.solid_viewport(&w.cx, ids!(viewport));
    [[0., 0.], [10., 0.], [0., 10.]]
        .into_iter()
        .map(|p| view.project_sketch_point(p))
        .collect()
}
// N-423 control. Deliver to Makepad only, i.e. return immediately
// at the window boundary, with no app events, widgets or queue entries.
fn platform_only(w: &mut Win, abs: DVec2, time: f64) {
    use makepad_widgets::makepad_platform::studio::{RemoteMouseDown, RemoteMouseUp, StudioToApp};
    let window = w
        .app
        .ui
        .window(&w.cx, ids!(main_window))
        .window_id()
        .unwrap();
    let button_raw_bits = MouseButton::PRIMARY.bits();
    w.cx.dispatch_studio_msg(
        StudioToApp::MouseDown(RemoteMouseDown {
            x: abs.x,
            y: abs.y,
            time,
            button_raw_bits,
            ..Default::default()
        }),
        window,
        DVec2::default(),
    );
    w.draw();
    w.cx.dispatch_studio_msg(
        StudioToApp::MouseUp(RemoteMouseUp {
            x: abs.x,
            y: abs.y,
            time: time + 0.01,
            button_raw_bits,
            ..Default::default()
        }),
        window,
        DVec2::default(),
    );
    w.draw();
}

#[test]
fn bn_five_before() {
    let m = fixed(64);
    let mut red = vec![];
    for source in [Typed::Size, Typed::Value] {
        for pos in [5., 14.] {
            for early in [true, false] {
                catch(format!("{source:?} {pos} early={early}"), &mut red, || {
                    let run = |held| {
                        let mut w = distance(&m);
                        edit(&mut w, source, "12");
                        let begin = bn_field(&w, source);
                        let key = if source == Typed::Size {
                            live_id!(sketch_size)
                        } else {
                            w.value_key().unwrap()
                        };
                        let rect = w.app.ui.text_input(&w.cx, &[key]).area().rect(&w.cx);
                        let dest = dvec2(rect.pos.x + pos, begin.y);
                        bn_motion(&mut w, "down", begin, 98., false);
                        assert_eq!(w.value_text().as_deref(), Some("12"));
                        assert_eq!(w.size_text(), "12");
                        w.withhold = held;
                        ask::ENDS.with(|e| e.borrow_mut().clear());
                        w.key(KeyCode::ReturnKey, false);
                        bn_motion(&mut w, "move", dest, 100., false);
                        bn_motion(&mut w, "up", dest, 100.02, false);
                        let drag = carets(&w);
                        if !early {
                            release(&mut w);
                        }
                        if !early || held {
                            w.type_text("40");
                        }
                        let mut trial = finish(&mut w, false);
                        trial.2.insert(0, drag);
                        trial
                    };
                    let disk = if early {
                        kept("12")
                    } else {
                        vec![(4, if pos == 5. { 4012. } else { 402. })]
                    };
                    compare(run(false), run(true), early.then_some(TYPING), disk)
                });
            }
        }
    }
    report("pre-send drag", 8, red);
}

#[test]
fn bn_five_wheel() {
    use makepad_widgets::makepad_platform::event::{ScrollEvent, ScrollPhase};
    let m = fixed(64);
    let mut red = vec![];
    for dx in [0., 60., 141., 282.] {
        catch(format!("{dx}"), &mut red, || {
            let mut trials = vec![];
            let mut faults = vec![];
            for held in [false, true] {
                let mut w = distance(&m);
                w.canvas();
                w.key(KeyCode::KeyQ, false);
                assert!(w.app.s.editor.as_ref().unwrap().drawing.tool == SketchTool::Pick);
                let label = bn_field(&w, Typed::Value);
                assert!(label.x > 0.);
                send(&mut w, Typed::Value, "12", held, false);
                let window_id = w
                    .app
                    .ui
                    .window(&w.cx, ids!(main_window))
                    .window_id()
                    .unwrap();
                let [x, y] = w
                    .app
                    .ui
                    .solid_viewport(&w.cx, ids!(viewport))
                    .project_sketch_point([-20., -26.])
                    .unwrap();
                let p = dvec2(x, y);
                let q = dvec2(x + dx, y);
                if held {
                    bn_motion(&mut w, "down", p, 100., false);
                    bn_motion(&mut w, "move", q, 100.05, false);
                } else {
                    platform_only(&mut w, p, 100.);
                }
                w.event(Event::Scroll(ScrollEvent {
                    window_id,
                    scroll: dvec2(0., 120.),
                    abs: q,
                    modifiers: Default::default(),
                    handled_x: Default::default(),
                    handled_y: Default::default(),
                    is_mouse: true,
                    time: 100.1,
                    phase: ScrollPhase::None,
                }));
                if held {
                    bn_motion(&mut w, "move", p + dvec2(34., 35.), 100.15, false);
                    bn_motion(&mut w, "up", p + dvec2(44., 46.), 100.20, false);
                }
                assert_eq!(w.app.dimension_edit.is_some(), held);
                release(&mut w);
                let camera = bn_camera(&w);
                let mut first = (observe(&w), carets(&w));
                // Wheel wording is shared with main. Keep the full answer
                // check where the wheel precedes the worker reply.
                if held {
                    check(
                        &mut faults,
                        "answer",
                        &first.0.bar,
                        &format!("{CLICK} {}", refused("12", 64)),
                    );
                }
                first.0.bar.clear();
                let q = bn_field(&w, Typed::Size);
                mouse_at(&mut w, q, MouseButton::PRIMARY, 104., false);
                let Trial(a, b, c) = finish(&mut w, false);
                eprintln!(
                    "BN-WHEEL {dx} {held} {first:?} {camera:?} {:?} {c:?}",
                    a.disk
                );
                assert_eq!(a.disk, kept("12"));
                trials.push((first, camera, b, c));
            }
            check(&mut faults, "saved bytes", trials[0].2 == trials[1].2, true);
            check(&mut faults, "camera", &trials[0].1, &trials[1].1);
            check(&mut faults, "reading", &trials[0].0, &trials[1].0);
            check(&mut faults, "carets", &trials[0].3, &trials[1].3);
            faults
        });
    }
    report("wheel", 4, red);
}

#[test]
fn retry_at_the_same_place() {
    let m = fixed(64);
    let mut red = vec![];
    for field in [Typed::Size, Typed::Value] {
        for (time, count) in [(100.1, 1), (102., 1), (100.1, 2)] {
            catch(
                format!("{field:?} time={time} prior={count}"),
                &mut red,
                || {
                    let run = |held| {
                        let mut w = distance(&m);
                        send(&mut w, field, "12", held, false);
                        let at = bn_field(&w, field);
                        for i in 0..count {
                            let t = 100. + i as f64 * 0.04;
                            if held {
                                mouse_at(&mut w, at, MouseButton::PRIMARY, t, false);
                            } else {
                                platform_only(&mut w, at, t);
                            }
                        }
                        release(&mut w);
                        let before = observe(&w);
                        let pos = carets(&w);
                        mouse_at(&mut w, at, MouseButton::PRIMARY, time, false);
                        let retry = carets(&w);
                        let selected = if field == Typed::Size {
                            retry.size
                        } else {
                            retry.value.unwrap()
                        };
                        assert_eq!(selected, if time == 102. { (2, 2) } else { (0, 2) });
                        assert_eq!(w.bar(), refused("12", 64));
                        w.type_text("40");
                        let mut trial = finish(&mut w, false);
                        trial.0.screen.insert(0, before);
                        trial.2.splice(0..0, [pos, retry]);
                        trial
                    };
                    compare(
                        run(false),
                        run(true),
                        Some(CLICK),
                        vec![(4, if time == 102. { 1240. } else { 40. })],
                    )
                },
            );
        }
    }
    report("retry", 6, red)
}

// BN 5. The click before Return and every later tap have identical
// timestamps in both orders. A split delivers the answer before mouse-up.
fn across_return(split: bool) {
    let m = fixed(64);
    let mut red = vec![];
    let mut made = 0;
    for field in [Typed::Size, Typed::Value] {
        for delay in [0.1, 2.] {
            for count in 1..=if split { 1 } else { 3 } {
                made += 1;
                catch(
                    format!("{field:?} delay={delay} count={count}"),
                    &mut red,
                    || {
                        let run = |held| {
                            let mut w = distance(&m);
                            let p = bn_field(&w, field);
                            mouse_at(&mut w, p, MouseButton::PRIMARY, 100., false);
                            w.key(KeyCode::KeyA, true);
                            w.type_text("12");
                            assert_eq!(
                                (w.size_text(), w.value_text()),
                                ("12".into(), Some("12".into()))
                            );
                            ask::ENDS.with(|e| e.borrow_mut().clear());
                            w.withhold = held;
                            w.key(KeyCode::ReturnKey, false);
                            assert_eq!(w.app.dimension_edit.is_some(), held);
                            for i in 0..count {
                                let t = 100. + delay + 0.09 * i as f64;
                                if held {
                                    mouse_at(&mut w, p, MouseButton::PRIMARY, t, split);
                                } else {
                                    platform_only(&mut w, p, t);
                                }
                            }
                            let before = if split {
                                Some((observe(&w), carets(&w)))
                            } else {
                                None
                            };
                            if held || split {
                                w.type_text("40");
                            }
                            let mut trial = finish(&mut w, false);
                            if let Some((screen, pos)) = before {
                                trial.0.screen.insert(0, screen);
                                trial.2.insert(0, pos);
                            }
                            trial
                        };
                        compare(
                            run(false),
                            run(true),
                            Some(if split { CLICK } else { KEYS }),
                            if split { vec![(4, 40.)] } else { kept("12") },
                        )
                    },
                );
            }
        }
    }
    report("across Return", made, red)
}
#[test]
fn same_place_across_return() {
    across_return(true)
}
#[test]
fn bn_five_quick() {
    across_return(false)
}

#[test]
fn move_to_save_after_the_circles_release() {
    let m = fixed(64);
    let mut red = vec![];
    for &source in Typed::ALL {
        for tab in [false, true] {
            catch(format!("{source:?} tab={tab}"), &mut red, || {
                let run = |order| {
                    let mut w = distance(&m);
                    send(&mut w, source, "12", order == Waiting, tab);
                    w.ignore_input = order == Ignored;
                    press(&mut w, Field(Typed::Size, 2));
                    w.key(KeyCode::KeyA, true);
                    w.type_text("40");
                    press(&mut w, Curve);
                    let abs = w
                        .app
                        .ui
                        .widget(&w.cx, ids!(save_doc))
                        .area()
                        .rect(&w.cx)
                        .center();
                    bn_motion(&mut w, "move", abs, 101., false);
                    mouse_at(&mut w, abs, MouseButton::PRIMARY, 102., false);
                    finish(&mut w, order == Settled)
                };
                assert_eq!(run(Settled).0.disk, [(4, 40.), (5, 2.)]);
                compare(run(Ignored), run(Waiting), Some(KEYS), kept("12"))
            });
        }
    }
    report("circle then Save", 6, red)
}

#[test]
fn correction_before_the_first_press() {
    let m = fixed(64);
    let mut red = vec![];
    for &source in Typed::ALL {
        for during in [true, false] {
            catch(
                format!("{source:?} click_during={during}"),
                &mut red,
                || {
                    let run = |held| {
                        let mut w = distance(&m);
                        send(&mut w, source, "12", held, false);
                        if held {
                            w.type_text("40");
                        }
                        if during {
                            w.ignore_input = !held;
                            press(&mut w, Curve);
                            w.ignore_input = false;
                        }
                        release(&mut w);
                        let first = observe(&w);
                        let pos = carets(&w);
                        point(&mut w, ROUND);
                        let mut trial = finish(&mut w, false);
                        trial.0.screen.insert(0, first);
                        trial.2.insert(0, pos);
                        trial
                    };
                    compare(
                        run(false),
                        run(true),
                        Some(if during { KEYS } else { TYPING }),
                        vec![(4, 42.059482), (5, 2.)],
                    )
                },
            );
        }
    }
    report("correction before press", 6, red)
}

// The independent display answer can arrive before either the sketch
// answer or mouse-up. A refused down must not hold it for release.
#[test]
fn a_refused_press_does_not_delay_a_display_reply() {
    use crate::answer_gate::Answer::Display;
    let mut m = fixed(64);
    let mut doc = Document::from_json(&m.json).unwrap();
    let body = doc.add(solid_model::ShapeKind::Box);
    m.json = doc.to_json();
    m.part = true;
    let run = |held| {
        let mut w = distance(&m);
        w.app.s.gate_hold_all();
        w.app.rebuild_part(&mut w.cx, body);
        send(&mut w, Typed::Size, "12", held, false);
        let p = bn_field(&w, Typed::Size);
        w.ignore_input = !held;
        bn_motion(&mut w, "down", p, 100., false);
        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while w.app.s.gate_has_all(Display) == Some(false) {
            crate::tests::worker_notice::wait(end, format_args!("the box display answer"));
        }
        assert_eq!(w.app.s.gate_has_all(Display), Some(true));
        assert!(!w.app.s.bodies[&body].current);
        w.app.s.gate_release(Display);
        if held {
            w.app.hold_reply_signal(&mut w.cx);
            assert!(w.app.waiting_for_ask());
        } else {
            w.app.service_model_replies(&mut w.cx);
        }
        assert!(
            w.app.s.bodies[&body].current,
            "display still waiting for up"
        );
        bn_motion(&mut w, "up", p, 100.1, false);
        finish(&mut w, false)
    };
    let faults = compare(run(false), run(true), Some(CLICK), kept("12"));
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn refused_release_does_not_reach_the_window() {
    let mut w = distance(&fixed(64));
    send(&mut w, Typed::Size, "12", true, false);
    let button = w
        .app
        .ui
        .widget(&w.cx, ids!(view_fit))
        .area()
        .rect(&w.cx)
        .center();
    let before = w.app.window_releases;
    bn_motion(&mut w, "down", button, 100., false);
    release(&mut w);
    let answer = (observe(&w), carets(&w));
    bn_motion(&mut w, "move", button, 100.1, false);
    bn_motion(&mut w, "up", button, 100.2, false);
    assert_eq!(w.app.window_releases, before, "refused mouse-up dispatched");
    assert_eq!((observe(&w), carets(&w)), answer);
    mouse_at(&mut w, button, MouseButton::PRIMARY, 102., false);
    assert_eq!(w.app.window_releases, before + 1);
    assert!(w.bar().contains("Fit to view"), "{}", w.bar());
    assert_eq!(finish(&mut w, false).0.disk, kept("12"));
}

#[test]
fn bn_five_cpu() {
    let m = fixed(200);
    let mut red = vec![];
    for value in ["12", "44"] {
        for keys in [false, true] {
            catch(format!("{value} keys={keys}"), &mut red, || {
                let mut w = distance(&m);
                send(&mut w, Typed::Size, value, true, false);
                assert_eq!(w.bar(), "Solving sketch");
                press(&mut w, Field(Typed::Size, 2));
                let mut f = vec![];
                check(&mut f, "wait", w.bar(), WAIT);
                if keys {
                    w.type_text("40");
                }
                assert!(w.app.dimension_edit.is_some());
                check(
                    &mut f,
                    "still waiting",
                    w.bar(),
                    if keys { WAIT_BOTH } else { WAIT },
                );
                release(&mut w);
                let answer = if value == "12" {
                    refused("12", 200)
                } else {
                    "Distance 1 = 44 mm. Sketch 1 has 597 degrees of freedom left. Circle 1 can still change radius".into()
                };
                let note = if keys { KEYS } else { CLICK };
                check(&mut f, "answer", w.bar(), format!("{note} {answer}"));
                w.draw();
                check(&mut f, "draw", w.bar(), format!("{note} {answer}"));
                w.key(KeyCode::ArrowRight, false);
                check(&mut f, "next key", w.bar(), answer);
                check(&mut f, "disk", finish(&mut w, false).0.disk, kept(value));
                f
            });
        }
    }
    report("note", 4, red)
}

// The fifth row moves either because the list scrolls or because a
// pattern above the row gets its checking notice when the edit lands.
#[test]
fn bn_five_tree() {
    use makepad_widgets::makepad_platform::event::{ScrollEvent, ScrollPhase};
    use solid_engine::Plane;
    use solid_model::{Axis, PatternKind};
    let mut red = vec![];
    for scroll in [true, false] {
        catch(format!("scroll={scroll}"), &mut red, || {
            let mut doc = Document::new();
            let sketch = doc.add_sketch(Plane::Xy);
            doc.sketch_add(
                sketch,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 7.,
                },
            )
            .unwrap();
            doc.sketch_constrain_dimension(sketch, Constraint::Diameter(1, 14.), None)
                .unwrap();
            for i in 0..63 {
                let x = 20. + i as f64;
                doc.sketch_add_curve(
                    sketch,
                    solid_model::LooseCurve::Line {
                        a: solid_model::SketchPoint::At([x, 1.]),
                        b: solid_model::SketchPoint::At([x, 2.]),
                    },
                )
                .unwrap();
            }
            if !scroll {
                let seed = doc.extrude(sketch, 5.).unwrap();
                doc.pattern(
                    seed,
                    PatternKind::Linear {
                        axis: Axis::Y,
                        spacing: 50.,
                        count: 2,
                    },
                )
                .unwrap();
            }
            let ids: Vec<_> = (2..=35).map(|_| doc.add_sketch(Plane::Xy)).collect();
            let target = ids[3];
            let m = Made {
                json: doc.to_json(),
                sketch,
                ids: Default::default(),
                part: !scroll,
            };
            let run = |held| {
                let mut w = window(&m);
                w.press_label(1, false);
                w.press_label(1, true);
                assert_eq!(w.value_text().as_deref(), Some("14"));
                if !scroll {
                    w.app.s.gate_hold_all();
                }
                let location = |w: &Win| {
                    let tree = w.app.ui.object_list(&w.cx, ids!(object_list));
                    let i = (0..20)
                        .find(|&i| tree.target(i) == Some((target, false)))
                        .unwrap();
                    let button = tree
                        .portal_list(&w.cx, ids!(list))
                        .get_item(i)
                        .unwrap()
                        .1
                        .button(&w.cx, ids!(name));
                    assert_eq!(button.text(), "Sketch 5");
                    button.area().rect(&w.cx).center()
                };
                let at = location(&w);
                send(&mut w, Typed::Value, "32", held, false);
                if held {
                    assert_eq!(location(&w), at);
                    mouse(&mut w, at, MouseButton::PRIMARY);
                } else {
                    platform_only(&mut w, at, 100.);
                }
                if scroll {
                    let window_id = w
                        .app
                        .ui
                        .window(&w.cx, ids!(main_window))
                        .window_id()
                        .unwrap();
                    w.event(Event::Scroll(ScrollEvent {
                        window_id,
                        scroll: dvec2(0., 151.),
                        abs: at,
                        modifiers: Default::default(),
                        handled_x: Default::default(),
                        handled_y: Default::default(),
                        is_mouse: true,
                        time: 100.1,
                        phase: ScrollPhase::None,
                    }));
                }
                if held {
                    press(&mut w, Name);
                    w.key(KeyCode::KeyA, true);
                    w.event(Event::TextInput(TextInputEvent {
                        input: "Wanted5".into(),
                        ..Default::default()
                    }));
                }
                release(&mut w);
                if !scroll {
                    assert!(
                        location(&w).y > at.y,
                        "checking notice did not move Sketch 5"
                    );
                    for answer in crate::answer_gate::ANSWERS {
                        w.app.s.gate_release(answer);
                    }
                    crate::refresh::tests::round(&mut w.app, &mut w.cx);
                    w.draw();
                } else {
                    let list = w
                        .app
                        .ui
                        .object_list(&w.cx, ids!(object_list))
                        .portal_list(&w.cx, ids!(list));
                    assert!(list.first_id() > 0, "wheel did not scroll");
                }
                let trial = finish(&mut w, false);
                let file = Document::from_json(std::str::from_utf8(&trial.1).unwrap()).unwrap();
                for (i, id) in ids.iter().enumerate() {
                    assert_eq!(file.item(*id).unwrap().name, format!("Sketch {}", i + 2));
                }
                trial
            };
            compare(run(false), run(true), Some(KEYS), vec![(1, 32.)])
        });
    }
    report("tree movement", 2, red)
}

#[test]
fn bn_five_no_frame() {
    let mut w = distance(&fixed(64));
    send(&mut w, Typed::Size, "12", true, false);
    press(&mut w, Field(Typed::Size, 2));
    w.framed = false;
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while w.app.dimension_edit.is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "awaiting worker reply"
        );
        w.event(Event::Signal);
        std::thread::yield_now();
    }
    w.type_text("40");
    assert_eq!(w.size_text(), "40", "a refused press should need no frame");
    w.framed = true;
    assert_eq!(finish(&mut w, false).0.disk, [(4, 40.)]);
}

#[test]
fn bn_five_motion() {
    let m = fixed(64);
    let mut red = vec![];
    let cases = [
        "orbit",
        "pan",
        "off",
        "release",
        "loss",
        "loss_up",
        "up_loss",
        "touch",
        "twice",
        "before",
        "loss_between",
    ];
    for kind in cases {
        catch(kind.into(), &mut red, || {
            let run = |held| {
                let mut w = distance(&m);
                let ui = &w.app.ui;
                let fit = ui.widget(&w.cx, ids!(view_fit)).area().rect(&w.cx).center();
                let blank =
                    ui.widget(&w.cx, ids!(viewport)).area().rect(&w.cx).center() + dvec2(180., 70.);
                let size = bn_field(&w, Typed::Size);
                let pan = kind == "pan";
                let p = match kind {
                    "orbit" | "pan" => blank,
                    "before" | "twice" | "touch" => size,
                    _ => fit,
                };
                // Window deactivation is live. A blur before refusal is
                // the viewport's, after refusal it is the sender's. Keep
                // the system event on the same side in both windows.
                let pending = held || matches!(kind, "loss" | "loss_up" | "up_loss");
                if kind == "before" {
                    edit(&mut w, Typed::Size, "12");
                    bn_motion(&mut w, "down", p, 99., false);
                    assert_eq!(w.size_text(), "12");
                    ask::ENDS.with(|e| e.borrow_mut().clear());
                    w.withhold = held;
                    w.key(KeyCode::ReturnKey, false);
                } else {
                    send(&mut w, Typed::Size, "12", pending, false);
                }
                assert_eq!(w.app.dimension_edit.is_some(), pending);
                let camera = bn_camera(&w);
                if kind == "touch" {
                    if held {
                        w.touch(p, false);
                        w.type_text("40");
                    }
                } else if kind == "twice" {
                    if held {
                        mouse_at(&mut w, p, MouseButton::PRIMARY, 100., false);
                        w.type_text("40");
                        mouse_at(&mut w, fit, MouseButton::PRIMARY, 101., false);
                    } else {
                        platform_only(&mut w, p, 100.);
                        platform_only(&mut w, fit, 101.);
                    }
                } else {
                    if kind != "before" {
                        if held {
                            bn_motion(&mut w, "down", p, 100., pan);
                        } else {
                            platform_only(&mut w, p, 100.);
                        }
                    }
                    if kind == "release" || kind == "loss_between" {
                        release(&mut w);
                    }
                    if matches!(kind, "loss" | "loss_up" | "loss_between") {
                        bn_motion(&mut w, "lost", p, 100.01, pan);
                        bn_motion(&mut w, "got", p, 100.02, pan);
                    }
                    if held || kind == "before" {
                        let end = if matches!(kind, "orbit" | "pan" | "off" | "before") {
                            bn_motion(&mut w, "move", p + dvec2(14., 10.), 100.03, pan);
                            bn_motion(&mut w, "move", p + dvec2(40., 24.), 100.04, pan);
                            p + dvec2(50., 33.)
                        } else {
                            p
                        };
                        if kind != "loss" {
                            bn_motion(&mut w, "up", end, 100.05, pan);
                        }
                    }
                    if kind == "up_loss" {
                        bn_motion(&mut w, "lost", p, 100.07, pan);
                        bn_motion(&mut w, "got", p, 100.08, pan);
                    }
                }
                assert_eq!(camera, bn_camera(&w));
                release(&mut w);
                assert_eq!(camera, bn_camera(&w));
                let first = observe(&w);
                let pos = carets(&w);
                let p = bn_field(&w, Typed::Size);
                mouse_at(&mut w, p, MouseButton::PRIMARY, 104., false);
                let mut trial = finish(&mut w, false);
                trial.0.screen.insert(0, first);
                trial.2.insert(0, pos);
                trial
            };
            let note = match kind {
                "before" => None,
                "twice" | "touch" => Some(KEYS),
                _ => Some(CLICK),
            };
            compare(run(false), run(true), note, kept("12"))
        });
    }
    report("motion", cases.len(), red)
}

pub(super) mod input;
