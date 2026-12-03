use super::*;
use crate::{
    dimensions::{Command, Pick},
    features, Feature, State,
};
use solid_engine::{Engine, MeshEngine, Plane};
use std::f64::consts::PI;

// Drive the same completions as clicks, the Size field and Return in the window.
fn draw(s: &mut State, tool: SketchTool, clicks: &[P2], size: Option<&str>) -> String {
    let e = s.editor.as_mut().unwrap();
    e.drawing.choose(tool);
    let mut effect = Effect::Preview;
    for &p in clicks {
        assert_eq!(effect, Effect::Preview);
        effect = e.drawing.click(p, 0.1);
    }
    if let Some(size) = size {
        assert_eq!(effect, Effect::Preview);
        effect = e.drawing.typed(size);
    }
    assert!(matches!(effect, Effect::Add(_) | Effect::Centreline(..) | Effect::Slot(..)), "{effect:?}");
    e.drawing.commit(&mut s.doc, e.id, effect)
}

fn dimension(s: &mut State, picks: &[Pick]) -> u32 {
    s.editor.as_mut().unwrap().picked = picks.to_vec();
    let msg = s.constrain_picked(Command::Dimension);
    let [Pick::Label(k)] = s.editor.as_ref().unwrap().picked[..] else { panic!("{msg}") };
    k
}

fn mesh_volume(s: &State, id: solid_model::ItemId) -> f64 {
    MeshEngine::new().build(&s.doc.solid_of(id).unwrap()).unwrap().volume
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() < tolerance, "{actual} vs {expected}");
}

#[test]
fn the_v03_line_chain_and_typed_hole_keep_the_bracket_areas_and_cut_volumes_after_an_edit() {
    let mut s = State::default();
    s.new_sketch(Plane::Xz);
    let id = s.selection[0];
    assert_eq!(
        draw(
            &mut s,
            SketchTool::Line,
            &[[0., 0.], [60., 0.], [60., 20.], [20., 20.], [20., 40.], [0., 40.], [0., 0.]],
            None
        ),
        "Outline added: 3 horizontal, 3 vertical, 1 coincident with the origin"
    );
    assert_eq!(s.measure(s.doc.item(id).unwrap()), "1 closed outline, area 1600 mm2");
    s.finish_sketch();
    s.make_feature(Feature::Extrude);
    let base = s.selection[0];
    assert_eq!(s.doc.volume_of(base), Some(16000.));
    s.new_sketch(Plane::Xz);
    let hole = s.selection[0];
    assert_eq!(draw(&mut s, SketchTool::Circle, &[[10., 10.]], Some("8")), "Added closed outline");
    assert_eq!(s.measure(s.doc.item(hole).unwrap()), "1 closed outline, area 50.265 mm2");
    s.finish_sketch();
    s.selection = vec![base, hole];
    s.build_cut_for_test();
    let cut = s.selection[0];
    near(mesh_volume(&s, cut), 16000. - 160. * PI, 1.);
    let o = features::sketch(&s.doc, id).unwrap().outlines[0].0;
    assert_eq!(path_text(&s.doc.sketch_outline(id, o).unwrap()), "0,0; 60,0; 60,20; 20,20; 20,40; 0,40");
    assert_eq!(features::edit_outline(&mut s.doc, id, o, 0, "0,0; 80,0; 80,20; 20,20; 20,40; 0,40"), "Updated outline");
    assert_eq!(s.measure(s.doc.item(id).unwrap()), "1 closed outline, area 2000 mm2");
    near(mesh_volume(&s, cut), 20000. - 160. * PI, 1.);
    assert!(s.doc.undo());
    near(mesh_volume(&s, cut), 16000. - 160. * PI, 1.);
}

#[test]
fn the_v05_rectangle_and_circle_keep_their_freedom_areas_and_extruded_volumes() {
    let mut s = State::default();
    s.new_sketch(Plane::Xz);
    let id = s.selection[0];
    assert_eq!(
        draw(&mut s, SketchTool::Rectangle, &[[0., 0.], [60., 40.]], None),
        "Outline added: 2 horizontal, 2 vertical, 1 coincident with the origin"
    );
    let dof = |s: &State| s.doc.sketch_state(id).unwrap().freedom;
    assert_eq!(dof(&s), 2);
    let width = dimension(&mut s, &[Pick::Curve(1)]);
    assert_eq!(dof(&s), 1);
    let height = dimension(&mut s, &[Pick::Curve(2)]);
    assert_eq!(dof(&s), 0);
    s.select_sketch(Some(Pick::Point(1)), false);
    assert!(s.constrain_picked(Command::Fix).contains("already fixed"));
    assert_eq!(dof(&s), 0);
    draw(&mut s, SketchTool::Circle, &[[15., 15.]], Some("10"));
    assert_eq!(dof(&s), 2);
    s.select_sketch(Some(Pick::Curve(5)), false);
    assert!(s.constrain_picked(Command::Dimension).starts_with("The driving dimension is redundant"));
    for (picks, left) in [
        (vec![Pick::Point(6), Pick::Curve(4)], 1),
        (vec![Pick::Point(6), Pick::Curve(1)], 0),
    ] {
        dimension(&mut s, &picks);
        assert_eq!(dof(&s), left);
    }
    s.finish_sketch();
    s.make_feature(Feature::Extrude);
    let body = s.selection[0];
    let check = |s: &State, gross: f64| {
        let area = gross - 25. * PI;
        assert_eq!(
            s.measure(s.doc.item(id).unwrap()),
            format!("2 closed outlines, area {} mm2", crate::show_number(area))
        );
        near(s.doc.volume_of(body).unwrap(), area * 10., 1e-5);
        near(mesh_volume(s, body), area * 10., 3.);
    };
    check(&s, 2400.);
    s.selection = vec![id];
    s.edit_sketch();
    crate::apply_field(&mut s.doc, id, crate::Field::Dimension(width), "80");
    assert_eq!(dof(&s), 0);
    check(&s, 3200.);
    s.select_sketch(Some(Pick::Curve(3)), false);
    let before = s.doc.revision();
    let refusal = s.constrain_picked(Command::Dimension);
    assert_eq!(
        refusal,
        "The driving dimension is redundant. Conflicts with Length 1 = 80 mm. Sketch 1 is fully constrained"
    );
    assert_eq!(s.doc.revision(), before);
    s.select_sketch(Some(Pick::Label(height)), false);
    s.delete_sketch_picks();
    assert_eq!(dof(&s), 1);
    s.begin_point_drag(2);
    s.preview_point_drag([80., 50.]);
    s.end_point_drag();
    assert_eq!(dof(&s), 1);
    check(&s, 4000.);
    assert!(s.doc.undo());
    check(&s, 3200.);
    assert!(s.doc.redo());
    check(&s, 4000.);
}

#[test]
fn the_v08_plate_loses_two_corner_scraps_and_a_slot_and_the_half_profile_turns_into_a_ring() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.selection[0];
    draw(&mut s, SketchTool::Line, &[[0., 0.], [60., 0.], [60., 40.], [0., 40.], [0., 0.]], None);
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
    for p in [[60., 0.], [0., 40.]] {
        s.pick_sketch_at(p, 0.1, false);
        assert_eq!(s.sketch_fillet("8"), "Corner rounded at 8 mm. Change Value to resize it");
    }
    let msg = draw(&mut s, SketchTool::Slot, &[[20., 20.], [40., 20.], [20., 23.]], None);
    assert_eq!(msg, "Slot added: 2 horizontal, 4 tangent, 1 parallel");
    let g = s.doc.sketch_geometry(id).unwrap();
    let edges = &features::sketch(&s.doc, id).unwrap().outlines[1].1;
    let (a, b) = (edges[1], edges[3]);
    let center = |c| crate::dimensions::lookup(&g.curves, c).unwrap().center().unwrap();
    dimension(&mut s, &[Pick::Curve(a)]);
    dimension(&mut s, &[Pick::Point(center(a)), Pick::Point(center(b))]);
    let area = 60. * 40. - 2. * (8. * 8. - PI * 8. * 8. / 4.) - (20. * 6. + PI * 3. * 3.);
    let profile = s.doc.profile_of(id).unwrap();
    near(solid_engine::sketch_mesh(&profile, Plane::Xy).unwrap().area, area, 1e-5);
    s.finish_sketch();
    s.make_feature(Feature::Extrude);
    near(s.doc.volume_of(s.selection[0]).unwrap(), area * 10., 1e-4);
    near(mesh_volume(&s, s.selection[0]), area * 10., 3.);

    s.new_sketch(Plane::Xy);
    let ring = s.selection[0];
    draw(&mut s, SketchTool::Line, &[[12., 0.], [22., 0.], [22., 10.], [12., 10.], [12., 0.]], None);
    assert_eq!(draw(&mut s, SketchTool::Centreline, &[[2., 0.], [2., 10.]], None), "Centreline added: 1 vertical");
    s.finish_sketch();
    let job = s.revolve_job().unwrap();
    let built = MeshEngine::new().build(&job.bodies[0].1);
    let msg = s.finish_revolve(solid_engine::Built { revision: job.revision, bodies: vec![(ring, built)] }).unwrap();
    assert!(msg.starts_with("Created"), "{msg}");
    let ring_volume = PI * (20. * 20. - 10. * 10.) * 10.;
    near(mesh_volume(&s, s.selection[0]), ring_volume, 0.002 * ring_volume);
}

#[test]
fn a_centre_and_any_corner_give_the_same_rectangle_as_typed_sizes() {
    for corner in [[-15.,-13.],[25.,17.],[-15.,17.],[25.,-13.]] {
        let mut s=State::default();
        s.new_sketch(Plane::Xy);
        let id=s.selection[0];
        assert_eq!(draw(&mut s,SketchTool::CentreRectangle,&[[5.,2.],corner],None),"Added Centre Rectangle");
        let sk=features::sketch(&s.doc,id).unwrap();
        assert_eq!(s.doc.sketch_outline(id,sk.outlines[0].0),Some(Outline::Rect{center:[5.,2.],size:[40.,30.]}));
        assert_eq!(s.doc.undo_description().as_deref(),Some("Centre Rectangle"));
    }
}
