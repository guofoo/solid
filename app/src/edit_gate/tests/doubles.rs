//! N-360, B: the view's double click is its own count. A double is the second of two accepted
//! presses close in time and place, by the platform's rule (`TAP_COUNT_TIME`,
//! `TAP_COUNT_DISTANCE`, a cycle of three); a refused press is forgotten. Review BH's third read
//! found two refused presses move the double: the platform counts 1, 2, 3, 1, and a count that
//! restarted at the platform's every 1 took the accepted pair as 1, 1 and the third press as the
//! double (nine curves and 3675 mm3 for the control's eight and 3600; a label opened one click
//! late).
//!
//! Each press enters the view as the platform's `Event::MouseDown`, at its place and time
//! (`press_view`), and the view says whether it is a double; the click it sends then is given to
//! the app as the view gives it (a test window draws nothing, so the press has no hit).
//! The table: r refused presses (0 to 4) during the check, then a accepted (1 to 4) after the
//! answer, all at one place and at once (0.1 s apart), and again with a pause past the
//! platform's double-click time between the refused and the accepted; for a Line chain's end
//! (after Undo and after Redo) and for a label's double click with Dimension in hand. Each
//! against r = 0: the same press is the double (the platform's count of the accepted presses
//! alone), the same curves, the same file.
use super::*;
use super::entries::{command, drawn, label_click, length_field, press, press_view, returned, type_into, AT_ONCE, PAUSE};

/// The platform's count for presses at one place, `gaps` seconds after the one before, by its
/// documented rule: within 0.5 s one more, after three a first again.
fn platform_counts(gaps: &[f64]) -> Vec<u32> {
    let mut count = 0;
    gaps.iter().enumerate().map(|(i, &gap)| {
        count = if i > 0 && gap < 0.5 && count < 3 { count + 1 } else { 1 };
        count
    }).collect()
}

fn refused_now() -> bool {
    edit_gate::REFUSED_WITH.with(|r| r.borrow_mut().take()).is_some()
}

/// What a run of presses came to: which accepted press the view took as a double, and what was
/// written.
#[derive(Debug, PartialEq)]
struct Came { doubles: Vec<bool>, opened: Option<usize>, curves: usize, volume: f64, file: String }

/// The gaps of the accepted presses: the first after a pause (it follows the chain's last
/// corner, elsewhere, or the refused presses with a pause), or at once after a refused press.
fn gaps(refused: usize, accepted: usize, pause: bool) -> Vec<f64> {
    (0..accepted).map(|i| if i == 0 && (refused == 0 || pause) { PAUSE } else { AT_ONCE }).collect()
}

/// A Line chain with its first segment in hand, the check run by Undo or Redo; r presses at
/// the third corner refused, a accepted after the answer; then a click on the first corner after
/// a pause, Escape, Finish and Extrude 3 built.
fn chain(step: Step, refused: usize, accepted: usize, pause: bool) -> Result<Came, String> {
    let (mut cx, mut app) = drawn(step, &CORNERS[..2], None);
    let at = CORNERS[2];
    let click = |app: &mut App, cx: &mut Cx, at: P2, after: f64| {
        viewport(app, cx, ViewportAction::SketchHover { point: at, snap: Snap::Free, reach: REACH });
        let double = press_view(app, cx, at, after);
        viewport(app, cx, ViewportAction::SketchClick { point: at, raw: at, reach: REACH, snap: Snap::Free, additive: false, double });
        double
    };
    refused_now();
    for i in 0..refused {
        click(&mut app, &mut cx, at, if i == 0 { PAUSE } else { AT_ONCE });
        if !refused_now() { return Err(format!("refused press {i} taken during the check")); }
    }
    release_all(&mut app, &mut cx);
    let doubles = gaps(refused, accepted, pause).into_iter().map(|gap| click(&mut app, &mut cx, at, gap)).collect();
    if refused_now() { return Err("an accepted press refused".into()); }
    click(&mut app, &mut cx, CORNERS[0], PAUSE);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    let (file, curves, volume) = finished(&mut app, &mut cx);
    app.s.gate = None;
    Ok(Came { doubles, opened: None, curves, volume, file })
}

/// Length 1 made 14 after the answer, Dimension in hand, the check run by Undo; r presses on
/// the label refused, a accepted after the answer; Length 1's value typed 18 (and Return) at
/// once where the label's double click opened it; Finish and Extrude 3 built.
fn label(refused: usize, accepted: usize, pause: bool) -> Result<Came, String> {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(LOSS).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    release_all(&mut app, &mut cx);
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    release_all(&mut app, &mut cx);
    label_click(&mut app, &mut cx, LENGTH_1);
    let key = length_field(&mut app, &mut cx);
    type_into(&mut app, &mut cx, &[key], "14");
    returned(&mut app, &mut cx, &[key]);
    release_all(&mut app, &mut cx);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    command(&mut app, &mut cx, SketchCommand::Tool(SketchTool::Dimension));
    hold_nested(&mut app);
    press(&mut app, &mut cx, ids!(undo), None);
    if app.s.unchecked_editor().is_none() { return Err("the check does not run".into()); }
    // A place clear of the sketch, where the label is: a single click there is the Dimension
    // tool's, a double click the label's.
    let at = P1;
    let px = dimensions::Projects::project(&Projection, at).unwrap();
    let give = |app: &mut App, cx: &mut Cx, after: f64| {
        let double = press_view(app, cx, at, after);
        app.sketch_pick(cx, px, Some(u64::from(LENGTH_1)), false, double, &Projection);
        double
    };
    refused_now();
    for i in 0..refused {
        give(&mut app, &mut cx, if i == 0 { PAUSE } else { AT_ONCE });
        if !refused_now() { return Err(format!("refused press {i} taken during the check")); }
    }
    release_all(&mut app, &mut cx);
    let mut doubles = Vec::new();
    let mut opened = None;
    for (i, gap) in gaps(refused, accepted, pause).into_iter().enumerate() {
        doubles.push(give(&mut app, &mut cx, gap));
        if refused_now() { return Err(format!("accepted press {i} refused")); }
        if app.dimension_value_focus && opened.is_none() {
            opened = Some(i);
            let key = length_field(&mut app, &mut cx);
            type_into(&mut app, &mut cx, &[key], "18");
            returned(&mut app, &mut cx, &[key]);
            release_all(&mut app, &mut cx);
        }
    }
    let (file, curves, volume) = finished(&mut app, &mut cx);
    app.s.gate = None;
    Ok(Came { doubles, opened, curves, volume, file })
}

/// One kind of run by the table: r refused (1 to 4) by a accepted (1 to 4), at once and with a
/// pause, each against r = 0 and against the platform's count of the accepted presses alone.
fn table(name: &str, run: &dyn Fn(usize, usize, bool) -> Result<Came, String>) {
    let mut faults = Vec::new();
    let mut cells = 0;
    for accepted in 1..=4 {
        let control = run(0, accepted, false).unwrap_or_else(|e| panic!("{name} control a={accepted}: {e}"));
        let expected: Vec<bool> = platform_counts(&gaps(0, accepted, false)).into_iter().map(|n| n == 2).collect();
        cells += 1;
        if control.doubles != expected { faults.push(format!("{name} r=0 a={accepted}: doubles {:?} for the platform's {expected:?}", control.doubles)); }
        for refused in 1..=4 {
            for pause in [false, true] {
                cells += 1;
                let cell = format!("{name} r={refused} a={accepted}{}", if pause { " paused" } else { "" });
                let came = match run(refused, accepted, pause) {
                    Ok(came) => came,
                    Err(e) => { faults.push(format!("{cell}: {e}")); continue; }
                };
                let mut wrong = Vec::new();
                if came.doubles != control.doubles { wrong.push(format!("doubles {:?} for {:?}", came.doubles, control.doubles)); }
                if came.opened != control.opened { wrong.push(format!("the value opened at press {:?} for {:?}", came.opened, control.opened)); }
                if came.curves != control.curves || (came.volume - control.volume).abs() > 1e-6 {
                    wrong.push(format!("{} curves, {} mm3 for {} and {}", came.curves, came.volume, control.curves, control.volume));
                }
                if came.file != control.file { wrong.push("file not the control's".into()); }
                if !wrong.is_empty() { faults.push(format!("{cell}: {}", wrong.join(", "))); }
            }
        }
    }
    eprintln!("edit gate doubles {name}: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn a_double_click_is_two_accepted_presses_line_end_after_undo() {
    table("Line end after Undo", &|r, a, p| chain(Step::Undo, r, a, p));
}

#[test]
fn a_double_click_is_two_accepted_presses_line_end_after_redo() {
    table("Line end after Redo", &|r, a, p| chain(Step::Redo, r, a, p));
}

#[test]
fn a_double_click_is_two_accepted_presses_label_with_dimension() {
    table("label with Dimension", &label);
}

/// The platform's rule as written here agrees with the platform's constants.
#[test]
fn the_platform_count_is_the_platforms() {
    assert_eq!(makepad_widgets::event::TAP_COUNT_TIME, 0.5);
    assert_eq!(platform_counts(&[PAUSE, AT_ONCE, AT_ONCE, AT_ONCE, AT_ONCE]), [1, 2, 3, 1, 2]);
    assert_eq!(platform_counts(&[PAUSE, AT_ONCE, PAUSE, AT_ONCE]), [1, 2, 1, 2]);
}
