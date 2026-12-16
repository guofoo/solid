//! N-408, N-422 and N-423. Keep the original settled controls. Compare
//! the wait with a settled window that ignores presses and later keys. Presses go through the drawn widgets, including
//! the Size and Value fields. No pick, focus change or action is injected.
//! Before a refused press, KeyDown waits for a dimension answer. No key
//! cancels this solve. The Kept rows check that Escape still keeps 10.
use super::*;

fn window(m: &Made) -> Win {
    let mut w = Win::open(m);
    w.framed = true;
    w
}

fn fixed(n: usize) -> Made {
    use solid_engine::{Plane, Segment};
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    let line = doc
        .sketch_add_path(s, [20., 20.], &[Segment::Line { to: [20., 37.] }], &[])
        .unwrap()[0];
    for constraint in [Constraint::Vertical(line), Constraint::Fix(1)] {
        doc.sketch_constrain_many(s, &[constraint]).unwrap();
    }
    for i in 0..n - 1 {
        doc.sketch_add(
            s,
            Outline::Circle {
                center: [-40. + 4. * (i % 12) as f64, -34. + 4. * (i / 12) as f64],
                radius: 1.,
            },
        )
        .unwrap();
    }
    Made {
        json: doc.to_json(),
        sketch: s,
        ids: Default::default(),
        part: false,
    }
}
fn hit(w: &mut Win, path: &[LiveId]) {
    let area = w.app.ui.widget(&w.cx, path).area();
    let rect = area.rect(&w.cx);
    assert!(rect.size.x > 0. && rect.size.y > 0., "{path:?} hidden");
    w.touch(rect.center(), false);
}
fn point(w: &mut Win, p: P2) {
    let view = w.app.ui.solid_viewport(&w.cx, ids!(viewport));
    let [x, y] = view.project_sketch_point(p).unwrap();
    let at = dvec2(x, y);
    assert!(
        w.app
            .ui
            .widget(&w.cx, ids!(viewport))
            .area()
            .rect(&w.cx)
            .contains(at),
        "{p:?} off screen {at:?}"
    );
    w.touch(at, false);
}
fn name_area(w: &Win) -> Area {
    let tree = w.app.ui.object_list(&w.cx, ids!(object_list));
    let list = tree.portal_list(&w.cx, ids!(list));
    let i = (0..10)
        .find(|&i| tree.target(i) == Some((w.sketch, false)))
        .unwrap();
    // Scrolling can take the sketch row out of the instantiated list.
    list.get_item(i).map_or(Area::Empty, |(_, item)| {
        item.button(&w.cx, ids!(name)).area()
    })
}
fn row(w: &mut Win) {
    let at = name_area(w).rect(&w.cx).center();
    w.touch(at, false);
}
#[derive(Debug, PartialEq)]
struct Reading {
    value: Option<String>,
    size: String,
    focus: &'static str,
    picks: Vec<Pick>,
    bar: String,
    ends: Vec<End>,
}
fn observe(w: &Win) -> Reading {
    let focus = if w.focus() == "another widget" {
        if w.cx
            .has_key_focus(w.app.ui.widget(&w.cx, ids!(view_fit)).area())
        {
            "Fit"
        } else if w
            .cx
            .has_key_focus(w.app.ui.widget(&w.cx, ids!(undo)).area())
        {
            "Undo"
        } else if w
            .cx
            .has_key_focus(w.app.ui.widget(&w.cx, ids!(finish_sketch)).area())
        {
            "Finish"
        } else if w.cx.has_key_focus(name_area(w)) {
            "Sketch row"
        } else {
            let mut focus = if w
                .cx
                .has_key_focus(w.app.ui.text_input(&w.cx, ids!(name)).area())
            {
                "Name"
            } else if w
                .cx
                .has_key_focus(w.app.ui.widget(&w.cx, ids!(roll_back)).area())
            {
                "Roll Back"
            } else {
                "unknown"
            };
            w.app
                .ui
                .widget(&w.cx, ids!(constraint_rows))
                .children(&mut |_, row| {
                    if w.cx.has_key_focus(row.area()) {
                        focus = "constraint";
                    }
                });
            focus
        }
    } else {
        w.focus()
    };
    Reading {
        value: w.value_text(),
        size: w.size_text(),
        focus,
        picks: w.picked(),
        bar: w.bar().replace(w.path.to_str().unwrap(), "<file>"),
        ends: ask::ENDS.with(|e| e.borrow().clone()),
    }
}
fn want(
    value: &str,
    size: &str,
    focus: &'static str,
    label: u32,
    bar: String,
    ends: Vec<End>,
) -> Reading {
    Reading {
        value: (!value.is_empty()).then(|| value.into()),
        size: size.into(),
        focus,
        picks: if label == 0 {
            vec![]
        } else {
            vec![Pick::Label(label)]
        },
        bar,
        ends,
    }
}
#[derive(Debug, PartialEq)]
struct Seen {
    screen: Vec<Reading>,
    disk: Vec<(u32, f64)>,
}
fn expected(r: Reading, disk: Vec<(u32, f64)>) -> Seen {
    Seen {
        screen: vec![r],
        disk,
    }
}
type Range = (usize, usize);
#[derive(Debug, PartialEq)]
struct Carets {
    // Distinguish focus on unnamed panel backgrounds as well.
    focus_rect: Option<(DVec2, DVec2)>,
    size: Range,
    value: Option<Range>,
}
fn carets(w: &Win) -> Carets {
    let selection = |k| {
        let s = TextInputRef::selection(&w.app.ui.text_input(&w.cx, &[k]));
        (s.start().index, s.end().index)
    };
    Carets {
        focus_rect: (!w.cx.key_focus().is_empty()).then(|| {
            let r = w.cx.key_focus().rect(&w.cx);
            (r.pos, r.size)
        }),
        size: selection(live_id!(sketch_size)),
        value: w.value_key().map(selection),
    }
}
struct Trial(Seen, Vec<u8>, Vec<Carets>);

const WAIT: &str = "Solving sketch. Click not taken. Please click again.";
const CLICK: &str = "Your click while the sketch was solving was not taken.";
const KEYS: &str =
    "Your click while the sketch was solving was not taken, nor was what you typed after it.";

#[derive(Clone, Copy, PartialEq)]
enum Order {
    Settled,
    Ignored,
    Waiting,
}
use Order::*;

fn compare(
    mut control: Trial,
    waited: Trial,
    note: Option<&str>,
    disk: Vec<(u32, f64)>,
) -> Vec<String> {
    let mut f = vec![];
    if let Some(note) = note {
        let first = &mut control.0.screen[0].bar;
        *first = format!("{note} {first}");
    }
    check(&mut f, "control disk", &control.0.disk, &disk);
    check(&mut f, "wait disk", &waited.0.disk, &disk);
    check(&mut f, "screen", waited.0, control.0);
    check(&mut f, "carets", waited.2, control.2);
    check(&mut f, "same file", waited.1 == control.1, true);
    f
}

fn pair(
    want: Seen,
    note: Option<&str>,
    disk: Vec<(u32, f64)>,
    run: impl Fn(Order) -> Trial,
) -> Vec<String> {
    let mut f = vec![];
    let settled = run(Settled);
    check(&mut f, "settled", &settled.0, &want);
    let control = if note.is_none() && disk == want.disk {
        settled
    } else {
        run(Ignored)
    };
    f.extend(compare(control, run(Waiting), note, disk));
    f
}

fn release(w: &mut Win) {
    w.ignore_presses = false;
    w.ignore_keys = false;
    w.withhold = false;
    w.after_input();
    w.draw();
    if w.app.s.file.is_some() {
        crate::tests::wait_for_file(&mut w.cx, &mut w.app);
    }
}
const BLANK: P2 = [34., -17.];
const ROUND: P2 = [-39., -34.];
fn edit(w: &mut Win, field: Typed, text: &str) {
    match field {
        Typed::Size => hit(w, ids!(sketch_size)),
        Typed::Value => hit(w, &[w.value_key().unwrap()]),
        Typed::Canvas => {
            w.type_text(text);
            return;
        }
    }
    w.key(KeyCode::KeyA, true);
    w.type_text(text);
}
fn distance(m: &Made) -> Win {
    let mut w = window(m);
    hit(&mut w, ids!(sketch_dimension));
    point(&mut w, [20., 37.]);
    point(&mut w, [0., 0.]);
    w.draw();
    w
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Then {
    Nothing,
    Return,
    Tab,
    Empty,
    Circle,
    Save,
    Shortcut,
}
use Then::*;
const FOLLOW: [Then; 7] = [Nothing, Return, Tab, Empty, Circle, Save, Shortcut];
fn follow(w: &mut Win, then: Then) {
    match then {
        Nothing => (),
        Return => w.key(KeyCode::ReturnKey, false),
        Tab => w.key(KeyCode::Tab, false),
        Empty => point(w, BLANK),
        Circle => point(w, ROUND),
        Save => hit(w, ids!(save_doc)),
        Shortcut => w.key(KeyCode::KeyS, true),
    }
}
fn finish(w: &mut Win, save: bool) -> Trial {
    release(w);
    let obs = observe(w);
    let pos = carets(w);
    if !save {
        w.save();
    }
    Trial(
        expected(obs, saved(w)),
        std::fs::read(&w.path).unwrap(),
        vec![pos],
    )
}
fn send(w: &mut Win, source: Typed, text: &str, held: bool, tab: bool) {
    if source == Typed::Canvas {
        w.canvas();
        assert_eq!(w.focus(), "view");
    }
    edit(w, source, text);
    assert_eq!(w.value_text().as_deref(), Some(text));
    assert_eq!(w.size_text(), text);
    w.worker_seen = 0;
    ask::ENDS.with(|e| e.borrow_mut().clear());
    w.withhold = held;
    follow(w, if tab { Tab } else { Return });
    assert!(w.worker_seen > 0 && w.app.dimension_edit.is_some() == held);
}
fn correction(
    m: &Made,
    order: Order,
    source: Typed,
    text: &str,
    where_to: Typed,
    all: bool,
    then: Then,
) -> Trial {
    let mut w = distance(m);
    send(&mut w, source, text, order == Waiting, false);
    w.ignore_presses = order == Ignored;
    match where_to {
        Typed::Value => {
            let key = w.value_key().unwrap();
            hit(&mut w, &[key])
        }
        Typed::Size => hit(&mut w, ids!(sketch_size)),
        Typed::Canvas => (),
    }
    if all {
        w.key(KeyCode::KeyA, true);
    }
    w.type_text(if where_to == Typed::Canvas { "8" } else { "40" });
    follow(&mut w, then);
    finish(
        &mut w,
        matches!(then, Save | Shortcut)
            && (order == Settled || where_to == Typed::Canvas && then == Shortcut),
    )
}
fn gesture(m: &Made, order: Order, field: Typed, typed: bool, end: Result<End, Target>) -> Trial {
    let undo = !typed && end == Ok(End::Undone);
    let mut w = if undo { distance(m) } else { window(m) };
    if !undo {
        if !matches!(end,Err(t) if t!=Target::Curve) {
            hit(&mut w, ids!(sketch_dimension));
        }
        w.press_label(1, false);
        w.press_label(1, true);
        w.draw();
    }
    // A changed spelling of the stored number takes the worker without
    // adding an Undo step. Reopen with a double click, leave it untouched.
    send(
        &mut w,
        field,
        if typed {
            "0"
        } else if undo {
            "42.0594820"
        } else {
            "10.0"
        },
        order == Waiting,
        false,
    );
    w.ignore_presses = order == Ignored;
    if typed {
        edit(&mut w, field, "14");
    } else {
        let label = if undo { 4 } else { 1 };
        w.press_label(label, false);
        w.press_label(label, true);
        if order != Waiting {
            w.draw();
        }
        if field == Typed::Size {
            hit(&mut w, ids!(sketch_size));
        }
    }
    match end {
        Ok(End::Answered) => follow(&mut w, if field == Typed::Size { Return } else { Tab }),
        Ok(End::Kept) => w.key(KeyCode::Escape, false),
        Ok(End::TakenByClick | End::Deselected) | Err(Target::Empty) => point(&mut w, BLANK),
        Ok(End::TakenBySave) => follow(&mut w, Shortcut),
        Ok(End::TakenByCommand) => {
            let window_id = w
                .app
                .ui
                .window(&w.cx, ids!(main_window))
                .window_id()
                .unwrap();
            w.event(Event::WindowCloseRequested(WindowCloseRequestedEvent {
                window_id,
                accept_close: std::rc::Rc::new(std::cell::Cell::new(true)),
            }));
            release(&mut w);
            if w.app.close_prompt.is_some() {
                hit(&mut w, ids!(close_cancel));
            }
            if !typed {
                w.key(KeyCode::Escape, false);
            }
        }
        Ok(End::Deleted) => {
            hit(&mut w, ids!(view_fit));
            w.key(KeyCode::Delete, false);
        }
        Ok(End::Undone) => hit(&mut w, ids!(undo)),
        Ok(End::SketchLeft) => hit(&mut w, ids!(finish_sketch)),
        Ok(End::AnotherAsk) | Err(Target::Curve) => point(&mut w, [42., -30.]),
        Err(Target::LabelOnce | Target::LabelTwice) => {
            w.press_label(2, false);
            if end == Err(Target::LabelTwice) {
                w.press_label(2, true);
            }
        }
        Err(Target::Button) => hit(&mut w, ids!(view_fit)),
        Err(Target::TreeRow) => row(&mut w),
    }
    finish(&mut w, order == Settled && end == Ok(End::TakenBySave))
}
const MISS:&str="Nothing to dimension here. Dimension: click a round curve for size, or pick a point or line for distance or angle. Click a line then empty space for length.";
const LENGTH: &str = "Sketch 1 has 193 degrees of freedom left. Circle 2 can still change radius";
const DIST: &str = "Sketch 1 has 189 degrees of freedom left. Circle 1 can still change radius";
fn refused(value: &str, n: usize) -> String {
    format!("Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold. Conflicts with Vertical: Line 1, Fix: Point 1, Distance 1 = {value} mm. Sketch 1 has {} degrees of freedom left. Circle 1 can still change radius",3*(n-1))
}
fn circle(n: usize, standing: bool) -> String {
    let action = if standing {
        "Size has “40”. Press Return to use it, or Escape to keep"
    } else {
        ASK
    };
    format!("Diameter 1 = 2 mm. {action} 2. Sketch 1 has {} degrees of freedom left. Circle 2 can still change radius",3*(n-1)-1)
}

fn corrected(source: Typed, sent: &str, dest: Typed, all: bool, then: Then) -> Seen {
    // A reached Return closes the ask. Size then belongs to the drawing,
    // Value edits the old selection, and a bare digit reaches neither.
    let size = dest == Typed::Size;
    let bare = dest == Typed::Canvas;
    let focus = if size || bare && source == Typed::Size {
        "Size"
    } else {
        "Value"
    };
    // The middle of the field is past two digits. Entering Size from
    // Value selects the draft. Re-entering the sender places the caret.
    let (digits, number) = match (sent, dest, source, all) {
        ("44", Typed::Value, _, false) => ("4440", 4440.),
        ("12", Typed::Value, _, false) | ("12", Typed::Size, Typed::Size, false) => ("1240", 1240.),
        _ => ("40", 40.),
    };
    let mut disk = vec![(4, number)];
    let screen = if sent == "44" {
        if size || bare {
            disk[0].1 = 44.;
        }
        let value = if size || bare { "44" } else { digits };
        let draft = if size { "40" } else { "" };
        let words = if all && bare {
            "Finish the sketch first".to_owned()
        } else {
            format!("Distance 1 = 44 mm. {DIST}")
        };
        let ends = vec![End::Answered];
        match then {
            Nothing => want(
                value,
                draft,
                if bare { "view" } else { focus },
                4,
                words,
                ends,
            ),
            Return if size => want(
                value,
                draft,
                "none",
                4,
                "Click the first point before entering a size".into(),
                ends,
            ),
            Return | Tab => {
                let focus = if then == Tab && !bare {
                    if size {
                        "Finish"
                    } else {
                        "constraint"
                    }
                } else {
                    "view"
                };
                want(
                    value,
                    draft,
                    focus,
                    4,
                    if all && bare {
                        words
                    } else {
                        format!("Distance 1 = {value} mm. {DIST}")
                    },
                    ends,
                )
            }
            Empty => want("", draft, "view", 0, MISS.into(), ends),
            Circle => {
                disk.push((5, if size { 40. } else { 2. }));
                want(
                    if size { "40" } else { "2" },
                    draft,
                    "Value",
                    5,
                    circle(64, size),
                    ends,
                )
            }
            Save | Shortcut => {
                let words = if size || bare {
                    "Saved <file>".into()
                } else {
                    format!("Distance 1 = {digits} mm. {DIST}. Saved <file>")
                };
                want(value, draft, "view", 4, words, ends)
            }
        }
    } else {
        // A refusal selects the sender. An unaddressed digit replaces
        // that selection. Eight is also too short for this fixed line.
        if bare {
            disk[0].1 = 42.059482;
        }
        let draft = if bare { "8" } else { digits };
        let taken = format!("Distance 1 = {digits} mm");
        let receipt = if bare {
            "Distance 1 stays 42.059482 mm"
        } else {
            &taken
        };
        let words = if bare {
            refused("8", 64)
        } else {
            format!("{receipt}. {DIST}")
        };
        match then {
            Nothing => want(draft, draft, focus, 4, refused("12", 64), vec![]),
            Return | Tab if bare => want("8", "8", focus, 4, words, vec![]),
            Return | Tab => want(digits, "", "view", 4, words, vec![End::Answered]),
            Empty => want(
                "",
                "",
                "view",
                0,
                format!("{words}. {MISS}"),
                vec![End::TakenByClick],
            ),
            Circle => {
                disk.push((5, 2.));
                want(
                    "2",
                    "",
                    "Value",
                    5,
                    format!("{receipt}. {}", circle(64, false)),
                    vec![End::TakenByClick],
                )
            }
            Save | Shortcut => {
                let kept = if bare { ". Kept 42.059482" } else { "" };
                want(
                    if bare { "42.059482" } else { digits },
                    "",
                    "view",
                    4,
                    format!("{words}{kept}. Saved <file>"),
                    vec![End::TakenBySave],
                )
            }
        }
    };
    expected(screen, disk)
}

#[test]
fn corrections() {
    let m = fixed(64);
    let mut red = vec![];
    let mut made = 0;
    for &source in Typed::ALL {
        for text in ["12", "44"] {
            for &dest in Typed::ALL {
                for all in [true, false] {
                    for then in FOLLOW {
                        made += 1;
                        catch(
                            format!("{source:?} {text} {dest:?} all={all} {then:?}"),
                            &mut red,
                            || {
                                let want = corrected(source, text, dest, all, then);
                                let note = if dest != Typed::Canvas {
                                    Some(KEYS)
                                } else if matches!(then, Empty | Circle | Save) {
                                    Some(CLICK)
                                } else {
                                    None
                                };
                                let disk = if note.is_some() {
                                    kept(text)
                                } else {
                                    want.disk.clone()
                                };
                                pair(want, note, disk, |order| {
                                    correction(&m, order, source, text, dest, all, then)
                                })
                            },
                        );
                    }
                }
            }
        }
    }
    report("corrections", made, red);
}

fn gesture_result(field: Typed, typed: bool, end: Result<End, Target>) -> Seen {
    use End::*;
    let mut ends = if typed { vec![] } else { vec![Answered] };
    let value = if typed { "14" } else { "10" };
    let mut disk = vec![(1, if typed { 14. } else { 10. }), (2, 20.)];
    let receipt = format!("Length 1 = {value} mm. {LENGTH}");
    let prior = if typed {
        format!("{receipt}. ")
    } else {
        String::new()
    };
    let first = if typed { "Length 1 = 14 mm. " } else { "" };
    let (reason, v, focus, pick, words) = match end {
        Ok(Answered) => (Answered, value, "view", 1, receipt),
        Ok(Kept) => {
            disk[0].1 = 10.;
            (
                Kept,
                "10",
                "view",
                1,
                format!("Length 1 kept at 10 mm. {LENGTH}"),
            )
        }
        Ok(TakenByCommand) if !typed => (
            Kept,
            "10",
            "view",
            1,
            format!("Length 1 kept at 10 mm. {LENGTH}"),
        ),
        Ok(TakenByCommand) => (
            TakenByCommand,
            value,
            "view",
            1,
            format!("{prior}Close cancelled"),
        ),
        Ok(TakenBySave) => (
            TakenBySave,
            value,
            "view",
            1,
            format!("{prior}Saved <file>"),
        ),
        Ok(TakenByClick | Deselected) | Err(Target::Empty) => {
            let miss = if end.is_err() {
                "No outline selected"
            } else {
                MISS
            };
            (Deselected, "", "view", 0, format!("{prior}{miss}"))
        }
        Ok(Deleted) => {
            disk.remove(0);
            (Deleted,"","Fit",0,"Removed Length 1. Sketch 1 has 194 degrees of freedom left. Circle 2 can still change radius".into())
        }
        Ok(Undone) if !typed => {
            disk.clear();
            (
                Undone,
                "",
                "Undo",
                0,
                "Undo edit to Sketch 1. Selected Sketch 1".into(),
            )
        }
        Ok(Undone) => {
            disk[0].1 = 10.;
            (
                Undone,
                "10",
                "Undo",
                1,
                format!("{prior}Undo edit to Sketch 1. Selected Sketch 1"),
            )
        }
        Ok(SketchLeft) => (
            SketchLeft,
            "",
            "view",
            0,
            format!(
                "{prior}Sketch 1: 61 closed outlines and 3 paths. Extrude makes a body from it"
            ),
        ),
        Ok(AnotherAsk) | Err(Target::Curve) => {
            disk.push((3, 24.));
            (AnotherAsk,"24","Value",3,format!("{first}Diameter 2 = 24 mm. {ASK} 24. Sketch 1 has 192 degrees of freedom left. Circle 3 can still change radius"))
        }
        Err(Target::LabelOnce) => (
            TakenByClick,
            "20",
            "view",
            2,
            format!("{prior}Diameter 1 = 20 mm"),
        ),
        Err(Target::LabelTwice) => (
            TakenByClick,
            "20",
            "Value",
            2,
            format!("{first}Diameter 1 = 20 mm. {ASK} 20. {LENGTH}"),
        ),
        Err(Target::Button) => (TakenByClick, "14", "Fit", 1, format!("{prior}Fit to view")),
        Err(Target::TreeRow) => (
            TakenByClick,
            "14",
            if field == Typed::Size {
                "none"
            } else {
                "Sketch row"
            },
            1,
            receipt,
        ),
    };
    ends.push(
        if typed
            && matches!(
                reason,
                Deselected | Deleted | Undone | SketchLeft | AnotherAsk
            )
        {
            TakenByClick
        } else {
            reason
        },
    );
    expected(want(v, "", focus, pick, words, ends), disk)
}

#[test]
fn gestures() {
    let m = labels(Path::Worker).0;
    let undo = fixed(64);
    let mut red = vec![];
    let mut made = 0;
    for field in fields() {
        for end in End::ALL
            .iter()
            .copied()
            .map(Ok)
            .chain(Target::ALL.iter().copied().map(Err))
        {
            for &typed in if end.is_ok() {
                &[true, false][..]
            } else {
                &[true][..]
            } {
                made += 1;
                let doc = if !typed && end == Ok(End::Undone) {
                    &undo
                } else {
                    &m
                };
                catch(format!("{field:?} {end:?} typed={typed}"), &mut red, || {
                    let note = match end {
                        // Only the untouched case sends Escape after delivery.
                        // Closing a clean document has no Cancel to click.
                        Ok(End::TakenByCommand) if !typed => None,
                        Ok(End::Answered | End::Kept | End::TakenBySave | End::Deleted) => {
                            Some(KEYS)
                        }
                        _ if typed => Some(KEYS),
                        _ => Some(CLICK),
                    };
                    let disk = if !typed && end == Ok(End::Undone) {
                        kept("12")
                    } else {
                        vec![(1, 10.), (2, 20.)]
                    };
                    let mut f = vec![];
                    check(
                        &mut f,
                        "settled",
                        gesture(doc, Settled, field, typed, end).0,
                        gesture_result(field, typed, end),
                    );
                    f.extend(compare(
                        gesture(doc, Ignored, field, typed, end),
                        gesture(doc, Waiting, field, typed, end),
                        note,
                        disk,
                    ));
                    f
                });
            }
        }
    }
    report("gestures", made, red);
}

// BN 2 and 3, including both sides of the second boundary (the 8 can
// itself be queued, or it can arrive after the queued click has settled).
#[derive(Clone, Copy, Debug)]
enum Sequence {
    Blank,
    EightAfter,
    EightHeld,
    FieldSpace,
    FieldCircle,
}

fn sequence(m: &Made, order: Order, tab: bool, seq: Sequence) -> Trial {
    use Sequence::*;
    let mut w = distance(m);
    send(&mut w, Typed::Size, "12", order == Waiting, tab);
    w.ignore_presses = order == Ignored;
    if matches!(seq, FieldSpace | FieldCircle) {
        edit(&mut w, Typed::Size, "40");
    }
    follow(
        &mut w,
        if matches!(seq, FieldCircle) {
            Circle
        } else {
            Empty
        },
    );
    if matches!(seq, EightHeld) {
        w.type_text("8");
    }
    release(&mut w);
    let mut screen = vec![observe(&w)];
    let mut pos = vec![carets(&w)];
    if matches!(seq, EightAfter) {
        w.type_text("8");
        screen.push(observe(&w));
        pos.push(carets(&w));
    }
    if !matches!(seq, FieldCircle) {
        follow(&mut w, Circle);
        release(&mut w);
        screen.push(observe(&w));
        pos.push(carets(&w));
    }
    w.save();
    Trial(
        Seen {
            screen,
            disk: saved(&w),
        },
        std::fs::read(&w.path).unwrap(),
        pos,
    )
}
fn sequence_result(n: usize, seq: Sequence) -> Seen {
    use Sequence::*;
    let corrected = matches!(seq, FieldSpace | FieldCircle);
    let mut screen = vec![];
    if !matches!(seq, FieldCircle) {
        let words = if corrected {
            format!("Distance 1 = 40 mm. Sketch 1 has {} degrees of freedom left. Circle 1 can still change radius",3*(n-1))
        } else {
            refused("12", n)
        };
        let empty = || {
            want(
                "",
                "",
                "view",
                0,
                format!("{words}. {MISS}"),
                vec![End::TakenByClick],
            )
        };
        screen.push(empty());
        if matches!(seq, EightAfter) {
            screen.push(empty());
        }
    }
    let first = if matches!(seq, FieldCircle) {
        "Distance 1 = 40 mm. "
    } else {
        ""
    };
    screen.push(want(
        "2",
        "",
        "Value",
        5,
        format!("{first}{}", circle(n, false)),
        vec![End::TakenByClick],
    ));
    Seen {
        screen,
        disk: vec![(4, if corrected { 40. } else { 42.059482 }), (5, 2.)],
    }
}
#[test]
fn review_bn_three() {
    use Sequence::*;
    let mut made = 0;
    let mut red = vec![];
    for n in [64, 100, 200] {
        let m = fixed(n);
        for tab in [true, false] {
            for seq in [Blank, EightAfter, EightHeld, FieldSpace, FieldCircle] {
                made += 1;
                catch(format!("{n} tab={tab} {seq:?}"), &mut red, || {
                    let note = if matches!(seq, Blank | EightAfter) {
                        CLICK
                    } else {
                        KEYS
                    };
                    let mut disk = kept("12");
                    if !matches!(seq, FieldCircle) {
                        disk.push((5, 2.));
                    }
                    pair(sequence_result(n, seq), Some(note), disk, |order| {
                        sequence(&m, order, tab, seq)
                    })
                });
            }
        }
    }
    report("BN wait", made, red);
}

// Unit check of the receipt callback in isolation. Separate its delivery
// from the panel refresh so a write of the stored number cannot pass just
// because Properties happens to have published the same text.
#[test]
fn an_ended_ask_owns_only_its_receipt() {
    let mut w = distance(&fixed(64));
    edit(&mut w, Typed::Size, "40");
    w.withhold = true;
    hit(&mut w, ids!(view_fit));
    let receipt = w.app.dimension_edit.as_mut().unwrap().ask.take().unwrap();
    assert!(w.app.ask().is_none());
    release(&mut w);
    edit(&mut w, Typed::Value, "44");
    assert_eq!(w.value_text().as_deref(), Some("44"));
    let words = format!("Distance 1 = 40 mm. {DIST}");
    w.app.ask_worker_answer(&mut w.cx, receipt, &words, "40");
    assert_eq!(w.app.ask_said.as_ref().unwrap().words, words);
    assert_eq!(w.focus(), "Value");
    assert_eq!(
        w.value_text().as_deref(),
        Some("44"),
        "the receipt wrote over the next edit"
    );
    assert_eq!(w.size_text(), "");
    w.save();
    assert_eq!(saved(&w), [(4, 44.)]);
}

fn kept(text: &str) -> Vec<(u32, f64)> {
    vec![(4, if text == "12" { 42.059482 } else { 44. })]
}

#[test]
fn bn_framed_insertion() {
    let m = fixed(200);
    let mut red = vec![];
    for sender in [Typed::Size, Typed::Value] {
        for all in [true, false] {
            catch(format!("{sender:?} all={all}"), &mut red, || {
                let run = |order| {
                    let mut w = distance(&m);
                    send(&mut w, sender, "12", order == Waiting, false);
                    w.draw();
                    w.ignore_presses = order == Ignored;
                    let key = if sender == Typed::Size {
                        live_id!(sketch_size)
                    } else {
                        w.value_key().unwrap()
                    };
                    hit(&mut w, &[key]);
                    if all {
                        w.key(KeyCode::KeyA, true);
                    }
                    w.type_text("40");
                    assert_eq!(w.app.dimension_edit.is_some(), order == Waiting);
                    finish(&mut w, false)
                };
                assert_eq!(run(Settled).0.disk, [(4, if all { 40. } else { 1240. })]);
                compare(run(Ignored), run(Waiting), Some(KEYS), kept("12"))
            });
        }
    }
    report("framed insertion", 4, red)
}

#[test]
fn bn_framed_row() {
    let m = fixed(200);
    let mut red = vec![];
    for sender in [Typed::Size, Typed::Value] {
        for redraw in [false, true] {
            catch(format!("{sender:?} draw={redraw}"), &mut red, || {
                let run = |order| {
                    let mut w = distance(&m);
                    send(&mut w, sender, "12", order == Waiting, false);
                    w.ignore_presses = order == Ignored;
                    row(&mut w);
                    if redraw {
                        w.draw();
                    }
                    assert_eq!(w.app.dimension_edit.is_some(), order == Waiting);
                    release(&mut w);
                    let middle = observe(&w);
                    let pos = carets(&w);
                    w.type_text("40");
                    let mut trial = finish(&mut w, false);
                    trial.0.screen.insert(0, middle);
                    trial.2.insert(0, pos);
                    trial
                };
                assert_eq!(run(Settled).0.disk, kept("12"));
                compare(run(Ignored), run(Waiting), Some(CLICK), vec![(4, 40.)])
            });
        }
    }
    report("framed row", 4, red)
}

mod press;
