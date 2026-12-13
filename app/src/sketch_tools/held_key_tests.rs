//! N-281. The window gets independent key and text events. Make each
//! press behind Finish, then compare with the settled window.
use super::*;
use solid_engine::FacePick;
use solid_model::{Axis, PatternKind, Plane3, Shape, ShapeKind};

fn text(cx: &mut Cx, app: &mut App, c: char) {
    app.handle_event(
        cx,
        &Event::TextInput(TextInputEvent {
            input: c.to_string(),
            ..Default::default()
        }),
    );
}

pub(super) fn key(cx: &mut Cx, app: &mut App, code: KeyCode, shift: bool) {
    let press = KeyEvent {
        key_code: code,
        modifiers: KeyModifiers {
            shift,
            ..Default::default()
        },
        ..Default::default()
    };
    app.handle_event(cx, &Event::KeyDown(press.clone()));
    text(cx, app, code.to_char(shift).unwrap());
    app.handle_event(cx, &Event::KeyUp(press));
}

// Run the real Save command after reading the answer. Each file has its
// own path and its own writer. The bytes must agree across both routes.
pub(super) fn saved_after(cx: &mut Cx, app: &mut App, path: &Path) -> Vec<u8> {
    assert!(app.command(cx, Command::Save));
    answered(cx, app);
    let bytes = std::fs::read(path).unwrap();
    let saved = app.s.doc.save_snapshot().into_document().to_json();
    assert!(bytes == saved.as_bytes());
    bytes
}

fn shortcut_cell(code: KeyCode, shift: bool) {
    let run = |here| {
        let place = TempPlace::new("finish-key");
        let path = place.join("key.solid");
        let (mut cx, mut app, other, _) = background(Case::Boundary(20));
        app.s.path = Some(path.clone());
        draft(&mut app, Finish, false);
        app.document_changed(&mut cx);
        crate::dimension_edit::DRAW_HERE.set(here);
        act(&mut cx, &mut app, Finish, other);
        crate::dimension_edit::DRAW_HERE.set(false);
        let first = if here {
            answered(&mut cx, &mut app);
            let receipt = status(&cx, &app);
            assert!(receipt.starts_with(OPEN));
            receipt
        } else {
            assert!(app.input_is_held());
            String::new()
        };
        key(&mut cx, &mut app, code, shift);
        if !here {
            assert_eq!(status(&cx, &app), "Solving sketch");
        }
        answered(&mut cx, &mut app);
        let answer = status(&cx, &app);
        assert_ne!(first, answer);
        let words = crate::refresh::join_status(&[first, answer]);
        (words, saved_after(&mut cx, &mut app, &path))
    };
    let expected = run(true);
    let actual = run(false);
    assert_eq!(actual.0, expected.0, "{code:?}, shift={shift}");
    assert!(!actual.0.contains("no longer applies"));
    assert!(actual.1 == expected.1);
}

#[test]
fn shortcuts_that_send_text() {
    // Makepad's key injection emits printable text for the plain key
    // and Shift, never for Control, Command or Alt. Ask shortcut itself
    // which of these keys are commands.
    let mut failures = vec![];
    let mut cells = 0;
    for shift in [false, true] {
        let mods = KeyModifiers {
            shift,
            ..Default::default()
        };
        for code in (0..KeyCode::Unknown.to_index()).map(KeyCode::from_index) {
            if code.to_char(shift).is_none()
                || crate::commands::shortcut(code, mods, false).is_none()
            {
                continue;
            }
            cells += 1;
            eprintln!("shortcut {code:?}, shift={shift}");
            if std::panic::catch_unwind(|| shortcut_cell(code, shift)).is_err() {
                failures.push((code, shift));
            }
        }
    }
    assert!(cells > 0);
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn size_starters_without_a_key() {
    let place = TempPlace::new("size-characters");
    let path = place.join("unchanged.solid");
    let (mut cx, mut app, other, _) = background(Case::Boundary(20));
    draft(&mut app, Finish, false);
    app.document_changed(&mut cx);
    crate::dimension_edit::DRAW_HERE.set(true);
    act(&mut cx, &mut app, Finish, other);
    crate::dimension_edit::DRAW_HERE.set(false);
    answered(&mut cx, &mut app);
    let expected = format!("{}. The sketch key no longer applies", status(&cx, &app));
    let document = app.s.doc.to_json();
    let starters: String = (' '..='~')
        .filter(|&c| crate::sketch_ui::starts_line_size(c))
        .collect();
    assert!(!starters.is_empty());
    eprintln!("size starters {starters:?}");
    for c in starters.chars() {
        let (mut cx, mut app, _) = pending(Finish, &path);
        text(&mut cx, &mut app, c);
        answered(&mut cx, &mut app);
        assert_eq!(status(&cx, &app), expected, "{c}");
        assert!(app.s.doc.to_json() == document);
    }
}

#[test]
fn an_unbound_letter_is_silent() {
    let place = TempPlace::new("unbound-letter");
    for direct in [false, true] {
        let (mut cx, mut app, _) = pending(Finish, &place.join("letter.solid"));
        if direct {
            assert!(app.sketch_key(&mut cx, KeyCode::KeyJ, false));
        } else {
            key(&mut cx, &mut app, KeyCode::KeyJ, false);
        }
        answered(&mut cx, &mut app);
        assert_eq!(
            status(&cx, &app),
            format!("{OPEN}. Sketch 1: 21 paths, no closed outline")
        );
    }
}

#[test]
fn a_label_in_the_closed_editor_is_silent() {
    let (mut cx, mut app, other, _) = background(Case::Boundary(20));
    let radius = app
        .s
        .doc
        .sketch_constrain(1, Constraint::Radius(6, 3.))
        .unwrap();
    draft(&mut app, Finish, false);
    app.document_changed(&mut cx);
    act(&mut cx, &mut app, Finish, other);
    assert!(app.input_is_held());
    let before = app.s.doc.history_mark();
    app.pick_label(&mut cx, radius.into(), false, None);
    answered(&mut cx, &mut app);
    assert_eq!(
        status(&cx, &app),
        format!("{OPEN}. Sketch 1: 21 paths, no closed outline")
    );
    assert_eq!(app.s.doc.history_mark(), before + 1);
    assert!(app.s.editor.is_none());
}

// AV's suppression sequence on both routes of seed_off::Route.
fn idle(mirror: bool) {
    let (mut cx, mut app, other, _) = background(Case::Boundary(63));
    let doc = &mut app.s.doc;
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(
        block,
        Shape::Box {
            width: 80.,
            height: 20.,
            depth: 40.,
        },
    );
    doc.set_position(block, [0.; 3]);
    let hole = doc
        .hole(
            block,
            4.,
            Some(6.),
            FacePick {
                point: [20., 10., 10.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let (repeat, name) = if mirror {
        (
            doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false)
                .unwrap(),
            "Mirror 1",
        )
    } else {
        (
            doc.pattern(
                hole,
                PatternKind::Linear {
                    axis: Axis::X,
                    spacing: 8.,
                    count: 2,
                },
            )
            .unwrap(),
            "Linear Pattern 1",
        )
    };
    draft(&mut app, Finish, false);
    app.document_changed(&mut cx);
    act(&mut cx, &mut app, Finish, other);
    app.pick_tree_row(&mut cx, hole, false, false, false);
    app.command(&mut cx, Command::Suppress(true));
    app.pick_tree_row(&mut cx, block, false, false, false);
    assert_eq!(status(&cx, &app), "Solving sketch");
    answered(&mut cx, &mut app);
    let finish = format!("{OPEN}. Sketch 1: 64 paths, no closed outline");
    let suppressed = format!("Hole 1 suppressed. {name} repeats nothing while it is");
    assert_eq!(
        status(&cx, &app),
        format!("{finish}. Selected Hole 1. {suppressed}. Selected Box 1")
    );
    assert_eq!(app.s.inputs().rows(), [block]);
    let saved = app.s.doc.save_snapshot().into_document();
    assert!(saved.item(hole).unwrap().suppressed);
    assert_eq!(saved.repeats_nothing_for(repeat), Some(hole));
}

#[test]
fn linear_repeat_follows_its_suppression() {
    idle(false);
}
#[test]
fn mirror_follows_its_suppression() {
    idle(true);
}
