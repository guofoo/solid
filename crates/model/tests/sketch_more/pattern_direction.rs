use super::*;

#[test]
fn five_ring_instances_keep_their_signed_angles_after_a_fourfold_seed_edit() {
    let (mut d, s) = part();
    let axis = guide(&mut d, s, [0., 0.], [1., 0.]);
    let pivot = entity(&d, s, axis).ends().unwrap().0;
    let seed = circle(&mut d, s, [10., 0.], 10.);
    let center = entity(&d, s, seed).center().unwrap();
    let dims = d
        .sketch_constrain_many(
            s,
            &[
                PointOn(center, axis),
                Distance(pivot, center, 10.),
                Radius(seed, 10.),
            ],
        )
        .unwrap();
    let copies = d.sketch_ring(s, &[seed], 5, pivot).unwrap();
    let check = |d: &Document, orbit: f64, radius: f64| {
        for (i, id) in std::iter::once(&seed).chain(&copies).enumerate() {
            let (sin, cos) = (2. * PI * i as f64 / 5.).sin_cos();
            let Curve::Circle {
                center,
                radius: actual,
            } = entity(d, s, *id)
            else {
                panic!()
            };
            point_near(xy(d, s, center), [orbit * cos, orbit * sin]);
            near(actual, radius);
        }
    };
    for (dim, value, orbit, radius) in [
        (dims[1], 40., 40., 10.),
        (dims[2], 40., 40., 40.),
        (dims[1], 10., 10., 40.),
    ] {
        d.sketch_set_dimension(s, dim, value).unwrap();
        check(&d, orbit, radius);
        check(&Document::from_json(&d.to_json()).unwrap(), orbit, radius);
        assert!(d.undo() && d.redo());
        check(&d, orbit, radius);
    }
}

#[test]
fn row_instances_keep_their_signed_spacing_when_the_picked_line_turns_through_vertical() {
    for spacing in [-8., 8.] {
        let (mut d, s) = part();
        let axis = d
            .sketch_add_curve(
                s,
                LooseCurve::Line {
                    a: At([0., 0.]),
                    b: At([20., 10.]),
                },
            )
            .unwrap();
        let (a, b) = entity(&d, s, axis).ends().unwrap();
        let seed = circle(&mut d, s, [12., 5.], 1.);
        let p = entity(&d, s, seed).center().unwrap();
        d.sketch_constrain_many(s, &[Fix(a), Fix(p)]).unwrap();
        let copies = d.sketch_row(s, &[seed], 4, spacing, Line(axis)).unwrap();
        for x in [-20., 0., 20.] {
            d.sketch_move_point(s, b, [x, 10.]).unwrap();
            point_near(xy(&d, s, b), [x, 10.]);
            let loaded = Document::from_json(&d.to_json()).unwrap();
            for doc in [&d, &loaded] {
                for (i, id) in copies.iter().enumerate() {
                    let k = (i + 1) as f64 * spacing / x.hypot(10.);
                    point_near(
                        xy(doc, s, entity(doc, s, *id).center().unwrap()),
                        [12. + k * x, 5. + k * 10.],
                    );
                }
            }
        }
    }
}

#[test]
fn a_row_follows_an_obtuse_turn_of_its_driving_angle_in_one_edit() {
    let (mut d, s) = part();
    let horizontal = guide(&mut d, s, [0., 0.], [10., 0.]);
    let dir = d
        .sketch_add_curve(
            s,
            LooseCurve::Line {
                a: At([0., 2.]),
                b: At([8., 8.]),
            },
        )
        .unwrap();
    let (a, b) = entity(&d, s, dir).ends().unwrap();
    let angle = 6.0_f64.atan2(8.).to_degrees();
    let labels = d
        .sketch_constrain_many(
            s,
            &[Fix(a), Length(dir, 10.), Angle(horizontal, dir, angle)],
        )
        .unwrap();
    let seed = circle(&mut d, s, [12., 5.], 2.);
    let p = entity(&d, s, seed).center().unwrap();
    d.sketch_constrain(s, Fix(p)).unwrap();
    let copy = d.sketch_row(s, &[seed], 2, 5., Line(dir)).unwrap()[0];
    d.sketch_set_dimension(s, labels[2], 180. - angle).unwrap();
    point_near(xy(&d, s, b), [-8., 8.]);
    point_near(xy(&d, s, entity(&d, s, copy).center().unwrap()), [8., 8.]);
}

#[test]
fn rows_directed_by_their_own_seed_side_keep_the_corner_angle_at_both_ends() {
    for spacing in [5., -5.] {
        let (mut d, s) = part();
        let side = line(&mut d, s, [0., 0.], [8., 6.]);
        let (a, b) = entity(&d, s, side).ends().unwrap();
        d.sketch_constrain(s, Fix(a)).unwrap();
        let copies = d.sketch_row(s, &[side], 2, spacing, Line(side)).unwrap();
        d.sketch_move_point(s, b, [-8., 6.]).unwrap();
        let (ca, cb) = entity(&d, s, copies[0]).ends().unwrap();
        point_near(xy(&d, s, ca), [-0.8 * spacing, 0.6 * spacing]);
        point_near(xy(&d, s, cb), [-8. - 0.8 * spacing, 6. + 0.6 * spacing]);
        roundtrip(&d);
    }
}

#[test]
fn an_older_row_keeps_its_saved_side_after_a_large_turn() {
    // v0.25 expressed the picked direction with Parallel and the guide's length.
    let old = include_str!("row-v21.solid");
    let mut d = Document::from_json(old).unwrap();
    let delta = 8. / 5_f64.sqrt();
    point_near(xy(&d, 1, 4), [12. - 2. * delta, 5. - delta]);
    d.sketch_move_point(1, 2, [-20., 10.]).unwrap();
    for i in 1..=3 {
        let gap = f64::from(i) * delta;
        point_near(xy(&d, 1, 3 + i), [12. + 2. * gap, 5. - gap]);
    }
    roundtrip(&d);

    let ordinary = Document::from_json(&old.replace(",\"guide\":true", "")).unwrap();
    assert!(ordinary
        .sketch_geometry(1)
        .unwrap()
        .constraints
        .contains(&(3, Parallel(1, 3))));
}
