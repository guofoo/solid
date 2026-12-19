//! N-284. A view change can answer twice, first in the command and then
//! at draw, when the view reports what is under the still pointer.
use super::*;
use crate::sketch_tools::stay_tests::viewport;
use solid_viewport::{SolidViewportWidgetRefExt, ViewportAction};

#[derive(Clone, Copy, Debug)]
enum ViewPress {
    Button(&'static [LiveId]),
    Key(KeyCode, bool),
}

fn views() -> Vec<ViewPress> {
    // Perspective changes the saved model camera only while editing.
    let camera = |cmd| matches!(cmd, Command::Fit | Command::View(_));
    let mut presses: Vec<_> = App::TOOLBAR_COMMANDS
        .iter()
        .copied()
        .filter(|&(_, cmd)| camera(cmd))
        .map(|(id, _)| ViewPress::Button(id))
        .collect();
    for shift in [false, true] {
        let mods = KeyModifiers {
            shift,
            ..Default::default()
        };
        for code in (0..KeyCode::Unknown.to_index()).map(KeyCode::from_index) {
            if crate::commands::shortcut(code, mods, false).is_some_and(camera) {
                presses.push(ViewPress::Key(code, shift));
            }
        }
    }
    presses
}

impl ViewPress {
    fn send(self, cx: &mut Cx, app: &mut App) {
        match self {
            Self::Key(code, shift) => keys::key(cx, app, code, shift),
            Self::Button(id) => {
                let uid = app.ui.button(cx, id).widget_uid();
                let actions = cx.capture_actions(|cx| {
                    cx.widget_action(uid, ButtonAction::Clicked(Default::default()))
                });
                app.handle_actions(cx, &actions);
            }
        }
    }
}

fn document() -> (String, ItemId) {
    let (_, mut app, other, _) = background(Case::Boundary(20));
    for point in [[-300., -150.], [300., 150.]] {
        app.s.doc.sketch_add_point(1, point, &[]).unwrap();
    }
    (app.s.doc.to_json(), other)
}

fn point_at_origin(cx: &mut Cx, app: &mut App, press: ViewPress) -> Rect {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let rect = Rect {
        pos: dvec2(231., 121.),
        size: dvec2(838., 658.),
    };
    // Resize before Fit so the camera changes. The origin is under
    // the centre pixel, including after Fit, by the two outer points.
    view.lay_out_for_test(Rect {
        size: dvec2(320., 500.),
        ..rect
    });
    if matches!(press, ViewPress::Button(id) if id == ids!(view_front)) {
        view.standard_view(cx, solid_viewport::StandardView::Back);
    }
    view.lay_out_for_test(rect);
    let centre = rect.pos + rect.size * 0.5;
    viewport(cx, app, view.hover_for_test(centre, false).unwrap());
    rect
}

fn cell(source: &str, first: Act, other: ItemId, press: ViewPress) {
    let run = |held: bool| {
        let place = TempPlace::new("held-view");
        let path = place.join("path.solid");
        let (mut cx, mut app) = fixture(source, first, &path);
        let rect = point_at_origin(&mut cx, &mut app, press);
        let centre = rect.pos + rect.size * 0.5;
        let view = app.ui.solid_viewport(&cx, ids!(viewport));
        act(&mut cx, &mut app, first, other);
        assert_eq!(status(&cx, &app), "Solving sketch");
        let mut words = vec![];
        if !held {
            answered(&mut cx, &mut app);
            words = receipt_parts(first, read(&cx, &app, &path).words);
        }
        press.send(&mut cx, &mut app);
        if held {
            assert_eq!(status(&cx, &app), "Solving sketch");
        }
        answered(&mut cx, &mut app);
        // Edge-on views have no hit.
        let cue = if let Some(action) = view.lay_out_for_test(rect) {
            assert!(matches!(action, ViewportAction::SketchHover { .. }));
            viewport(&mut cx, &mut app, action);
            app.s.editor.as_ref().unwrap().on_curve.is_some()
        } else {
            false
        };
        let result = read(&cx, &app, &path);
        if first == Save && matches!(press, ViewPress::Key(..)) {
            assert!(
                cue && result.words.contains("The point goes on the Origin"),
                "{}",
                result.words
            );
        }
        if !held && first == EditRow {
            // The held view belongs to the part. Its receipt precedes
            // the new sketch's opening cue, which is still said once.
            assert_eq!(words, [OPEN, "Pick: click an outline to edit it"]);
            words.insert(1, result.words);
        } else { words.push(result.words); }
        // A move within the snap radius names the same target again.
        // A tool which names nothing (e.g. Pick) leaves the bar alone.
        let moved = if cue {
            let action = view.hover_for_test(centre + dvec2(1., 0.), false).unwrap();
            viewport(&mut cx, &mut app, action);
            Some(read(&cx, &app, &path).words)
        } else {
            None
        };
        let bytes = if first == Save {
            let bytes = result.file.unwrap();
            assert_eq!(bytes, result.snapshot.as_bytes());
            bytes
        } else {
            keys::saved_after(&mut cx, &mut app, &path)
        };
        (crate::refresh::join_status(&words), moved, bytes)
    };
    let expected = run(false);
    let actual = run(true);
    assert!(actual.2 == expected.2, "saved bytes");
    assert_eq!(actual.0, expected.0);
    assert_eq!(actual.1, expected.1, "the next move");
}

#[test]
fn held_views_in_the_editor() {
    let (source, other) = document();
    let presses = views();
    let mut failed = vec![];
    let mut cells = 0;
    for &first in CALLERS.iter().flat_map(|c| c.3) {
        let place = TempPlace::new("editor");
        let (mut cx, mut app) = fixture(&source, first, &place.join("probe.solid"));
        act(&mut cx, &mut app, first, other);
        answered(&mut cx, &mut app);
        eprintln!(
            "{first:?} editor {:?}: {}",
            app.s.editor.as_ref().map(|e| e.id),
            status(&cx, &app)
        );
        if app.s.editor.is_none() {
            continue;
        }
        for &press in &presses {
            cells += 1;
            eprintln!("view {first:?} {press:?}");
            if std::panic::catch_unwind(|| cell(&source, first, other, press)).is_err() {
                failed.push((first, press));
            }
        }
    }
    eprintln!("{cells} cells, {} failed", failed.len());
    assert!(cells > 0);
    assert!(failed.is_empty(), "{failed:?}");
}

// An actual move can arrive instead of the redraw. A later held answer
// can also have been collected by the time the redraw arrives.
#[test]
fn fit_owns_only_its_own_answer_and_only_at_the_still_pointer() {
    for moved in [false, true] {
        let place = TempPlace::new("held-fit");
        let path = place.join("fit.solid");
        let (source, other) = document();
        let (mut cx, mut app) = fixture(&source, Save, &path);
        let fit = ViewPress::Key(KeyCode::KeyF, false);
        let rect = point_at_origin(&mut cx, &mut app, fit);
        let centre = rect.pos + rect.size * 0.5;
        let view = app.ui.solid_viewport(&cx, ids!(viewport));
        act(&mut cx, &mut app, Save, other);
        fit.send(&mut cx, &mut app);
        keys::key(&mut cx, &mut app, KeyCode::KeyW, false);
        assert_eq!(status(&cx, &app), "Solving sketch");
        answered(&mut cx, &mut app);
        let action = if moved {
            view.hover_for_test(centre + dvec2(1., 0.), false)
        } else {
            view.lay_out_for_test(rect)
        };
        viewport(&mut cx, &mut app, action.unwrap());
        let answer = read(&cx, &app, &path);
        eprintln!("moved={moved} {}", answer.words);
        let cue = "Path: click the corners. Return finishes the path. The point goes on the Origin, at (0, 0); hold Alt to place it free";
        if moved {
            assert_eq!(answer.words, cue);
        } else {
            assert_eq!(answer.words, format!("Path added: 1 horizontal, 3 coincident. Saved <file>. {cue}. Finish the sketch first"));
        }
    }
}
