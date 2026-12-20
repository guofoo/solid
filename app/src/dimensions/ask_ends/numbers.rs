//! N-519. Both fields edit a single target. Exercise the operations, including
//! their empty notifications, and read the number back from Save's bytes.
use super::*;
use product::SendBy;
use solid_engine::Segment;

#[derive(Clone, Copy, Debug)]
enum Shape {
    Distance,
    Length,
    Angle,
    Negative,
    Radius,
    Diameter,
}
use self::Shape::*;

#[derive(Clone, Copy)]
struct Number {
    shape: Shape,
    stored: f64,
    shown: &'static str,
    entered: f64,
}
const NUMBERS: [Number; 6] = [
    Number {
        shape: Distance,
        stored: 42.059481736,
        shown: "42.059482",
        entered: 42.059482,
    },
    Number {
        shape: Length,
        stored: 10.12345678,
        shown: "10.123457",
        entered: 10.123457,
    },
    Number {
        shape: Angle,
        stored: 36.869897645,
        shown: "36.869898",
        entered: 36.869898,
    },
    Number {
        shape: Negative,
        stored: -36.869897645,
        shown: "-36.869898",
        entered: -36.869898,
    },
    Number {
        shape: Radius,
        stored: 10.000000268,
        shown: "10",
        entered: 10.,
    },
    Number {
        shape: Diameter,
        stored: 20.55555555,
        shown: "20.555556",
        entered: 20.555556,
    },
];

struct Specimen {
    made: Made,
    curve: u32,
    id: u32,
    number: Number,
}

fn specimen(number: Number) -> Specimen {
    let (mut doc, s, ids) = plain(&["l1", "l2", "circle", "arc"], FREE_PLACES);
    let (curve, c) = match number.shape {
        Distance => (ids.l1, Constraint::Distance(1, 2, 10.)),
        Length => (ids.l1, Constraint::Length(ids.l1, 10.)),
        Diameter => (ids.circle, Constraint::Diameter(ids.circle, 20.)),
        Radius => (ids.arc, Constraint::Radius(ids.arc, 10.)),
        Angle | Negative => {
            let angle = number.stored.to_radians();
            let line = doc
                .sketch_add_path(
                    s,
                    [-30., 15.],
                    &[Segment::Line {
                        to: [-30. + 16. * angle.cos(), 15. + 16. * angle.sin()],
                    }],
                    &[],
                )
                .unwrap()[0];
            (line, Constraint::Angle(ids.l1, line, number.stored))
        }
    };
    doc.sketch_constrain_dimension(s, c, None).unwrap();
    let id = dims(&doc, s)[0].0;
    doc.sketch_set_dimension(s, id, number.stored).unwrap();
    fill_to_worker(&mut doc, s);
    let made = Made {
        json: doc.to_json(),
        sketch: s,
        ids,
        part: false,
    };
    Specimen {
        made,
        curve,
        id,
        number,
    }
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Back,
    Delete,
    Cut,
    Paste,
    Remove,
    Undo,
    Redo,
    Digits,
    Other,
}
use Operation::*;
const UNCHANGED: [Operation; 7] = [Back, Delete, Cut, Paste, Remove, Undo, Redo];

#[derive(Debug, Clone, Copy)]
enum Draft {
    None,
    Shown,
    Full,
    Other,
}
#[derive(Debug, Clone, Copy)]
enum Side {
    Value,
    Size,
}
use self::Side::{Size, Value};

fn operate(w: &mut Win, side: Side, op: Operation, shown: &str) {
    let key = match side {
        Value => w.value_key().unwrap(),
        Size => live_id!(sketch_size),
    };
    let input = w.app.ui.text_input(&w.cx, &[key]);
    if !w.cx.has_key_focus(input.area()) {
        w.draw();
        let center = input.area().rect(&w.cx).center();
        w.touch(center, false);
    }
    assert!(w.cx.has_key_focus(input.area()), "{side:?} {:?}", w.focus());
    let before = input.text();
    w.key(KeyCode::KeyA, true);
    assert_eq!(input.selected_text(), before);
    match op {
        Digits | Other => {
            let text = if matches!(op, Digits) { shown } else { "44" };
            w.event(Event::TextInput(TextInputEvent {
                input: text.into(),
                ..Default::default()
            }));
            assert_eq!(input.text(), text);
            return;
        }
        Back => {
            w.key(KeyCode::ArrowLeft, false);
            assert!(input.selected_text().is_empty());
            assert_eq!(input.cursor().index, 0);
            w.key(KeyCode::Backspace, false);
        }
        Delete | Cut | Paste | Remove | Redo => {
            w.key(KeyCode::ArrowRight, false);
            assert!(input.selected_text().is_empty());
            assert_eq!(input.cursor().index, before.len());
            match op {
                Delete => w.key(KeyCode::Delete, false),
                Cut => w.event(Event::TextCut(Default::default())),
                Paste => w.event(Event::TextInput(TextInputEvent {
                    was_paste: true,
                    ..Default::default()
                })),
                Remove | Redo => {
                    w.type_text("7");
                    assert_eq!(input.text(), format!("{before}7"));
                    w.key(KeyCode::Backspace, false);
                    if matches!(op, Redo) {
                        w.key(KeyCode::KeyZ, true);
                        assert_eq!(input.text(), format!("{before}7"));
                        let redo = KeyEvent {
                            key_code: KeyCode::KeyZ,
                            modifiers: KeyModifiers {
                                logo: true,
                                shift: true,
                                ..Default::default()
                            },
                            is_repeat: false,
                            time: 0.,
                        };
                        w.event(Event::KeyDown(redo.clone()));
                        w.event(Event::KeyUp(redo));
                    }
                }
                _ => unreachable!(),
            }
        }
        Undo => {
            let text = if before == "44" { "77" } else { "44" };
            w.event(Event::TextInput(TextInputEvent {
                input: text.into(),
                ..Default::default()
            }));
            assert_eq!(input.text(), text);
            w.key(KeyCode::KeyZ, true);
        }
    }
    assert_eq!(input.text(), before, "{side:?} {op:?}");
}

fn cell(
    spec: &Specimen,
    draft: Draft,
    ops: &[(Side, Operation)],
    end: Option<SendBy>,
) -> (f64, usize) {
    let mut w = Win::open(&spec.made);
    let n = spec.number;
    let standing = match draft {
        Draft::None => String::new(),
        Draft::Full => n.stored.to_string(),
        Draft::Shown => n.shown.into(),
        Draft::Other => "44".into(),
    };
    if !standing.is_empty() {
        w.click_size();
        w.type_text(&standing);
        assert_eq!(w.size_text(), standing);
    }
    let at = w.on(spec.curve);
    w.click(at, Some(spec.id), false, false);
    w.click(at, Some(spec.id), false, true);
    w.draw();
    assert!(w.app.ask().is_some(), "{}", w.bar());
    assert_eq!(
        w.value_text().unwrap(),
        if standing.is_empty() {
            n.shown
        } else {
            &standing
        }
    );
    assert_eq!(dims(&w.app.s.doc, w.sketch), [(spec.id, n.stored)]);
    w.worker_seen = 0;
    for &(side, op) in ops {
        operate(&mut w, side, op, n.shown);
    }
    match end {
        Some(route) => route.send(&mut w),
        None => w.key(KeyCode::Escape, false),
    }
    if !matches!(end, Some(SendBy::Shortcut | SendBy::Save)) {
        w.save();
    }
    let disk = saved(&w);
    (lookup(&disk, spec.id).unwrap(), w.worker_seen)
}

fn table(n: Number) {
    let spec = specimen(n);
    let mut failed = vec![];
    let mut count = 0;
    let mut run = |draft, ops: &[(Side, Operation)], target| {
        for end in End::ALL
            .iter()
            .copied()
            .flat_map(product::sends)
            .copied()
            .map(Some)
            .chain([None])
        {
            count += 1;
            let expected = if end.is_some() { target } else { n.stored };
            let name = format!("{:?}\t{draft:?}\t{ops:?}\t{end:?}", n.shape);
            let (got, workers) = cell(&spec, draft, ops, end);
            eprintln!("NUMBER\t{name}\t{expected}\t{got}\t{workers}");
            if got != expected || (workers > 0) != (expected != n.stored) {
                failed.push(format!(
                    "{name}: saved {got}, expected {expected}, workers {workers}"
                ));
            }
        }
    };
    for (first, second) in [(Value, Size), (Size, Value)] {
        for op in UNCHANGED {
            run(Draft::None, &[(first, op)], n.stored);
            for next in UNCHANGED {
                run(Draft::None, &[(first, op), (second, next)], n.stored);
            }
        }
        run(Draft::None, &[(first, Digits)], n.entered);
        run(Draft::None, &[(first, Other)], 44.);
    }
    for (draft, target) in [
        (Draft::Shown, n.entered),
        (Draft::Full, n.stored),
        (Draft::Other, 44.),
    ] {
        run(draft, &[], target);
        for side in [Value, Size] {
            for op in UNCHANGED {
                run(draft, &[(side, op)], target);
            }
        }
    }
    assert_eq!(count, 1127);
    assert!(
        failed.is_empty(),
        "{} red of {count}, first {}",
        failed.len(),
        failed[0]
    );
}

#[test]
fn distance() {
    table(NUMBERS[0]);
}
#[test]
fn length() {
    table(NUMBERS[1]);
}
#[test]
fn angle() {
    table(NUMBERS[2]);
}
#[test]
fn negative_angle() {
    table(NUMBERS[3]);
}
#[test]
fn radius() {
    table(NUMBERS[4]);
}
#[test]
fn diameter() {
    table(NUMBERS[5]);
}

#[test]
fn empty_deletions_keep_the_distance() {
    let spec = specimen(NUMBERS[0]);
    assert_eq!(
        cell(
            &spec,
            Draft::None,
            &[(Value, Back), (Size, Back)],
            Some(SendBy::Return)
        ),
        (42.059481736, 0)
    );
}
#[test]
fn offered_size_writes_the_distance() {
    let spec = specimen(NUMBERS[0]);
    assert_eq!(
        cell(&spec, Draft::Shown, &[], Some(SendBy::Return)).0,
        42.059482
    );
}

// A replacement with identical digits can be silent. It still supplied
// characters to the same edit, whichever of the two controls received it.
#[test]
fn replacement_over_the_displayed_digits() {
    use a11y_tree::{ActionArg, ActionRequest, Actions, NodeId};
    let spec = specimen(NUMBERS[0]);
    for side in [Value, Size] {
        for replace in [false, true] {
            let mut w = Win::open(&spec.made);
            let at = w.on(spec.curve);
            w.click(at, Some(spec.id), false, false);
            w.click(at, Some(spec.id), false, true);
            w.draw();
            operate(&mut w, Value, Back, spec.number.shown);
            let key = match side {
                Value => w.value_key().unwrap(),
                Size => live_id!(sketch_size),
            };
            let input = w.app.ui.text_input(&w.cx, &[key]);
            let text = input.text();
            assert_eq!(text, "42.059482");
            let (action, arg) = if replace {
                (
                    Actions::REPLACE_TEXT,
                    ActionArg::Replace(0, text.len() as u32, text),
                )
            } else {
                (Actions::SET_VALUE, ActionArg::Text(text))
            };
            w.event(Event::A11yAction(ActionRequest {
                req: 0,
                node: NodeId::widget(input.widget_uid().0),
                action,
                arg,
            }));
            w.save();
            assert_eq!(saved(&w), [(spec.id, 42.059482)], "{side:?} {replace}");
        }
    }
}
