use solid_engine::{BuildError, DisplayWorker, Job, Mesh, Outline, Plane};
use solid_model::{CombineMode, Document, ExtrusionEnd, ItemId, Shape, ShapeKind};
use std::{
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};

const PILLOW: &str = include_str!("../../../docs/notes/2026-12-02/by-hand-4/pillow-v1.solid");
const ENCLOSURE: &str = include_str!("../../../docs/notes/2026-12-02/by-hand-4/enclosure.solid");

fn final_build(doc: &Document, id: ItemId) -> Result<Arc<Mesh>, BuildError> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = wake.send(());
    });
    worker.submit(Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    let deadline = Instant::now() + Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
    loop {
        while let Some((mut built, finished)) = worker.poll() {
            if finished {
                return built.bodies.pop().unwrap().1;
            }
        }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("waiting for final build");
    }
}

fn exact(doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = final_build(doc, id).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

#[test]
fn the_oil_hole_leaves_the_first_wall_into_the_bore() {
    let mut doc = Document::from_json(PILLOW).unwrap();
    doc.set_extrusion_end(14, ExtrusionEnd::UpToNext, None).unwrap();
    let mesh = exact(&doc, 14);
    assert!((mesh.volume - 191667.448).abs() < 0.001, "{}", mesh.volume);
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    let finished = exact(&reopened, 15);
    assert!((finished.volume - 191555.398).abs() < 0.001, "{}", finished.volume);
}

#[test]
fn the_back_wall_cut_clears_the_wall_with_the_chamfer_before_it_or_after_it() {
    // The designer saved a rolled-back insertion before the finish. Reconnect the
    // same feature after the finish to exercise the original failure as well.
    let after = ENCLOSURE
        .replace("\"body\":24,", "\"body\":10,")
        .replace("\"inputs\": [24, 12]", "\"inputs\": [10, 12]")
        .replace("\"body\":10,\"origin\":[0.0, 0.0, -35.0]", "\"body\":17,\"origin\":[0.0, 0.0, -35.0]")
        .replace("\"inputs\": [10, 23]", "\"inputs\": [17, 23]");
    let fillet = after.replace(r#""chamfer": {"source": 16, "size":"#, r#""fillet": {"source": 16, "radius":"#);
    for (file, stock, root) in [(after.as_str(), 17, 24), (ENCLOSURE, 10, 17), (fillet.as_str(), 17, 24)] {
        let mut doc = Document::from_json(file).unwrap();
        let before = exact(&doc, stock).volume;
        doc.set_extrusion_end(24, ExtrusionEnd::UpToNext, None).unwrap();
        let removed = before - exact(&doc, 24).volume;
        assert!((removed - 600.).abs() < 0.0005, "{removed}");
        if file != fillet {
            let body = exact(&doc, root);
            assert!((body.volume - 77973.774).abs() < 0.001, "{}", body.volume);
        } else {
            assert!((before - removed - 78089.956).abs() < 0.0005);
        }
    }
}

// Integrate perpendicular drill chords through the two concentric cylinders.
// x = offset + a sin(theta) keeps the endpoints smooth for Simpson's rule.
fn oil_volume(offset: f64, bore: f64, plane_above_axis: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    let a = 3.;
    let n = 1024;
    let h = PI / n as f64;
    (0..=n)
        .map(|i| {
            let angle = -FRAC_PI_2 + i as f64 * h;
            let x = offset + a * angle.sin();
            let outside = f64::sqrt(30. * 30. - x * x).min(plane_above_axis);
            let inside = f64::sqrt(bore * bore / 4. - x * x);
            let weight = if i == 0 || i == n {
                1.
            } else if i % 2 == 0 {
                2.
            } else {
                4.
            };
            weight * 2. * (a * angle.cos()).powi(2) * (outside - inside) * h / 3.
        })
        .sum()
}

#[test]
fn a_perpendicular_drill_follows_the_bore_on_or_off_axis_from_air_or_inside_material() {
    use std::f64::consts::PI;

    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    let circle = |height, radius| Outline::Circle { center: [0., height], radius };
    let outside = doc.try_sketch_add(sketch, circle(45., 30.)).unwrap();
    let inside = doc.try_sketch_add(sketch, circle(45., 17.5)).unwrap();
    let stock = doc.extrude(sketch, 50.).unwrap();
    let drill = doc.add_sketch_placed(Plane::Xz, [0., 75., 25.], [0.; 3]).unwrap();
    let hole = doc.try_sketch_add(drill, Outline::Circle { center: [0.; 2], radius: 3. }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, drill, -13.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    for (height, bore, offset, plane) in
        [(45., 35., 0., 75.), (60., 40., 0., 102.), (60., 40., 8., 102.), (60., 40., 8., 84.)]
    {
        doc.sketch_set(sketch, outside, circle(height, 30.));
        doc.sketch_set(sketch, inside, circle(height, bore / 2.));
        doc.sketch_set(drill, hole, Outline::Circle { center: [offset, 0.], radius: 3. });
        doc.set_position(drill, [0., plane, 25.]);
        let removed = oil_volume(offset, bore, plane - height);
        let volume = PI * (900. - bore * bore / 4.) * 50. - removed;
        let mesh = exact(&doc, cut);
        assert!(
            (mesh.volume - volume).abs() < 0.0005,
            "bore {bore}, offset {offset}, plane {plane}, expected {volume} got {}",
            mesh.volume
        );
        assert_eq!(doc.extrusion_settings(cut).unwrap().end, ExtrusionEnd::UpToNext);
    }
}

fn block(doc: &mut Document, [width, height, depth]: [f64; 3], center: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width, height, depth });
    doc.set_position(id, center);
    id
}

#[test]
fn a_round_tool_excludes_its_box_corners_and_detects_a_post_just_inside_its_circle() {
    let mut doc = Document::new();
    let front = block(&mut doc, [20., 20., 2.], [0., 0., 1.]);
    let rear = block(&mut doc, [20., 20., 2.], [0., 0., 10.]);
    let post = block(&mut doc, [1., 1., 7.], [4.5, 4.5, 5.5]);
    let stock = doc.combine(CombineMode::Union, &[front, rear, post]).unwrap();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, 1.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let expected = 1607. - 50. * std::f64::consts::PI;
    assert!((exact(&doc, cut).volume - expected).abs() < 0.0005);
    doc.set_position(post, [4., 4., 5.5]);
    let reason = final_build(&doc, cut).unwrap_err().message;
    assert!(reason.contains("Box") && reason.contains("Blind or Up to Face"), "{reason}");
    assert!(doc.undo());
    assert!((exact(&doc, cut).volume - expected).abs() < 0.0005);
    assert!(doc.redo());
    assert_eq!(final_build(&doc, cut).unwrap_err().message, reason);
}

#[test]
fn separate_outlines_clear_different_thicknesses_and_an_overhanging_outline_only_cuts_material() {
    let mut doc = Document::new();
    let front = block(&mut doc, [20., 20., 2.], [0., 0., 1.]);
    let step = block(&mut doc, [10., 20., 3.], [5., 0., 3.5]);
    let stock = doc.combine(CombineMode::Union, &[front, step]).unwrap();
    let sketch = doc.add_sketch_placed(Plane::Xy, [0., 0., -4.], [0.; 3]).unwrap();
    doc.try_sketch_add(sketch, Outline::Rect { center: [-10., 0.], size: [4., 4.] }).unwrap();
    doc.try_sketch_add(sketch, Outline::Rect { center: [5., 0.], size: [4., 4.] }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, 1.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let expected = 1400. - 8. * 2. - 16. * 5.;
    assert!((exact(&doc, cut).volume - expected).abs() < 0.0005);
    let old = doc.to_json();
    assert!(old.contains(r#""version": 22"#));
    let reopened = Document::from_json(&old).unwrap();
    assert!((exact(&reopened, cut).volume - expected).abs() < 0.0005);
}

#[test]
fn the_raised_pillow_block_and_larger_bore_accept_the_same_oil_hole_from_a_higher_plane() {
    // Precisely placed, fully dimensioned input. The independently reported
    // solver residuals in pillow-h60-approx.solid fail before the oil drill.
    let (profile, rest) = PILLOW.split_once("\"name\": \"Extrude 1\"").unwrap();
    let raised = profile
        .replace("45.0", "60.0")
        .replace("\"radius\": 17.5", "\"radius\": 20.0")
        .replace("\"curve\": 9, \"value\": 35.0", "\"curve\": 9, \"value\": 40.0");
    let mut doc = Document::from_json(&format!("{raised}\"name\": \"Extrude 1\"{rest}")).unwrap();
    assert!(doc.set_plane_offset(11, 102.));
    doc.set_extrusion_end(14, ExtrusionEnd::UpToNext, None).unwrap();
    let stock = exact(&doc, 10).volume;
    let removed = oil_volume(0., 40., 42.);
    let expected_stock = 192021.640 + 60. * 15. * 50. - std::f64::consts::PI * (400. - 17.5_f64.powi(2)) * 50.;
    assert!((stock - expected_stock).abs() < 0.001, "{stock}");
    let body = exact(&doc, 14);
    assert!((stock - body.volume - removed).abs() < 0.0005, "stock {stock}, cut {}, removed {removed}", body.volume);
}

#[test]
fn an_up_to_next_cut_inserted_at_the_rollback_position_survives_roll_forward() {
    let mut doc = Document::new();
    let stock = block(&mut doc, [20., 20., 6.], [0., 0., 0.]);
    let later =
        doc.hole(stock, 2., None, solid_engine::FacePick { point: [5., 0., 3.], normal: [0., 0., 1.] }).unwrap();
    let shown = doc.history_input(later).unwrap();
    let sketch = doc.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
    doc.try_sketch_add(sketch, Outline::Rect { center: [-4., 0.], size: [2., 3.] }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, shown, sketch, -9.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    assert_eq!(doc.history_input(later), Ok(cut));
    assert!((exact(&doc, cut).volume - 2364.).abs() < 0.0005);
    assert!((exact(&doc, later).volume - (2364. - 6. * std::f64::consts::PI)).abs() < 0.0005);
}

#[test]
fn one_outline_can_clear_its_wall_exactly_as_another_reaches_the_next_face() {
    let mut doc = Document::new();
    let front = block(&mut doc, [20., 10., 2.], [0., 0., 1.]);
    let step = block(&mut doc, [10., 10., 3.], [5., 0., 3.5]);
    let next = block(&mut doc, [20., 10., 1.], [0., 0., 5.5]);
    let stock = doc.combine(CombineMode::Union, &[front, step, next]).unwrap();
    // The right column must end at z=5, not continue through the next slab:
    // separate its footprint from that slab with an opening around this tool.
    let bore_sketch = doc.add_sketch_placed(Plane::Xy, [0., 0., 6.], [0.; 3]).unwrap();
    doc.try_sketch_add(bore_sketch, Outline::Rect { center: [5., 0.], size: [6., 6.] }).unwrap();
    let (opened, _) = doc.extrude_on_body(CombineMode::Cut, stock, bore_sketch, -1.).unwrap();
    let sketch = doc.add_sketch(Plane::Xy);
    for x in [-5., 5.] {
        doc.try_sketch_add(sketch, Outline::Rect { center: [x, 0.], size: [2., 2.] }).unwrap();
    }
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, opened, sketch, 1.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    assert!((exact(&doc, cut).volume - (900. - 36. - 4. * 7.)).abs() < 0.0005);
}

#[test]
fn a_boss_aimed_at_the_round_side_names_it_and_asks_for_a_flat_face() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 20. }).unwrap();
    let stock = doc.extrude(sketch, 24.).unwrap();
    let tool = doc.add_sketch_placed(Plane::Xz, [0., 30., 12.], [0.; 3]).unwrap();
    doc.try_sketch_add(tool, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let (boss, _) = doc.extrude_on_body(CombineMode::Union, stock, tool, -10.).unwrap();
    doc.set_extrusion_end(boss, ExtrusionEnd::UpToNext, None).unwrap();
    let reason = final_build(&doc, boss).unwrap_err().message;
    assert!(reason.contains("for a boss needs a flat face") && reason.contains("Extrude 1"), "{reason}");
}

#[test]
fn a_cutter_inside_a_round_opening_does_not_hit_the_facets_of_its_rim() {
    let mut doc = Document::new();
    let front = block(&mut doc, [30., 30., 2.], [0., 0., 1.]);
    let leg = block(&mut doc, [2., 2., 4.], [10., 0., 4.]);
    let post = block(&mut doc, [2., 2., 8.], [0., 0., 6.]);
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 6.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Rect { center: [0.; 2], size: [30., 30.] }).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 6. }).unwrap();
    let lid = doc.extrude(sk, 2.).unwrap();
    let stock = doc.combine(CombineMode::Union, &[front, post, leg, lid]).unwrap();
    let before = exact(&doc, stock).volume;
    let drill = doc.add_sketch(Plane::Xy);
    let circle = doc.try_sketch_add(drill, Outline::Circle { center: [0.; 2], radius: 5.999 }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, drill, 2.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    for radius in [5.999, 6.] {
        doc.sketch_set(drill, circle, Outline::Circle { center: [0.; 2], radius });
        let after = exact(&doc, cut).volume;
        assert!((before - after - (2. * std::f64::consts::PI * radius.powi(2) + 32.)).abs() < 0.0005);
    }
    doc.sketch_set(drill, circle, Outline::Circle { center: [0.; 2], radius: 6.001 });
    assert!(final_build(&doc, cut).unwrap_err().message.contains("Blind or Up to Face"));
}

#[test]
fn a_round_backing_that_the_tool_just_grazes_cannot_be_cut_as_a_second_wall() {
    let mut doc = Document::new();
    let floor = block(&mut doc, [32., 32., 2.], [0., 0., 1.]);
    let post = block(&mut doc, [2., 2., 8.], [0., 0., 6.]);
    let strut = block(&mut doc, [2., 2., 4.], [10., 0., 4.]);
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 6.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [10., 0.], radius: 6. }).unwrap();
    let lid = doc.extrude(sk, 2.).unwrap();
    let stock = doc.combine(CombineMode::Union, &[floor, post, strut, lid]).unwrap();
    let before = exact(&doc, stock).volume;
    // A lens narrower than the chord error, at an angle between mesh stations.
    let theta = 12_f64.to_radians();
    let circle =
        |distance: f64| Outline::Circle { center: [10. - distance * theta.cos(), -distance * theta.sin()], radius: 4. };
    let drill = doc.add_sketch(Plane::Xy);
    let outline = doc.try_sketch_add(drill, circle(9.9992)).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, drill, 2.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let reason = final_build(&doc, cut).err().expect("a second wall would be cut").message;
    assert!(reason.contains("Blind or Up to Face") && reason.contains("Extrude 1"), "{reason}");
    for distance in [10., 10.0008] {
        doc.sketch_set(drill, outline, circle(distance));
        let after = exact(&doc, cut).volume;
        assert!((before - after - (32. + 32. * std::f64::consts::PI)).abs() < 0.0005);
    }
}
