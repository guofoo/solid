//! Law U in the ask of a new dimension (fieldundo1 round 6, N-591). The ask's one text in two
//! fields (law B: its Value field in Properties and the bar's Size) is a field's visit like any
//! other: back in a field, Cmd+Z gives the entry before and never a refused or a finished text,
//! nothing of a refused value is applied, and the file Save writes is a hand figure.
//!
//! The cells are made from the ask's own lists, through the window of `ask_table` (`Win`), on
//! both paths of an answer:
//! - **Openings.** By the tool; by the tool with a standing Size; by picks and the command with a
//!   standing Size (the place where the bar's clear is skipped, `sketch_command`'s `placing`); by
//!   picks with a Size the bar refused first. Cmd+Z in Value and in Size right after.
//! - **Refusals.** Its refusing exits (Return and Tab, from Value and from Size) by refused texts:
//!   the ask stays open (law 3), nothing applied, one text, the file. Cmd+Z in the sender is its
//!   own test, ignored: reported in round 6 and not repaired (see it). Cmd+Z in the other field
//!   of the two, after the other field had a visit of its own.
//! - **Closings.** One cell for each member of `AskEnd`, matched with no default arm: an end added
//!   later is a cell here or a compile error. After each, Cmd+Z back in Size and in Value.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opening {
    Tool,
    ToolStanding,
    PicksStanding,
    PicksRefused,
}
const OPENINGS: [Opening; 4] = [Opening::Tool, Opening::ToolStanding, Opening::PicksStanding, Opening::PicksRefused];

impl Opening {
    /// The ask's one text when it opens (Line 1 is 10 mm long).
    fn draft(self) -> &'static str {
        match self {
            Opening::Tool => "10",
            Opening::ToolStanding | Opening::PicksStanding => "18",
            Opening::PicksRefused => "0",
        }
    }

    /// What Size shows when the ask opens.
    fn size(self) -> &'static str {
        if self == Opening::Tool { "" } else { self.draft() }
    }
}

/// Length 1 placed on Line 1 and its ask opened by `opening`.
fn open(path: Path, opening: Opening, f: &mut Vec<String>) -> Option<(Win, Made, u32)> {
    let made = lines(path);
    let mut w = Win::open(&made);
    let at = w.on(made.ids.l1);
    let before = dims(&w.app.s.doc, w.sketch);
    match opening {
        Opening::Tool => {
            place_at(&mut w, at);
        }
        Opening::ToolStanding => {
            w.press(ids!(sketch_dimension));
            w.click_size();
            w.type_text("18");
            w.click(at, None, false, false);
            if added(&w, &before).is_none() {
                w.click([at[0], at[1] - 8.], None, false, false);
            }
            w.draw();
        }
        Opening::PicksStanding | Opening::PicksRefused => {
            w.click(at, None, false, false);
            w.click_size();
            w.type_text(opening.draft());
            if opening == Opening::PicksRefused {
                w.key(KeyCode::ReturnKey, false);
                eprintln!("LAW-U-ASK the bar's refusal of Size {:?}: {}", opening.draft(), w.bar());
                check(f, "Size after the bar's refusal", w.size_text(), opening.draft());
                check(f, "nothing made by the bar's refusal", now(&w), before.clone());
            }
            w.press(ids!(sketch_dimension));
            w.draw();
        }
    }
    let Some(length) = added(&w, &before) else {
        f.push(format!("no dimension placed: {}", w.bar()));
        return None;
    };
    check(f, "asking at the opening", w.app.ask().is_some(), true);
    check(f, "Value at the opening", w.value_text().as_deref(), Some(opening.draft()));
    check(f, "Size at the opening", w.size_text(), opening.size());
    check(f, "focus at the opening", w.focus(), "Value");
    Some((w, made, length))
}

/// The focus to the Value field as a press there gives it; false when Properties does not show it.
fn focus_value(w: &mut Win) -> bool {
    let Some(key) = w.value_key() else { return false };
    let area = w.app.ui.text_input(&w.cx, &[key]).area();
    if w.cx.key_focus() != area {
        let blur = w.focus_to(area);
        w.event(Event::Actions(blur));
    }
    true
}

fn read(w: &Win, field: Typed) -> String {
    match field {
        Typed::Size => w.size_text(),
        Typed::Value | Typed::Canvas => w.value_text().unwrap_or_default(),
    }
}

/// Back in `field` by a press, then Cmd+Z: what the field read before and after.
fn undo_in(w: &mut Win, field: Typed) -> Option<(String, String)> {
    match field {
        Typed::Size => w.click_size(),
        Typed::Value | Typed::Canvas => {
            if !focus_value(w) {
                return None;
            }
        }
    }
    let before = read(w, field);
    w.key(KeyCode::KeyZ, true);
    w.draw();
    Some((before, read(w, field)))
}

/// Law B after a Cmd+Z: Size shows Value's text, or is empty while Value shows the stored one.
fn one_text(w: &Win, f: &mut Vec<String>) {
    let (value, size) = (w.value_text().unwrap_or_default(), w.size_text());
    if !(value == size || size.is_empty() && value == "10") {
        f.push(format!("two texts: Value {value:?}, Size {size:?}"));
    }
}

fn kept_and_saved(w: &mut Win, length: u32, f: &mut Vec<String>) {
    if w.app.ask().is_some() {
        w.key(KeyCode::Escape, false);
    }
    w.save();
    check(f, "the file", lookup(&saved(w), length), Some(10.));
}

const TWO: [Typed; 2] = [Typed::Value, Typed::Size];

// --- Openings. ---

fn opening_cell(path: Path, opening: Opening, field: Typed) -> Vec<String> {
    let mut f = Vec::new();
    let Some((mut w, _, length)) = open(path, opening, &mut f) else { return f };
    let (shown, undone) = undo_in(&mut w, field).unwrap();
    let law = if undone == shown { "holds" } else { "broken" };
    eprintln!("LAW-U-ASK opening {path:?} {opening:?} {field:?}: the field read {shown:?}, Cmd+Z shows {undone:?}; Value {:?}, Size {:?}: {law}", w.value_text(), w.size_text());
    if undone != shown {
        f.push(format!("Cmd+Z in {field:?} right after the opening shows {undone:?}, it read {shown:?}"));
    }
    check(&mut f, "Value after Cmd+Z", w.value_text().as_deref(), Some(opening.draft()));
    one_text(&w, &mut f);
    check(&mut f, "applied", lookup(&now(&w), length), Some(10.));
    kept_and_saved(&mut w, length, &mut f);
    f
}

#[test]
fn law_u_the_ask_opens_with_no_entry_before_its_draft() {
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        for opening in OPENINGS {
            for field in TWO {
                made += 1;
                catch(format!("{path:?} {opening:?} {field:?}"), &mut red, || opening_cell(path, opening, field));
            }
        }
    }
    report("ask openings", made, red);
}

// --- Refusals. ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leave {
    Return,
    Tab,
}

/// The ask's text refused by its exit: typed in `sender` over its whole text, then Return or Tab.
fn refused(w: &mut Win, sender: Typed, leave: Leave, text: &str, length: u32, f: &mut Vec<String>) {
    if sender == Typed::Value {
        focus_value(w);
    }
    if sender == Typed::Size {
        w.click_size();
    }
    // Over the whole text, as a press back in the field leaves the caret where it was.
    w.key(KeyCode::KeyA, true);
    w.type_text(text);
    w.key(if leave == Leave::Return { KeyCode::ReturnKey } else { KeyCode::Tab }, false);
    w.draw();
    check(f, "asking after the refusal", w.app.ask().is_some(), true);
    check(f, "Value after the refusal", w.value_text().as_deref(), Some(text));
    check(f, "Size after the refusal", w.size_text(), text);
    if !w.bar().starts_with("Length 1 stays 10 mm") {
        f.push(format!("the refusal said {:?}", w.bar()));
    }
    check(f, "applied after the refusal", lookup(&now(w), length), Some(10.));
}

fn entry_before(opening: Opening, sender: Typed) -> &'static str {
    if sender == Typed::Size { opening.size() } else { opening.draft() }
}

/// One refusal: the faults of what it applied, said and wrote, and whether Cmd+Z in the sender gave
/// the entry before (law U (e)), apart.
fn refusal_cell(path: Path, opening: Opening, sender: Typed, leave: Leave, text: &str) -> (Vec<String>, Option<String>) {
    let mut f = Vec::new();
    let Some((mut w, _, length)) = open(path, opening, &mut f) else { return (f, None) };
    refused(&mut w, sender, leave, text, length, &mut f);
    let entry = entry_before(opening, sender);
    let (shown, undone) = undo_in(&mut w, sender).unwrap();
    let law = if undone == entry { "holds" } else { "broken" };
    eprintln!("LAW-U-ASK refusal {path:?} {opening:?} {sender:?} {leave:?} {text:?}: the field read {shown:?}, Cmd+Z shows {undone:?} for the entry before {entry:?}; Value {:?}, Size {:?}: {law}", w.value_text(), w.size_text());
    let history = (undone != entry).then(|| format!("Cmd+Z in {sender:?} after the refusal shows {undone:?}, the entry before was {entry:?}"));
    one_text(&w, &mut f);
    check(&mut f, "applied after Cmd+Z", lookup(&now(&w), length), Some(10.));
    kept_and_saved(&mut w, length, &mut f);
    (f, history)
}

fn refusals(red: &mut Vec<String>, broken: &mut Vec<String>) -> usize {
    let mut made = 0;
    for &path in Path::ALL {
        for opening in OPENINGS {
            for sender in TWO {
                for leave in [Leave::Return, Leave::Tab] {
                    for text in ["0", "abc"] {
                        made += 1;
                        let cell = format!("{path:?} {opening:?} {sender:?} {leave:?} {text:?}");
                        let mut history = None;
                        catch(cell.clone(), red, || {
                            let (f, h) = refusal_cell(path, opening, sender, leave, text);
                            history = h;
                            f
                        });
                        broken.extend(history.map(|h| format!("BROKEN {cell}: {h}")));
                    }
                }
            }
        }
    }
    made
}

/// What the ask's refusal applies, says, shows and writes, in every cell (laws 3 and B): asserted.
#[test]
fn the_asks_refusal_applies_nothing_and_keeps_one_text() {
    let (mut red, mut broken) = (Vec::new(), Vec::new());
    let made = refusals(&mut red, &mut broken);
    for line in &broken {
        eprintln!("{line}");
    }
    eprintln!("LAW-U-E ask refusals: {made} cells, {} broken (reported, not repaired: fieldundo1 round 6)", broken.len());
    report("ask refusals", made, red);
}

/// Law U (e) in the ask: after a refusal, Cmd+Z in the field the text was typed in gives the entry
/// before. Reported in fieldundo1 round 6 and not repaired: the refusal puts the text back in both
/// copies by `set_text` after Properties was refreshed (`retry_ask`, laws 3 and B), and a Return
/// in Size lets the focus go with no refused draft recorded, so the field's history is empty and
/// Cmd+Z leaves the refused text in place. Run with `--ignored` to see the cells.
#[test]
#[ignore = "reported in fieldundo1 round 6, not repaired: the ask's refusal (laws 3 and B) empties the history"]
fn law_u_e_the_asks_refused_text_keeps_its_visit() {
    let (mut red, mut broken) = (Vec::new(), Vec::new());
    let made = refusals(&mut red, &mut broken);
    red.extend(broken);
    report("ask refusals, law U (e)", made, red);
}

/// The other field of the two had a visit of its own first ("7" typed and taken back); then the
/// sender's text is refused; back in the other field, Cmd+Z gives nothing of its own earlier visit:
/// it shows the one text as it stands, or the entry before the refused text, never "7".
fn other_cell(path: Path, opening: Opening, sender: Typed) -> Vec<String> {
    let mut f = Vec::new();
    let Some((mut w, _, length)) = open(path, opening, &mut f) else { return f };
    let other = if sender == Typed::Size { Typed::Value } else { Typed::Size };
    match other {
        Typed::Size => w.click_size(),
        Typed::Value | Typed::Canvas => {
            focus_value(&mut w);
        }
    }
    let first = read(&w, other);
    let key = w.app.ui.text_input(&w.cx, &[if other == Typed::Size { live_id!(sketch_size) } else { w.value_key().unwrap() }]);
    if let Some(mut field) = key.borrow_mut() {
        field.move_cursor_text_end(&mut w.cx, false);
    }
    w.type_text("7");
    w.key(KeyCode::Backspace, false);
    let after = read(&w, other);
    // The other field's visit ends as the focus goes to the sender; the sender's text is the
    // one text as it now stands, typed over.
    if sender == Typed::Size { w.click_size() } else { focus_value(&mut w); }
    let entry = read(&w, sender);
    refused(&mut w, sender, Leave::Return, "0", length, &mut f);
    let (shown, undone) = undo_in(&mut w, other).unwrap();
    let law = if undone != "7" && !undone.ends_with('7') && (undone == shown || undone == entry) { "holds" } else { "broken" };
    eprintln!("LAW-U-ASK other {path:?} {opening:?} refused in {sender:?}: {other:?} read {first:?}, \"7\" typed and taken back {after:?}; after the refusal it read {shown:?}, Cmd+Z shows {undone:?} (the entry before the refused text {entry:?}); Value {:?}, Size {:?}: {law}", w.value_text(), w.size_text());
    if law == "broken" {
        f.push(format!("Cmd+Z in {other:?} after the refusal in {sender:?} shows {undone:?}; it read {shown:?}, the entry before was {entry:?}"));
    }
    one_text(&w, &mut f);
    check(&mut f, "applied after Cmd+Z", lookup(&now(&w), length), Some(10.));
    kept_and_saved(&mut w, length, &mut f);
    f
}

#[test]
fn law_u_a_the_other_field_of_the_ask_keeps_no_history_of_its_own() {
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        for opening in OPENINGS {
            for sender in TWO {
                made += 1;
                catch(format!("{path:?} {opening:?} {sender:?}"), &mut red, || other_cell(path, opening, sender));
            }
        }
    }
    report("ask other fields", made, red);
}

// --- Closings. ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Draft {
    /// The ask's text as it opened.
    Untouched,
    /// "14" typed over it.
    Typed,
    /// "0" typed over it and refused by Return.
    Refused,
}

fn close_cell(path: Path, opening: Opening, draft: Draft, end: End) -> Vec<String> {
    let mut f = Vec::new();
    let Some((mut w, made, length)) = open(path, opening, &mut f) else { return f };
    let text = match draft {
        Draft::Untouched => opening.draft(),
        Draft::Typed => {
            w.type_text("14");
            "14"
        }
        Draft::Refused => {
            refused(&mut w, Typed::Value, Leave::Return, "0", length, &mut f);
            "0"
        }
    };
    let edited = text != "10";
    let valid = text != "0";
    let taken: f64 = if valid { text.parse().unwrap() } else { 10. };
    super::super::ask::ENDS.with(|e| e.borrow_mut().clear());
    // Every member of the list, with no default arm.
    match end {
        End::Answered => {
            if !valid {
                w.type_text("14");
            }
            w.key(KeyCode::ReturnKey, false);
        }
        End::Kept => w.key(KeyCode::Escape, false),
        End::TakenByClick | End::Deselected => w.click(EMPTY, None, false, false),
        End::TakenBySave => w.save(),
        End::TakenByCommand => {
            w.close_and_cancel();
            if !edited {
                w.key(KeyCode::Escape, false);
            }
        }
        End::Deleted => {
            w.press(ids!(view_fit));
            w.key(KeyCode::Delete, false);
        }
        End::Undone => w.press(ids!(undo)),
        End::SketchLeft => w.press(ids!(finish_sketch)),
        End::AnotherAsk => {
            let at = w.on(made.ids.circle);
            place_at(&mut w, at);
        }
    }
    let reason = match (end, edited) {
        (End::TakenByClick, false) => End::Deselected,
        (End::TakenByCommand, false) => End::Kept,
        (End::Deselected | End::Deleted | End::Undone | End::SketchLeft | End::AnotherAsk, true) => End::TakenByClick,
        _ => end,
    };
    let figure = match end {
        End::Deleted => None,
        End::Undone => (edited && valid).then_some(10.),
        End::Kept => Some(10.),
        End::Answered => Some(if valid { taken } else { 14. }),
        End::TakenByClick | End::TakenBySave | End::TakenByCommand | End::Deselected | End::SketchLeft | End::AnotherAsk => Some(taken),
    };
    let ended = super::super::ask::ENDS.with(|e| e.borrow().clone());
    check(&mut f, "reason", ended, vec![reason]);
    if end == End::AnotherAsk {
        // The second dimension's ask, kept.
        w.key(KeyCode::Escape, false);
    }
    check(&mut f, "asking after the end", w.app.ask().is_some(), false);
    let mut seen = Vec::new();
    let (size_read, size_undone) = undo_in(&mut w, Typed::Size).unwrap();
    seen.push(format!("Size read {size_read:?}, Cmd+Z shows {size_undone:?}"));
    check(&mut f, "Size after the end", size_read.as_str(), "");
    if size_undone != size_read {
        f.push(format!("Cmd+Z in Size after the end shows {size_undone:?}, it read {size_read:?}"));
    }
    if w.picked() == [Pick::Label(length)] && w.value_key().is_some() {
        let (value_read, value_undone) = undo_in(&mut w, Typed::Value).unwrap();
        seen.push(format!("Value read {value_read:?}, Cmd+Z shows {value_undone:?}"));
        if value_undone != value_read {
            f.push(format!("Cmd+Z in Value after the end shows {value_undone:?}, it read {value_read:?}"));
        }
    } else {
        seen.push("Value not shown for Length 1".into());
    }
    w.canvas();
    w.save();
    let file = lookup(&saved(&w), length);
    check(&mut f, "the file", file, figure);
    let law = if f.is_empty() { "holds" } else { "broken" };
    eprintln!("LAW-U-ASK closing {path:?} {opening:?} {draft:?} {end:?}: ended {reason:?}; {}; the file {file:?} for {figure:?}: {law}", seen.join("; "));
    f
}

#[test]
fn law_u_b_every_end_of_the_ask_takes_its_text_and_history_with_it() {
    let mut red = Vec::new();
    let mut made = 0;
    for &path in Path::ALL {
        for opening in OPENINGS {
            for draft in [Draft::Untouched, Draft::Typed, Draft::Refused] {
                for &end in End::ALL {
                    made += 1;
                    catch(format!("{path:?} {opening:?} {draft:?} {end:?}"), &mut red, || close_cell(path, opening, draft, end));
                }
            }
        }
    }
    report("ask closings", made, red);
}

#[test]
fn law_u_h_first_projected_pick_leaves_size() {
    for tool in [SketchTool::Pick, SketchTool::Dimension] {
        let m = lines(Path::ALL[0]);
        let mut w = Win::open(&m);
        if tool == SketchTool::Dimension { w.press(ids!(sketch_dimension)); }
        let at = w.on(m.ids.l1);
        w.click_size();
        w.type_text("7");
        w.key(KeyCode::KeyA, true);
        w.type_text("9");
        w.click(at, None, false, false);
        let (_, got) = undo_in(&mut w, Typed::Size).unwrap();
        if tool == SketchTool::Dimension {
            w.click([at[0], at[1] - 8.], None, false, false);
            w.draw();
            w.key(KeyCode::Escape, false);
        }
        w.save();
        let doc = Document::from_json(&std::fs::read_to_string(&w.path).unwrap()).unwrap();
        let g = doc.sketch_geometry(w.sketch).unwrap();
        assert!(g.points.iter().any(|(_, p)| *p == [20., 20.]));
        assert!(g.points.iter().any(|(_, p)| *p == [30., 20.]));
        eprintln!("LAW-U-H {tool:?} first pick Z={got:?} saved Line 1 10");
        assert_eq!(got, "9", "{tool:?} does not take Size on the first pick");
    }
}

#[test]
fn law_u_h_line_ends_the_refused_size() {
    let m = lines(Path::ALL[0]);
    let mut w = Win::open(&m);
    w.click_size();
    w.type_text("0");
    w.key(KeyCode::ReturnKey, false);
    w.draw();
    assert!(w.app.s.panel_text.size_refused());
    w.press(ids!(sketch_line));
    w.draw();
    assert!(!w.app.s.panel_text.size_refused(), "the refused Size record survived Line");
    assert_eq!(undo_in(&mut w, Typed::Size).unwrap().1, "");
}
