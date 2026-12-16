//! N-393: the tables of an ask's end (law A), its one text (law B), its numbers whole (law C) and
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
use super::ask_table::{dims, fill_to_worker, new_curve, curve_ids, plain, Made, Win, EMPTY, FREE_PLACES};
use super::*;
use makepad_widgets::*;
use solid_engine::Outline;
use solid_model::{Document, ItemId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Path { AtOnce, Worker }
const PATHS: [Path; 2] = [Path::AtOnce, Path::Worker];

/// Where the ask's text is typed, or where the focus is when nothing is typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typed { Value, Size }
const TYPED: [Typed; 2] = [Typed::Value, Typed::Size];

/// The reasons an ask ends (law A's closed list): the app's own enum, matched below with no
/// default arm, so that a new reason does not compile until the table has its inputs and what it
/// leaves; `ask::ENDS` records which reason each end was given.
use super::ask::{AskEnd as End, ASK_ENDS as ENDS};

const ASK: &str = super::ask::ASK;

/// Two lines and a circle (Line 1 from (20, 20) to (30, 20), Line 2 from (20, 40) to (40, 40), the
/// circle of radius 10 at (-30, -30)), on the worker's path with small circles added.
fn lines(path: Path) -> Made {
    let (mut doc, sketch, ids) = plain(&["l1", "l2", "circle"], FREE_PLACES);
    if path == Path::Worker { fill_to_worker(&mut doc, sketch); }
    Made { json: doc.to_json(), sketch, ids, part: false }
}

/// The dimension added since `before`.
fn added(win: &Win, before: &[(u32, f64)]) -> Option<u32> {
    dims(&win.app.s.doc, win.sketch).iter().map(|d| d.0).find(|k| !before.iter().any(|b| b.0 == *k))
}

/// A dimension placed with the Dimension tool on the curve at `at`: a second click places the
/// label where the bar asks for it. The frame after it gives Value the focus.
fn place_at(win: &mut Win, at: P2) -> Option<u32> {
    if win.tool() != Some(SketchTool::Dimension) { win.press(ids!(sketch_dimension)); }
    let before = dims(&win.app.s.doc, win.sketch);
    win.click(at, None, false, false);
    // A line waits for a place for its label; a dimension about a centreline asks for one.
    if added(win, &before).is_none() { win.click([at[0], at[1] - 8.], None, false, false); }
    win.draw();
    added(win, &before)
}

fn saved(win: &Win) -> Vec<(u32, f64)> {
    dims(&Document::from_json(&std::fs::read_to_string(&win.path).unwrap()).unwrap(), win.sketch)
}

fn now(win: &Win) -> Vec<(u32, f64)> { dims(&Document::from_json(&win.app.s.doc.to_json()).unwrap(), win.sketch) }

fn type_in(win: &mut Win, typed: Typed, text: &str) {
    if typed == Typed::Size { win.click_size(); }
    win.type_text(text);
}

fn near(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) { (Some(a), Some(b)) => (a - b).abs() < 1e-9, (None, None) => true, _ => false }
}

/// Faults of a run of cells: "RED cell: why", printed, and the count of red cells asserted.
fn report(name: &str, made: usize, red: Vec<String>) {
    let cells: std::collections::BTreeSet<_> = red.iter().map(|l| l.split(':').next().unwrap().to_owned()).collect();
    for line in &red { eprintln!("{line}"); }
    eprintln!("CELLS {name}: {made} made, {} red", cells.len());
    assert!(red.is_empty(), "{name}: {} of {made} cells red", cells.len());
}

fn catch(cell: String, red: &mut Vec<String>, run: impl FnOnce() -> Vec<String>) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(faults) => red.extend(faults.into_iter().map(|f| format!("RED {cell}: {f}"))),
        Err(panic) => {
            let why = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
            red.push(format!("RED {cell}: the cell failed: {why}"));
        }
    }
}

// --- Ends. ---

/// What each end leaves, written by hand: Length 1's value (none when it is gone) and the words
/// the bar begins with (none where the end says nothing of its own).
fn end_leaves(end: End) -> (Option<f64>, Option<&'static str>) {
    match end {
        End::Answered | End::TakenByClick => (Some(14.), Some("Length 1 = 14 mm")),
        End::TakenBySave | End::TakenByCommand => (Some(14.), None),
        End::Kept => (Some(10.), Some("Length 1 kept at 10 mm")),
        End::Deselected | End::SketchLeft => (Some(10.), None),
        End::AnotherAsk => (Some(10.), Some("Diameter 1 = 20 mm. Type its value and press Return, or Escape to keep 20.")),
        End::Deleted | End::Undone => (None, None),
    }
}

/// The inputs that end the ask, from Length 1's ask open with the focus in Value.
fn end_by(win: &mut Win, end: End, typed: Typed, circle: u32) {
    let focus = |win: &mut Win| if typed == Typed::Size { win.click_size(); };
    match end {
        End::Answered => { type_in(win, typed, "14"); win.key(if typed == Typed::Value { KeyCode::Tab } else { KeyCode::ReturnKey }, false); }
        End::Kept => { type_in(win, typed, "14"); win.key(KeyCode::Escape, false); }
        End::TakenByClick => { type_in(win, typed, "14"); win.click(EMPTY, None, false, false); }
        End::TakenBySave => { type_in(win, typed, "14"); win.save(); }
        End::TakenByCommand => { type_in(win, typed, "14"); win.close_and_cancel(); }
        End::Deselected => { focus(win); win.click(EMPTY, None, false, false); }
        End::Deleted => { focus(win); win.press(ids!(view_fit)); win.key(KeyCode::Delete, false); }
        End::Undone => { focus(win); win.press(ids!(undo)); }
        End::SketchLeft => { focus(win); win.press(ids!(finish_sketch)); }
        End::AnotherAsk => { focus(win); let at = win.on(circle); place_at(win, at); }
    }
}

fn end_cell(path: Path, end: End, typed: Typed) -> Vec<String> {
    let made = lines(path);
    let mut win = Win::open(&made);
    let mut f = Vec::new();
    let at = win.on(made.ids.l1);
    let Some(length) = place_at(&mut win, at) else { return vec![format!("Length 1 not placed: {}", win.bar())] };
    if !win.bar().contains(ASK) { f.push(format!("no ask at the placement: {}", win.bar())); }
    win.worker_seen = 0;
    super::ask::ENDS.with(|ends| ends.borrow_mut().clear());
    end_by(&mut win, end, typed, made.ids.circle);
    // Each reason reached through the window: the one end of this ask is the one by these inputs.
    let ended = super::ask::ENDS.with(|ends| ends.borrow().clone());
    if ended != [end] { f.push(format!("the ask ended by {ended:?}, not [{end:?}]")); }
    let (value, words) = end_leaves(end);
    let after = if end == End::TakenBySave { saved(&win) } else { now(&win) };
    let bar = win.bar();
    if !near(lookup(&after, length), value) { f.push(format!("Length 1 is {:?} after the end, not {value:?}", lookup(&after, length))); }
    if let Some(words) = words { if !bar.starts_with(words) { f.push(format!("the bar says {bar:?}, not {words:?} first")); } }
    if end == End::TakenBySave && !bar.contains("Length 1 = 14 mm") { f.push(format!("Save says {bar:?}, without \"Length 1 = 14 mm\"")); }
    if !matches!(end, End::AnotherAsk) && bar.contains(ASK) { f.push(format!("the bar still asks: {bar:?}")); }
    // Law B: no field holds a text of the ask after its end.
    if win.size_text() != "" { f.push(format!("Size holds {:?} after the end", win.size_text())); }
    if win.picked() == [Pick::Label(length)] {
        let stored = lookup(&now(&win), length).map(crate::fields::full_number);
        if win.value_text() != stored { f.push(format!("Value holds {:?} after the end, not the stored {stored:?}", win.value_text())); }
    }
    // The path: a text taken is solved on the worker in its state, and at once in the other.
    if matches!(end, End::Answered | End::TakenByClick | End::TakenBySave | End::TakenByCommand) && (win.worker_seen > 0) != (path == Path::Worker) {
        f.push(format!("the path: {} inputs held a worker's edit on the {path:?} path", win.worker_seen));
    }
    // Law A: a digit on the canvas reaches no dimension, and Save writes the value the end left.
    if win.focus() == "Value" && end != End::AnotherAsk { f.push(format!("the focus is with Value after the end")); }
    // An ask is not found again: its dimension selected again alone opens nothing (only a
    // placement or a double click asks, law 1), and a digit and Save below leave it as it was.
    if end == End::Deselected {
        win.press(ids!(sketch_pick));
        win.select_label(length);
        if win.picked() != [Pick::Label(length)] { f.push(format!("selecting Length 1 again picked {:?}", win.picked())); }
        if win.bar().contains(ASK) { f.push(format!("selecting Length 1 again asks: {:?}", win.bar())); }
    }
    if end != End::AnotherAsk {
        win.type_text("4");
        win.save();
        let file = saved(&win);
        if !near(lookup(&file, length), value) { f.push(format!("a digit on the canvas and Save wrote Length 1 = {:?}, not {value:?}", lookup(&file, length))); }
    }
    // Law B: a second placement and Return in Size keep its placed value.
    if end == End::Deselected { win.click(EMPTY, None, false, false); }
    if end != End::SketchLeft {
        let at = win.on(made.ids.l2);
        match place_at(&mut win, at) {
            None => f.push(format!("the second placement made nothing: {}", win.bar())),
            Some(second) => {
                win.click_size();
                win.key(KeyCode::ReturnKey, false);
                let dims = now(&win);
                if !near(lookup(&dims, second), Some(20.)) { f.push(format!("Return in Size made the second dimension {:?}, not its placed 20", lookup(&dims, second))); }
                if end != End::AnotherAsk && !near(lookup(&dims, length), value) { f.push(format!("Return in Size made Length 1 {:?}, not {value:?}", lookup(&dims, length))); }
            }
        }
    }
    f
}

#[test]
fn every_end_of_an_ask_by_where_it_was_typed_on_both_paths() {
    let mut red = Vec::new();
    let mut made = 0;
    for path in PATHS { for end in ENDS { for typed in TYPED {
        made += 1;
        catch(format!("{path:?} {end:?} {typed:?}"), &mut red, || end_cell(path, end, typed));
    } } }
    report("ends", made, red);
}

// --- Clicks (law 5, completed). ---

/// What a click can land on with an ask open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target { Empty, Curve, LabelOnce, LabelTwice, Button, TreeRow }
const TARGETS: [Target; 6] = [Target::Empty, Target::Curve, Target::LabelOnce, Target::LabelTwice, Target::Button, Target::TreeRow];

/// Line 1 with Length 1 = 10, a circle with Diameter 1 = 20 and a free circle of radius 12 at
/// (30, -30), made by the model; on the worker's path with small circles added inside the same
/// extent, so that the view is drawn at the same scale on both paths. (With `fill_to_worker`'s
/// circles far away the view is wider, Diameter 1's label lies on its own circle, and a single
/// click there picks the circle, as it does on main with nothing asking.)
fn labels(path: Path) -> (Made, u32, u32, u32) {
    let (mut doc, s, ids) = plain(&["l1", "l2", "circle"], FREE_PLACES);
    doc.sketch_constrain_dimension(s, Constraint::Length(ids.l1, 10.), None).unwrap();
    doc.sketch_constrain_dimension(s, Constraint::Diameter(ids.circle, 20.), None).unwrap();
    let known = curve_ids(&doc, s);
    doc.sketch_add(s, Outline::Circle { center: [30., -30.], radius: 12. }).unwrap();
    let free = new_curve(&doc, s, &known);
    if path == Path::Worker {
        let mut i = 0;
        while !crate::dimension_edit::large(crate::features::sketch(&doc, s).unwrap()) {
            doc.sketch_add(s, Outline::Circle { center: [-40. + 2. * f64::from(i % 16), 26. + 2. * f64::from(i / 16)], radius: 0.5 }).unwrap();
            i += 1;
        }
    }
    let ds = dims(&doc, s);
    let length = ds.iter().find(|d| d.1 == 10.).unwrap().0;
    let diameter = ds.iter().find(|d| d.1 == 20.).unwrap().0;
    (Made { json: doc.to_json(), sketch: s, ids, part: false }, length, diameter, free)
}

fn click_cell(path: Path, target: Target, typed: Typed) -> Vec<String> {
    let (made, length, diameter, free) = labels(path);
    let mut win = Win::open(&made);
    let mut f = Vec::new();
    win.draw();
    if target == Target::Curve { win.press(ids!(sketch_dimension)); }
    win.press_label(length, false);
    win.press_label(length, true);
    win.draw();
    if !win.bar().starts_with("Length 1 = 10 mm. Type its value") { f.push(format!("no ask by the double click: {}", win.bar())); }
    type_in(&mut win, typed, "14");
    win.worker_seen = 0;
    let before = dims(&win.app.s.doc, win.sketch);
    let (picked, words): (Vec<Pick>, String) = match target {
        Target::Empty => { win.click(EMPTY, None, false, false); (vec![], "Length 1 = 14 mm. ".into()) }
        Target::Curve => {
            let at = win.on(free);
            let new = place_at(&mut win, at);
            (new.map(|k| vec![Pick::Label(k)]).unwrap_or_default(), "Length 1 = 14 mm. Diameter 2 = 24 mm. Type its value and press Return, or Escape to keep 24.".into())
        }
        // The receipt, then what selecting the label says (no ask opens: law 5 asks the one
        // sentence only of a click that opens the next ask).
        Target::LabelOnce => { win.press_label(diameter, false); (vec![Pick::Label(diameter)], "Length 1 = 14 mm. ".into()) }
        Target::LabelTwice => {
            win.press_label(diameter, false);
            win.press_label(diameter, true);
            win.draw();
            (vec![Pick::Label(diameter)], "Length 1 = 14 mm. Diameter 1 = 20 mm. Type its value and press Return, or Escape to keep 20.".into())
        }
        Target::Button => { win.press(ids!(view_fit)); (vec![Pick::Label(length)], "Length 1 = 14 mm".into()) }
        Target::TreeRow => { win.tree_row(made.sketch); (win.picked(), "Length 1 = 14 mm".into()) }
    };
    let _ = before;
    let bar = win.bar();
    let dims_now = now(&win);
    if !near(lookup(&dims_now, length), Some(14.)) { f.push(format!("Length 1 is {:?}, not the typed 14", lookup(&dims_now, length))); }
    if !bar.starts_with(&words) { f.push(format!("the bar says {bar:?}, not {words:?} first")); }
    if target == Target::LabelOnce && !bar[words.len().min(bar.len())..].contains("Diameter 1 = 20 mm") { f.push(format!("the bar says {bar:?}, without the selected \"Diameter 1 = 20 mm\" after the receipt")); }
    if win.picked() != picked { f.push(format!("the click picked {:?}, not {picked:?}", win.picked())); }
    if (win.worker_seen > 0) != (path == Path::Worker) { f.push(format!("the path: {} inputs held a worker's edit on the {path:?} path", win.worker_seen)); }
    if win.size_text() != "" { f.push(format!("Size holds {:?} after the click", win.size_text())); }
    let opens = matches!(target, Target::Curve | Target::LabelTwice);
    if opens != (win.focus() == "Value") { f.push(format!("the focus is with {} after the click", win.focus())); }
    // No ask of Length 1 is open: a digit on the canvas and Save leave it at 14.
    if !opens {
        win.type_text("4");
        win.save();
        let file = saved(&win);
        if !near(lookup(&file, length), Some(14.)) { f.push(format!("a digit on the canvas and Save wrote Length 1 = {:?}", lookup(&file, length))); }
        if !near(lookup(&file, diameter), Some(20.)) { f.push(format!("a digit on the canvas and Save wrote Diameter 1 = {:?}", lookup(&file, diameter))); }
    }
    f
}

#[test]
fn every_click_with_text_typed_takes_it_first_on_both_paths() {
    let mut red = Vec::new();
    let mut made = 0;
    for path in PATHS { for target in TARGETS { for typed in TYPED {
        made += 1;
        catch(format!("{path:?} {target:?} {typed:?}"), &mut red, || click_cell(path, target, typed));
    } } }
    report("clicks", made, red);
}

// --- Numbers (law C). ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sentence { Ask, Reached, Kept, Stays }
const SENTENCES: [Sentence; 4] = [Sentence::Ask, Sentence::Reached, Sentence::Kept, Sentence::Stays];
const NUMBERS: [&str; 2] = ["0.000000001", "12.3456789"];

/// Each sentence's first words for each stored number, written by hand.
fn literal(sentence: Sentence, number: &str) -> &'static str {
    match (sentence, number) {
        (Sentence::Ask, "0.000000001") => "Length 1 = 0.000000001 mm. Type its value and press Return, or Escape to keep 0.000000001.",
        (Sentence::Ask, _) => "Length 1 = 12.3456789 mm. Type its value and press Return, or Escape to keep 12.3456789.",
        (Sentence::Reached, "0.000000001") => "Length 1 = 0.000000001 mm.",
        (Sentence::Reached, _) => "Length 1 = 12.3456789 mm.",
        (Sentence::Kept, "0.000000001") => "Length 1 kept at 0.000000001 mm.",
        (Sentence::Kept, _) => "Length 1 kept at 12.3456789 mm.",
        (Sentence::Stays, "0.000000001") => "Length 1 stays 0.000000001 mm.",
        (Sentence::Stays, _) => "Length 1 stays 12.3456789 mm.",
    }
}

/// The figure the drawn label keeps, three decimals.
fn drawn(number: &str) -> &'static str { if number == "12.3456789" { "12.346" } else { "0" } }

fn number_cell(sentence: Sentence, number: &str) -> Vec<String> {
    let (mut doc, s, ids) = plain(&["l1"], FREE_PLACES);
    let stored: f64 = number.parse().unwrap();
    doc.sketch_constrain_dimension(s, Constraint::Length(ids.l1, 10.), None).unwrap();
    let length = dims(&doc, s)[0].0;
    if sentence != Sentence::Reached { doc.sketch_set_dimension(s, length, stored).unwrap(); }
    let mut win = Win::open(&Made { json: doc.to_json(), sketch: s, ids, part: false });
    let mut f = Vec::new();
    win.draw();
    win.press_label(length, false);
    win.press_label(length, true);
    win.draw();
    match sentence {
        Sentence::Ask => {
            let shown = crate::edit_gate::tests_drawn_label(u64::from(length));
            if shown.as_deref() != Some(drawn(number)) { f.push(format!("the drawn label is {shown:?}, not {}", drawn(number))); }
        }
        Sentence::Reached => { win.type_text(number); win.key(KeyCode::ReturnKey, false); }
        Sentence::Kept => win.key(KeyCode::Escape, false),
        Sentence::Stays => { win.type_text("0"); win.key(KeyCode::ReturnKey, false); }
    }
    let bar = win.bar();
    let words = literal(sentence, number);
    if !bar.starts_with(words) { f.push(format!("the bar says {bar:?}, not {words:?}")); }
    let value = lookup(&now(&win), length);
    if !near(value, Some(stored)) { f.push(format!("Length 1 is {value:?}, not {stored}")); }
    f
}

#[test]
fn the_asks_sentences_give_the_stored_number_whole() {
    let mut red = Vec::new();
    let mut made = 0;
    for sentence in SENTENCES { for number in NUMBERS {
        made += 1;
        catch(format!("{sentence:?} {number}"), &mut red, || number_cell(sentence, number));
    } }
    report("numbers", made, red);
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
    assert!(win.bar().starts_with("Length 1 = 12 mm"), "the click on Line 2 said {:?}", win.bar());
    win.click([at[0], at[1] - 8.], None, false, false);
    win.draw();
    let length2 = *dims(&win.app.s.doc, win.sketch).iter().map(|(k, _)| k).find(|&&k| k != length1).unwrap();
    assert_eq!(win.size_text(), "", "Size after the second placement");
    win.click_size();
    win.key(KeyCode::ReturnKey, false);
    win.save();
    let file = saved(&win);
    assert_eq!((lookup(&file, length1), lookup(&file, length2)), (Some(12.), Some(20.)), "{}", win.bar());
}

/// Finding 2: a sketch of 63 circles and a line (64 curves); 14 and Return, or Tab; a 9 typed on
/// the canvas and Save write 14.
#[test]
fn review_bn_2_an_answer_from_the_worker_ends_the_ask() {
    for key in [KeyCode::ReturnKey, KeyCode::Tab] {
        let (mut doc, s, ids) = plain(&["l1"], FREE_PLACES);
        fill_to_worker(&mut doc, s);
        let mut win = Win::open(&Made { json: doc.to_json(), sketch: s, ids, part: false });
        let at = win.on(ids.l1);
        let length = place_at(&mut win, at).unwrap();
        win.type_text("14");
        win.key(key, false);
        assert!(win.worker_seen > 0, "{key:?}: the worker's path");
        assert!(win.bar().starts_with("Length 1 = 14 mm"), "{key:?}: {}", win.bar());
        assert_eq!(win.focus(), "view", "{key:?}");
        win.type_text("9");
        win.save();
        assert_eq!(lookup(&saved(&win), length), Some(14.), "{key:?}: {}", win.bar());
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
    assert!(win.bar().contains("Length 1 = 12 mm") && win.bar().contains("Saved"), "{}", win.bar());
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
    assert!(win.bar().starts_with("Length 1 = 12 mm. Diameter 1 = 20 mm. Type its value"), "{}", win.bar());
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
        doc.sketch_add(s, Outline::Circle { center: [30., -30.], radius: 12. }).unwrap();
        let second = new_curve(&doc, s, &known);
        doc.sketch_constrain_dimension(s, Constraint::Diameter(ids.circle, 24.), None).unwrap();
        doc.sketch_constrain_dimension(s, Constraint::Diameter(second, 24.), None).unwrap();
        let ds = dims(&doc, s);
        let (d1, d2) = (ds[0].0, ds[1].0);
        let mut win = Win::open(&Made { json: doc.to_json(), sketch: s, ids, part: false });
        win.draw();
        win.press_label(d1, false);
        win.press_label(d1, true);
        win.draw();
        win.type_text("27");
        win.press_label(d2, false);
        if twice { win.press_label(d2, true); win.draw(); }
        // Twice: the receipt and the next ask in one sentence; once: the receipt, then what
        // selecting the label says.
        let bar = win.bar();
        if twice {
            assert!(bar.starts_with("Diameter 1 = 27 mm. Diameter 2 = 24 mm. Type its value"), "twice: {bar}");
        } else {
            assert!(bar.starts_with("Diameter 1 = 27 mm. ") && bar.contains(". Diameter 2 = 24 mm"), "once: {bar}");
        }
        assert_eq!(win.picked(), [Pick::Label(d2)], "twice {twice}");
        win.type_text("9");
        if twice { win.key(KeyCode::ReturnKey, false); }
        win.save();
        let file = saved(&win);
        let want = if twice { (Some(27.), Some(9.)) } else { (Some(27.), Some(24.)) };
        assert_eq!((lookup(&file, d1), lookup(&file, d2)), want, "twice {twice}: {}", win.bar());
    }
}

/// The table's size, counted from its lists.
#[test]
fn the_tables_of_ends_clicks_and_numbers_hold_their_lists() {
    assert_eq!(PATHS.len() * ENDS.len() * TYPED.len(), 2 * 10 * 2);
    // Every reason in the list once, by a match with no default arm.
    let place = |end: End| match end {
        End::Answered => 0, End::Kept => 1, End::TakenByClick => 2, End::TakenBySave => 3, End::TakenByCommand => 4,
        End::Deselected => 5, End::Deleted => 6, End::Undone => 7, End::SketchLeft => 8, End::AnotherAsk => 9,
    };
    assert!(ENDS.iter().enumerate().all(|(i, &end)| place(end) == i), "ASK_ENDS lists every reason once, in order");
    assert_eq!(PATHS.len() * TARGETS.len() * TYPED.len(), 2 * 6 * 2);
    assert_eq!(SENTENCES.len() * NUMBERS.len(), 4 * 2);
    let _: ItemId = 0;
}



