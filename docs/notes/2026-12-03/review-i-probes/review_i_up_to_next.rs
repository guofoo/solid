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
    build_on(&worker, &events, 1, doc, id)
}

fn build_on(worker: &DisplayWorker, events: &mpsc::Receiver<()>, revision: u64, doc: &Document, id: ItemId)
    -> Result<Arc<Mesh>, BuildError>
{
    worker.submit(Job { revision, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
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
    doc.set_position(post, [4.02, 4.02, 5.5]);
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
    for radius in [5.9995, 6.] {
        doc.sketch_set(drill, circle, Outline::Circle { center: [0.; 2], radius });
        let after = exact(&doc, cut).volume;
        assert!((before - after - (2. * std::f64::consts::PI * radius.powi(2) + 32.)).abs() < 0.0005);
    }
    doc.sketch_set(drill, circle, Outline::Circle { center: [0.; 2], radius: 6.0005 });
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
    let outline = doc.try_sketch_add(drill, circle(9.9996)).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, drill, 2.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let reason = final_build(&doc, cut).err().expect("a second wall would be cut").message;
    assert!(reason.contains("Blind or Up to Face") && reason.contains("Extrude 1"), "{reason}");
    for distance in [10., 10.0004] {
        doc.sketch_set(drill, outline, circle(distance));
        let after = exact(&doc, cut).volume;
        assert!((before - after - (32. + 32. * std::f64::consts::PI)).abs() < 0.0005);
    }
}

#[test]
fn a_tool_grazing_a_spherical_second_wall_never_nicks_it() {
    use solid_engine::Segment;
    use std::f64::consts::PI;
    let mut doc = Document::new();
    let base = block(&mut doc, [100., 100., 2.], [0., 0., 1.]);
    let step = block(&mut doc, [10., 10., 34.], [-30., 0., 19.]);
    let profile = doc.add_sketch(Plane::Xy);
    let hemisphere =
        |r: f64| Outline::Path { start: [0., -r], segments: vec![Segment::Arc { through: [r, 0.], to: [0., r] }] };
    let arc = doc.try_sketch_add(profile, hemisphere(10.)).unwrap();
    let sphere = doc.revolve(profile, 360.).unwrap();
    doc.set_position(sphere, [15., 0., 18.]);
    let stock = doc.combine(CombineMode::Union, &[base, step, sphere]).unwrap();
    let sketch = doc.add_sketch_placed(Plane::Xy, [0., 0., -3.], [0.; 3]).unwrap();
    let drill = |center| Outline::Circle { center, radius: 5. };
    let hole = doc.try_sketch_add(sketch, drill([0.; 2])).unwrap();
    doc.try_sketch_add(sketch, Outline::Circle { center: [-30., 0.], radius: 2. }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, 1.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = wake.send(());
    });
    let mut revision = 0;
    // Keep the stock in the exact worker's cache while the drill moves around
    // the silhouette. At 13 degrees and 0.01 overlap this is the reviewer's part.
    let theta = 13_f64.to_radians();
    let (x, y) = (14.99 * theta.cos(), 14.99 * theta.sin());
    doc.set_position(sphere, [x, y, 18.]);
    for r in [10., 12.] {
        doc.sketch_set(profile, arc, hemisphere(r));
        for angle in [0_f64, 13., 45., 90.] {
            let (s, c) = angle.to_radians().sin_cos();
            for overlap in [0.0008, 0.012, 0.032, -0.0008, -0.012, -0.052] {
                doc.sketch_set(sketch, hole, drill([x - (r + 5. - overlap) * c, y - (r + 5. - overlap) * s]));
                revision += 1;
                let actual = build_on(&worker, &events, revision, &doc, cut);
                if overlap > 0. {
                    let reason = actual
                        .err()
                        .unwrap_or_else(|| panic!("sphere R{r}, {angle}°, overlap {overlap} was cut"))
                        .message;
                    assert!(
                        reason.contains("Revolve 1")
                            && reason.contains("again")
                            && reason.contains("Blind or Up to Face"),
                        "{reason}"
                    );
                } else {
                    let body = actual.unwrap();
                    let volume = 23400. + 4. / 3. * PI * r.powi(3) - 194. * PI;
                    assert!(
                        body.exact && (body.volume - volume).abs() < 0.0005,
                        "sphere R{r}, {angle}°, clearance {}: {}, expected {volume}",
                        -overlap,
                        body.volume
                    );
                }
            }
        }
    }
}

#[test]
fn a_second_cone_torus_or_spline_wall_is_protected_with_one_or_two_outlines() {
    use solid_engine::Segment;
    use std::f64::consts::PI;
    for shape in ["cone", "torus", "spline loft", "transverse cylinder"] {
        let mut doc = Document::new();
        let plate = block(&mut doc, [100., 100., 2.], [0., 0., 1.]);
        let step = block(&mut doc, [10., 10., 34.], [-30., 0., 19.]);
        let (rear, rear_volume, x) = if shape == "spline loft" {
            // Offset circular sections: the kernel skins a rational spline side.
            let mut sections = Vec::new();
            for (y, x, radius) in [(0., 0., 8.), (8., 2., 6.)] {
                let sk = doc.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
                doc.try_sketch_add(sk, Outline::Circle { center: [x, 0.], radius }).unwrap();
                sections.push(sk);
            }
            (doc.loft(&sections).unwrap(), 8. * PI * (64. + 48. + 36.) / 3., 6.02)
        } else if shape == "transverse cylinder" {
            let sk = doc.add_sketch(Plane::Xz);
            doc.try_sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 10. }).unwrap();
            (doc.extrude(sk, 8.).unwrap(), 800. * PI, 14.998)
        } else if shape == "torus" {
            let sk = doc.add_sketch(Plane::Xy);
            doc.try_sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 10. }).unwrap();
            let cylinder = doc.extrude(sk, 8.).unwrap();
            let rounded = doc.fillet(cylinder, 2., vec![[10., 0., 0.]]).unwrap();
            // Revolve the quarter-circle on the lower rim. The tool reaches its
            // toroidal blend while missing the flat end of radius 8 entirely.
            let lost = PI * (72. - 16. / 3. - 16. * PI);
            (rounded, 800. * PI - lost, 14.)
        } else {
            let sk = doc.add_sketch(Plane::Xy);
            let outline = Outline::Path {
                start: [0., -4.],
                segments: [[10., -4.], [6., 4.], [0., 4.]].map(|to| Segment::Line { to }).into(),
            };
            doc.try_sketch_add(sk, outline).unwrap();
            (doc.revolve(sk, 360.).unwrap(), 8. * PI * (100. + 60. + 36.) / 3., 8.02)
        };
        doc.set_position(rear, [x, 0., 18.]);
        let stock = doc.combine(CombineMode::Union, &[plate, step, rear]).unwrap();
        let input = exact(&doc, stock);
        let original = input.volume;
        let rear_faces: Vec<_> = input
            .face_info
            .iter()
            .enumerate()
            .filter(|(_, face)| face.normal.is_none())
            .map(|(i, _)| input.face_description(i).map(str::to_owned).unwrap_or_else(|| format!("face {}", i + 1)))
            .collect();
        assert!((original - 23400. - rear_volume).abs() < 0.0005, "{shape}, stock {original}");
        let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -3.], [0.; 3]).unwrap();
        doc.try_sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sk, 1.).unwrap();
        doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
        let removed = original - exact(&doc, cut).volume;
        assert!((removed - 50. * PI).abs() < 0.0005, "{shape}, one outline removed {removed}");
        doc.try_sketch_add(sk, Outline::Circle { center: [-30., 0.], radius: 2. }).unwrap();
        if shape == "torus" {
            // The top of the lower fillet approaches the cylindrical silhouette.
            doc.set_position(rear, [14.998, 0., 18.]);
        }
        let reason = final_build(&doc, cut).err().unwrap_or_else(|| panic!("{shape}: re-entry accepted")).message;
        assert!(
            reason.contains("Blind or Up to Face")
                && rear_faces.iter().any(|face| reason.contains(&format!("({face})"))),
            "{shape}: {reason}"
        );
        doc.set_position(rear, [30., 0., 18.]);
        let removed = original - exact(&doc, cut).volume;
        assert!((removed - 194. * PI).abs() < 0.0005, "{shape}, two outlines removed {removed}");
    }
}

#[test]
fn a_tilted_round_end_cannot_hide_a_second_wall_between_its_rim_chords() {
    use std::f64::consts::PI;
    let mut doc = Document::new();
    let floor = block(&mut doc, [100., 100., 2.], [0., 0., 1.]);
    let step = block(&mut doc, [10., 10., 34.], [-30., 0., 19.]);
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 10. }).unwrap();
    let round = doc.extrude(sk, 8.).unwrap();
    doc.set_rotation(round, [0., 23., 0.]);
    let tilt = 23_f64.to_radians().cos();
    let (y, x) = 13_f64.to_radians().sin_cos();
    let span = (tilt * x).hypot(y);
    let place = |overlap| [(5. - overlap) * x + 10. * tilt * tilt * x / span, (5. - overlap) * y + 10. * y / span, 18.];
    doc.set_position(round, place(0.002));
    let stock = doc.combine(CombineMode::Union, &[floor, step, round]).unwrap();
    let tool = doc.add_sketch_placed(Plane::Xy, [0., 0., -3.], [0.; 3]).unwrap();
    for (center, radius) in [([0.; 2], 5.), ([-30., 0.], 2.)] {
        doc.try_sketch_add(tool, Outline::Circle { center, radius }).unwrap();
    }
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, tool, 1.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let reason = final_build(&doc, cut).err().expect("the profile reaches the tilted rim").message;
    assert!(reason.contains("again") && reason.contains("Extrude 1"), "{reason}");
    doc.set_position(round, place(-0.1));
    let result = exact(&doc, cut);
    assert!((result.volume - (23400. + 606. * PI)).abs() < 0.0005, "{}", result.volume);
}
#[test]
fn review_i_bowed_arc_with_the_same_endpoints_as_a_straight_trim(){
    use solid_engine::Segment;
    let mut bad=Vec::new();
    for sag in [0.008_f64,0.03,0.08] {
        for angle in [0.,27.]{
            let mut doc=Document::new();let w=0.65;
            let r=(sag*sag+w*w)/(2.*sag);let t=2.*(sag/w).atan();
            let segment=r*r*(t-t.sin()*t.cos());
            let floor=block(&mut doc,[100.,100.,2.],[0.,0.,1.]);
            let post=block(&mut doc,[10.,10.,34.],[-30.,0.,19.]);
            let sk=doc.add_sketch(Plane::Xy);
            doc.try_sketch_add(sk,Outline::Circle{center:[r-sag,0.],radius:r}).unwrap();
            let cy=doc.extrude(sk,2.).unwrap();
            let clip=block(&mut doc,[4.,8.,4.],[-2.,0.,1.]);
            let shard=doc.combine(CombineMode::Intersect,&[cy,clip]).unwrap();
            doc.set_rotation(shard,[angle,0.,0.]);
            doc.set_position(shard,[5.+sag,0.,18.]);
            let stock=doc.combine(CombineMode::Union,&[floor,post,shard]).unwrap();
            let tool=doc.add_sketch_placed(Plane::Xy,[0.,0.,-3.],[0.;3]).unwrap();
            for (center,radius) in [([0.;2],5.),([-30.,0.],2.)]{doc.try_sketch_add(tool,Outline::Circle{center,radius}).unwrap();}
            let (cut,_)=doc.extrude_on_body(CombineMode::Cut,stock,tool,1.).unwrap();doc.set_extrusion_end(cut,ExtrusionEnd::UpToNext,None).unwrap();
            let nominal=23400.+2.*segment;
            for overlap in [0.003,-0.003,-0.08]{
                doc.set_position(shard,[5.+sag-overlap,0.,18.]);
                let support=final_build(&doc,stock);
                println!("arc fixture sag {sag} angle {angle} overlap {overlap} stock {:?} nominal {nominal}",support.as_ref().map(|m|(m.volume,m.exact)).map_err(|e|&e.message));
                if !matches!(support,Ok(ref m) if m.exact && (m.volume-nominal).abs()<0.0005){continue;}
                let got=final_build(&doc,cut);let want=nominal-194.*std::f64::consts::PI;
                println!("arc fixture cut {:?} if clear {want}",got.as_ref().map(|m|(m.volume,m.exact)).map_err(|e|&e.message));
                if let Ok(m)=got{if m.exact && (overlap>0. || (m.volume-want).abs()>0.0005){bad.push((sag,angle,overlap,m.volume));}}
            }
        }
    }
    assert!(bad.is_empty(),"accepted {bad:?}");
}
#[test]
fn review_i_two_real_collinear_trim_edges_separated_by_a_notch(){
    let mut d=Document::new();let floor=block(&mut d,[100.,100.,2.],[0.,0.,1.]);let step=block(&mut d,[10.,10.,34.],[-30.,0.,19.]);
    let sk=d.add_sketch(Plane::Xy);d.try_sketch_add(sk,Outline::Rect{center:[0.,6.],size:[24.,12.]}).unwrap();
    d.try_sketch_add(sk,Outline::Circle{center:[6.,7.],radius:1.}).unwrap();let plate=d.extrude(sk,2.).unwrap();
    let nib=block(&mut d,[2.,8.,6.],[0.,0.,1.]);let rear=d.combine(CombineMode::Cut,&[plate,nib]).unwrap();
    d.set_rotation(rear,[17.,0.,0.]);d.set_position(rear,[0.,0.,18.]);let stock=d.combine(CombineMode::Union,&[floor,step,rear]).unwrap();
    let before=23400.+2.*(288.-8.-std::f64::consts::PI);let m=exact(&d,stock);assert!((m.volume-before).abs()<0.0005);
    let tool=d.add_sketch_placed(Plane::Xy,[0.,0.,-3.],[0.;3]).unwrap();
    let outline=|end|Outline::Rect{center:[end-0.4,0.],size:[0.8,0.4]};let t=d.try_sketch_add(tool,outline(0.99)).unwrap();
    d.try_sketch_add(tool,Outline::Rect{center:[-30.,0.],size:[1.,1.]}).unwrap();
    let (c,_)=d.extrude_on_body(CombineMode::Cut,stock,tool,1.).unwrap();d.set_extrusion_end(c,ExtrusionEnd::UpToNext,None).unwrap();
    for end in [0.97,0.99,0.999,1.001,1.01,1.03]{
        d.sketch_set(tool,t,outline(end));let built=final_build(&d,c);let want=before-36.-0.8*0.4*2.;
        println!("real notch endpoint {end} result {:?} if clear {want}",built.as_ref().map(|m|(m.exact,m.volume)).map_err(|e|&e.message));
        if end>1.{assert!(built.is_err(),"positive re-entry");}else{let m=built.unwrap();assert!(m.exact && (m.volume-want).abs()<0.0005);}
    }
}
