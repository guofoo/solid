//! N-393: the tables of an ask's end (law A), its one text (law B), its displayed numbers (law C) and
//! what a click takes (law 5, completed), each generated from its lists, on real documents, through
//! the window of `ask_table` (`Win`), asserting on the file Save writes, the bar, the focus and the
//! fields.
//!
//! - **Ends.** Every reason an ask ends, by where its text was typed (Value or Size), on both paths
//!   of an answer (settled at once on a small sketch; solved on the sketch worker on one of
//!   `dimension_edit::LARGE_SKETCH` curves, which the window shows by holding a worker's edit,
//!   `Win::worker_seen`). After each end: the fields hold no text of it; a digit on the canvas and
//!   a Save write the value the end left; a second placement and a Return in Size keep the second
//!   dimension's placed value.
//! - **Clicks.** Each thing a click can land on, with text typed in Value or in Size, on both
//!   paths: the text is taken first, the bar begins with what became of it, and the click then does
//!   what it does with no ask open.
//! - **Numbers.** 0.000000001 and 12.3456789 in the ask's four sentences, against literals.
//! - **The reviewer's sequences** (review BN), each as its own cell.
use super::ask_table::{
    curve_ids, dims, fill_to_worker, new_curve, plain, Made, Win, EMPTY, FREE_PLACES,
};
use super::*;
use makepad_widgets::*;
use solid_engine::Outline;
use solid_model::Document;

use super::ask::{AskEnd as End, Click as Target, EditPath as Path, Source as Typed};
const ASK: &str = "Type its value and press Return, or Escape to keep";
mod product;
use product::check;

/// Two lines and a circle (Line 1 from (20, 20) to (30, 20), Line 2 from (20, 40) to (40, 40), the
/// circle of radius 10 at (-30, -30)), on the worker's path with small circles added.
fn lines(path: Path) -> Made {
    let (mut doc, sketch, ids) = plain(&["l1", "l2", "circle"], FREE_PLACES);
    if path == Path::Worker {
        fill_to_worker(&mut doc, sketch);
    }
    Made {
        json: doc.to_json(),
        sketch,
        ids,
        part: false,
    }
}

/// The dimension added since `before`.
fn added(win: &Win, before: &[(u32, f64)]) -> Option<u32> {
    dims(&win.app.s.doc, win.sketch)
        .iter()
        .map(|d| d.0)
        .find(|k| !before.iter().any(|b| b.0 == *k))
}

/// A dimension placed with the Dimension tool on the curve at `at`: a second click places the
/// label where the bar asks for it. The frame after it gives Value the focus.
fn place_at(win: &mut Win, at: P2) -> Option<u32> {
    if win.tool() != Some(SketchTool::Dimension) {
        win.press(ids!(sketch_dimension));
    }
    let before = dims(&win.app.s.doc, win.sketch);
    win.click(at, None, false, false);
    // A line waits for a place for its label; a dimension about a centreline asks for one.
    if added(win, &before).is_none() {
        win.click([at[0], at[1] - 8.], None, false, false);
    }
    win.draw();
    added(win, &before)
}

fn saved(win: &Win) -> Vec<(u32, f64)> {
    dims(
        &Document::from_json(&std::fs::read_to_string(&win.path).unwrap()).unwrap(),
        win.sketch,
    )
}

fn now(win: &Win) -> Vec<(u32, f64)> {
    dims(
        &Document::from_json(&win.app.s.doc.to_json()).unwrap(),
        win.sketch,
    )
}

fn type_in(win: &mut Win, typed: Typed, text: &str) {
    if typed == Typed::Size {
        win.click_size();
    }
    win.type_text(text);
}

/// Faults of a run of cells: "RED cell: why", printed, and the count of red cells asserted.
fn report(name: &str, made: usize, red: Vec<String>) {
    let cells: std::collections::BTreeSet<_> = red
        .iter()
        .map(|l| l.split(':').next().unwrap().to_owned())
        .collect();
    for line in &red {
        eprintln!("{line}");
    }
    eprintln!("CELLS {name}: {made} made, {} red", cells.len());
    assert!(
        red.is_empty(),
        "{name}: {} of {made} cells red",
        cells.len()
    );
}

fn catch(cell: String, red: &mut Vec<String>, run: impl FnOnce() -> Vec<String>) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(faults) => red.extend(faults.into_iter().map(|f| format!("RED {cell}: {f}"))),
        Err(panic) => {
            let why = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default();
            red.push(format!("RED {cell}: the cell failed: {why}"));
        }
    }
}

// --- Ends. ---

// A gesture with no edit can end the ask by changing the selection or the document.
// With text, the same gesture first commits on blur. That is the one recorded reason.
// A blank click takes no text. A close without text leaves the selection and ask
// intact, so follow Cancel with Escape, checking both steps.
fn end_cell(path: Path, end: End, field: Typed, typed: bool) -> Vec<String> {
    let made = lines(path);
    let mut w = Win::open(&made);
    let mut f = Vec::new();
    let at = w.on(made.ids.l1);
    let length = place_at(&mut w, at).unwrap();
    if !w.bar().contains(ASK) {
        f.push(format!("no ask: {}", w.bar()));
    }
    if field == Typed::Size {
        w.click_size();
    }
    if typed {
        w.type_text("14");
    }
    w.worker_seen = 0;
    super::ask::ENDS.with(|e| e.borrow_mut().clear());
    let mut first = None;
    match end {
        End::Answered => w.key(
            if field == Typed::Size {
                KeyCode::ReturnKey
            } else {
                KeyCode::Tab
            },
            false,
        ),
        End::Kept => w.key(KeyCode::Escape, false),
        End::TakenByClick | End::Deselected => w.click(EMPTY, None, false, false),
        End::TakenBySave => w.save(),
        End::TakenByCommand => {
            w.close_and_cancel();
            if !typed {
                check(
                    &mut f,
                    "untouched command ends",
                    super::ask::ENDS.with(|e| e.borrow().len()),
                    0,
                );
                w.key(KeyCode::Escape, false);
            }
        }
        End::Deleted => {
            w.press(ids!(view_fit));
            first = Some(w.bar());
            w.key(KeyCode::Delete, false);
        }
        End::Undone => w.press(ids!(undo)),
        End::SketchLeft => w.press(ids!(finish_sketch)),
        End::AnotherAsk => {
            let at = w.on(made.ids.circle);
            place_at(&mut w, at);
        }
    }
    let reason = match (end, typed) {
        (End::TakenByClick, false) => End::Deselected,
        (End::TakenByCommand, false) => End::Kept,
        (
            End::Deselected | End::Deleted | End::Undone | End::SketchLeft | End::AnotherAsk,
            true,
        ) => End::TakenByClick,
        _ => end,
    };
    let ended = super::ask::ENDS.with(|e| e.borrow().clone());
    check(&mut f, "reason", ended, vec![reason]);
    let took = typed && end != End::Kept;
    check(
        &mut f,
        "worker",
        w.worker_seen > 0,
        took && path == Path::Worker,
    );
    let bar = first.unwrap_or_else(|| w.bar());
    let words = if reason == End::Kept {
        "Length 1 kept at 10 mm"
    } else if took {
        "Length 1 = 14 mm"
    } else if end == End::Answered {
        "Length 1 = 10 mm"
    } else {
        ""
    };
    if !bar.starts_with(words) {
        f.push(format!("expected {words:?} first in {bar:?}"));
    }
    let value = match end {
        End::Deleted => None,
        End::Undone => typed.then_some(10.),
        End::Kept => Some(10.),
        End::Answered
        | End::TakenByClick
        | End::TakenBySave
        | End::TakenByCommand
        | End::Deselected
        | End::SketchLeft
        | End::AnotherAsk => Some(if typed { 14. } else { 10. }),
    };
    check(&mut f, "Size after end", w.size_text(), "");
    if w.picked() == [Pick::Label(length)] {
        check(
            &mut f,
            "Value after end",
            w.value_text().as_deref(),
            value.map(|v| if v == 14. { "14" } else { "10" }),
        );
    }
    if end == End::AnotherAsk {
        if !w
            .bar()
            .contains("Diameter 1 = 20 mm. Type its value and press Return, or Escape to keep 20.")
        {
            f.push(w.bar());
        }
        w.key(KeyCode::Escape, false);
    } else if w.bar().contains(ASK) || w.focus() == "Value" {
        f.push(format!("still asking: {}", w.bar()));
    }
    if end == End::TakenBySave {
        check(&mut f, "first Save", lookup(&saved(&w), length), value);
    }
    if end == End::Deselected {
        w.press(ids!(sketch_pick));
        w.select_label(length);
        check(&mut f, "reselected", w.picked(), vec![Pick::Label(length)]);
        if w.bar().contains(ASK) {
            f.push(w.bar());
        }
    }
    w.type_text("4");
    w.save();
    check(&mut f, "file after 4", lookup(&saved(&w), length), value);
    if end == End::SketchLeft {
        w.app.pick(&mut w.cx, Some(w.sketch), false);
        w.app.command(
            &mut w.cx,
            crate::Command::Sketch(crate::features::SketchCommand::Edit),
        );
        w.draw();
    }
    if end == End::Deselected {
        w.click(EMPTY, None, false, false);
    }
    let at = w.on(made.ids.l2);
    if let Some(second) = place_at(&mut w, at) {
        w.click_size();
        w.key(KeyCode::ReturnKey, false);
        w.save();
        let file = saved(&w);
        check(&mut f, "first after Size", lookup(&file, length), value);
        check(
            &mut f,
            "second after Size",
            lookup(&file, second),
            Some(20.),
        );
    } else {
        f.push(format!("missing second placement: {}", w.bar()));
    }
    f
}

#[test]
fn every_end_of_an_ask_by_where_it_was_typed_on_both_paths() {
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        for &end in End::ALL {
            for field in fields() {
                for typed in [false, true] {
                    made += 1;
                    catch(
                        format!("{path:?} {end:?} {field:?} typed={typed}"),
                        &mut red,
                        || end_cell(path, end, field, typed),
                    );
                }
            }
        }
    }
    report("ends", made, red);
}

// Only the two text fields can have the focus for these exits. Canvas input
// goes to Value on the first digit and is exercised by the product below.
fn fields() -> impl Iterator<Item = Typed> {
    Typed::ALL.iter().copied().filter(|field| match field {
        Typed::Value | Typed::Size => true,
        Typed::Canvas => false,
    })
}

/// Line 1 with Length 1 = 10, a circle with Diameter 1 = 20 and a free circle of radius 12 at
/// (30, -30), made by the model; on the worker's path with small circles added inside the same
/// extent, so that the view is drawn at the same scale on both paths. (With `fill_to_worker`'s
/// circles far away the view is wider, Diameter 1's label lies on its own circle, and a single
/// click there picks the circle, as it does on main with nothing asking.)
fn labels(path: Path) -> (Made, u32, u32, u32) {
    let (mut doc, s, ids) = plain(&["l1", "l2", "circle"], FREE_PLACES);
    doc.sketch_constrain_dimension(s, Constraint::Length(ids.l1, 10.), None)
        .unwrap();
    doc.sketch_constrain_dimension(s, Constraint::Diameter(ids.circle, 20.), None)
        .unwrap();
    let known = curve_ids(&doc, s);
    doc.sketch_add(
        s,
        Outline::Circle {
            center: [30., -30.],
            radius: 12.,
        },
    )
    .unwrap();
    let free = new_curve(&doc, s, &known);
    if path == Path::Worker {
        let mut i = 0;
        while !crate::dimension_edit::large(crate::features::sketch(&doc, s).unwrap()) {
            doc.sketch_add(
                s,
                Outline::Circle {
                    center: [-40. + 2. * f64::from(i % 16), 26. + 2. * f64::from(i / 16)],
                    radius: 0.5,
                },
            )
            .unwrap();
            i += 1;
        }
    }
    let ds = dims(&doc, s);
    let length = ds.iter().find(|d| d.1 == 10.).unwrap().0;
    let diameter = ds.iter().find(|d| d.1 == 20.).unwrap().0;
    (
        Made {
            json: doc.to_json(),
            sketch: s,
            ids,
            part: false,
        },
        length,
        diameter,
        free,
    )
}

fn click_cell(path: Path, target: Target, typed: Typed) -> Vec<String> {
    let (made, length, diameter, free) = labels(path);
    let mut win = Win::open(&made);
    let mut f = Vec::new();
    win.draw();
    if target == Target::Curve {
        win.press(ids!(sketch_dimension));
    }
    win.press_label(length, false);
    win.press_label(length, true);
    win.draw();
    if !win.bar().starts_with("Length 1 = 10 mm. Type its value") {
        f.push(format!("no ask by the double click: {}", win.bar()));
    }
    type_in(&mut win, typed, "14");
    win.worker_seen = 0;
    let state = match path {
        Path::AtOnce => "Sketch 1 has 16 degrees of freedom left. Circle 2 can still change radius",
        Path::Worker => {
            "Sketch 1 has 193 degrees of freedom left. Circle 2 can still change radius"
        }
    };
    let receipt = format!("Length 1 = 14 mm. {state}");
    let (picked, words, focus, value) = match target {
        Target::Empty => {
            win.click(EMPTY, None, false, false);
            (
                vec![],
                format!("{receipt}. No outline selected"),
                "view",
                None,
            )
        }
        Target::Curve => {
            let at = win.on(free);
            place_at(&mut win, at);
            let next = match path {
                Path::AtOnce => "Sketch 1 has 15 degrees of freedom left. Point 1 can still move",
                Path::Worker => {
                    "Sketch 1 has 192 degrees of freedom left. Circle 3 can still change radius"
                }
            };
            (vec![Pick::Label(3)],format!("Length 1 = 14 mm. Diameter 2 = 24 mm. Type its value and press Return, or Escape to keep 24. {next}"),"Value",Some("24"))
        }
        Target::LabelOnce => {
            win.press_label(diameter, false);
            (
                vec![Pick::Label(2)],
                format!("{receipt}. Diameter 1 = 20 mm"),
                "view",
                Some("20"),
            )
        }
        Target::LabelTwice => {
            win.press_label(diameter, false);
            win.press_label(diameter, true);
            win.draw();
            (vec![Pick::Label(2)],format!("Length 1 = 14 mm. Diameter 1 = 20 mm. Type its value and press Return, or Escape to keep 20. {state}"),"Value",Some("20"))
        }
        Target::Button => {
            win.press(ids!(view_fit));
            (
                vec![Pick::Label(1)],
                format!("{receipt}. Fit to view"),
                "none",
                Some("14"),
            )
        }
        Target::TreeRow => {
            win.tree_row(made.sketch);
            (vec![Pick::Label(1)], receipt, "none", Some("14"))
        }
    };
    check(&mut f, "bar", win.bar(), words);
    check(&mut f, "focus", win.focus(), focus);
    check(&mut f, "Value", win.value_text().as_deref(), value);
    check(
        &mut f,
        "first length",
        lookup(&now(&win), length),
        Some(14.),
    );
    if win.picked() != picked {
        f.push(format!(
            "the click picked {:?}, not {picked:?}",
            win.picked()
        ));
    }
    if (win.worker_seen > 0) != (path == Path::Worker) {
        f.push(format!(
            "the path: {} inputs held a worker's edit on the {path:?} path",
            win.worker_seen
        ));
    }
    if win.size_text() != "" {
        f.push(format!("Size holds {:?} after the click", win.size_text()));
    }
    let opens = matches!(target, Target::Curve | Target::LabelTwice);
    if opens != (win.focus() == "Value") {
        f.push(format!("the focus is with {} after the click", win.focus()));
    }
    // No ask of Length 1 is open: a digit on the canvas and Save leave it at 14.
    win.type_text("4");
    win.save();
    let file = saved(&win);
    check(&mut f, "first length", lookup(&file, length), Some(14.));
    check(
        &mut f,
        "first diameter",
        lookup(&file, diameter),
        Some(if target == Target::LabelTwice {
            4.
        } else {
            20.
        }),
    );
    if target == Target::Curve {
        check(&mut f, "next diameter", lookup(&file, 3), Some(4.));
    }
    f
}

#[test]
fn every_click_with_text_typed_takes_it_first_on_both_paths() {
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        for &target in Target::ALL {
            for typed in fields() {
                made += 1;
                catch(format!("{path:?} {target:?} {typed:?}"), &mut red, || {
                    click_cell(path, target, typed)
                });
            }
        }
    }
    report("clicks", made, red);
}

// --- Numbers (law C). ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sentence {
    Ask,
    Reached,
    Kept,
    Stays,
}
const SENTENCES: [Sentence; 4] = [
    Sentence::Ask,
    Sentence::Reached,
    Sentence::Kept,
    Sentence::Stays,
];
const NUMBERS: [&str; 2] = ["0.000000001", "12.3456789"];

/// Each sentence's first words for each stored number, written by hand.
fn literal(sentence: Sentence, number: &str) -> &'static str {
    match (sentence, number) {
        (Sentence::Ask, "0.000000001") => "Length 1 = 0 mm. Type its value and press Return, or Escape to keep 0.",
        (Sentence::Ask, _) => "Length 1 = 12.345679 mm. Type its value and press Return, or Escape to keep 12.345679.",
        (Sentence::Reached, "0.000000001") => "Length 1 = 0 mm.",
        (Sentence::Reached, _) => "Length 1 = 12.345679 mm.",
        (Sentence::Kept, "0.000000001") => "Length 1 kept at 0 mm.",
        (Sentence::Kept, _) => "Length 1 kept at 12.345679 mm.",
        (Sentence::Stays, "0.000000001") => "Length 1 stays 0 mm.",
        (Sentence::Stays, _) => "Length 1 stays 12.345679 mm.",
    }
}

/// N-396. The field, label and receipt agree.
fn drawn(number: &str) -> &'static str {
    if number == "12.3456789" {
        "12.345679"
    } else {
        "0"
    }
}

fn number_cell(sentence: Sentence, number: &str) -> Vec<String> {
    let (mut doc, s, ids) = plain(&["l1"], FREE_PLACES);
    let stored: f64 = number.parse().unwrap();
    doc.sketch_constrain_dimension(s, Constraint::Length(ids.l1, 10.), None)
        .unwrap();
    let length = dims(&doc, s)[0].0;
    if sentence != Sentence::Reached {
        doc.sketch_set_dimension(s, length, stored).unwrap();
    }
    let mut win = Win::open(&Made {
        json: doc.to_json(),
        sketch: s,
        ids,
        part: false,
    });
    let mut f = Vec::new();
    win.draw();
    win.press_label(length, false);
    win.press_label(length, true);
    win.draw();
    match sentence {
        Sentence::Ask => {
            let shown = crate::edit_gate::tests_drawn_label(u64::from(length));
            if shown.as_deref() != Some(drawn(number)) {
                f.push(format!(
                    "the drawn label is {shown:?}, not {}",
                    drawn(number)
                ));
            }
        }
        Sentence::Reached => {
            win.type_text(number);
            win.key(KeyCode::ReturnKey, false);
        }
        Sentence::Kept => win.key(KeyCode::Escape, false),
        Sentence::Stays => {
            win.type_text("0");
            win.key(KeyCode::ReturnKey, false);
        }
    }
    let bar = win.bar();
    let words = literal(sentence, number);
    let extra = if sentence == Sentence::Stays {
        " Length must be finite and positive. Conflicts with Length 1 = 0 mm."
    } else {
        ""
    };
    check(
        &mut f,
        "bar",
        bar,
        format!("{words}{extra} Sketch 1 has 7 degrees of freedom left. Point 1 can still move"),
    );
    let expected = if sentence == Sentence::Stays || number == "0.000000001" {
        "0"
    } else {
        "12.345679"
    };
    check(&mut f, "Value", win.value_text().as_deref(), Some(expected));
    check(
        &mut f,
        "Size",
        win.size_text(),
        if sentence == Sentence::Stays { "0" } else { "" },
    );
    check(
        &mut f,
        "focus",
        win.focus(),
        if matches!(sentence, Sentence::Ask | Sentence::Stays) {
            "Value"
        } else {
            "view"
        },
    );
    win.save();
    check(
        &mut f,
        "saved length",
        lookup(&saved(&win), length),
        Some(stored),
    );
    f
}

#[test]
fn the_asks_sentences_give_the_stored_number_whole() {
    let mut red = Vec::new();
    let mut made = 0;
    for sentence in SENTENCES {
        for number in NUMBERS {
            made += 1;
            catch(format!("{sentence:?} {number}"), &mut red, || {
                number_cell(sentence, number)
            });
        }
    }
    report("numbers", made, red);
}

// N-487. The local and worker-sized documents hold more digits than
// the Value row. Read back the file, never the text used for display.
fn precision_window(path: Path, stored: f64) -> (Win, u32) {
    let (mut doc, sketch, ids) = plain(&["l1"], FREE_PLACES);
    doc.sketch_constrain_dimension(sketch, Constraint::Length(ids.l1, 10.), None).unwrap();
    let length = dims(&doc, sketch)[0].0;
    doc.sketch_set_dimension(sketch, length, stored).unwrap();
    if path == Path::Worker {
        fill_to_worker(&mut doc, sketch);
    }
    let mut w = Win::open(&Made { json: doc.to_json(), sketch, ids, part: false });
    let at = w.on(ids.l1);
    w.click(at, Some(length), false, false);
    w.click(at, Some(length), false, true);
    w.draw();
    assert!(w.app.ask().is_some(), "{}", w.bar());
    assert_eq!(lookup(&now(&w), length), Some(stored));
    w.worker_seen = 0;
    (w, length)
}

#[test]
fn untouched_ask_preserves_the_stored_digits_on_disk() {
    use product::SendBy;
    let mut cells = 0;
    for &path in Path::ALL {
        for (stored, shown) in [(1e-9, "0"), (12.3456789, "12.345679")] {
            for by in End::ALL.iter().copied().flat_map(product::sends).copied().map(Some)
                .chain([None]) {
                let (mut w, length) = precision_window(path, stored);
                assert_eq!(w.value_text().as_deref(), Some(shown));
                let edits = crate::dimension_edit::EDITS.get();
                match by {
                    Some(route) => route.send(&mut w),
                    None => w.key(KeyCode::Escape, false),
                }
                if !matches!(by, Some(SendBy::Save | SendBy::Shortcut)) {
                    w.save();
                }
                let on_disk = lookup(&saved(&w), length);
                eprintln!("untouched {path:?} {stored} {by:?} saved {on_disk:?}");
                assert_eq!(on_disk, Some(stored), "{path:?} {by:?}");
                assert_eq!(w.worker_seen, 0);
                assert_eq!(crate::dimension_edit::EDITS.get(), edits);
                assert!(w.app.ask().is_none());
                cells += 1;
            }
        }
    }
    assert_eq!(cells, 28);
}

#[test]
fn retyping_the_displayed_value_changes_the_saved_number() {
    for &path in Path::ALL {
        let (mut w, length) = precision_window(path, 12.3456789);
        assert_eq!(w.value_text().as_deref(), Some("12.345679"));
        // A single insertion can replace the selection with identical text.
        w.event(Event::TextInput(TextInputEvent { input: "12.345679".into(), ..Default::default() }));
        w.key(KeyCode::ReturnKey, false);
        assert!(!w.app.waiting_for_ask() && w.app.ask().is_none());
        assert_eq!(w.worker_seen > 0, path == Path::Worker);
        w.save();
        assert_eq!(lookup(&saved(&w), length), Some(12.345679));
    }
}

// --- Review BN's sequences. ---

/// Finding 1: 12 typed in Size and left; a click on the second line and a place opens Length 2's
/// ask at 20; Return in Size. The click took the 12 for Length 1 (law 5) and said so; Length 2
/// keeps 20.
#[test]
fn review_bn_1_a_number_typed_in_size_stays_with_its_dimension() {
    let made = lines(Path::AtOnce);
    let mut win = Win::open(&made);
    let at = win.on(made.ids.l1);
    let length1 = place_at(&mut win, at).unwrap();
    win.click_size();
    win.type_text("12");
    let at = win.on(made.ids.l2);
    win.click(at, None, false, false);
    assert!(
        win.bar().starts_with("Length 1 = 12 mm"),
        "the click on Line 2 said {:?}",
        win.bar()
    );
    win.click([at[0], at[1] - 8.], None, false, false);
    win.draw();
    let length2 = *dims(&win.app.s.doc, win.sketch)
        .iter()
        .map(|(k, _)| k)
        .find(|&&k| k != length1)
        .unwrap();
    assert_eq!(win.size_text(), "", "Size after the second placement");
    win.click_size();
    win.key(KeyCode::ReturnKey, false);
    win.save();
    let file = saved(&win);
    assert_eq!(
        (lookup(&file, length1), lookup(&file, length2)),
        (Some(12.), Some(20.)),
        "{}",
        win.bar()
    );
}

/// Finding 2: a sketch of 63 circles and a line (64 curves); 14 and Return, or Tab; a 9 typed on
/// the canvas and Save write 14.
#[test]
fn review_bn_2_an_answer_from_the_worker_ends_the_ask() {
    for key in [KeyCode::ReturnKey, KeyCode::Tab] {
        let (mut doc, s, ids) = plain(&["l1"], FREE_PLACES);
        fill_to_worker(&mut doc, s);
        let mut win = Win::open(&Made {
            json: doc.to_json(),
            sketch: s,
            ids,
            part: false,
        });
        let at = win.on(ids.l1);
        let length = place_at(&mut win, at).unwrap();
        win.type_text("14");
        win.key(key, false);
        assert!(win.worker_seen > 0, "{key:?}: the worker's path");
        assert!(
            win.bar().starts_with("Length 1 = 14 mm"),
            "{key:?}: {}",
            win.bar()
        );
        assert_eq!(win.focus(), "view", "{key:?}");
        win.type_text("9");
        win.save();
        assert_eq!(
            lookup(&saved(&win), length),
            Some(14.),
            "{key:?}: {}",
            win.bar()
        );
    }
}

/// Finding 3: 12 typed and Save clicked; a 3 on the canvas and Save write 12.
#[test]
fn review_bn_3_save_ends_the_ask() {
    let made = lines(Path::AtOnce);
    let mut win = Win::open(&made);
    let at = win.on(made.ids.l1);
    let length = place_at(&mut win, at).unwrap();
    win.type_text("12");
    win.press(ids!(save_doc));
    crate::tests::wait_for_file(&mut win.cx, &mut win.app);
    assert!(
        win.bar().contains("Length 1 = 12 mm") && win.bar().contains("Saved"),
        "{}",
        win.bar()
    );
    win.type_text("3");
    win.save();
    assert_eq!(lookup(&saved(&win), length), Some(12.), "{}", win.bar());
}

/// Finding 3: a diameter, 24 typed, Pick; a click on empty space; one click on its label; a 9 on
/// the canvas and Save write 24.
#[test]
fn review_bn_3_an_ask_is_not_found_again_by_selecting_its_label() {
    let made = lines(Path::AtOnce);
    let mut win = Win::open(&made);
    let at = win.on(made.ids.circle);
    let diameter = place_at(&mut win, at).unwrap();
    win.type_text("24");
    win.press(ids!(sketch_pick));
    win.click(EMPTY, None, false, false);
    assert!(win.picked().is_empty(), "{:?}", win.picked());
    win.press_label(diameter, false);
    assert_eq!(win.picked(), [Pick::Label(diameter)], "{}", win.bar());
    win.type_text("9");
    win.save();
    assert_eq!(lookup(&saved(&win), diameter), Some(24.), "{}", win.bar());
}

/// Law 5: a placing click on another curve with 12 typed takes the 12 and says it first, in the
/// next ask's sentence.
#[test]
fn review_bn_law_5_a_placing_click_says_what_it_took_first() {
    let made = lines(Path::AtOnce);
    let mut win = Win::open(&made);
    let at = win.on(made.ids.l1);
    let length = place_at(&mut win, at).unwrap();
    win.type_text("12");
    let at = win.on(made.ids.circle);
    place_at(&mut win, at).unwrap();
    assert!(
        win.bar()
            .starts_with("Length 1 = 12 mm. Diameter 1 = 20 mm. Type its value"),
        "{}",
        win.bar()
    );
    win.save();
    assert_eq!(lookup(&saved(&win), length), Some(12.));
}

/// Law 5: two circles of 24 with their diameters; Diameter 1 opened by a double click, 27 typed;
/// a click on Diameter 2's label selects it (once) or opens its ask (twice), the 27 said first.
#[test]
fn review_bn_law_5_a_click_on_another_label_takes_the_text_and_selects_it() {
    for twice in [false, true] {
        let (mut doc, s, ids) = plain(&["circle"], FREE_PLACES);
        let known = curve_ids(&doc, s);
        doc.sketch_add(
            s,
            Outline::Circle {
                center: [30., -30.],
                radius: 12.,
            },
        )
        .unwrap();
        let second = new_curve(&doc, s, &known);
        doc.sketch_constrain_dimension(s, Constraint::Diameter(ids.circle, 24.), None)
            .unwrap();
        doc.sketch_constrain_dimension(s, Constraint::Diameter(second, 24.), None)
            .unwrap();
        let ds = dims(&doc, s);
        let (d1, d2) = (ds[0].0, ds[1].0);
        let mut win = Win::open(&Made {
            json: doc.to_json(),
            sketch: s,
            ids,
            part: false,
        });
        win.draw();
        win.press_label(d1, false);
        win.press_label(d1, true);
        win.draw();
        win.type_text("27");
        win.press_label(d2, false);
        if twice {
            win.press_label(d2, true);
            win.draw();
        }
        // Twice: the receipt and the next ask in one sentence; once: the receipt, then what
        // selecting the label says.
        let bar = win.bar();
        if twice {
            assert!(
                bar.starts_with("Diameter 1 = 27 mm. Diameter 2 = 24 mm. Type its value"),
                "twice: {bar}"
            );
        } else {
            assert!(
                bar.starts_with("Diameter 1 = 27 mm. ") && bar.contains(". Diameter 2 = 24 mm"),
                "once: {bar}"
            );
        }
        assert_eq!(win.picked(), [Pick::Label(d2)], "twice {twice}");
        win.type_text("9");
        if twice {
            win.key(KeyCode::ReturnKey, false);
        }
        win.save();
        let file = saved(&win);
        let want = if twice {
            (Some(27.), Some(9.))
        } else {
            (Some(27.), Some(24.))
        };
        assert_eq!(
            (lookup(&file, d1), lookup(&file, d2)),
            want,
            "twice {twice}: {}",
            win.bar()
        );
    }
}

mod wait;

mod numbers;

mod undo;
