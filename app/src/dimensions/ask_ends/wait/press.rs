//! N-417. Press the drawn window. A pair differs only in whether the
//! worker's answer is delivered before or after the following input.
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

fn mouse_at(w: &mut Win, abs: DVec2, button: MouseButton, time: f64, split: bool) {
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
        if !w.withhold {
            assert!(w.app.open_menu_target(&w.cx).is_some(), "menu did not open")
        }
        w.key(KeyCode::Escape, false);
    } else {
        mouse(w, at, MouseButton::PRIMARY)
    }
}

fn run(m: &Made, source: Typed, text: &str, place: Place, next: Next, held: bool) -> Trial {
    let mut w = distance(m);
    send(&mut w, source, text, held, false);
    press(&mut w, place);
    if !held {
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
    finish(&mut w, next == Write)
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
                            let Trial(a, one, x) = run(doc, source, text, target, next, false);
                            let Trial(b, two, y) = run(doc, source, text, target, next, true);
                            let mut f = vec![];
                            let want = disk(source, text, target, next);
                            check(&mut f, "after disk", &a.disk, &want);
                            check(&mut f, "during disk", &b.disk, &want);
                            if target == Relation && text == "12" && next == Stop {
                                check(
                                    &mut f,
                                    "relation",
                                    &a.screen[0].bar,
                                    &format!("{}. Vertical: Line 1", refused("12", 64)),
                                );
                            }
                            check(&mut f, "orders", b, a);
                            check(&mut f, "carets", y, x);
                            check(&mut f, "same file", one == two, true);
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

// Return separates these two presses. The platform can still count the
// second one as a double click when both are made at the same point.
// The times are input data. Only withholding the answer controls delivery.
#[test]
fn same_place_across_return() {
    let m = fixed(64);
    let mut red = vec![];
    let mut made = 0;
    for source in [Typed::Size, Typed::Value] {
        for split in [false, true] {
            made += 1;
            catch(
                format!("{source:?} release_after_answer={split}"),
                &mut red,
                || {
                    pair(corrected(source, "12", source, false, Nothing), |held| {
                        let mut w = distance(&m);
                        let key = if source == Typed::Size {
                            live_id!(sketch_size)
                        } else {
                            w.value_key().unwrap()
                        };
                        let pos = w
                            .app
                            .ui
                            .text_input(&w.cx, &[key])
                            .area()
                            .rect(&w.cx)
                            .center();
                        mouse_at(&mut w, pos, MouseButton::PRIMARY, 100., false);
                        w.key(KeyCode::KeyA, true);
                        w.type_text("12");
                        assert_eq!(w.size_text(), "12");
                        assert_eq!(w.value_text().as_deref(), Some("12"));
                        ask::ENDS.with(|ends| ends.borrow_mut().clear());
                        w.withhold = held;
                        w.key(KeyCode::ReturnKey, false);
                        assert_eq!(w.app.dimension_edit.is_some(), held);
                        mouse_at(
                            &mut w,
                            pos,
                            MouseButton::PRIMARY,
                            if held { 100.1 } else { 102. },
                            split,
                        );
                        w.type_text("40");
                        finish(&mut w, false)
                    })
                },
            );
        }
    }
    report("same place", made, red)
}

// A circle press leaves Size. Its blur starts a second solve. The
// physical mouse has already come up when it moves on to Save.
#[test]
fn move_to_save_after_the_circles_release() {
    let m = fixed(64);
    let mut red = vec![];
    let mut made = 0;
    for &source in Typed::ALL {
        for tab in [false, true] {
            made += 1;
            catch(format!("{source:?} tab={tab}"), &mut red, || {
                let run = |held| {
                    let mut w = distance(&m);
                    send(&mut w, source, "12", held, tab);
                    press(&mut w, Field(Typed::Size, 2));
                    w.key(KeyCode::KeyA, true);
                    w.type_text("40");
                    press(&mut w, Curve);
                    if held {
                        let deadline =
                            std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
                        while !w
                            .app
                            .dimension_edit
                            .as_ref()
                            .and_then(|e| e.submitted.as_ref())
                            .is_some_and(|(_, _, s)| s == "40")
                        {
                            assert!(
                                std::time::Instant::now() < deadline,
                                "waiting for the circle press to send 40"
                            );
                            assert!(w.app.input_is_held(), "the click ended without sending 40");
                            w.event(Event::Signal);
                            std::thread::yield_now();
                        }
                    }
                    let abs = w
                        .app
                        .ui
                        .widget(&w.cx, ids!(save_doc))
                        .area()
                        .rect(&w.cx)
                        .center();
                    let window_id = w
                        .app
                        .ui
                        .window(&w.cx, ids!(main_window))
                        .window_id()
                        .unwrap();
                    w.event(Event::MouseMove(MouseMoveEvent {
                        abs,
                        window_id,
                        time: 101.,
                        modifiers: Default::default(),
                        handled: Default::default(),
                        lock_delta: Default::default(),
                    }));
                    mouse_at(&mut w, abs, MouseButton::PRIMARY, 102., false);
                    finish(&mut w, true)
                };
                let Trial(a, one, x) = run(false);
                let Trial(b, two, y) = run(true);
                let mut f = vec![];
                let want = vec![(4, 40.), (5, 2.)];
                check(&mut f, "after disk", &a.disk, &want);
                check(&mut f, "during disk", &b.disk, &want);
                check(&mut f, "orders", b, a);
                check(&mut f, "carets", y, x);
                check(&mut f, "same file", one == two, true);
                f
            });
        }
    }
    report("circle then Save", made, red)
}
