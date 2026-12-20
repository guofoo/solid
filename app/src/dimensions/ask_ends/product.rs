use super::*;
fn specimen(worker: bool, blocked: bool) -> Made {
    use solid_engine::{Plane, Segment};
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    let to = if blocked { [20., 37.] } else { [30., 20.] };
    let line = doc
        .sketch_add_path(s, [20., 20.], &[Segment::Line { to }], &[])
        .unwrap()[0];
    let cs = if blocked {
        vec![Constraint::Vertical(line), Constraint::Fix(1)]
    } else {
        vec![Constraint::Horizontal(line)]
    };
    for c in cs {
        doc.sketch_constrain_many(s, &[c]).unwrap();
    }
    if worker {
        // Keep the label clear of the line even at Fit on the larger sketch.
        let mut i = 0;
        while !crate::dimension_edit::large(crate::features::sketch(&doc, s).unwrap()) {
            doc.sketch_add(
                s,
                Outline::Circle {
                    center: [-36. + 3. * f64::from(i % 9), -36. + 3. * f64::from(i / 9)],
                    radius: 1.,
                },
            )
            .unwrap();
            i += 1;
        }
    }
    Made {
        json: doc.to_json(),
        sketch: s,
        ids: Default::default(),
        part: false,
    }
}
fn open_specimen(m: &Made, blocked: bool, standing: bool) -> Win {
    let mut w = Win::open(m);
    w.press(ids!(sketch_dimension));
    if standing {
        w.click_size();
        w.type_text("18");
    }
    if blocked {
        w.click([20., 37.], None, false, false);
        w.click([0., 0.], None, false, false);
    } else {
        w.click([25., 20.], None, false, false);
        w.click([25., 12.], None, false, false);
    }
    w.draw();
    w
}
// N-405. Each receipt, independently of the implementation, on the same two sketches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SendBy {
    Return,
    Tab,
    Click,
    Save,
    Shortcut,
    Command,
}

impl SendBy {
    fn reason(self) -> End {
        match self {
            Self::Return | Self::Tab => End::Answered,
            Self::Click => End::TakenByClick,
            Self::Save | Self::Shortcut => End::TakenBySave,
            Self::Command => End::TakenByCommand,
        }
    }
    pub(super) fn send(self, w: &mut Win) {
        match self {
            Self::Return => w.key(KeyCode::ReturnKey, false),
            Self::Tab => w.key(KeyCode::Tab, false),
            Self::Click => w.click(EMPTY, None, false, false),
            Self::Save => {
                w.press(ids!(save_doc));
                crate::tests::wait_for_file(&mut w.cx, &mut w.app);
            }
            Self::Shortcut => w.save(),
            Self::Command => w.close_and_cancel(),
        }
    }
    fn saves(self) -> bool {
        matches!(self, Self::Save | Self::Shortcut)
    }
}

// Enumerate the four taking ends from the reasons themselves. A new reason
// requires a decision here as well as an input in the ends table.
pub(super) fn sends(end: End) -> &'static [SendBy] {
    use SendBy::*;
    match end {
        End::Answered => &[Return, Tab],
        End::TakenByClick => &[Click],
        End::TakenBySave => &[Save, Shortcut],
        End::TakenByCommand => &[Command],
        End::Kept
        | End::Deselected
        | End::Deleted
        | End::Undone
        | End::SketchLeft
        | End::AnotherAsk => &[],
    }
}

fn selected(w: &Win) -> String {
    match w.focus() {
        "Size" => w
            .app
            .ui
            .text_input(&w.cx, ids!(sketch_size))
            .selected_text(),
        "Value" => w
            .app
            .ui
            .text_input(&w.cx, &[w.value_key().unwrap()])
            .selected_text(),
        _ => String::new(),
    }
}

pub(super) fn check<T: std::fmt::Debug + PartialEq<U>, U: std::fmt::Debug>(
    f: &mut Vec<String>,
    what: &str,
    actual: T,
    expected: U,
) {
    if actual != expected {
        f.push(format!("{what} was {actual:?}, expected {expected:?}"));
    }
}
const INPUTS: [&str; 8] = [
    "14",
    "0",
    "-3",
    "abc",
    "1/0",
    "12",
    "0.000000001",
    "12.3456789",
];

fn state(path: Path, blocked: bool) -> &'static str {
    match (path, blocked) {
        (Path::AtOnce, false) => "Sketch 1 has 2 degrees of freedom left. Point 1 can still move",
        (Path::AtOnce, true) => "Sketch 1 is fully constrained",
        (Path::Worker, false) => {
            "Sketch 1 has 191 degrees of freedom left. Circle 1 can still change radius"
        }
        (Path::Worker, true) => {
            "Sketch 1 has 189 degrees of freedom left. Circle 1 can still change radius"
        }
    }
}

// (stored value, stored text, the entire edit answer before the sketch state).
// The vertical line has its foot fixed at (20,20), so no distance to the
// origin below 20 is possible. Its tip starts at (20,37), sqrt(1769) mm.
fn receipt(text: &str) -> (f64, &'static str, &'static str) {
    match text {
       "3" | " 3" | "+3" | "(3)" | "03" => (3.,"3","Length 1 = 3 mm"),
       ".3" | ",3" => (0.3,"0.3","Length 1 = 0.3 mm"),
       "13" => (13.,"13","Length 1 = 13 mm"),
       "23" => (23.,"23","Length 1 = 23 mm"),
       "33" => (33.,"33","Length 1 = 33 mm"),
       "43" => (43.,"43","Length 1 = 43 mm"),
       "53" => (53.,"53","Length 1 = 53 mm"),
       "63" => (63.,"63","Length 1 = 63 mm"),
       "73" => (73.,"73","Length 1 = 73 mm"),
       "83" => (83.,"83","Length 1 = 83 mm"),
       "93" => (93.,"93","Length 1 = 93 mm"),
       "14"=>(14.,"14","Length 1 = 14 mm"),
       "18"=>(18.,"18","Length 1 = 18 mm"),
       "0"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. Length must be finite and positive. Conflicts with Length 1 = 0 mm"),
       "-3"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. Length must be finite and positive. Conflicts with Length 1 = -3 mm"),
       "abc"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. \"abc\" is not a number"),
       "1/0"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. '1/0': cannot divide by zero"),
       "12"=>(42.059482,"42.059482","Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold. Conflicts with Vertical: Line 1, Fix: Point 1, Distance 1 = 12 mm"),
       "0.000000001"=>(1e-9,"0","Length 1 = 0 mm"),
       "12.3456789"=>(12.3456789,"12.345679","Length 1 = 12.345679 mm"),
       _=>unreachable!()
    }
}
fn refused(text: &str) -> bool {
    matches!(text, "0" | "-3" | "abc" | "1/0" | "12")
}
fn answer(text: &str, path: Path, by: SendBy, pick: bool) -> String {
    let (_, stored, words) = receipt(text);
    let tail=match by{
        SendBy::Return|SendBy::Tab=>String::new(),
        SendBy::Click if pick => ". No outline selected".into(),
        SendBy::Click=>". Nothing to dimension here. Dimension: click a round curve for size, or pick a point or line for distance or angle. Click a line then empty space for length.".into(),
        SendBy::Save|SendBy::Shortcut if refused(text)=>format!(". Kept {stored}. Saved <file>"),
        SendBy::Save|SendBy::Shortcut=>". Saved <file>".into(),
        SendBy::Command=>". Close cancelled".into()
    };
    format!("{words}. {}{tail}", state(path, text == "12"))
}
fn bar(w: &Win) -> String {
    w.bar().replace(w.path.to_str().unwrap(), "<file>")
}
fn disk(w: &Win) -> Vec<f64> {
    saved(w).into_iter().map(|(_, v)| v).collect()
}

fn opening(w: &Win, path: Path, blocked: bool, standing: bool, f: &mut Vec<String>) {
    let (name, stored, value) = if blocked {
        ("Distance", "42.059482", 42.059482)
    } else {
        ("Length", "10", 10.)
    };
    let draft = if standing { "18" } else { stored };
    let instruction = if standing {
        "Size has “18”. Press Return to use it, or Escape to keep"
    } else {
        "Type its value and press Return, or Escape to keep"
    };
    check(f, "opening Value", w.value_text().as_deref(), Some(draft));
    check(
        f,
        "opening Size",
        w.size_text(),
        if standing { "18" } else { "" },
    );
    check(f, "opening focus", w.focus(), "Value");
    check(f, "opening selection", selected(w), draft);
    check(
        f,
        "opening bar",
        bar(w),
        format!(
            "{name} 1 = {stored} mm. {instruction} {stored}. {}",
            state(path, blocked)
        ),
    );
    check(
        f,
        "before submission",
        now(w).into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
        vec![value],
    );
}

fn submit(
    w: &mut Win,
    path: Path,
    source: Typed,
    text: &str,
    by: SendBy,
    pick: bool,
    f: &mut Vec<String>,
) {
    check(f, "typed Value", w.value_text().as_deref(), Some(text));
    check(f, "typed Size", w.size_text(), text);
    w.worker_seen = 0;
    super::ask::ENDS.with(|v| v.borrow_mut().clear());
    by.send(w);
    let (value, stored, _) = receipt(text);
    let retry = by.reason() == End::Answered && refused(text);
    let expected = if retry { vec![] } else { vec![by.reason()] };
    check(
        f,
        "ends",
        super::ask::ENDS.with(|e| e.borrow().clone()),
        expected,
    );
    check(f, "worker_seen", w.worker_seen > 0, path == Path::Worker);
    check(f, "answer", bar(w), answer(text, path, by, pick));
    check(
        f,
        "Value",
        w.value_text().as_deref(),
        if by == SendBy::Click {
            None
        } else if retry {
            Some(text)
        } else {
            Some(stored)
        },
    );
    check(f, "Size", w.size_text(), if retry { text } else { "" });
    check(
        f,
        "focus",
        w.focus(),
        if retry {
            if source == Typed::Size {
                "Size"
            } else {
                "Value"
            }
        } else {
            "view"
        },
    );
    check(f, "ask open", w.app.ask().is_some(), retry);
    if retry {
        check(f, "selected", selected(w), text);
        w.click_size();
        check(f, "refocused Size", w.size_text(), text);
        check(f, "refocused Value", w.value_text().as_deref(), Some(text));
    }
    if !by.saves() {
        w.save();
    }
    check(f, "file", disk(w), vec![value]);
}

// A selected label in Pick leaves the canvas listening and the ask open.
fn label(m: &Made, standing: &str) -> Win {
    let mut w = placed_length(m, standing);
    w.press_label(2, false);
    w
}
fn placed_length(m: &Made, standing: &str) -> Win {
    let mut w = Win::open(m);
    w.click([25., 20.], None, false, false);
    if !standing.is_empty() {
        w.click_size();
        w.type_text(standing);
    }
    w.press(ids!(sketch_dimension));
    w.draw();
    w
}

// Letters alone leave the ask untouched. The key or command that follows
// acts on the selection, with no edit to send to either solver.
fn letters(w: &mut Win, draft: &str, by: SendBy, f: &mut Vec<String>) {
    let label = "Length 1 = 10 mm";
    check(f, "before", w.value_text().as_deref(), Some("10"));
    check(f, "before Size", w.size_text(), draft);
    w.worker_seen = 0;
    ask::ENDS.with(|e| e.borrow_mut().clear());
    by.send(w);
    let ends = match by {
        SendBy::Save | SendBy::Shortcut => vec![End::TakenBySave],
        SendBy::Click => vec![End::Deselected],
        SendBy::Return | SendBy::Tab | SendBy::Command => vec![],
    };
    check(f, "ends", ask::ENDS.with(|e| e.borrow().clone()), ends);
    let words = match by {
        SendBy::Return => "A line outline needs at least three corners",
        SendBy::Tab => label,
        SendBy::Click => "No outline selected",
        SendBy::Save | SendBy::Shortcut => "Saved <file>",
        SendBy::Command => "Close cancelled",
    };
    check(f, "bar", bar(w), words);
    check(f, "focus", w.focus(), "view");
    check(
        f,
        "Value",
        w.value_text().as_deref(),
        (by != SendBy::Click).then_some("10"),
    );
    check(
        f,
        "Size",
        w.size_text(),
        if matches!(by, SendBy::Return | SendBy::Tab | SendBy::Command) {
            draft
        } else {
            ""
        },
    );
    check(f, "worker", w.worker_seen, 0);
    if !by.saves() {
        w.save();
    }
    check(f, "disk", disk(w), vec![10.]);
}

fn canvas(m: &Made, path: Path, standing: bool, text: &str, by: SendBy) -> Vec<String> {
    let mut f = vec![];
    let blocked = text == "12";
    if standing {
        // Type immediately after placement, before the frame giving Value
        // the focus. These keys (even letters) belong to the selected Value.
        let mut w = Win::open(m);
        w.press(ids!(sketch_dimension));
        w.click_size();
        w.type_text("18");
        for p in if blocked {
            [[20., 37.], [0., 0.]]
        } else {
            [[25., 20.], [25., 12.]]
        } {
            w.click(p, None, false, false);
        }
        check(&mut f, "awaiting Value", w.app.dimension_value_focus, true);
        check(
            &mut f,
            "standing Value",
            w.value_text().as_deref(),
            Some("18"),
        );
        check(&mut f, "standing Size", w.size_text(), "18");
        let (name, stored, number) = if blocked {
            ("Distance", "42.059482", 42.059482)
        } else {
            ("Length", "10", 10.)
        };
        check(&mut f,"opening bar",bar(&w),format!("{name} 1 = {stored} mm. Size has “18”. Press Return to use it, or Escape to keep {stored}. {}",state(path,blocked)));
        check(
            &mut f,
            "stored before frame",
            now(&w).into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
            vec![number],
        );
        check(&mut f, "focus at first key", w.focus(), "view");
        w.type_text(text);
        w.draw();
        submit(&mut w, path, Typed::Canvas, text, by, false, &mut f);
    } else {
        let mut w = if blocked {
            let mut w = open_specimen(m, true, false);
            opening(&w, path, true, false, &mut f);
            w.canvas();
            w
        } else {
            let mut w = placed_length(m, "");
            opening(&w, path, false, false, &mut f);
            w.press_label(2, false);
            w
        };
        check(&mut f, "canvas", w.focus(), "view");
        check(&mut f, "ask", w.app.ask().is_some(), true);
        w.type_text(text);
        if text == "abc" {
            letters(&mut w, "", by, &mut f);
        } else {
            submit(&mut w, path, Typed::Canvas, text, by, !blocked, &mut f);
        }
    }
    f
}
#[test]
fn every_opening_source_draft_send_and_path() {
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        let free = specimen(path == Path::Worker, false);
        let held = specimen(path == Path::Worker, true);
        for standing in [false, true] {
            for &source in Typed::ALL {
                for text in INPUTS {
                    for &by in End::ALL.iter().copied().flat_map(sends) {
                        made += 1;
                        catch(
                            format!("{path:?} standing={standing} {source:?} {text} {by:?}"),
                            &mut red,
                            || {
                                let blocked = text == "12";
                                let m = if blocked { &held } else { &free };
                                if source == Typed::Canvas {
                                    return canvas(m, path, standing, text, by);
                                }
                                let mut f = vec![];
                                let mut w = open_specimen(m, blocked, standing);
                                opening(&w, path, blocked, standing, &mut f);
                                type_in(&mut w, source, text);
                                submit(&mut w, path, source, text, by, false, &mut f);
                                f
                            },
                        );
                    }
                }
            }
        }
    }
    report("product", made, red);
}

// The other reachable order: leaving an unchanged draft takes nothing.
// Even a single label click now leaves Size standing and the canvas free.
#[test]
fn equal_standing_draft() {
    let mut red = vec![];
    let mut made = 0;
    for &path in Path::ALL {
        let free = specimen(path == Path::Worker, false);
        let held = specimen(path == Path::Worker, true);
        for text in INPUTS {
            for &by in End::ALL.iter().copied().flat_map(sends) {
                made += 1;
                catch(format!("{path:?} {text} {by:?}"), &mut red, || {
                    let mut f = vec![];
                    let blocked = text == "12";
                    let mut w = if blocked {
                        let mut w = Win::open(&held);
                        w.press(ids!(sketch_dimension));
                        w.click_size();
                        w.type_text("42.059482");
                        w.click([20., 37.], None, false, false);
                        w.click([0., 0.], None, false, false);
                        w.draw();
                        w.canvas();
                        w
                    } else {
                        label(&free, "10")
                    };
                    let stored = if blocked { "42.059482" } else { "10" };
                    check(&mut f, "standing Size", w.size_text(), stored);
                    check(
                        &mut f,
                        "standing Value",
                        w.value_text().as_deref(),
                        Some(stored),
                    );
                    check(&mut f, "canvas", w.focus(), "view");
                    check(&mut f, "ask", w.app.ask().is_some(), true);
                    w.type_text(text);
                    if text == "abc" {
                        letters(&mut w, stored, by, &mut f);
                    } else {
                        submit(&mut w, path, Typed::Canvas, text, by, !blocked, &mut f);
                    }
                    f
                });
            }
        }
    }
    report("equal draft", made, red);
}

#[test]
fn printable_starters() {
    use crate::field_number::{read_value, Quantity};
    let m = specimen(false, false);
    let mut red = vec![];
    for c in ' '..='~' {
        let mut w = label(&m, "");
        let event = Event::TextInput(TextInputEvent {
            input: c.to_string(),
            ..Default::default()
        });
        let took = w.app.ask_window_event(&mut w.cx, &event);
        let reads = ["3", "3)"]
            .iter()
            .any(|suffix| read_value(&format!("{c}{suffix}"), Quantity::Length).is_ok());
        if reads != took {
            red.push(format!(
                "RED first U+{:04X}: {c:?} reader {reads}, canvas {took}",
                c as u32
            ));
        }
    }
    report("printable", 95, red);
}

#[test]
fn first_key() {
    let mut red = vec![];
    let mut made = 0;
    for &path in Path::ALL {
        let m = specimen(path == Path::Worker, false);
        for keys in [
            "03", "13", "23", "33", "43", "53", "63", "73", "83", "93", ".3", ",3", "-3", "+3",
            "(3)", " 3", "f3", "q3", "a3",
        ] {
            made += 1;
            catch(format!("{path:?} {keys:?}"), &mut red, || {
                let mut f = vec![];
                let mut w = label(&m, "");
                let letter = keys.starts_with(char::is_alphabetic);
                let mut typed = String::new();
                for c in keys.chars() {
                    w.type_text(&c.to_string());
                    if c.is_alphabetic() {
                        check(&mut f, "letter", w.size_text(), "");
                        check(
                            &mut f,
                            "command",
                            bar(&w),
                            match c {
                                'f' => "Fit to view",
                                'q' => "Pick: click an outline to edit it",
                                _ => "Length 1 = 10 mm",
                            },
                        );
                    } else {
                        typed.push(c);
                        check(
                            &mut f,
                            "prefix Value",
                            w.value_text().as_deref(),
                            Some(typed.as_str()),
                        );
                        check(&mut f, "prefix Size", w.size_text(), typed.as_str());
                    }
                }
                submit(
                    &mut w,
                    path,
                    Typed::Canvas,
                    if letter { "3" } else { keys },
                    SendBy::Return,
                    true,
                    &mut f,
                );
                f
            });
        }
    }
    report("first key", made, red);
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Before {
    LineTool,
    BeforePick,
    AfterPick,
    SaveBetween,
    PicksFirst,
    DoubleClick,
}
#[test]
fn pending_size_at_each_opening() {
    use Before::*;
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        let m = specimen(path == Path::Worker, false);
        for before in [
            LineTool,
            BeforePick,
            AfterPick,
            SaveBetween,
            PicksFirst,
            DoubleClick,
        ] {
            // A tool change clears the field. There is no retained 18 to send then.
            for by in End::ALL
                .iter()
                .copied()
                .flat_map(sends)
                .copied()
                .map(Some)
                .chain([None])
            {
                made += 1;
                catch(format!("{path:?} {before:?} {by:?}"), &mut red, || {
                    let mut f = vec![];
                    let mut w = Win::open(&m);
                    match before {
                        LineTool => w.press(ids!(sketch_line)),
                        PicksFirst => w.click([25., 20.], None, false, false),
                        DoubleClick => {
                            place_at(&mut w, [25., 20.]);
                            w.key(KeyCode::Escape, false);
                            w.press(ids!(sketch_pick));
                        }
                        AfterPick | BeforePick | SaveBetween => {
                            w.press(ids!(sketch_dimension));
                            if before == AfterPick {
                                w.click([25., 20.], None, false, false);
                            }
                        }
                    }
                    w.click_size();
                    w.type_text("18");
                    check(&mut f, "standing Size", w.size_text(), "18");
                    if before == SaveBetween {
                        w.save();
                        check(&mut f, "Size after Save", w.size_text(), "18");
                        check(&mut f, "before length", disk(&w), vec![] as Vec<f64>);
                    }
                    match before {
                        DoubleClick => {
                            w.click([25., 20.], Some(2), false, false);
                            w.click([25., 20.], Some(2), false, true);
                        }
                        PicksFirst => w.press(ids!(sketch_dimension)),
                        _ => {
                            if before == LineTool {
                                w.press(ids!(sketch_dimension));
                                check(&mut f, "tool change", w.size_text(), "");
                            }
                            if before != AfterPick {
                                w.click([25., 20.], None, false, false);
                            }
                            w.click([25., 12.], None, false, false);
                        }
                    }
                    w.draw();
                    opening(&w, path, false, before != LineTool, &mut f);
                    if let Some(by) = by {
                        if before == LineTool {
                            by.send(&mut w);
                            if !by.saves() {
                                w.save();
                            }
                            check(&mut f, "tool change file", disk(&w), vec![10.]);
                        } else {
                            submit(
                                &mut w,
                                path,
                                Typed::Value,
                                "18",
                                by,
                                matches!(before, PicksFirst | DoubleClick),
                                &mut f,
                            );
                        }
                    } else {
                        w.key(KeyCode::Escape, false);
                        check(
                            &mut f,
                            "kept",
                            bar(&w),
                            format!("Length 1 kept at 10 mm. {}", state(path, false)),
                        );
                        check(&mut f, "kept Value", w.value_text().as_deref(), Some("10"));
                        check(&mut f, "cleared Size", w.size_text(), "");
                        w.save();
                        check(&mut f, "Escape file", disk(&w), vec![10.]);
                    }
                    f
                });
            }
        }
    }
    report("openings", made, red);
}
