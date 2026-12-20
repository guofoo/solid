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

pub(in crate::refresh) fn check(app: &App, cx: &mut Cx, said: &str, pieces: Option<&StatusPieces>) {
    {
        let mut longest = LONGEST.lock().unwrap_or_else(|e| e.into_inner());
        if said.len() > *longest {
            *longest = said.len();
            eprintln!("[bar-longest] {} chars, {} lines at 1320: {said}", said.len(), app.bar_lines(cx, said, WIDTHS[0].1));
        }
    }
    for (window, width) in WIDTHS {
        let shown = app.bar_shows(cx, said, pieces, width);
        if let Err(why) = judge(app, cx, said, pieces, &shown, width) {
            panic!("In a window {window} wide the bar shows {shown:?} of {said:?} ({pieces:?}): {why}");
        }
    }
}

/// Whether what the bar shows is what N-283 (ruling 3) promises: never more than three lines;
/// the status whole where it fits; else the receipt and the rows' pieces in order, each whole or
/// not at all, as many as fit, then the closing words; and where even that takes more than
/// three lines, its beginning cut at the end of a word and ending in "…".
fn judge(app: &App, cx: &mut Cx, said: &str, pieces: Option<&StatusPieces>, shown: &str, width: f64) -> Result<(), String> {
    let lines = app.bar_lines(cx, shown, width);
    if lines > STATUS_LINES { return Err(format!("{lines} lines")); }
    if shown == said { return Ok(()); }
    let fits: Vec<String> = match pieces {
        Some(pieces) => {
            if pieces.joined(pieces.rows.len()) != said { return Err("the pieces are not the status".into()); }
            (0..=pieces.rows.len()).map(|k| pieces.joined(k)).collect()
        }
        None => vec![said.to_owned()],
    };
    if let Some(kept) = fits.iter().position(|f| f == shown) {
        let Some(pieces) = pieces else { return Err("a status of no rows' pieces is cut".into()) };
        if fits.iter().skip(kept + 1).any(|text| app.bar_lines(cx, text, width) <= STATUS_LINES) {
            return Err(format!("a longer prefix fits after {kept} of {} pieces", pieces.rows.len()));
        }
        return Ok(());
    }
    // N-429 supersedes the trailing ellipsis only when retaining the
    // entry end forces a shorter reply or would remove its first words.
    if let Some(end) = app.entry_end.map(editor_entry::End::words).filter(|end| said.ends_with(end)) {
        if !shown.contains(end) { return Err("cut inside the entry cancellation".into()); }
        if fits.iter().any(|s| !s.starts_with(end) && app.bar_lines(cx, s, width) <= STATUS_LINES) {
            return Err("shortened a reply that fits with the cancellation".into());
        }
        if !shown.starts_with(said.split_whitespace().next().unwrap_or("")) {
            return Err("lost the beginning of the reply".into());
        }
        return Ok(());
    }
    let Some(begun) = shown.strip_suffix(STATUS_CUT) else { return Err("cut, and not ended in \"…\"".into()) };
    if !fits.iter().any(|f| f.starts_with(begun)) { return Err("not the beginning of the status".into()); }
    // Cut only where the least the fit can show takes more than three lines.
    if app.bar_lines(cx, &fits[0], width) <= STATUS_LINES { return Err("cut where the receipt fits".into()); }
    Ok(())
}

fn pieces(receipt: &str, rows: &[&str]) -> StatusPieces {
    StatusPieces { receipt: receipt.into(), rows: rows.iter().map(|r| crate::health::RowPiece { words: (*r).to_owned(), ..Default::default() }).collect(), hidden: Default::default(), shown: None, picking: false, prompt: None, after: vec![] }
}

/// Three failing parts and a pattern's notice (by-hand 13's `s7-threefail` as it reads on this
/// build, a third part's, `s4-twofail`'s notice under the reviewer's name with a full stop).
const ROWS: [&str; 4] = [
    "Fillet 3 failed. The face of Extrude 3 is 4 mm wide beside this edge, Extrude 3 edge (Line 3 / Line 4). A 6 mm fillet needs 6 mm. Showing Extrude 3",
    "Fillet 2 failed. The face of Extrude 1 is 20 mm wide beside this edge, Extrude 1 edge (Line 1 / Line 2). A 25 mm fillet needs 25 mm. Showing Extrude 1",
    "Fillet 1 failed. The face of Extrude 2 is 8 mm wide beside this edge, Extrude 2 edge (Line 1 / Line 2). A 20 mm fillet needs 20 mm. Showing Linear Pattern 1",
    "West wing. Inner holes beyond mounting slots: 2 of 9 copies are off the body and remove nothing: check the pattern's spacing, count or direction",
];

#[test]
fn the_bar_leaves_out_whole_rows_pieces_and_never_cuts_inside_one() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let long = pieces("Nothing selected", &ROWS);
    let said = long.joined(4);
    // At 1320 x 900 two parts are said and the rest is left to the rows; at 900 wide, one.
    for (width, kept) in [(WIDTHS[0].1, 2), (900. - 412., 1)] {
        let shown = app.bar_shows(cx, &said, Some(&long), width);
        assert_eq!(shown, long.joined(kept), "at {width}");
        judge(&app, cx, &said, Some(&long), &shown, width).unwrap();
    }
    // A name with a full stop in it is inside its piece: the bar never ends at "West wing.".
    let named = pieces("Selected Plane 1", &ROWS[3..]);
    for width in [WIDTHS[1].1, 665. - 412., 700. - 412.] {
        let shown = app.bar_shows(cx, &named.joined(1), Some(&named), width);
        assert!(!shown.contains("West wing. There is more"), "{shown}");
        assert!(shown == named.joined(0) || shown == named.joined(1), "{shown}");
    }
}

/// The reviewer's 637 characters (the by-hand 7 bracket, Extrude 1 reversed, Sketch 4
/// selected): Sketch 4's own row's notice is a piece like any other row's.
const SKETCH4: [&str; 4] = [
    "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, copy 2 of Mirror 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now",
    "Union 1: The bodies do not touch",
    "Mirror 1: The repeated feature leaves pieces that do not touch",
    "Fillet 1: The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, copy 2 of Mirror 1 where it was picked; it is rounded from end to end, 100 mm. Open Edges and press Return to keep it as it is now",
];

#[test]
fn the_637_characters_take_three_lines_at_900_wide() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let mut status = pieces("Selected Sketch 4", &SKETCH4);
    status.shown = Some(10);
    for (row, id) in status.rows.iter_mut().zip([10, 6, 7, 13]) { row.owners.push(id); }
    let said = status.joined(4);
    assert_eq!(said.len(), 637);
    for width in [WIDTHS[0].1, 900. - 412.] {
        let shown = app.bar_shows(cx, &said, Some(&status), width);
        assert!(app.bar_lines(cx, &shown, width) <= STATUS_LINES, "at {width}: {shown}");
        let ending = if shown.contains(SKETCH4[0]) { "There is more: select another marked row in the tree to read it" }
            else { "The rest is in Properties and at the other marked rows in the tree" };
        assert!(shown.ends_with(ending), "{shown}");
        judge(&app, cx, &said, Some(&status), &shown, width).unwrap();
    }
}

#[test]
fn a_prompt_of_more_than_three_lines_keeps_its_beginning_and_ends_in_an_ellipsis() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    // Circular Pattern's first hover is whole at every width.
    let hover = "Under the pointer: the top of Extrude 1. Circular Pattern of Hole 1: click a round face or a round edge to turn about its axis, a straight edge to turn about it, or choose X, Y or Z. The right button offers Select Other, for a face or an edge behind it.";
    for (_, width) in ALONE { assert_eq!(app.bar_shows(cx, hover, None, width), hover); }
    // Fillet's tip over an edge of a body named with a hundred letters (the frames: three lines
    // at 900 x 700): whole at 1320; at 640 it takes more than three lines and ends in "…"
    // (N-283, ruling 3: a prompt can end in "…" in a narrow window).
    let hover = format!("Under the pointer: {} middle edge (bottom / front). Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. The right button offers Select Other, for a face or an edge behind it.", "Mounting ".repeat(10).trim_end());
    assert_eq!(app.bar_shows(cx, &hover, None, ALONE[2].1), hover);
    let narrow = app.bar_shows(cx, &hover, None, ALONE[0].1);
    assert!(narrow.starts_with("Under the pointer: Mounting") && narrow.ends_with(STATUS_CUT), "{narrow}");
    let hover = hover.as_str();
    judge(&app, cx, hover, None, &narrow, ALONE[0].1).unwrap();
}

#[test]
fn a_receipt_of_more_than_three_lines_keeps_its_first_words_and_ends_in_an_ellipsis() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    // A receipt longer than three lines keeps its first words, the rows' pieces wait for their
    // rows, and the closing words are counted in the three lines.
    let receipt = format!("Renamed to {}", "Mounting ".repeat(80).trim_end());
    let status = pieces(&receipt, &ROWS[..1]);
    for (_, width) in ALONE {
        let shown = app.bar_shows(cx, &status.joined(1), Some(&status), width);
        assert!(shown.starts_with("Renamed to Mounting") && shown.ends_with(STATUS_CUT), "{shown}");
        judge(&app, cx, &status.joined(1), Some(&status), &shown, width).unwrap();
    }
}

/// The width of the bar's text where the status takes the whole line and the hint none (a
/// status of more than one line, N-283 ruling 2): the window less the bar's padding and the
/// status's sides (22 + 6; the frames: the status 878 wide at 900 x 700).
pub(in crate::refresh) const ALONE: [(u32, f64); 3] = [(640, 612.), (900, 872.), (1320, 1292.)];

/// Every kind of thing the bar is given (N-283, ruling 3), each longer than three lines, by
/// three widths, on the bar's own label: never more than three lines; the first words are the
/// receipt's; "…" or the closing words end it where something was left.
#[test]
fn every_kind_of_status_takes_at_most_three_lines_at_every_width() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let long = |head: &str| format!("{head} {}", "Mounting flange with four counterbores, ".repeat(24).trim_end());
    let receipt = long("Renamed Box 1 to");
    let report = "The display worker stopped and was started again: the part is built anew".to_owned();
    let kinds: Vec<(&str, String, Option<StatusPieces>)> = vec![
        ("a receipt", receipt.clone(), Some(pieces(&receipt, &[]))),
        ("a prompt", long("Fillet: click the edges."), None),
        ("a hover's tip", long("Under the pointer: Extrude 1 edge (Line 1 / top)."), None),
        ("a selected row with its notice", String::new(), Some(pieces("Selected Linear Pattern 1", &[&long("Linear Pattern 1: 7 of 9 copies are off the body:")]))),
        ("a receipt with rows' pieces", String::new(), Some(pieces(&long("Height 2 mm."), &ROWS))),
        ("a worker's report", String::new(), Some(StatusPieces { receipt: "Height 2 mm".into(), rows: ROWS.iter().map(|r| crate::health::RowPiece { words: (*r).to_owned(), ..Default::default() }).collect(), hidden: Default::default(), shown: None, picking: false, prompt: None, after: vec![long(&report)] })),
    ];
    for (kind, said, status) in &kinds {
        let said = status.as_ref().map_or_else(|| said.clone(), |p| p.joined(p.rows.len()));
        let first: String = said.split(' ').take(3).collect::<Vec<_>>().join(" ");
        for (window, width) in ALONE {
            assert!(app.bar_lines(cx, &said, width) > STATUS_LINES, "{kind} at {window}: the cell's text fits");
            let shown = app.bar_shows(cx, &said, status.as_ref(), width);
            assert!(shown.starts_with(&first), "{kind} at {window}: {shown}");
            assert!(shown.ends_with(STATUS_CUT) || shown.ends_with(STATUS_MORE), "{kind} at {window}: {shown}");
            if let Err(why) = judge(&app, cx, &said, status.as_ref(), &shown, width) { panic!("{kind} at {window}: {why}: {shown}"); }
        }
    }
}

/// The selected row's own notice is a row's piece (N-283, ruling 3; review AS's second read):
/// by the real path, the receipt said and its pieces read as the bar holds them, at 900 wide.
fn selected_at_900(app: &mut App, cx: &mut Cx, name: &str) -> (String, StatusPieces, String) {
    let id = app.s.doc.items().iter().find(|i| i.name == name).unwrap().id;
    app.pick(cx, Some(id), false);
    round(app, cx);
    let (said, pieces) = app.status_said.clone();
    let pieces = pieces.unwrap_or_else(|| panic!("{name}: the status has no pieces: {said}"));
    let note = app.s.change_notice(id).or_else(|| app.s.failure_text(id)).unwrap_or_else(|| panic!("{name} has no notice"));
    // The receipt is the selection's words alone; the row's notice is in a row's piece.
    assert_eq!(pieces.receipt, format!("Selected {name}"), "{name}: the receipt of {said:?}");
    assert!(pieces.rows.iter().any(|r| r.words.contains(note.trim_end_matches('.'))), "{name}: its notice is no row's piece of {said:?}");
    let shown = app.bar_shows(cx, &said, Some(&pieces), ALONE[1].1);
    judge(app, cx, &said, Some(&pieces), &shown, ALONE[1].1).unwrap_or_else(|why| panic!("{name}: {why}: {shown}"));
    assert!(shown.starts_with(&format!("Selected {name}")), "{shown}");
    assert!(!shown.ends_with(STATUS_CUT), "{name}: the bar cut its pieces: {shown}");
    (said, pieces, shown)
}

const BRACKET7: &str = include_str!("../../../../docs/notes/2026-12-03/by-hand-7/bracket.solid");

#[test]
fn the_reversed_brackets_sketch_4_gives_its_notice_as_a_rows_piece_at_900() {
    // The by-hand 7 bracket with Extrude 1 reversed (the reviewer's reverse.solid).
    let text = BRACKET7.replacen(r#""extrude": {"sketch": 1, "height": 100.0,"#, r#""extrude": {"sketch": 1, "height": -100.0,"#, 1);
    assert_ne!(text, BRACKET7);
    let (mut cx, mut app) = super::orders::opened_as_saved(&text);
    round(&mut app, &mut cx);
    let (said, pieces, shown) = selected_at_900(&mut app, &mut cx, "Sketch 4");
    assert!(app.bar_lines(&mut cx, &said, ALONE[1].1) > STATUS_LINES, "the whole status fits: {said}");
    // As the window shows it at 900 x 700: the receipt, Sketch 4's notice, Union 1's, the
    // closing words.
    assert!(pieces.rows[0].words.starts_with("The edge Extrude 1 edge (Line 4 / Line 5) no longer ends"), "{said}");
    assert_eq!(shown, join_status(&[&pieces.receipt, &pieces.rows[0].words, &pieces.rows[1].words,
        "There is more: select another marked row in the tree to read it"]));
}

const S4_TWOFAIL: &str = include_str!("../../../../docs/notes/2026-12-11/by-hand-13-parts/s4-twofail.solid.unchecked");

#[test]
fn the_linear_pattern_after_count_9_gives_its_notice_as_a_rows_piece_at_900() {
    let (mut cx, mut app) = super::orders::opened_as_saved(S4_TWOFAIL);
    round(&mut app, &mut cx);
    let pattern = app.s.doc.items().iter().find(|i| i.name == "Linear Pattern 1").unwrap().id;
    let receipt = crate::fields::apply_field(&mut app.s.doc, pattern, Field::Size(2), "9");
    assert!(receipt.starts_with("Count 9"), "{receipt}");
    app.status(&mut cx, &receipt);
    app.document_changed(&mut cx);
    round(&mut app, &mut cx);
    let plane = app.s.doc.items().iter().find(|i| i.name == "Plane 1").unwrap().id;
    app.pick(&mut cx, Some(plane), false);
    round(&mut app, &mut cx);
    // Its notice of five copies off the part takes more than three lines: the receipt and the
    // closing words, as the window shows them at 900 x 700.
    let (_, pieces, shown) = selected_at_900(&mut app, &mut cx, "Linear Pattern 1");
    assert!(pieces.rows[0].words.contains("Copy 9 lands off the part"), "{:?}", pieces.rows);
    assert_eq!(shown, "Selected Linear Pattern 1. The rest is in Properties");
}

/// The hint takes what the status leaves of the bar's line (N-283, ruling 2): the reviewer's
/// receipt and hint at 900 x 700, and by the three widths: the status has its one line's width
/// first; the hint the rest, or none; a status of more than one line leaves it nothing.
#[test]
fn the_hint_takes_what_the_status_leaves_of_the_bars_line() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let name = format!("{} middle", "Mounting ".repeat(10).trim_end());
    let receipt = format!("Selected the front of {name}");
    let hint = format!("Flat face of {name}, 6000 mm2. Shell, Hole or Sketch on Face");
    let one_line = |text: &str, cx: &mut Cx| app.ui.label(cx, ids!(status)).borrow().unwrap()
        .draw_text.layout(cx, 0., 0., None, false, Align::default(), text).size_in_lpxs.width as f64;
    // The line the status's box and the hint share: the window less the bar's padding (22).
    for (window, share) in [(640, 618.), (900, 878.), (1320, 1298.)] {
        for status in [receipt.as_str(), "Selected Box 1", &format!("Renamed to {}", "Mounting ".repeat(30).trim_end())] {
            let room = app.hint_room(cx, status, &hint, share).unwrap();
            let left = share - 4. - room - 7.;
            let width = one_line(status, cx);
            if width <= share - 4. - 7. - 48. {
                assert!(left >= width, "at {window}: the status {status:?} needs {width} and has {left}");
                assert!(room > 0., "at {window}: the hint gets nothing beside {status:?}");
            } else {
                assert_eq!(room, 0., "at {window}: the hint takes {room} from {status:?}");
            }
        }
    }
    // The reviewer's case: at 900 the receipt is whole on its line and the hint is cut after it.
    let room = app.hint_room(cx, &receipt, &hint, 878.).unwrap();
    assert!(room > 0. && room < one_line(&hint, cx), "{room}");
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
        assert!(laid.is_truncated, "{template}: the caption is cut");
        // A sign is drawn: the row ends in the ellipsis glyph, which stands beyond the text
        // (review AS, 7: with the text clipped and no ellipsis the row was cut and unmarked).
        let row = &laid.rows[0];
        assert!(row.glyphs.last().is_some_and(|g| g.cluster >= row.text.len()), "{template}: the caption is cut with no ellipsis drawn");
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
    // And it does not shrink below the two lines it had, nor the bar below one line of the tag.
    for (floor, height) in [(app.ui.view(cx, ids!(note_floor)), 42.), (app.ui.view(cx, ids!(status_box)), 28.)] {
        let floor = floor.borrow().unwrap();
        assert_eq!(floor.walk.height, Size::Fixed(height));
    }
}

const LINK: &str = include_str!("../../../../docs/notes/2026-12-11/by-hand-13-parts/s7-fillet.solid.unchecked");

/// What the panel's line under the edge count shows, the Fillet selected, after its part settled.
fn edges_line(app: &mut App, cx: &mut Cx) -> Option<String> {
    let fillet = app.s.doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
    app.pick(cx, Some(fillet), false);
    round(app, cx);
    app.refresh_panels(cx);
    let line = app.ui.label(cx, ids!(edges_said));
    line.visible().then(|| line.text())
}

#[test]
fn the_panel_says_how_far_a_fillet_runs_whether_its_part_builds_or_fails() {
    // The link's Fillet 1 at r4 rounds the tangent loop: four edges from the one picked. Read
    // on the window's own label, the count coming with the build's answer for the row (item 8).
    let (mut cx, mut app) = super::orders::opened_as_saved(LINK);
    let cx = &mut cx;
    round(&mut app, cx);
    let built = edges_line(&mut app, cx);
    let run = ". Fillet 1 runs on from it round the edges tangent to it: 4 edges, 215.398 mm in all";
    assert!(built.as_deref().is_some_and(|l| l.starts_with("1 edge picked: ") && l.ends_with(run)), "r4: {built:?}");
    // At r11 the fillet fails beside the far edge: the line says the pick, and that how far it
    // runs on is not known (N-340).
    let fillet = app.s.doc.items().iter().find(|i| i.name == "Fillet 1").unwrap().id;
    let message = crate::fields::apply_field(&mut app.s.doc, fillet, Field::Size(0), "11");
    app.status(cx, &message);
    app.document_changed(cx);
    round(&mut app, cx);
    assert!(app.s.failures.contains_key(&fillet), "r11 built");
    let failed = edges_line(&mut app, cx);
    let unknown = ". How far Fillet 1 runs on round the edges tangent to it is not known while Fillet 1 fails";
    assert!(failed.as_deref().is_some_and(|l| l.starts_with("1 edge picked: ") && l.ends_with(unknown)), "r11: {failed:?}");
}

pub(super) mod readout;

#[test]
fn the_status_keeps_grouped_numbers_whole() {
    // Room for "Load 1…" but not all four digits. Also try a grouped
    // number first, where the oversized-word fallback could split it.
    for space in ['\u{a0}', '\u{2007}', '\u{202f}'] {
        let number = format!("1{space}400 N");
        let message = format!("Load {number}");
        assert_eq!(cap_status(&message, |s| s.chars().count() <= 7), "Load…");
        assert_eq!(cap_status(&number, |s| s.chars().count() <= 3), "…");
    }
}

#[test]
fn ask_wait_note_widths() {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let kept = "Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold. Conflicts with Vertical: Line 1, Fix: Point 1, Distance 1 = 12 mm. Sketch 1 has 597 degrees of freedom left. Circle 1 can still change radius";
    let reached = "Distance 1 = 44 mm. Sketch 1 has 597 degrees of freedom left. Circle 1 can still change radius";
    let mut red = vec![];
    for (window, width) in readout::measured([1320, 760, 483]) {
        let notes = ["Your click while the sketch was solving was not taken.",
            "What you typed while the sketch was solving was not taken.",
            "Your click and typing while the sketch was solving were not taken."];
        for words in ["Solving sketch — click not taken, please click again.",
            "Solving sketch — typing not taken, please type again.",
            "Solving sketch — click and typing not taken, please try again.", kept, reached]
            .into_iter().map(str::to_owned)
            .chain(notes.into_iter().flat_map(|note| [kept, reached].map(|answer| format!("{note} {answer}")))) {
            let lines = app.bar_lines(&mut cx, &words, width);
            let shown = app.bar_shows(&mut cx, &words, None, width);
            eprintln!("FIT {window} {width} {lines} lines: {words:?} -> {shown:?}");
            judge(&app, &mut cx, &words, None, &shown, width).unwrap();
            let must_show = words.split_once(". Conflicts with").map_or(words.as_str(), |(verdict, _)| verdict);
            if !shown.starts_with(must_show) || (window != 483 && shown != words) {
                red.push((window,lines,shown));
            }
        }
    }
    assert!(red.is_empty(), "bar did not fit {red:?}");
}
