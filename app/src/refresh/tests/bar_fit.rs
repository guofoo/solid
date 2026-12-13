//! smalls2 A: what the bar, the tree and the panel say can be read whole. The bar's fit is
//! computed from the layout of its own font: every status a test writes (`write_status`) is
//! checked here at the bar's width in a window 1320 x 900 and in a small one, so the status
//! tables' cells hold it over every string they make (rule 3).
use super::*;
use std::sync::Mutex;

/// The width of the bar's text: the window less the hint and the bar's padding (406), less
/// the status's own padding (6). The window 1320 x 900 of the gate, and one 640 wide: the app
/// sets no least size (it takes 1 x 1, where the status has no width and is off the window).
pub(in crate::refresh) const WIDTHS: [(u32, f64); 2] = [(1320, 908.), (640, 228.)];

/// The longest status a run has checked, said once each time it grows ("[bar-longest]").
static LONGEST: Mutex<usize> = Mutex::new(0);

pub(in crate::refresh) fn check(app: &App, cx: &mut Cx, said: &str, keep: usize) {
    {
        let mut longest = LONGEST.lock().unwrap_or_else(|e| e.into_inner());
        if said.len() > *longest {
            *longest = said.len();
            eprintln!("[bar-longest] {} chars, {} lines at 1320: {said}", said.len(), app.bar_lines(cx, said, WIDTHS[0].1));
        }
    }
    for (window, width) in WIDTHS {
        let shown = app.bar_shows(cx, said, keep, width);
        if let Err(why) = judge(app, cx, said, keep, &shown, width) {
            panic!("In a window {window} wide the bar shows {shown:?} of {said:?}: {why}");
        }
    }
}

/// The end of the first sentence that holds the receipt's last letter.
fn receipt_end(said: &str, keep: usize) -> usize {
    said.char_indices().filter(|&(i, c)| matches!(c, '.' | '?' | '!') && said[i + 1..].starts_with(' '))
        .map(|(i, _)| i + 1).find(|&end| end >= keep.min(said.len())).unwrap_or(said.len())
}

/// Whether what the bar shows reads: the status whole in three lines; or the status to the end
/// of a sentence, the receipt whole, and the closing words; more than three lines only where the
/// receipt's own sentence takes them.
fn judge(app: &App, cx: &mut Cx, said: &str, keep: usize, shown: &str, width: f64) -> Result<(), String> {
    let lines = app.bar_lines(cx, shown, width);
    let whole = receipt_end(said, keep);
    if shown == said {
        return if lines <= STATUS_LINES || whole >= said.len() { Ok(()) } else { Err(format!("{lines} lines, whole")) };
    }
    let Some(cut) = shown.strip_suffix(STATUS_MORE).map(str::trim_end) else { return Err("cut, and not closed by the closing words".into()) };
    if !said.starts_with(cut) { return Err("not the start of the status".into()); }
    if !cut.ends_with(['.', '?', '!']) || !said[cut.len()..].starts_with(' ') { return Err("not cut at a sentence's end".into()); }
    if cut.len() < whole { return Err("the receipt is cut".into()); }
    if lines > STATUS_LINES && cut.len() != whole { return Err(format!("{lines} lines")); }
    Ok(())
}

/// Three failing parts and a notice: the session's two-failing-parts status (by-hand 13,
/// `s7-threefail`, as it reads on this build), a third part's, and the pattern's notice of
/// `s4-twofail`.
const LONG: &str = "Nothing selected. Fillet 3 failed. The face of Extrude 3 is 4 mm wide beside this edge, Extrude 3 edge (Line 3 / Line 4). A 6 mm fillet needs 6 mm. Showing Extrude 3. Fillet 2 failed. The face of Extrude 1 is 20 mm wide beside this edge, Extrude 1 edge (Line 1 / Line 2). A 25 mm fillet needs 25 mm. Showing Extrude 1. Fillet 1 failed. The face of Extrude 2 is 8 mm wide beside this edge, Extrude 2 edge (Line 1 / Line 2). A 20 mm fillet needs 20 mm. Showing Linear Pattern 1. Linear Pattern 1: 2 of 6 copies are off the body and remove nothing: check the pattern's spacing, count or direction";

#[test]
fn a_status_past_three_lines_ends_after_its_last_whole_sentence_with_the_closing_words() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let keep = "Nothing selected".len();
    // At 1320 x 900 two parts are said whole and the third by its name; the rest is its rows'.
    let shown = app.bar_shows(cx, LONG, keep, WIDTHS[0].1);
    assert_eq!(shown, format!("{} {STATUS_MORE}", &LONG[..LONG.find(" The face of Extrude 2").unwrap()]));
    assert!(app.bar_lines(cx, &shown, WIDTHS[0].1) <= STATUS_LINES);
    assert!(app.bar_lines(cx, LONG, WIDTHS[0].1) > STATUS_LINES, "the cell no longer needs the cut");
    // In a window 900 wide: the first part, and the second by its name.
    let shown = app.bar_shows(cx, LONG, keep, 900. - 412.);
    assert_eq!(shown, format!("{} {STATUS_MORE}", &LONG[..LONG.find(" The face of Extrude 1").unwrap()]));
    // The receipt is whole past three lines, closed where nothing else fits.
    let receipt = "Radius 11 mm. Fillet 1 failed. The face of Extrude 1 is 5 mm wide beside Extrude 1 edge (Line 2 / top), which this fillet runs on to from the edge picked";
    let said = format!("{receipt}. Showing Mirror 1");
    let shown = app.bar_shows(cx, &said, receipt.len(), WIDTHS[1].1);
    assert_eq!(shown, format!("{receipt}. {STATUS_MORE}"));
    for (said, keep) in [(LONG, keep), (said.as_str(), receipt.len())] {
        for (_, width) in WIDTHS { let shown = app.bar_shows(cx, said, keep, width); judge(&app, cx, said, keep, &shown, width).unwrap(); }
    }
}

/// A row renamed to forty letters (decision N-237).
const FORTY: &str = "Mounting flange with four counterbores x";

#[test]
fn a_tree_caption_of_forty_letters_ends_with_an_ellipsis_on_its_one_line() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    assert_eq!(FORTY.len(), 40);
    let list = app.ui.widget(cx, ids!(object_list)).portal_list(cx, ids!(list));
    // The caption's width in a row two deep at the tree's default width (the frames: 154 for the
    // button, less its padding).
    for template in [live_id!(Item), live_id!(ItemSelected)] {
        let row = list.item(cx, 0, template);
        let name = row.button(cx, ids!(name));
        let button = name.borrow().unwrap();
        let laid = button.draw_text.layout(cx, 0., 0., Some(140.), true, Align::default(), FORTY);
        assert_eq!(laid.rows.len(), 1, "{template}: the caption takes {} lines", laid.rows.len());
        assert!(laid.is_truncated, "{template}: the caption is cut with no ellipsis");
        // A caption that fits is not marked.
        let laid = button.draw_text.layout(cx, 0., 0., Some(140.), true, Align::default(), "Fillet 1");
        assert!(!laid.is_truncated && laid.rows.len() == 1);
    }
}

/// The panel's sentence for a repeat whose feature is off, of the length `seed1` brings (on
/// `seed1` it was cut after "makes").
const SEED1: &str = "The repeated feature, Cut 1, is suppressed: Mirror 1 makes nothing until Cut 1 is enabled";

#[test]
fn a_panel_sentence_of_more_than_two_lines_is_shown_whole() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let note = app.ui.label(cx, ids!(selection_note));
    // The note's width in the panel at 1320 x 900 (the frames: 227, less nothing).
    let lines = note.borrow().unwrap().draw_text.layout(cx, 0., 0., Some(227.), true, Align::default(), SEED1).rows.len();
    assert!(lines >= 3, "the cell's sentence takes {lines} lines");
    // Every line of it is shown: the note and the view that holds it take the height of the text.
    let row = app.ui.view(cx, ids!(note_row));
    let row = row.borrow().unwrap();
    assert!(matches!(row.walk.height, Size::Fit { .. }), "the note's row is {:?} high: {lines} lines do not show", row.walk.height);
    assert!(matches!(note.borrow().unwrap().walk.height, Size::Fit { .. }));
}
