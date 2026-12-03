//! Hole on a cylinder, using the exact placement and volume paths.
use solid_engine::{CylinderHolePick, Mesh, MeshEngine, MeshHit, MeshPart, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);
fn build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = engine
        .build_within(&doc.tagged_solid_of(id).unwrap(), CPU)
        .unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

fn cylinder(doc: &mut Document, radius: f64, height: f64) -> ItemId {
    let id = doc.add(ShapeKind::Cylinder);
    doc.set_shape(id, Shape::Cylinder { radius, height });
    doc.set_position(id, [0.; 3]);
    id
}

#[track_caller]
fn pick(mesh: &Mesh, point: P3, outward: P3) -> CylinderHolePick {
    let face = mesh
        .face_at(point, outward)
        .expect("the displayed cylinder at the drill");
    mesh.cylinder_hole_pick(MeshHit {
        part: MeshPart::Face(face),
        point,
        normal: outward,
    })
    .unwrap()
    .unwrap()
}

fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut c = k;
    let mut sum = c * c / 2.;
    let mut power = 1.;
    for _ in 0..40 {
        let next = ((a + b) / 2., (a * b).sqrt());
        c = (a - b) / 2.;
        power *= 2.;
        sum += power * c * c / 2.;
        (a, b) = next;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

/// The integral of sqrt(R^2 - x^2) over a disc of radius r centred on the tube's axis (closed form).
fn half_steinmetz(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

fn near(result: f64, target: f64) {
    assert!(
        (result - target).abs() < 0.0005,
        "{result:.9} expected {target:.9}"
    );
}

#[test]
fn a_named_radial_hole_follows_a_resized_hub_through_each_depth_and_file_round_trip() {
    let mut doc = Document::new();
    let outer = cylinder(&mut doc, 22.5, 40.);
    let inner = cylinder(&mut doc, 10., 120.);
    let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, hub);
    let clicked = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
    near(clicked.location.from_end, 15.);
    near(clicked.location.angle, 270.);
    assert_eq!(clicked.guide.zero_direction, "local −Z");
    let hole = doc.hole_on_cylinder(hub, clicked, 4.2).unwrap();
    let wall = half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1);
    near(
        build(&mut engine, &doc, hole).volume,
        stock.volume - 2. * wall,
    );
    assert!(doc.set_hole_to_next(hole, true));
    near(build(&mut engine, &doc, hole).volume, stock.volume - wall);
    assert!(doc.set_hole_to_next(hole, false));
    assert!(doc.set_hole(hole, 4.2, Some(5.)));
    let blind = PI * 2.1_f64.powi(2) * (5. - 22.5) + half_steinmetz(22.5, 2.1);
    near(build(&mut engine, &doc, hole).volume, stock.volume - blind);
    assert!(doc.set_hole_to_next(hole, true));
    doc.set_shape(
        outer,
        Shape::Cylinder {
            radius: 24.,
            height: 50.,
        },
    );
    doc.set_shape(
        inner,
        Shape::Cylinder {
            radius: 12.,
            height: 120.,
        },
    );
    let changed = PI * 50. * (24_f64.powi(2) - 12_f64.powi(2)) - half_steinmetz(24., 2.1)
        + half_steinmetz(12., 2.1);
    let mut position = doc.cylinder_hole(hole).unwrap();
    position.angle = 90.;
    assert!(doc.set_cylinder_hole(hole, position));
    near(build(&mut engine, &doc, hole).volume, changed);
    let encoded = doc.to_json();
    assert!(encoded.contains(r#""version": 38"#));
    assert!(
        Document::from_json(&encoded.replace(r#""version": 38"#, r#""version": 36"#))
            .err()
            .unwrap()
            .contains("version 38")
    );
    let opened = Document::from_json(&encoded).unwrap();
    assert_eq!(opened.cylinder_hole(hole), Some(position));
    assert_eq!(opened.to_json(), encoded);
    near(build(&mut engine, &opened, hole).volume, changed);
}

const HUB: &str =
    include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub-tapped-utn-fail.solid");

#[test]
fn the_finishes_of_the_designer_hub_leave_the_flange_datum_and_the_m5_hole_follows_the_keyway() {
    let mut doc = Document::from_json(HUB).unwrap();
    doc.delete_features(&[12]).unwrap();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, 9);
    let clicked = pick(&stock, [22.5, 25., 0.], [1., 0., 0.]);
    near(clicked.location.from_end, 15.);
    assert!(
        clicked.guide.end.contains("Revolve 1"),
        "{}",
        clicked.guide.end
    );
    let id = doc.hole_on_cylinder(9, clicked, 4.2).unwrap();
    let (spec, diameter) = solid_model::HoleSpec::preset(
        solid_model::HoleKind::Tapped,
        solid_model::Metric::named("M5").unwrap(),
    );
    assert!(doc.set_hole_spec(id, spec, diameter, None));
    assert!(doc.set_hole_to_next(id, true));
    let outer = half_steinmetz(22.5, 2.1);
    near(
        stock.volume - build(&mut engine, &doc, id).volume,
        outer - half_steinmetz(10., 2.1),
    );
    let mut location = doc.cylinder_hole(id).unwrap();
    location.angle = 0.;
    assert!(doc.set_cylinder_hole(id, location));
    near(
        stock.volume - build(&mut engine, &doc, id).volume,
        outer - PI * 2.1_f64.powi(2) * 12.8,
    );
    assert!(doc.undo());
    assert!(doc.redo());
    assert_eq!(doc.cylinder_hole(id), Some(location));
}

fn plain_hub() -> (Document, ItemId) {
    let mut doc = Document::new();
    let outside = cylinder(&mut doc, 22.5, 40.);
    let bore = cylinder(&mut doc, 10., 120.);
    let hub = doc.combine(CombineMode::Cut, &[outside, bore]).unwrap();
    (doc, hub)
}

#[test]
fn a_radial_drill_with_a_successor_can_repeat_about_its_named_axis_along_it_and_by_mirror() {
    use solid_engine::Plane3;
    for which in [0, 1, 2] {
        let (mut doc, hub) = plain_hub();
        let mut engine = MeshEngine::new();
        let stock = build(&mut engine, &doc, hub);
        let clicked = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
        let surface = clicked.face.clone();
        let hole = doc.hole_on_cylinder(hub, clicked, 4.2).unwrap();
        assert!(doc.set_hole_to_next(hole, true));
        let successor = doc
            .hole(
                hole,
                3.,
                None,
                solid_engine::FacePick {
                    point: [13., 20., 13.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap();
        let single = build(&mut engine, &doc, successor).volume;
        let pattern = doc
            .wrap_body(hole, |doc| match which {
                0 => doc.pattern_about_pick(hole, 360., 4, surface),
                1 => doc.pattern_along_cylinder(hole, 10., 2, surface),
                _ => doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false),
            })
            .unwrap();
        assert_eq!(doc.history_input(successor), Ok(pattern));
        let wall = half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1);
        near(
            build(&mut engine, &doc, successor).volume,
            single - if which == 0 { 3. * wall } else { wall },
        );
        assert!(doc.undo());
        assert_eq!(doc.history_input(successor), Ok(hole));
        assert!(doc.redo());
        assert_eq!(doc.history_input(successor), Ok(pattern));
    }
}

#[test]
fn a_radial_drill_too_near_the_end_tells_how_to_move_it() {
    let (mut doc, hub) = plain_hub();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, hub);
    let anchor = pick(&stock, [22.5, 19.5, 0.], [1., 0., 0.]);
    let hole = doc.hole_on_cylinder(hub, anchor, 4.2).unwrap();
    let reason = engine
        .build_within(&doc.tagged_solid_of(hole).unwrap(), CPU)
        .unwrap_err();
    assert!(
        reason
            .message
            .contains("extends past the end of the cylindrical face"),
        "{reason}"
    );
    let mut location = doc.cylinder_hole(hole).unwrap();
    location.from_end = 37.;
    assert!(doc.set_cylinder_hole(hole, location));
    let wall = half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1);
    near(
        build(&mut engine, &doc, hole).volume,
        stock.volume - 2. * wall,
    );
}

#[test]
fn swapping_ends_keeps_the_centre_and_a_delete_of_the_support_allows_replacement() {
    let mut doc = Document::new();
    let c = cylinder(&mut doc, 22.5, 40.);
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, c);
    let anchor = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
    let guide = anchor.guide.clone();
    let hole = doc.hole_on_cylinder(c, anchor.clone(), 4.2).unwrap();
    assert!(doc.set_hole(hole, 4.2, Some(5.)));
    let volume = build(&mut engine, &doc, hole).volume;
    assert!(doc.use_other_cylinder_end(hole, &guide));
    let other = doc.cylinder_hole(hole).unwrap();
    assert!(other.upper);
    near(other.from_end, 25.);
    near(build(&mut engine, &doc, hole).volume, volume);
    doc.set_shape(c, Shape::Sphere { radius: 22.5 });
    let reason = engine
        .build_within(&doc.tagged_solid_of(hole).unwrap(), CPU)
        .unwrap_err();
    assert!(reason.message.contains("Replace Reference"), "{reason}");
    assert!(reason.is_missing_pick() || reason.message.contains("no longer cylindrical"));
    let history = doc.build_history(hole, &mut engine, &|| false).unwrap();
    assert!(history.rows[&hole].failure.is_some());
    let pass = history.rows[&hole].mesh.as_ref().unwrap();
    assert!(pass.exact);
    near(pass.volume, 4. * PI * 22.5_f64.powi(3) / 3.);
    doc.set_shape(
        c,
        Shape::Cylinder {
            radius: 24.,
            height: 50.,
        },
    );
    let stock = build(&mut engine, &doc, c);
    let anchor = pick(&stock, [0., 0., -24.], [0., 0., -1.]);
    assert!(doc.replace_cylinder_hole(hole, anchor));
    let blind = PI * 2.1_f64.powi(2) * (5. - 24.) + half_steinmetz(24., 2.1);
    near(build(&mut engine, &doc, hole).volume, stock.volume - blind);
}

#[test]
fn a_drill_uses_the_makers_axes_on_a_cylinder_along_x_or_z_or_slanted() {
    let mut engine = MeshEngine::new();
    for rotation in [[0., 0., 90.], [90., 0., 0.], [16., 27., -32.]] {
        let mut doc = Document::new();
        let outer = cylinder(&mut doc, 22.5, 40.);
        let inner = cylinder(&mut doc, 10., 120.);
        for id in [outer, inner] {
            doc.set_rotation(id, rotation);
            doc.set_position(id, [15., -10., 25.]);
        }
        let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
        let stock = build(&mut engine, &doc, hub);
        let matrix = solid_engine::placement_matrix([15., -10., 25.], rotation);
        let point = matrix.map(|[x, y, _, d]| 22.5 * x - 5. * y + d);
        let outward = matrix.map(|row| row[0]);
        let anchor = pick(&stock, point, outward);
        near(anchor.location.from_end, 15.);
        near(anchor.location.angle, 270.);
        let hole = doc.hole_on_cylinder(hub, anchor, 4.2).unwrap();
        assert!(doc.set_hole_to_next(hole, true));
        let wall = half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1);
        near(build(&mut engine, &doc, hole).volume, stock.volume - wall);
    }
}

#[test]
fn two_radial_blind_holes_that_meet_remove_the_union_of_the_drills() {
    let mut doc = Document::new();
    let body = cylinder(&mut doc, 22.5, 40.);
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, body);
    let first = doc
        .hole_on_cylinder(body, pick(&stock, [22.5, 0., 0.], [1., 0., 0.]), 4.2)
        .unwrap();
    assert!(doc.set_hole(first, 4.2, Some(25.)));
    let input = build(&mut engine, &doc, first);
    let second = doc
        .hole_on_cylinder(first, pick(&input, [0., 0., -22.5], [0., 0., -1.]), 4.2)
        .unwrap();
    assert!(doc.set_hole(second, 4.2, Some(25.)));
    let individual = half_steinmetz(22.5, 2.1) + PI * 2.1_f64.powi(2) * 2.5;
    let overlap = 16. * 2.1_f64.powi(3) / 3.;
    near(
        build(&mut engine, &doc, second).volume,
        stock.volume - 2. * individual + overlap,
    );
}

#[test]
fn a_cylinder_hole_can_be_inserted_on_the_rolled_back_stock_and_undone() {
    let (mut doc, hub) = plain_hub();
    let successor = doc
        .hole(
            hub,
            3.,
            None,
            solid_engine::FacePick {
                point: [13., 20., 13.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let shown = doc.history_input(successor).unwrap();
    let mut engine = MeshEngine::new();
    let before = build(&mut engine, &doc, successor).volume;
    let stock = build(&mut engine, &doc, shown);
    let anchor = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
    let radial = doc
        .wrap_body(shown, |doc| doc.hole_on_cylinder(shown, anchor, 4.2))
        .unwrap();
    let removal = 2. * (half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1));
    near(build(&mut engine, &doc, successor).volume, before - removal);
    assert!(doc.undo());
    assert_eq!(doc.history_input(successor), Ok(hub));
    near(build(&mut engine, &doc, successor).volume, before);
    assert!(doc.redo());
    assert_eq!(doc.history_input(successor), Ok(radial));
    near(build(&mut engine, &doc, successor).volume, before - removal);
}

#[test]
fn the_cylindrical_quarter_face_of_a_fillet_can_take_a_blind_hole() {
    let mut doc = Document::new();
    let shape = doc.add(ShapeKind::Box);
    doc.set_shape(
        shape,
        Shape::Box {
            width: 40.,
            height: 20.,
            depth: 30.,
        },
    );
    doc.set_position(shape, [0.; 3]);
    let blend = doc.fillet(shape, 5., vec![[20., 10., 0.]]).unwrap();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, blend);
    let t = 2_f64.sqrt().recip();
    let point = [15. + 5. * t, 5. + 5. * t, 0.];
    let anchor = pick(&stock, point, [t, t, 0.]);
    let hole = doc.hole_on_cylinder(blend, anchor, 2.).unwrap();
    assert!(doc.set_hole(hole, 2., Some(3.)));
    near(
        build(&mut engine, &doc, hole).volume,
        stock.volume - (half_steinmetz(5., 1.) - 2. * PI),
    );
}

#[test]
fn noncylindrical_surfaces_keep_the_plane_workflow_and_round_entries_need_no_seat() {
    use solid_model::{HoleKind, HoleSpec, Metric};
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    for shape in [
        Shape::Sphere { radius: 15. },
        Shape::Cone {
            radius: 15.,
            top_radius: 10.,
            height: 25.,
        },
        Shape::Torus {
            radius: 15.,
            tube: 3.,
        },
    ] {
        let id = doc.add(shape.kind());
        doc.set_shape(id, shape);
        let mesh = build(&mut engine, &doc, id);
        let face = mesh
            .face_info
            .iter()
            .position(|f| f.normal.is_none())
            .unwrap() as u32;
        let err = mesh
            .cylinder_hole_pick(MeshHit {
                part: MeshPart::Face(face),
                point: mesh.face(face).unwrap().middle,
                normal: [1., 0., 0.],
            })
            .unwrap_err();
        for help in ["Plane", "Sketch on Face", "Point", "Hole"] {
            assert!(err.message.contains(help), "{err}");
        }
    }
    let (mut doc, hub) = plain_hub();
    let stock = build(&mut engine, &doc, hub);
    let inside = stock.face_at([10., 0., 0.], [-1., 0., 0.]).unwrap();
    let err = stock
        .cylinder_hole_pick(MeshHit {
            part: MeshPart::Face(inside),
            point: [10., 0., 0.],
            normal: [-1., 0., 0.],
        })
        .unwrap_err();
    assert!(err.message.contains("inside of a bore"), "{err}");
    let hole = doc
        .hole_on_cylinder(hub, pick(&stock, [22.5, -5., 0.], [1., 0., 0.]), 4.2)
        .unwrap();
    for kind in [HoleKind::Counterbore, HoleKind::Countersink] {
        let (seat, diameter) = HoleSpec::preset(kind, Metric::named("M6").unwrap());
        assert!(!doc.set_hole_spec(hole, seat, diameter, None));
    }
}

#[test]
fn the_drill_can_cross_the_seam_between_two_cylindrical_side_faces() {
    use solid_engine::{Outline, Plane, Segment};
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    let radius = 20.;
    let height = 30.;
    doc.sketch_add(sketch, Outline::Path {
        start: [radius, 0.],
        segments: vec![
            Segment::Arc { through: [0., radius], to: [-radius, 0.] },
            Segment::Arc { through: [0., -radius], to: [radius, 0.] },
        ],
    }).unwrap();
    let body = doc.extrude(sketch, height).unwrap();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, body);
    let picked_on = |y: f64| {
        let x = (radius * radius - y * y).sqrt();
        pick(&stock, [x, y, height / 2.], [x / radius, y / radius, 0.])
    };
    let above = picked_on(0.5);
    let below = picked_on(-0.5);
    assert_ne!(above.face, below.face);
    assert_eq!(above.guide.zero_direction, "local +X");
    let hole = doc.hole_on_cylinder(body, above, 4.).unwrap();
    let mut at = doc.cylinder_hole(hole).unwrap();
    at.angle = 0.;
    assert!(doc.set_cylinder_hole(hole, at));
    assert!(doc.set_hole(hole, 4., Some(6.)));
    let removed = half_steinmetz(radius, 2.) + PI * 4. * (6. - radius);
    near(build(&mut engine, &doc, hole).volume, stock.volume - removed);
}

#[test]
fn separate_radial_holes_stop_in_the_bore_even_opposite_an_open_drill() {
    let wall = half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1);
    for angles in [
        vec![0., 180.], vec![0., 179.], vec![0., 175.], vec![0., 170.],
        vec![0., 135.], vec![0., 90.], vec![0., 120., 240.],
    ] {
        let (mut doc, hub) = plain_hub();
        let mut engine = MeshEngine::new();
        let stock = build(&mut engine, &doc, hub);
        let mut input = hub;
        for &angle in &angles {
            let mesh = build(&mut engine, &doc, input);
            let anchor = pick(&mesh, [22.5, -5., 0.], [1., 0., 0.]);
            let hole = doc.hole_on_cylinder(input, anchor, 4.2).unwrap();
            let mut location = doc.cylinder_hole(hole).unwrap();
            location.angle = angle;
            doc.set_cylinder_hole(hole, location);
            assert!(doc.set_hole_to_next(hole, true));
            input = hole;
        }
        near(build(&mut engine, &doc, input).volume, stock.volume - angles.len() as f64 * wall);
    }
}

#[test]
fn an_opening_wider_than_the_second_drill_does_not_take_away_the_bore() {
    let (mut doc, hub) = plain_hub();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, hub);
    let mut input = hub;
    for (diameter, angle) in [(8., 0.), (4.2, 180.)] {
        let mesh = build(&mut engine, &doc, input);
        let hole = doc.hole_on_cylinder(input, pick(&mesh, [22.5, -5., 0.], [1., 0., 0.]), diameter).unwrap();
        let mut loc = doc.cylinder_hole(hole).unwrap();
        loc.angle = angle;
        doc.set_cylinder_hole(hole, loc);
        assert!(doc.set_hole_to_next(hole, true));
        input = hole;
    }
    let removed: f64 = [4., 2.1].iter().map(|&r| half_steinmetz(22.5, r) - half_steinmetz(10., r)).sum();
    near(build(&mut engine, &doc, input).volume, stock.volume - removed);
}

#[test]
fn a_pattern_or_a_through_hole_can_precede_another_bore_entry() {
    let wall = half_steinmetz(22.5, 2.1) - half_steinmetz(10., 2.1);
    for pattern in [true, false] {
        let (mut doc, hub) = plain_hub();
        let mut engine = MeshEngine::new();
        let stock = build(&mut engine, &doc, hub);
        let clicked = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
        let axis = clicked.face.clone();
        let seed = doc.hole_on_cylinder(hub, clicked, 4.2).unwrap();
        let input = if pattern {
            doc.set_hole_to_next(seed, true);
            doc.pattern_about_pick(seed, 90., 2, axis).unwrap()
        } else { seed };
        let mesh = build(&mut engine, &doc, input);
        let second = doc.hole_on_cylinder(input, pick(&mesh, [0., -5., 22.5], [0., 0., 1.]), 4.2).unwrap();
        let mut location = doc.cylinder_hole(second).unwrap();
        location.angle = if pattern { 90. } else { 0. };
        doc.set_cylinder_hole(second, location);
        assert!(doc.set_hole_to_next(second, true));
        near(build(&mut engine, &doc, second).volume, stock.volume - 3.*wall);
    }
}

#[test]
fn a_slanted_cylinder_end_is_measured_to_the_extreme_of_its_true_ellipse() {
    for scale in [1., 10.] {
        let mut doc = Document::new();
        let r = 10. * scale;
        let c = cylinder(&mut doc, r, 60. * scale);
        let slab = doc.add(ShapeKind::Box);
        doc.set_shape(slab, Shape::Box { width: 20.*r, height: 10.*r, depth: 20.*r });
        let turn = [11., 0., 23.];
        let m = solid_engine::placement_matrix([0.;3], turn);
        let n = m.map(|row| row[1]);
        doc.set_rotation(slab, turn);
        doc.set_position(slab, [-5.*r*n[0], -2.*r-5.*r*n[1], -5.*r*n[2]]);
        let body = doc.combine(CombineMode::Cut, &[c, slab]).unwrap();
        let mut engine = MeshEngine::new();
        let stock = build(&mut engine, &doc, body);
        let anchor = pick(&stock, [0., 0., r], [0., 0., 1.]);
        let distance = 2.*r + r*n[0].hypot(n[2])/n[1];
        assert!((anchor.location.from_end-distance).abs() <= 0.5e-6, "{} versus {distance}", anchor.location.from_end);
        assert!(anchor.guide.end.contains("extreme"), "{}", anchor.guide.end);
        let hole = doc.hole_on_cylinder(body, anchor, 2.).unwrap();
        doc.set_hole(hole, 2., Some(3.));
        let saved = doc.to_json();
        assert!(saved.contains(r#""version": 42"#));
        let opened = Document::from_json(&saved).unwrap();
        let guide = opened.cylinder_hole_guide(hole, &stock).unwrap();
        assert!(guide.rays[1][1][1].abs() <= 0.5e-6);
        assert!(opened.unknown_fields().is_none());
        let old_distance = if scale == 1. { 24.740762 } else { 247.40762 };
        let old_bytes = saved.replace(r#""version": 42"#, r#""version": 38"#)
            .replace(r#", "exact_end": true"#, "")
            .replace(&format!(r#""from_end": {:?}"#, guide.measured.from_end), &format!(r#""from_end": {old_distance}"#));
        let mut old = Document::from_json(&old_bytes).unwrap();
        let before = old.cylinder_hole_guide(hole, &stock).unwrap();
        // Version 38 used the lowest tessellated vertex. Reconstruct that original
        // physical seat, independently of the new trim-curve calculation.
        let face = stock.face_at([0., 0., r], [0., 0., 1.]).unwrap();
        let legacy_low = stock.face_triangles().filter(|(id, _)| *id == face)
            .flat_map(|(_, tri)| tri).map(|p| p[1]).fold(f64::INFINITY, f64::min);
        assert!((before.rays[1][1][1] - (legacy_low + old_distance)).abs() < 1e-10);
        assert!((before.measured.from_end - before.rays[1][1][1] - distance).abs() <= 0.5e-6);
        assert!(old.use_other_cylinder_end(hole, &before));
        let after = old.cylinder_hole_guide(hole, &stock).unwrap();
        assert!((after.rays[1][1][1] - before.rays[1][1][1]).abs() < 1.1e-6);
    }
}

#[test]
fn from_end_between_two_fillets_uses_the_named_shoulders() {
    let mut doc = Document::new();
    let part = cylinder(&mut doc, 12., 40.);
    let fillets = doc.fillet(part, 2., vec![[12.,-20.,0.],[12.,20.,0.]]).unwrap();
    let mut engine = MeshEngine::new();
    let stock = build(&mut engine, &doc, fillets);
    let p = pick(&stock,[12., -5., 0.], [1., 0., 0.]);
    assert_eq!(p.location.from_end,15.);
    assert!((p.guide.span - 40.).abs() < 1e-9);
    let h = doc.hole_on_cylinder(fillets,p.clone(),2.).unwrap();
    assert!(doc.use_other_cylinder_end(h,&p.guide));
    let g = doc.cylinder_hole_guide(h,&stock).unwrap();
    assert_eq!(g.measured.from_end,25.);
    assert_ne!(g.end,p.guide.end);
}

fn obround(doc: &mut Document, height: f64) -> ItemId {
    use solid_engine::{Outline, Plane, Segment};
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sk, Outline::Path { start: [-10., -3.], segments: vec![
        Segment::Line { to: [10., -3.] }, Segment::Arc { through: [13., 0.], to: [10., 3.] },
        Segment::Line { to: [-10., 3.] }, Segment::Arc { through: [-13., 0.], to: [-10., -3.] },
    ]}).unwrap();
    doc.extrude(sk, height).unwrap()
}

#[test]
fn a_deep_drill_from_either_round_end_of_an_extruded_slot_stays_exact() {
    for side in [1., -1.] {
        let mut doc = Document::new();
        let body = obround(&mut doc, 10.);
        let mut engine = MeshEngine::new();
        let stock = build(&mut engine, &doc, body);
        let hole = doc.hole_on_cylinder(body, pick(&stock,[side*13.,0.,5.],[side,0.,0.]), 2.).unwrap();
        for depth in [Some(3.), Some(10.), Some(20.), None] {
            doc.set_hole(hole, 2., depth);
            let end = half_steinmetz(3., 1.);
            let removed = depth.map_or(20.*PI + 2.*end, |d| (d-3.)*PI + end);
            near(stock.volume-build(&mut engine, &doc, hole).volume,removed);
        }
    }
}

#[test]
fn drilling_to_the_concave_slot_end_and_picking_it_from_inside_have_distinct_results() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate,Shape::Box {width:60.,height:20.,depth:10.});
    doc.set_position(plate,[0.,0.,4.]);
    let slot = obround(&mut doc,20.);
    let stock = doc.combine(CombineMode::Cut,&[plate,slot]).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = build(&mut engine,&doc,stock);
    let point = [13.,0.,4.5];
    let normal = [-1.,0.,0.];
    let face = mesh.face_at(point,normal).unwrap();
    let err = mesh.cylinder_hole_pick(MeshHit{part:MeshPart::Face(face),point,normal}).unwrap_err();
    assert!(err.message.contains("inside of a bore"), "{err}");
    let h = doc.hole(stock,2.,None,solid_engine::FacePick{point:[30.,0.,4.5],normal:[1.,0.,0.]}).unwrap();
    doc.set_hole_to_next(h,true);
    near(mesh.volume-build(&mut engine,&doc,h).volume, 20.*PI-half_steinmetz(3.,1.));
}

#[test]
fn a_keyway_can_open_the_far_wall_and_an_exterior_flat_still_ends_the_part() {
    let (mut doc, hub) = plain_hub();
    let opening = doc.add(ShapeKind::Box);
    doc.set_shape(opening, Shape::Box { width: 6., height: 12., depth: 30. });
    doc.set_position(opening, [0.,-5.,-15.]);
    let opened = doc.combine(CombineMode::Cut,&[hub,opening]).unwrap();
    let mut e = MeshEngine::new();
    let stock = build(&mut e,&doc,opened);
    let strip = |r: f64| 3.*(r*r-9.).sqrt()+r*r*(3./r).asin();
    near(stock.volume,PI*40.*(22.5*22.5-100.)-12.*(strip(22.5)-strip(10.)));
    let h = doc.hole_on_cylinder(opened,pick(&stock,[0.,-5.,22.5],[0.,0.,1.]),4.2).unwrap();
    doc.set_hole_to_next(h,true);
    near(stock.volume-build(&mut e,&doc,h).volume,half_steinmetz(22.5,2.1)-half_steinmetz(10.,2.1));

    let mut doc = Document::new();
    let shaft = cylinder(&mut doc, 22.5,40.);
    let slab = doc.add(ShapeKind::Box);
    doc.set_shape(slab,Shape::Box{width:60.,height:60.,depth:40.});
    doc.set_position(slab,[0.,0.,-30.]);
    let flat = doc.combine(CombineMode::Cut,&[shaft,slab]).unwrap();
    let stock = build(&mut e,&doc,flat);
    // The flat splits the shaft's cylindrical skin into two faces of one maker.
    // A sketch point on a plane picks the positive side unambiguously.
    let plane = doc.add_reference_plane(solid_model::ReferencePlane {
        support: solid_model::PlaneSupport::Base(solid_engine::Plane::Xy), offset: 30.,
    }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    doc.sketch_add_point(sketch, [0.,0.], &[]).unwrap();
    let h = doc.hole_at_sketch_points(flat,sketch,Default::default(),4.2,None).unwrap();
    assert!(stock.volume < PI*40.*22.5*22.5);
    doc.set_hole_to_next(h,true);
    let reason = e.build_within(&doc.tagged_solid_of(h).unwrap(),CPU).unwrap_err();
    assert!(reason.message.contains("finds no void"), "{reason}");
}

#[test]
fn a_through_seed_rejects_an_absent_entry_and_only_new_wall_material_is_removed() {
    let wall = half_steinmetz(22.5,2.1)-half_steinmetz(10.,2.1);
    for angle in [180_f64,179.,175.,170.,135.,90.] {
        let (mut doc,hub) = plain_hub();
        let mut e = MeshEngine::new();
        let stock = build(&mut e,&doc,hub);
        let h = doc.hole_on_cylinder(hub,pick(&stock,[0.,-5.,-22.5],[0.,0.,-1.]),4.2).unwrap();
        let opened = build(&mut e,&doc,h);
        near(opened.volume,stock.volume-2.*wall);
        let second = doc.hole_on_cylinder(h,pick(&opened,[22.5,-5.,0.],[1.,0.,0.]),4.2).unwrap();
        let mut p = doc.cylinder_hole(second).unwrap();
        p.angle=angle;
        doc.set_cylinder_hole(second,p);
        doc.set_hole_to_next(second,true);
        if 22.5*angle.to_radians().sin() < 2.1 {
            let reason = e.build_within(&doc.tagged_solid_of(second).unwrap(), CPU).unwrap_err();
            assert!(reason.message.contains("drill centre misses"), "{angle}: {reason}");
        } else if angle == 170. {
            // One ray misses the entire near wall through the previous drill.
            // It has yet to leave the far wall when the centre ray re-enters it.
            let a = (180.-angle).to_radians();
            let old_drill_distance = |s: f64, u: f64| (s*a.sin()+u*a.cos()).abs();
            for s in [10.,22.5] { assert!(old_drill_distance(s,-2.08) < 2.1); }
            assert!(old_drill_distance(-15.,0.) > 2.1);
            assert!(old_drill_distance(-15.,-2.08) > 2.1);
            let reason = e.build_within(&doc.tagged_solid_of(second).unwrap(), CPU).unwrap_err();
            assert!(reason.message.contains("again before the whole profile clears"), "{reason}");
        } else {
            near(build(&mut e,&doc,second).volume, opened.volume-wall);
        }
    }
}
