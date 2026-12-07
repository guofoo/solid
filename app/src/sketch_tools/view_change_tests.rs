//! N-153, on the window's own paths with a view of its own (the app's widget tree has no window,
//! so the view is laid out and pointed by its test calls; what it answers is its own):
//! - C1: when the view changes under a still pointer, what is under it is told again, and the
//!   cue and the click after it say and make the same thing as after a move to that pixel.
//! - T1: the pointer has left the last click's reach where the view no longer snaps it there,
//!   the view's 8 px: not before, not only under Alt, and not at 16.
use crate::tests::widget_tree_without_a_window;
use crate::{App, Command, SketchTool};
use crate::features::SketchCommand;
use makepad_widgets::*;
use solid_engine::{Plane, P2};
use solid_viewport::{SolidViewportWidgetRefExt, StandardView, ViewportAction};
use super::next::stay;

fn rect(w: f64, h: f64) -> Rect {
    Rect { pos: dvec2(231., 41.), size: dvec2(w, h) }
}

fn tell(cx: &mut Cx, app: &mut App, told: Vec<ViewportAction>) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| for a in told { cx.widget_action(view.widget_uid(), a) });
    app.handle_actions(cx, &actions);
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

fn open() -> (Cx, App) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    app.refresh_sketches(&mut cx);
    app.ui.solid_viewport(&mut cx, ids!(viewport)).lay_out_for_test(rect(838., 738.));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Line))));
    (cx, app)
}

fn at(cx: &mut Cx, app: &App, p: P2) -> DVec2 {
    app.ui.solid_viewport(cx, ids!(viewport)).window_point_for_test(p).unwrap()
}

fn hover(cx: &mut Cx, app: &mut App, at: DVec2) -> String {
    let told = app.ui.solid_viewport(cx, ids!(viewport)).hover_for_test(at, false);
    tell(cx, app, told.into_iter().collect());
    status(cx, app)
}

/// A press and release where the pointer rests, with no move.
fn press(cx: &mut Cx, app: &mut App, at: DVec2) -> String {
    let told = app.ui.solid_viewport(cx, ids!(viewport)).click_for_test(at, false);
    assert!(matches!(told.as_slice(), [ViewportAction::SketchClick { double: false, .. }]), "{told:?}");
    tell(cx, app, told);
    status(cx, app)
}

fn click(cx: &mut Cx, app: &mut App, p: P2) -> DVec2 {
    let px = at(cx, app, p);
    hover(cx, app, px);
    press(cx, app, px);
    px
}

fn corners(app: &App) -> Vec<P2> {
    app.s.editor.as_ref().unwrap().drawing.corners.clone()
}

fn blank_point(app: &App) -> P2 {
    app.s.editor.as_ref().unwrap().drawing.blank_point()
}

/// The changes of the view the app makes, by command or key (Fit: F; the standard views), and
/// the window's own (a resize, which a draw lays out). The view's own by the mouse (zoom, turn,
/// pan) are told by the same `sketch_rehover`: `every_change_of_the_view_under_a_still_pointer_
/// tells_what_is_under_it_again` in the view's crate.
#[derive(Clone, Copy, Debug)]
enum Change { Resize, Fit, Isometric, Back }

#[test]
fn a_change_of_the_view_under_a_still_pointer_makes_the_cue_again() {
    for change in [Change::Resize, Change::Fit, Change::Isometric, Change::Back] {
        let (mut cx, mut app) = open();
        click(&mut cx, &mut app, [0., 0.]);
        let px = click(&mut cx, &mut app, [20., 0.]);
        assert_eq!(status(&cx, &app), stay(2), "{change:?}");
        let view = app.ui.solid_viewport(&mut cx, ids!(viewport));
        let resized = rect(1100. - 482., 760. - 82.);
        match change {
            Change::Resize => {}
            // Fit after a resize: the framing for the new size is not the one drawn in.
            Change::Fit => {
                let told = view.lay_out_for_test(resized);
                tell(&mut cx, &mut app, told.into_iter().collect());
                assert!(app.command(&mut cx, Command::Fit));
            }
            Change::Isometric => { assert!(app.command(&mut cx, Command::View(StandardView::Isometric))); }
            Change::Back => { assert!(app.command(&mut cx, Command::View(StandardView::Back))); }
        }
        // The draw after it: the window's size, the same but for a resize.
        let size = if matches!(change, Change::Resize | Change::Fit) { resized } else { rect(838., 738.) };
        let told = view.lay_out_for_test(size);
        assert!(told.is_some(), "{change:?}: the view changed under the pointer, and nothing was told");
        tell(&mut cx, &mut app, told.into_iter().collect());
        let cue = status(&cx, &app);
        // As a move to the same pixel says it (Fit's own words, "Fit to view", give way to it).
        let lands = blank_point(&app);
        assert_eq!(hover(&mut cx, &mut app, px), cue, "{change:?}");
        assert_eq!(blank_point(&app), lands, "{change:?}");
        if matches!(change, Change::Resize) {
            assert!(cue.starts_with("Segment "), "{change:?}: {cue}");
        }
        // The press with no move makes what the cue said: a corner where it measured to, or
        // nothing where it said a click places nothing.
        let lands = blank_point(&app);
        let said = status(&cx, &app);
        press(&mut cx, &mut app, px);
        if said == stay(2) {
            assert_eq!(corners(&app).len(), 2, "{change:?}");
        } else {
            assert_eq!(corners(&app).len(), 3, "{change:?}: {said}");
            assert_eq!(corners(&app)[2], lands, "{change:?}: {said}");
        }
    }
}

/// How the view looks when the chain is drawn: as the sketch was entered (about 3.7 pixels to
/// the millimetre), closer (about 13: a reach fixed in millimetres, say 2.433 or 1, says the
/// pointer is still on the corner at 12 pixels there), and turned (Isometric), where the pixels
/// of a millimetre differ along the plane's two directions.
#[derive(Clone, Copy, Debug)]
enum Look { AsEntered, Closer, Turned }

#[test]
fn the_pointer_leaves_the_last_click_where_the_view_no_longer_snaps_it_there() {
    for look in [Look::AsEntered, Look::Closer, Look::Turned] {
        let (mut cx, mut app) = open();
        let view = app.ui.solid_viewport(&mut cx, ids!(viewport));
        let told = match look {
            Look::AsEntered => None,
            // A taller view at the same framing: more pixels to the millimetre.
            Look::Closer => view.lay_out_for_test(rect(838. * 3.5, 738. * 3.5)),
            Look::Turned => {
                assert!(app.command(&mut cx, Command::View(StandardView::Isometric)));
                view.lay_out_for_test(rect(838., 738.))
            }
        };
        tell(&mut cx, &mut app, told.into_iter().collect());
        let per_mm = (at(&mut cx, &app, [1., 0.]) - at(&mut cx, &app, [0., 0.])).length();
        if matches!(look, Look::Closer) { assert!(per_mm > 12.5, "{look:?}: {per_mm} px to the mm"); }
        click(&mut cx, &mut app, [0., 0.]);
        let px = click(&mut cx, &mut app, [20., 0.]);
        assert_eq!(status(&cx, &app), stay(2), "{look:?}");
        // Within the view's 8 px the pointer is still on the last click.
        for by in [3., 7.] {
            assert_eq!(hover(&mut cx, &mut app, px + dvec2(by, 0.)), stay(2), "{look:?}, {by} px");
            assert_eq!(press(&mut cx, &mut app, px + dvec2(by, 0.)), stay(2), "{look:?}, {by} px");
            assert_eq!(corners(&app).len(), 2, "{look:?}, {by} px");
        }
        // At 12 px it has left, without Alt: the cue measures to where the click then lands.
        let cue = hover(&mut cx, &mut app, px + dvec2(12., 0.));
        assert!(cue.starts_with("Segment "), "{look:?} ({per_mm} px to the mm): {cue}");
        let lands = blank_point(&app);
        assert_ne!(lands, [20., 0.], "{look:?}");
        press(&mut cx, &mut app, px + dvec2(12., 0.));
        assert_eq!(corners(&app), vec![[0., 0.], [20., 0.], lands], "{look:?}");
    }
}
