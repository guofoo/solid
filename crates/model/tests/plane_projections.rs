use solid_engine::{Constraint, Engine, Mesh, MeshEngine, Plane, Plane3, ProjectedCurve, ProjectedEdge, P2};
use solid_model::{CombineMode, Document, DrawRelation, ItemId, Shape, ShapeKind, SketchDatum};
use std::collections::HashSet;
use std::sync::Arc;

#[track_caller]
fn document(text: &str) -> Document {
    Document::from_json(text).unwrap()
}

fn projected(doc: &Document, sketch: ItemId, engine: &mut MeshEngine) -> Arc<Mesh> {
    engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn reaches(edge: &ProjectedEdge, point: P2) -> bool {
    edge.curve.is_some_and(|curve| {
        let at = curve.nearest(point);
        close(at[0], point[0]) && close(at[1], point[1])
    })
}

fn at(mesh: &Mesh, point: u32) -> P2 {
    assert!(mesh.sketch_error.is_none(), "{:?}", mesh.sketch_error);
    mesh.sketch_geometry.as_ref().unwrap().points.iter().find(|r| r.0 == point).unwrap().1
}

fn line(mesh: &Mesh, axis: usize, coordinate: f64, allow: impl Fn(&ProjectedEdge) -> bool) -> ProjectedEdge {
    mesh.sketch_edges.iter().find(|e| {
        allow(e) && matches!(e.curve, Some(ProjectedCurve::Line { a, b })
            if close(a[axis], coordinate) && close(b[axis], coordinate))
    }).unwrap_or_else(|| panic!("no projected line on axis {axis} at {coordinate}: {:?}", mesh.sketch_edges)).clone()
}

fn dimension_to(doc: &mut Document, sketch: ItemId, point: u32, edge: &ProjectedEdge, gap: f64) {
    doc.edit_on_part(sketch, None, |d| {
        let curve = d.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        d.sketch_constrain(sketch, Constraint::DistanceToLine(point, curve, gap))
    }).unwrap();
}

#[test]
fn a_revolve_reports_bore_changes_caused_by_its_projected_stock() {
    let mut doc = document(include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid"));
    let mut engine = MeshEngine::new();
    let stock = box_at(&mut doc, 60., 0.);
    doc.set_position(stock, [0., -5., 100.]);
    for relation in [Constraint::Fix(1), Constraint::Length(1, 80.)] {
        doc.sketch_constrain(1, relation).unwrap();
    }
    let display = doc.sketch_projection_query(1, &[stock], &HashSet::new(), &HashSet::new()).unwrap();
    let support = engine.build(&display).unwrap();
    let edge = line(&support, 1, 0., |e| e.unique && reaches(e, [20., 0.]));
    doc.edit_on_part(1, None, |d| {
        let curve = d.convert_edges(1, &[edge], true)?[0];
        d.sketch_constrain(1, Constraint::PointOn(6, curve))
    }).unwrap();
    let rebuild = |doc: &mut Document, engine: &mut MeshEngine| {
        let body = engine.build(&doc.tagged_solid_of(2).unwrap()).unwrap();
        assert!(body.exact);
        doc.observe_referenced_revolves(&body, &HashSet::new());
        body
    };
    let before = rebuild(&mut doc, &mut engine);
    assert_eq!(before.referenced_revolves(), &[(2, true)]);
    assert!(doc.revolve_notices().is_empty());
    doc.set_position(stock, [0., -3., 100.]);
    let after = rebuild(&mut doc, &mut engine);
    assert_eq!(after.referenced_revolves(), &[(2, false)]);
    assert!(close(after.volume, 3840. * std::f64::consts::PI));
    assert!(doc.revolve_notices()[0].1.ends_with("now has a bore"));
    rebuild(&mut doc, &mut engine);
    assert_eq!(doc.revolve_notices().len(), 1);
    assert!(doc.undo());
    rebuild(&mut doc, &mut engine);
    assert!(doc.revolve_notices()[0].1.ends_with("no longer has a bore"));
}

#[test]
fn the_shaft_hole_and_flats_follow_the_shoulder_when_the_middle_grows() {
    let mut doc = document(include_str!("../../../docs/notes/2026-12-03/by-hand-7/shaft-v1.solid"));
    let mut engine = MeshEngine::new();
    doc.sketch_constrain(1, Constraint::PointOn(3, 1)).unwrap();
    doc.sketch_constrain(1, Constraint::Fix(3)).unwrap();
    assert!(doc.sketch_unconstrain(8, 3));
    let hole_support = projected(&doc, 8, &mut engine);
    let shoulder = line(&hole_support, 0, 30., |edge| edge.seen_edge_on && edge.name.faces.len() == 2 && edge.unique);
    dimension_to(&mut doc, 8, 1, &shoulder, 25.);
    let before = projected(&doc, 8, &mut engine);
    assert!(close(at(&before, 1)[0], 5.));
    assert!(close(at(&before, 1)[1], 0.));

    assert!(doc.sketch_unconstrain(10, 10));
    doc.sketch_constrain(10, Constraint::Length(3, 20.)).unwrap();
    let flats_support = projected(&doc, 10, &mut engine);
    let shoulder = line(&flats_support, 0, 30., |edge| edge.seen_edge_on && edge.name.faces.len() == 2 && edge.unique);
    dimension_to(&mut doc, 10, 4, &shoulder, 10.);
    doc.sketch_set_dimension(1, 14, 70.).unwrap();
    assert!(close(at(&projected(&doc, 8, &mut engine), 1)[0], 25.));
    assert!(close(at(&projected(&doc, 10, &mut engine), 4)[0], 60.));
    assert!(engine.build(&doc.tagged_solid_of(9).unwrap()).unwrap().exact);
    let body = engine.build(&doc.tagged_solid_of(12).unwrap()).unwrap();
    assert!(body.exact);
    assert!(body.volume > 74_000.);
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 41"));
    assert!(Document::from_json(&saved.replace("\"version\": 41", "\"version\": 40")).is_err());
    let opened = document(&saved);
    assert_eq!(opened.to_json(), saved);
    assert!(close(at(&projected(&opened, 8, &mut engine), 1)[0], 25.));
}

#[test]
fn the_brackets_gusset_on_a_plane_inside_the_part_follows_the_wall() {
    let mut doc = document(include_str!("../../../docs/notes/2026-12-03/by-hand-7/bracket-v1.solid"));
    let mut engine = MeshEngine::new();
    assert!(doc.sketch_unconstrain(4, 5));
    assert!(doc.sketch_unconstrain(4, 4));
    let frame = projected(&doc, 4, &mut engine);
    assert!(close(frame.sketch_frame.unwrap().position[0], 30.));
    let wall = line(&frame, 0, 17., |e| e.unique && reaches(e, [17., 8.]));
    let base = line(&frame, 1, 8., |e| e.unique && reaches(e, [17., 8.]));
    let top = line(&frame, 1, 48., |e| e.unique && reaches(e, [17., 48.]));
    doc.edit_on_part(4, None, |d| {
        let refs = d.convert_edges(4, &[wall, base, top], true)?;
        d.sketch_constrain_many(4, &[
            Constraint::PointOn(1, refs[0]), Constraint::PointOn(1, refs[1]),
            Constraint::DistanceToLine(3, refs[2], 15.),
        ])
    }).unwrap();
    assert!(close(at(&projected(&doc, 4, &mut engine), 3)[1], 33.));
    doc.sketch_set_dimension(1, 10, 55.).unwrap();
    let pose = projected(&doc, 4, &mut engine);
    assert!(close(at(&pose, 1)[1], 8.));
    assert!(close(at(&pose, 3)[1], 48.));
    let stock = engine.build(&doc.tagged_solid_of(7).unwrap()).unwrap();
    assert!(stock.exact);
    assert!(stock.volume > 70_000.);
}

fn box_at(doc: &mut Document, width: f64, x: f64) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width, height: 10., depth: 10. });
    doc.set_position(id, [x, 0., 0.]);
    id
}

#[test]
fn two_parts_can_drive_one_base_sketch_and_a_removed_edge_reports_its_name() {
    let mut doc = Document::new();
    let a = box_at(&mut doc, 20., -20.);
    let b = box_at(&mut doc, 20., 20.);
    let s = doc.add_sketch(Plane::Xy);
    let p = doc.sketch_add_point(s, [-8., 7.], &[]).unwrap();
    let q = doc.sketch_add_point(s, [8., 7.], &[]).unwrap();
    let mut engine = MeshEngine::new();
    let edges = projected(&doc, s, &mut engine);
    let right = line(&edges, 0, -10., |e| e.source == Some(a) && e.unique && e.name.faces.len() == 1);
    let left = line(&edges, 0, 10., |e| e.source == Some(b) && e.unique && e.name.faces.len() == 2);
    let lost = right.name.description.clone();
    dimension_to(&mut doc, s, p, &right, 2.);
    dimension_to(&mut doc, s, q, &left, 2.);
    let serialized = doc.to_json();
    assert_eq!(document(&serialized).to_json(), serialized);
    doc.set_shape(a, Shape::Box { width: 24., height: 10., depth: 10. });
    let mesh = projected(&doc, s, &mut engine);
    assert!(close(at(&mesh, p)[0], -6.));
    assert!(close(at(&mesh, q)[0], 8.));

    let before = doc.sketch_geometry(s).unwrap();
    let tool = box_at(&mut doc, 6., -10.);
    doc.set_shape(tool, Shape::Box { width: 6., height: 20., depth: 20. });
    doc.combine(CombineMode::Cut, &[a, tool]).unwrap();
    let mesh = projected(&doc, s, &mut engine);
    let message = &mesh.sketch_error.as_ref().unwrap().message;
    assert!(message.contains(&lost) && message.contains("is gone"), "{message}");
    assert_eq!(doc.sketch_geometry(s), Some(before));
}

#[test]
fn the_mirrored_copy_keeps_its_reference_and_rollback_can_hide_it() {
    let mut doc = Document::new();
    let stock = box_at(&mut doc, 20., -20.);
    let mirror = doc.mirror(stock, Plane3::Yz, 0., true).unwrap();
    let s = doc.add_sketch(Plane::Xy);
    let p = doc.sketch_add_point(s, [8., 7.], &[]).unwrap();
    let mut engine = MeshEngine::new();
    let edges = projected(&doc, s, &mut engine);
    let left = line(&edges, 0, 10., |e| e.source == Some(mirror) && e.unique && e.name.faces.len() == 2);
    assert!(left.name.faces.iter().any(|face| !face.copies().is_empty()));
    dimension_to(&mut doc, s, p, &left, 2.);
    doc.set_shape(stock, Shape::Box { width: 24., height: 10., depth: 10. });
    assert!(close(at(&projected(&doc, s, &mut engine), p)[0], 6.));
    let rolled = doc.rolled_back_rows(mirror);
    let parts = doc.projection_bodies(s, &rolled);
    let sketch = doc.sketch_projection_query(s, &parts, &rolled, &HashSet::new()).unwrap();
    let response = engine.build(&sketch).unwrap();
    assert!(response.sketch_error.as_ref().unwrap().message.contains("is gone"));
    assert!(response.sketch_geometry.is_none());
    assert!(close(at(&projected(&doc, s, &mut engine), p)[0], 6.));
}

#[test]
fn converting_projected_edges_closes_a_profile_and_a_snapped_corner_follows_it() {
    let mut doc = Document::new();
    let stock = box_at(&mut doc, 20., 20.);
    let sketch = doc.add_sketch(Plane::Xy);
    let mut engine = MeshEngine::new();
    let view = projected(&doc, sketch, &mut engine);
    let on_front = |edge: &ProjectedEdge| edge.unique && edge.name.faces.len() == 2
        && edge.name.faces.iter().any(|face| face.role == "front");
    let sources = [
        line(&view, 0, 10., on_front), line(&view, 1, 5., on_front),
        line(&view, 0, 30., on_front), line(&view, 1, -5., on_front),
    ];
    let curves = doc.convert_edges(sketch, &sources, false).unwrap();
    assert_eq!(doc.profile_of(sketch).unwrap().outlines.len(), 1);
    let link = doc.sketch_geometry(sketch).unwrap().curves.into_iter().find(|r| r.0 == curves[0]).unwrap().1;
    let corner = link.ends().unwrap().0;
    let position = doc.sketch_geometry(sketch).unwrap().points.into_iter().find(|r| r.0 == corner).unwrap().1;
    let snapped = doc.sketch_add_point(sketch, position, &[DrawRelation::Coincident(0, corner)]).unwrap();
    let mirror = doc.mirror(stock, Plane3::Yz, 0., true).unwrap();
    assert!(doc.item(mirror).is_some());
    doc.set_shape(stock, Shape::Box { width: 24., height: 10., depth: 10. });
    let rebuilt = projected(&doc, sketch, &mut engine);
    assert_eq!(at(&rebuilt, snapped), at(&rebuilt, corner));
    assert!(close(at(&rebuilt, snapped)[0], 8.));
}

#[test]
fn both_sketch_axes_can_display_a_diameter_without_changing_the_distance() {
    for axis in [SketchDatum::HorizontalAxis, SketchDatum::VerticalAxis] {
        let mut doc = Document::new();
        let s = doc.add_sketch(Plane::Xy);
        let p = doc.sketch_add_point(s, [5., 5.], &[]).unwrap();
        let l = doc.sketch_datum(s, axis).unwrap();
        let d = doc.sketch_constrain(s, Constraint::DistanceToLine(p, l, 5.)).unwrap();
        assert_eq!(doc.sketch_axis_measure(s, d), Some(false));
        let original = doc.sketch_geometry(s).unwrap().points;
        doc.sketch_set_axis_measure(s, d, true).unwrap();
        assert_eq!(doc.sketch_geometry(s).unwrap().points, original);
        assert_eq!(doc.sketch_axis_measure(s, d), Some(true));
        let reopened = document(&doc.to_json());
        assert_eq!(reopened.sketch_axis_measure(s, d), Some(true));
    }
}

const SHEAVE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid");

#[test]
fn adopting_the_longer_sheave_projection_does_not_report_a_moved_centreline() {
    for text in [SHEAVE, include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-rc2.solid")] {
        let mut doc = document(text);
        let mut engine = MeshEngine::new();
        doc.sketch_set_dimension(1, 24, 100.).unwrap();
        let drawing = projected(&doc, 3, &mut engine);
        assert!(close(at(&drawing, 4)[1], 50.));
        assert!(close(at(&drawing, 5)[1], -50.));
        assert!(close(at(&drawing, 4)[0], 0.));
        let (result, edit) = doc.file_snapshot().edit_sketch(3, |d| {
            d.edit_on_part(3, drawing.sketch_geometry.as_deref(), |d| d.sketch_set_dimension(3, 5, 50.))
        });
        result.unwrap();
        assert!(doc.commit_sketch_edit(edit.unwrap()));
        assert!(doc.sketch_motion_notices().is_empty());
        assert!(doc.undo() && doc.sketch_motion_notices().is_empty());
        assert!(doc.redo() && doc.sketch_motion_notices().is_empty());
    }
}

#[test]
fn a_radius_to_the_drawn_axis_is_named_as_a_radius_and_a_projected_offset_is_a_distance() {
    let mut doc = document(SHEAVE);
    doc.sketch_set_axis_measure(1, 23, false).unwrap();
    assert_eq!(doc.sketch_constraint_name(1, 23).unwrap(), "Radius Point 6 to Line 1 = 15 mm");
    assert!(doc.sketch_constraint_name(3, 2).unwrap().starts_with("Distance "));
    doc.sketch_set_axis_measure(1, 23, true).unwrap();
    assert!(doc.sketch_constraint_name(1, 23).unwrap().starts_with("Diameter "));
}
