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
                    b: At([2., 10.]),
                },
            )
            .unwrap();
        let (a, b) = entity(&d, s, axis).ends().unwrap();
        let seed = circle(&mut d, s, [12., 5.], 1.);
        let p = entity(&d, s, seed).center().unwrap();
        d.sketch_constrain_many(s, &[Fix(a), Fix(p)]).unwrap();
        let copies = d.sketch_row(s, &[seed], 4, spacing, Line(axis)).unwrap();
        for x in [-2., 0., 2.] {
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
