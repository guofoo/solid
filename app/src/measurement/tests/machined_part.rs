//! Measure the same manufactured geometry through rims, walls and seats.
use super::*;
use solid_engine::FacePick;
use solid_model::{Axis, CombineMode, HoleSpec, PatternKind, Plane3};

fn up(point: P3) -> FacePick {
    FacePick { point, normal: [0., 1., 0.] }
}

fn housing() -> (State, ItemId) {
    let mut s = State::default();
    let doc = &mut s.doc;
    let base = doc.add(ShapeKind::Box);
    doc.set_shape(base, Shape::Box { width: 160., height: 40., depth: 140. });
    doc.set_position(base, [0.; 3]);
    let shell = doc.shell(base, 4., Some(up([0., 20., 0.]))).unwrap();
    let boss = doc.add(ShapeKind::Cylinder);
    doc.set_shape(boss, Shape::Cylinder { radius: 7., height: 20. });
    doc.set_position(boss, [0., -6., 0.]);
    let stock = doc.combine(CombineMode::Union, &[shell, boss]).unwrap();
    let bore = doc.hole(stock, 4., None, up([0., 4., 0.])).unwrap();
    let pilot = doc.hole(bore, 3., None, up([28., -16., 18.])).unwrap();
    let mirrored = doc.mirror_with_mode(pilot, Plane3::Yz, 0., true, false).unwrap();
    let seed = doc.hole(mirrored, 4., None, up([47.5, -16., 0.])).unwrap();
    let spec = HoleSpec {
        shape: solid_engine::HoleShape::Counterbore { diameter: 8., depth: 1.5 },
        ..Default::default()
    };
    assert!(doc.set_hole_spec(seed, spec, 4., None));
    let root = doc
        .pattern(seed, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 6 })
        .unwrap();
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(root).unwrap()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    s.accept_body(root, Ok(mesh));
    (s, root)
}

fn hit(s: &State, body: ItemId, point: P3, normal: Option<P3>) -> Hit {
    let mesh = &s.bodies[&body].mesh;
    let part = match normal {
        Some(n) => Part::Face(mesh.face_at(point, n).unwrap_or_else(|| panic!("no face at {point:?}"))),
        None => Part::Edge(mesh.edge_at(point).unwrap_or_else(|| panic!("no edge at {point:?}"))),
    };
    Hit { body, part: Some(part), point }
}

fn check_axes(s: &State, a: (Hit, P3), b: (Hit, P3)) {
    for ((first, x), (second, y)) in [(a, b), (b, a)] {
        let measured =
            Measurement::pair(s.measurement_point(first).unwrap(), s.measurement_point(second).unwrap());
        let want = (x[0] - y[0]).hypot(x[2] - y[2]);
        let (guide, label, _) = measured.overlay().unwrap();
        let [p, q] = label.clear_of.unwrap();
        let text = measured.status();
        assert!(
            text.starts_with("Axis")
                && text.contains(" to Axis")
                && text.ends_with(&format!(": {} mm", show_number(want))),
            "{text}; expected {want:.3}, endpoints {p:?} {q:?}"
        );
        assert_eq!(guide.look, SketchLook::OverlayGuide);
        let [on_a, on_b] = guide.lines[0].map(|p| apply(&guide.matrix, p.map(f64::from)));
        for (actual, center) in [(on_a, x), (on_b, y)] {
            assert!(
                (actual[0] - center[0]).hypot(actual[2] - center[2]) < 1e-5
                    && (-20.001..=4.001).contains(&actual[1]),
                "{text}: {actual:?}"
            );
        }
        assert!((length(sub(q, p)) - want).abs() < 1e-8 && (p[1] - q[1]).abs() < 1e-8);
        assert_eq!(label.text, format!("{} mm", show_number(want)));
    }
}

#[test]
fn machined_axes_on_a_pattern_a_mirror_and_a_boss_measure_between_their_centrelines() {
    let (s, root) = housing();
    let axis = |x: f64, z: f64, r: f64, y: f64, face: Option<P3>| {
        let center = [x, y, z];
        (hit(&s, root, [x + r, y, z], face), center)
    };
    let rim = |x, z| axis(x, z, 2., -17.5, None);
    let seed = rim(47.5, 0.);
    let adjacent = rim(23.75, -47.5 * 3_f64.sqrt() / 2.);
    let opposite = rim(-47.5, 0.);
    let shaft = axis(47.5, 0., 2., -19., Some([-1., 0., 0.]));
    let counterbore = axis(-47.5, 0., 4., -16.75, Some([-1., 0., 0.]));
    let big_rim = axis(-47.5, 0., 4., -16., None);
    let simple = axis(28., 18., 1.5, -18., Some([-1., 0., 0.]));
    let mirror = axis(-28., 18., 1.5, -16., None);
    let boss = axis(0., 0., 7., 0., Some([1., 0., 0.]));
    let bore = axis(0., 0., 2., 4., None);
    for (a, b) in [
        (seed, adjacent),
        (seed, opposite),
        (bore, seed),
        (simple, mirror),
        (mirror, big_rim),
        (boss, opposite),
        (bore, boss),
        (shaft, counterbore),
        (shaft, seed),
        (counterbore, big_rim),
    ] {
        check_axes(&s, a, b);
    }
    let seat = |x| axis(x, 0., 3., -17.5, Some([0., 1., 0.]));
    for (a, b) in
        [(seat(47.5), adjacent), (seat(-47.5), shaft), (seat(-47.5), seat(47.5)), (boss, seat(47.5))]
    {
        check_axes(&s, a, b);
    }
}

fn countersink(s: &mut State, stock: ItemId, x: f64, z: f64) -> ItemId {
    let sink = s.doc.hole(stock, 2., None, up([x, -16., z])).unwrap();
    let spec = HoleSpec {
        shape: solid_engine::HoleShape::Countersink { diameter: 6., angle: 90. },
        ..Default::default()
    };
    assert!(s.doc.set_hole_spec(sink, spec, 2., None));
    sink
}

fn check_faceted(s: &State, first: Hit, second: Hit, expected: f64) {
    for (a, b) in [(first, second), (second, first)] {
        let m = Measurement::pair(s.measurement_point(a).unwrap(), s.measurement_point(b).unwrap());
        let label = m.overlay().unwrap().1;
        let [p, q] = label.clear_of.unwrap();
        assert!(label.text.starts_with("about ") && m.status().contains(&label.text), "{}", m.status());
        assert!((length(sub(p, q)) - expected).abs() < 0.005, "{expected} vs {}", m.status());
    }
}

#[test]
fn shell_counterbores_and_mirrored_holes_show_the_bounded_distances_angles_and_sizes() {
    let (mut s, root) = housing();
    let first = countersink(&mut s, root, -60., 20.);
    let sink = countersink(&mut s, first, -44., 20.);
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(sink).unwrap()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    s.accept_body(sink, Ok(mesh));
    let point = |p| Hit { body: sink, part: None, point: p };
    let edge = |p| hit(&s, sink, p, None);
    let face = |p, n| hit(&s, sink, p, Some(n));
    let bottom_right = edge([80., -20., 0.]);
    let bottom_front = edge([0., -20., 70.]);
    let top_front = edge([0., 20., 70.]);
    let top_right = edge([80., 20., 0.]);
    let floor = face([35., -16., 40.], [0., 1., 0.]);
    let underside = face([0., -20., 30.], [0., -1., 0.]);
    let right_wall = face([80., 0., 0.], [1., 0., 0.]);
    let inside_right = face([76., 0., 0.], [-1., 0., 0.]);
    let shaft = edge([49.5, -17.5, 0.]);
    let wide = edge([51.5, -16., 0.]);
    let seat = face([50.5, -17.5, 0.], [0., 1., 0.]);
    let conical = face([-42., -17., 20.], [-1., 1., 0.]);

    for (description, a, b, expected, detail) in [
        ("point/point", point([10., -20., 30.]), point([13., -20., 34.]), 5., "dX 3, dY 0, dZ 4"),
        ("point/edge", point([68., -20., 5.]), bottom_right, 12., ""),
        ("point/axis", point([40., -20., 10.]), shaft, 12.5, ""),
        ("point/face", point([10., -20., 30.]), floor, 4., ""),
        ("parallel edges", bottom_right, top_right, 40., ""),
        ("incident edges", bottom_right, bottom_front, 0., "Edge angle 90°"),
        ("skew edges", bottom_right, top_front, 40., "Edge angle 90°"),
        ("edge/axis", bottom_right, shaft, 32.5, ""),
        ("incident edge/face", bottom_right, right_wall, 0., ""),
        ("edge/trimmed face", bottom_right, inside_right, 4_f64.hypot(4.), "4 mm to its plane"),
        ("axis/parallel face", shaft, right_wall, 32.5, ""),
        ("axis/opening", shaft, floor, 4., "0 mm to its plane"),
        ("wall thickness", inside_right, right_wall, 4., "Face angle 180°. Faces parallel, 4 mm apart"),
        ("perpendicular faces", right_wall, underside, 0., "Face angle 90°"),
        ("counterbore depth", seat, floor, 1.5, "Face angle 0°. Faces parallel, 1.5 mm apart"),
        ("point/seat", point([50.5, -20., 0.]), seat, 2.5, ""),
    ] {
        for (first, second) in [(a, b), (b, a)] {
            let m =
                Measurement::pair(s.measurement_point(first).unwrap(), s.measurement_point(second).unwrap());
            let label = m.overlay().unwrap().1;
            let [p, q] = label.clear_of.unwrap();
            assert!((length(sub(p, q)) - expected).abs() < 1e-5, "{description}: {}", m.status());
            assert_eq!(label.text, format!("{} mm", show_number(expected)), "{description}");
            if first == a || description != "point/point" {
                assert!(m.status().contains(detail), "{description}: {}", m.status());
            }
        }
    }
    let other_cone = face([-58., -17., 20.], [-1., 1., 0.]);
    let pilot = edge([-26.5, -16., 18.]);
    for (other, expected) in [
        (underside, 2.),
        (point([-39., -16., 20.]), 2.),
        (edge([-80., -20., 0.]), 33_f64.hypot(4.)),
        (pilot, 16_f64.hypot(2.) - 3.),
        (other_cone, 16. - 2. * 3.),
    ] {
        check_faceted(&s, conical, other, expected);
    }
    for (pick, value) in [
        (bottom_front, "160 mm"),
        (shaft, "diameter 4 mm"),
        (wide, "diameter 8 mm"),
        (seat, "diameter 8 mm"),
        (edge([-26.5, -16., 18.]), "diameter 3 mm"),
        (edge([7., 4., 0.]), "diameter 14 mm"),
    ] {
        let mut m = Measurement::default();
        let status = m.pick(s.measurement_point(pick).unwrap());
        assert!(status.contains(value), "{status}");
    }
    let pick =
        |hit: Hit| PickedPart { body: sink, part: hit.part.unwrap(), point: hit.point, normal: [0.; 3] };
    s.pick_part(Some(pick(wide)), false);
    assert_eq!(
        s.picked_note().unwrap(),
        format!("Selected: 1 edge, {} mm in all", show_number(std::f64::consts::PI * 8.))
    );
    s.pick_part(Some(pick(seat)), true);
    assert!(s
        .picked_note()
        .unwrap()
        .contains(&format!("1 face, {} mm2 in all", show_number(std::f64::consts::PI * 12.))));
    s.pick_part(Some(pick(right_wall)), false);
    assert!(s.picked_note().unwrap().contains("5600 mm2 in all"));
}

#[test]
fn an_oblique_drill_on_the_housing_reports_its_elliptical_rim_as_a_curve() {
    let (mut s, stock) = housing();
    let stock = countersink(&mut s, stock, 0., -54.);
    let drill = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(drill, Shape::Cylinder { radius: 4., height: 30. });
    s.doc.set_position(drill, [0., -16., -40.]);
    s.doc.set_rotation(drill, [0., 0., 30.]);
    let root = s.doc.combine(CombineMode::Cut, &[stock, drill]).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(root).unwrap()).unwrap();
    assert!(mesh.exact);
    s.accept_body(root, Ok(mesh));
    let rim = hit(&s, root, [0., -16., -44.], None);
    let mesh = &s.bodies[&root].mesh;
    let Part::Edge(i) = rim.part.unwrap() else { unreachable!() };
    assert!(mesh.round_edge(i as usize).is_none() && mesh.straight_edge(i as usize).is_none());
    // Integrate the speed along the ellipse independently of the B-rep.
    let major = 4. / 30_f64.to_radians().cos();
    let perimeter = (0..4096)
        .map(|i| {
            let (sin, cos) = (std::f64::consts::TAU * i as f64 / 4096.).sin_cos();
            (major * sin).hypot(4. * cos)
        })
        .sum::<f64>()
        * std::f64::consts::TAU
        / 4096.;
    let mut one = Measurement::default();
    let status = one.pick(s.measurement_point(rim).unwrap());
    // The seam splits the rim into two equal topological edges.
    assert!(status.contains(&format!("{} mm", show_number(perimeter / 2.))), "{status}, {perimeter}");
    let point = Hit { body: root, part: None, point: [0., -16., -50.] };
    let edge = hit(&s, root, [0., -20., -70.], None);
    let inner_wall = hit(&s, root, [0., 0., -66.], Some([0., 0., 1.]));
    let second_rim = hit(&s, root, [4. * 30_f64.to_radians().tan(), -20., -44.], None);
    let drill_axis = hit(&s, root, [2. * 30_f64.to_radians().tan(), -18., -44.], Some([0., 0., 1.]));
    let cone = hit(&s, root, [0., -17., -52.], Some([0., 1., -1.]));
    for (other, expected) in [
        (point, 6.),
        (edge, 26_f64.hypot(4.)),
        (inner_wall, 22.),
        (second_rim, 4.),
        (drill_axis, 4.),
        (cone, 14. - 4. - 3.),
    ] {
        check_faceted(&s, rim, other, expected);
    }
}
