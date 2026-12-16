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
        fill_to_worker(&mut doc, s);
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
// A digit on the canvas goes to Value. A minus or a letter does not start an edit there.
// With a standing draft, leaving the fields for the canvas takes it (law 5), so there
// is no such open ask. These are the only skipped combinations.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SendBy {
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
    fn send(self, w: &mut Win) {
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
fn sends(end: End) -> &'static [SendBy] {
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
       "14"=>(14.,"14","Length 1 = 14 mm"),
       "18"=>(18.,"18","Length 1 = 18 mm"),
       "0"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. Length must be finite and positive. Conflicts with Length 1 = 0 mm"),
       "-3"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. Length must be finite and positive. Conflicts with Length 1 = -3 mm"),
       "abc"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. \"abc\" is not a number"),
       "1/0"=>(10.,"10","Length 1 stays 10 mm. Related constraints: Horizontal: Line 1. '1/0': cannot divide by zero"),
       "12"=>(42.059482,"42.059482","Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold. Conflicts with Vertical: Line 1, Fix: Point 1, Distance 1 = 12 mm"),
       "0.000000001"=>(1e-9,"0.000000001","Length 1 = 0.000000001 mm"),
       "12.3456789"=>(12.3456789,"12.3456789","Length 1 = 12.3456789 mm"),
       _=>unreachable!()
    }
}
fn answer(text: &str, path: Path, by: SendBy, pick: bool) -> String {
    let (_, stored, words) = receipt(text);
    let tail=match by{
        SendBy::Return|SendBy::Tab=>String::new(),
        SendBy::Click if pick => ". No outline selected".into(),
        SendBy::Click=>". Nothing to dimension here. Dimension: click a round curve for size, or pick a point or line for distance or angle. Click a line then empty space for length.".into(),
        SendBy::Save|SendBy::Shortcut if text!=stored=>format!(". Kept {stored}. Saved <file>"),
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
    let retry = by.reason() == End::Answered && stored != text;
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

#[test]
fn every_opening_source_draft_send_and_path() {
    let mut red = Vec::new();
    let mut made = 0;
    let mut omitted = 0;
    for &path in Path::ALL {
        let free = specimen(path == Path::Worker, false);
        let held = specimen(path == Path::Worker, true);
        for standing in [false, true] {
            for &source in Typed::ALL {
                for text in INPUTS {
                    for &by in End::ALL.iter().copied().flat_map(sends) {
                        if source == Typed::Canvas && (standing || matches!(text, "abc" | "-3")) {
                            omitted += 1;
                            continue;
                        }
                        made += 1;
                        catch(
                            format!("{path:?} standing={standing} {source:?} {text} {by:?}"),
                            &mut red,
                            || {
                                let mut f = vec![];
                                let blocked = text == "12";
                                let mut w = open_specimen(
                                    if blocked { &held } else { &free },
                                    blocked,
                                    standing,
                                );
                                opening(&w, path, blocked, standing, &mut f);
                                match source {
                                    Typed::Size => w.click_size(),
                                    Typed::Value => (),
                                    Typed::Canvas => {
                                        w.press(ids!(view_fit));
                                        let view = w.app.ui.widget(&w.cx, ids!(viewport)).area();
                                        let blur = w.focus_to(view);
                                        if !blur.is_empty() {
                                            w.event(Event::Actions(blur));
                                        }
                                        check(&mut f, "canvas before typing", w.focus(), "view");
                                    }
                                }
                                w.type_text(text);
                                submit(&mut w, path, source, text, by, false, &mut f);
                                f
                            },
                        );
                    }
                }
            }
        }
    }
    eprintln!("product omitted {omitted} canvas inputs");
    report("product", made, red);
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
