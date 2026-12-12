use super::*;
use solid_engine::{Constraint, Plane};
use solid_model::Document;

fn setup() -> (Document, u64, Drawing) {
    let mut d = Drawing::default();
    d.choose(SketchTool::Path);
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    (doc, id, d)
}

#[test]
fn return_or_a_second_click_on_the_last_corner_finishes_one_open_path_in_one_edit() {
    for repeat in [false, true] {
        let (mut doc, id, mut d) = setup();
        let before = doc.sketch_geometry(id);
        for p in [[0., 0.], [7., 0.], [7., 4.]] {
            assert_eq!(d.click(p, 0.1), Effect::Preview);
        }
        let done = if repeat { d.click([7., 4.], 0.1) } else { d.close() };
        assert_eq!(
            d.commit(&mut doc, id, done),
            "Path added: 1 horizontal, 1 vertical, 1 coincident with the origin"
        );
        assert_eq!(doc.sketch_paths(id), [vec![1, 2]]);
        assert!(doc.profile_of(id).unwrap().outlines.is_empty());
        assert!(!d.in_progress());
        assert!(doc.undo());
        assert_eq!(doc.sketch_geometry(id), before);
    }
}

#[test]
fn clicking_the_first_corner_closes_a_filled_outline_with_a_line_or_an_arc() {
    for arc in [false, true] {
        let (mut doc, id, mut d) = setup();
        d.click([0., 0.], 0.1);
        d.click([10., 0.], 0.1);
        d.click([10., 10.], 0.1);
        if arc {
            d.arc();
        }
        let mut done = d.click([0., 0.], 0.1);
        if arc {
            assert_eq!(done, Effect::Preview);
            done = d.click([0., 10.], 0.1);
        }
        assert!(d.commit(&mut doc, id, done).starts_with("Path added"));
        let g = doc.sketch_geometry(id).unwrap();
        assert!(doc.rail(id).unwrap().closed);
        assert_eq!(g.curves[0].1.ends().unwrap().0, g.curves[2].1.ends().unwrap().1);
        assert_eq!(doc.profile_of(id).unwrap().outlines.len(), 1);
    }
}

#[test]
fn backspace_retakes_the_arc_and_escape_discards_a_path_at_every_click_boundary() {
    for n in 0..=4 {
        let (doc, id, mut d) = setup();
        d.arc();
        for &p in &[[0., 0.], [10., 0.], [5., 5.], [10., 10.]][..n] {
            d.click(p, 0.1);
        }
        assert!(matches!(d.escape(), Effect::Say(_)));
        assert_eq!(d.tool, SketchTool::Path);
        assert_eq!(d.escape(), Effect::Preview);
        assert_eq!(d.tool, SketchTool::Pick);
        assert!(doc.sketch_paths(id).is_empty());
    }
    let (mut doc, id, mut d) = setup();
    d.click([0., 0.], 0.1);
    d.arc();
    d.click([10., 0.], 0.1);
    assert!(matches!(d.close(), Effect::Say(_)));
    assert!(matches!(d.click([5., 0.], 0.1), Effect::Say(_)));
    d.click([5., 5.], 0.1);
    d.backspace();
    d.backspace();
    d.click([12., 0.], 0.1);
    d.click([6., -6.], 0.1);
    d.click([12., 8.], 0.1);
    d.backspace();
    let done = d.close();
    assert_eq!(d.commit(&mut doc, id, done), "Path added: 1 coincident with the origin");
    let g = doc.sketch_geometry(id).unwrap();
    let Segment::Arc { through, to } = g.path_segment(1, true).unwrap().1 else {
        panic!("expected an arc")
    };
    assert!(distance(through, [6., -6.]) < 1e-10);
    assert_eq!(to, [12., 0.]);
}

#[test]
fn a_path_needs_one_segment_and_a_rejected_finish_keeps_its_first_corner() {
    let (mut doc, id, mut d) = setup();
    let empty = Effect::Say("Draw at least one line or arc for the path.".into());
    assert_eq!(d.close(), empty);
    d.click([2., 3.], 0.1);
    assert_eq!(d.click([2., 3.], 0.1), empty);
    assert!(!d.in_progress());
    assert_eq!(d.close(), empty);
    d.click([8., 3.], 0.1);
    d.click([18., 3.], 0.1);
    let done = d.close();
    assert_eq!(d.commit(&mut doc, id, done), "Path added: 1 horizontal");
}

#[test]
fn a_path_shares_snapped_joints_and_infers_only_adjacent_tangencies_unless_alt_is_held() {
    for free in [false, true] {
        let (mut doc, id, mut d) = setup();
        doc.sketch_add_path(id, [-20., 0.], &[Segment::Line { to: [-10., 0.] }], &[])
            .unwrap();
        let place = |d: &mut Drawing, p, point| d.place(p, 0.1, Placement { point, free });
        place(&mut d, [-10., 0.], Some(2));
        place(&mut d, [0., 0.], None);
        d.arc();
        place(&mut d, [10., 10.], None);
        place(&mut d, [6., 2.], None);
        place(&mut d, [10., 20.], None);
        let done = d.close();
        let msg = d.commit(&mut doc, id, done);
        let g = doc.sketch_geometry(id).unwrap();
        assert_eq!(doc.sketch_paths(id).len(), if free { 2 } else { 1 }, "{msg}");
        for c in [
            Constraint::Horizontal(2),
            Constraint::Vertical(4),
            Constraint::Tangent(2, 3),
            Constraint::Tangent(3, 4),
        ] {
            assert_eq!(g.constraints.iter().any(|(_, a)| *a == c), !free, "{c:?}: {msg}");
        }
    }
}

#[test]
fn a_level_inference_between_two_fixed_ends_is_left_out_and_the_path_keeps_both_ends() {
    let (mut doc, id, mut d) = setup();
    doc.sketch_add_path(id, [-5., 0.], &[Segment::Line { to: [0., 0.] }], &[])
        .unwrap();
    doc.sketch_add_path(id, [10., 0.2], &[Segment::Line { to: [15., 0.2] }], &[])
        .unwrap();
    for p in [2, 3] {
        doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
    }
    let before = doc.sketch_geometry(id);
    d.place(
        [0., 0.],
        0.1,
        Placement {
            point: Some(2),
            free: false,
        },
    );
    d.place(
        [10., 0.2],
        0.1,
        Placement {
            point: Some(3),
            free: false,
        },
    );
    let done = d.close();
    let message = d.commit(&mut doc, id, done);
    // Both ends are held 0.2 mm off level: the sketch refuses the Horizontal on trial, so it is
    // not added and nothing is said of it; the joints are kept (sketch9, rule 2). Before, the
    // Horizontal conflicted and the path was added "without automatic directions".
    assert_eq!(message, "Path added: 2 coincident");
    assert!(!doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_, c)| matches!(c, Constraint::Horizontal(_))));
    assert_eq!(doc.sketch_paths(id), [vec![1, 3, 2]]);
    assert!(doc.undo());
    assert_eq!(doc.sketch_geometry(id), before);
}

/// The fallback that keeps the snapped joints (review AF, finding B): a conflict that is not a
/// direction's, here an arc tangent at both ends to lines between four fixed points, refuses the
/// chain's relations even with no direction; the path is added with its four joints and without
/// its directions and tangencies, and says so.
#[test]
fn a_tangency_that_conflicts_between_fixed_ends_keeps_the_path_on_its_four_joints() {
    let (mut doc, id, mut d) = setup();
    // Four fixed ends, each the end of a short line going off square: A (0, 0), P (10, 0),
    // Q (20, 0.5) and B (30, 0.5).
    for (at, off) in [([0., 0.], [0., -5.]), ([10., 0.], [10., -5.]), ([20., 0.5], [20., 5.5]), ([30., 0.5], [30., 5.5])] {
        doc.sketch_add_path(id, off, &[Segment::Line { to: at }], &[]).unwrap();
    }
    let g = doc.sketch_geometry(id).unwrap();
    let ends: Vec<u32> = [[0., 0.], [10., 0.], [20., 0.5], [30., 0.5]].iter()
        .map(|at| g.points.iter().find(|(_, p)| p == at).unwrap().0).collect();
    for &p in &ends { doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
    let curves = g.curves.len();
    let at = |p: P2, k: usize| (p, Placement { point: Some(ends[k]), free: false });
    let (p, placement) = at([0., 0.], 0);
    assert_eq!(d.place(p, 0.1, placement), Effect::Preview);
    let (p, placement) = at([10., 0.], 1);
    assert_eq!(d.place(p, 0.1, placement), Effect::Preview);
    d.arc();
    let (p, placement) = at([20., 0.5], 2);
    assert_eq!(d.place(p, 0.1, placement), Effect::Preview);
    // Through a point near the chord's middle: both ends turn under 5 degrees from the lines.
    assert_eq!(d.click([15., 0.26], 0.1), Effect::Preview);
    let (p, placement) = at([30., 0.5], 3);
    assert_eq!(d.place(p, 0.1, placement), Effect::Preview);
    let done = d.close();
    let message = d.commit(&mut doc, id, done);
    assert!(message.starts_with("Path added with snapped joints, without automatic directions or tangencies: "), "{message}");
    let g = doc.sketch_geometry(id).unwrap();
    // Three new curves, joined end to end on the four fixed points and on no new point.
    let new: Vec<_> = g.curves[curves..].iter().map(|(_, c)| c.ends().unwrap()).collect();
    assert_eq!(new, [(ends[0], ends[1]), (ends[1], ends[2]), (ends[2], ends[3])], "{message}");
    assert!(!g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Horizontal(_) | Constraint::Tangent(..))), "{message}");
}

#[test]
fn alt_return_finishes_an_open_path_and_preserves_each_clicks_placement() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let editor = app.s.editor.as_mut().unwrap();
    let id = editor.id;
    editor.drawing.choose(SketchTool::Path);
    editor.drawing.click([0., 0.], 0.1);
    editor.drawing.click([10., 0.], 0.1);
    let free_end = [10.2, 10.];
    editor.drawing.place(free_end, 0.1, Placement { point: None, free: true });
    use makepad_widgets::{AppMain, Event, KeyCode, KeyEvent, KeyModifiers};
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::ReturnKey, modifiers: KeyModifiers { alt: true, ..Default::default() },
        is_repeat: false, time: 0.,
    }));
    let g = app.s.doc.sketch_geometry(id).unwrap();
    assert_eq!(g.points[2].1, free_end);
    assert_eq!(g.constraints, [(1, Constraint::Horizontal(1)), (2, Constraint::Fix(4)), (3, Constraint::Coincident(1, 4))]);
    assert_eq!(app.s.doc.sketch_paths(id), [vec![1, 2]]);
}

#[test]
fn finish_sketch_keeps_complete_path_segments_and_explains_an_open_outline() {
    for tool in [SketchTool::Path, SketchTool::Line] {
        let mut s = crate::State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        let d = &mut s.editor.as_mut().unwrap().drawing;
        d.choose(tool);
        for p in [[0., 0.], [10., 0.], [10., 5.]] { d.click(p, 0.1); }
        let status = s.finish_sketch();
        assert_eq!(s.doc.sketch_paths(id), [vec![1, 2]], "{status}");
        assert!(status.contains("1 path"));
    }
}

#[test]
fn a_middle_corner_is_refused_for_a_line_or_arc_without_changing_the_chain() {
    for tool in [SketchTool::Line, SketchTool::Path] {
        let (_, _, mut d) = setup();
        d.choose(tool);
        for p in [[0., 0.], [10., 0.], [10., 5.]] { d.click(p, 0.1); }
        for arc in [false, true] {
            if arc { d.arc(); }
            let points = d.corners.clone();
            assert_eq!(d.click([10., 0.], 0.1), Effect::Say("That corner is already in this chain".into()));
            assert_eq!(d.corners, points);
        }
    }
}

#[test]
fn line_and_path_report_the_length_from_the_last_corner_to_the_pointer() {
    for tool in [SketchTool::Line, SketchTool::Path] {
        let mut d = Drawing::default();
        d.choose(tool);
        d.click([1., 2.], 0.1);
        d.click([11., 2.], 0.1);
        d.hover([14., 6.]);
        assert_eq!(d.status(), "Segment 5 mm at 53.13 degrees, 2 corners");
    }
}

#[test]
fn save_in_a_sketch_keeps_complete_paths_and_guards_an_unfinished_outline() {
    use crate::{Command, Discard, SketchCommand};
    use makepad_widgets::*;

    for tool in [SketchTool::Path, SketchTool::Line] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.command(&mut cx, Command::Sketch(SketchCommand::New(solid_engine::Plane::Xy)));
        app.command(&mut cx, Command::Sketch(SketchCommand::Tool(tool)));
        let id = app.s.inputs().rows()[0];
        let click = |app: &mut crate::App, cx: &mut Cx, point| {
            let effect = app.s.editor.as_mut().unwrap().drawing.click(point, 0.1);
            app.drawing_effect(cx, effect);
        };
        for p in [[0., 0.], [20., 0.], [20., 30.]] { click(&mut app, &mut cx, p); }
        let place = crate::tests::temp_place::TempPlace::new(&format!("active-{tool:?}")); let path = place.join(format!("active-{tool:?}.solid"));
        app.s.path = Some(path.clone());
        assert!(app.command(&mut cx, Command::Save));
        crate::tests::wait_for_file(&mut cx, &mut app);
        let saved = solid_model::Document::open(&path).unwrap();
        let window = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
        assert_eq!(app.s.editor.as_ref().unwrap().id, id);
        if tool == SketchTool::Path {
            assert_eq!(saved.sketch_paths(id), [vec![1, 2]]);
            assert!(!cx.windows[window].create_title.contains(" *"));
            assert!(app.command(&mut cx, Command::Discard(Discard::Close)));
        } else {
            assert!(saved.profile_of(id).unwrap().outlines.is_empty());
            assert!(app.ui.label(&cx, ids!(status)).text().contains("unfinished outline was not saved"));
            assert!(cx.windows[window].create_title.contains(" *"));
            assert!(!app.command(&mut cx, Command::Discard(Discard::Close)));
            click(&mut app, &mut cx, [0., 0.]);
            assert!(!app.command(&mut cx, Command::Discard(Discard::Close)));
            app.command(&mut cx, Command::Save);
            crate::tests::wait_for_file(&mut cx, &mut app);
            assert_eq!(solid_model::Document::open(&path).unwrap().profile_of(id).unwrap().outlines.len(), 1);
            click(&mut app, &mut cx, [40., 0.]);
            assert!(cx.windows[window].create_title.contains(" *"));
            app.sketch_key(&mut cx, KeyCode::Escape, false);
            assert!(!cx.windows[window].create_title.contains(" *"));
            assert!(app.command(&mut cx, Command::Discard(Discard::Close)));
        }
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn escape_in_line_keeps_completed_segments_as_one_undoable_open_path() {
    let mut s = crate::State::default();
    s.new_sketch(solid_engine::Plane::Xy);
    let e = s.editor.as_mut().unwrap();
    let id = e.id;
    e.drawing.choose(SketchTool::Line);
    e.drawing.click([0.,0.],0.1);
    e.drawing.click([8.,0.],0.1);
    e.drawing.click([8.,4.],0.1);
    e.drawing.arc();
    e.drawing.click([15.,4.],0.1);
    let effect = e.drawing.escape();
    let text = e.drawing.commit(&mut s.doc,id,effect);
    assert_eq!(text,"Kept as an open path. An outline must be closed to extrude");
    let sk = crate::features::sketch(&s.doc,id).unwrap();
    assert_eq!(sk.curves.len(),3);
    assert!(sk.constraints.iter().any(|(_, c)| *c == solid_engine::Constraint::Tangent(2, 3)));
    assert!(crate::features::sketch(&s.doc,id).unwrap().outlines.is_empty());
    s.doc.undo();
    assert!(crate::features::sketch(&s.doc,id).unwrap().curves.is_empty());
}
