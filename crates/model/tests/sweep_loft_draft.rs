#[path = "support/temp_place.rs"]
mod temp_place;
use solid_engine::{plane_axes, Constraint, Engine, Mesh, MeshEngine, Outline, Plane, Segment, P2};
use solid_model::{Axis, CombineMode, Document, DrawRelation, ItemId, Kind, PatternKind, Plane3, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Instant};

fn rect(w: f64, h: f64) -> Outline {
    Outline::Rect {
        center: [0.; 2],
        size: [w, h],
    }
}
fn circle(r: f64) -> Outline {
    Outline::Circle {
        center: [0.; 2],
        radius: r,
    }
}
fn line(to: P2) -> Segment {
    Segment::Line { to }
}
fn section(d: &mut Document, plane: Plane, at: [f64; 3], r: [f64; 3], outline: Outline) -> ItemId {
    let id = d.add_sketch_placed(plane, at, r).unwrap();
    d.try_sketch_add(id, outline).unwrap();
    id
}
fn mesh(d: &Document, id: ItemId) -> Arc<Mesh> {
    MeshEngine::new().build(&d.solid_of(id).unwrap()).unwrap()
}
fn build_error(d: &Document, id: ItemId) -> String {
    MeshEngine::new().build(&d.solid_of(id).unwrap()).unwrap_err().message
}
fn near(actual: f64, expected: f64, tol: f64) {
    assert!((actual - expected).abs() <= tol, "{actual} vs {expected} ± {tol}");
}
fn bounds(m: &Mesh, min: [f64; 3], max: [f64; 3], tol: f64) {
    for i in 0..3 {
        near(m.min[i] as f64, min[i], tol);
        near(m.max[i] as f64, max[i], tol);
    }
}
fn step<T>(d: &mut Document, edit: impl FnOnce(&mut Document) -> T) -> T {
    let before = d.items().to_vec();
    let result = edit(d);
    let after = d.items().to_vec();
    assert!(d.undo());
    assert_eq!(d.items(), before);
    assert!(d.redo());
    assert_eq!(d.items(), after);
    result
}
fn roundtrip(d: &Document) {
    let saved = d.to_json();
    let opened = Document::from_json(&saved).unwrap();
    assert_eq!(opened.items(), d.items());
    assert_eq!(opened.to_json(), saved);
}
fn pipe(d: &mut Document, segments: &[Segment]) -> (ItemId, ItemId, ItemId) {
    let p = section(d, Plane::Yz, [0.; 3], [0.; 3], circle(2.));
    let path = d.add_sketch(Plane::Xy);
    d.sketch_add_path(path, [0.; 2], segments, &[]).unwrap();
    let body = step(d, |d| d.sweep(p, path).unwrap());
    (p, path, body)
}
#[test]
fn a_positive_draft_narrows_from_the_start_even_for_negative_heights_and_both_sides() {
    for outline in [rect(20., 12.), circle(10.)] {
        for h in [10_f64, -10.] {
            for both in [false, true] {
                let mut d = Document::new();
                let s = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], outline.clone());
                let e = d.extrude(s, h).unwrap();
                d.set_extrude(e, h, both);
                step(&mut d, |d| d.set_extrude_draft(e, 5.).unwrap());
                let inset = h.abs() * 5_f64.to_radians().tan();
                let expected = match outline {
                    Outline::Circle { radius: r, .. } => PI * h.abs() * (r * r - r * inset + inset * inset / 3.),
                    _ => h.abs() * (240. - 32. * inset + 4. * inset * inset / 3.),
                };
                assert_eq!(d.volume_of(e), None);
                let m = mesh(&d, e);
                near(m.volume, expected, expected * 0.003);
                let end = if both { h / 2. } else { h };
                let top = m
                    .positions
                    .iter()
                    .filter(|p| (p[2] as f64 - end).abs() < 1e-5)
                    .map(|p| p[0] as f64)
                    .fold(f64::NEG_INFINITY, f64::max);
                near(top, 10. - inset, 0.003);
                roundtrip(&d);
            }
        }
    }
}
#[test]
fn a_draft_that_closes_a_wall_reverses_an_edge_or_merges_outlines_is_refused() {
    for outlines in [
        vec![rect(4., 4.)],
        vec![rect(20., 20.), circle(7.)],
        vec![Outline::Path {
            start: [0., 0.],
            segments: [
                [15., 0.],
                [15., 4.],
                [30., 4.],
                [30., -2.],
                [45., -2.],
                [45., 12.],
                [30., 12.],
                [30., 8.],
                [15., 8.],
                [15., 14.],
                [0., 14.],
            ]
            .map(line)
            .to_vec(),
        }],
    ] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        for o in outlines {
            d.try_sketch_add(s, o).unwrap();
        }
        let e = d.extrude(s, 10.).unwrap();
        d.set_extrude_draft(e, 30.).unwrap();
        assert!(build_error(&d, e).contains("draft"));
        for bad in [80., -80., f64::NAN] {
            assert!(d.set_extrude_draft(e, bad).is_err());
        }
        assert!(d.set_extrude_draft(s, 5.).is_err());
    }
}
#[test]
fn a_path_shares_its_joints_and_fills_only_when_closed() {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    let edges = step(&mut d, |d| {
        d.sketch_add_path(
            s,
            [0., 0.],
            &[
                line([20., 0.]),
                Segment::Arc {
                    through: [25., 5.],
                    to: [20., 10.],
                },
            ],
            &[DrawRelation::Horizontal(0)],
        )
        .unwrap()
    });
    assert_eq!(d.sketch_paths(s), [edges.clone()]);
    assert!(d.extrude(s, 10.).is_none());
    let g = d.sketch_geometry(s).unwrap();
    let (start, joint) = g.curves[0].1.ends().unwrap();
    assert_eq!(g.curves[1].1.ends().unwrap().0, joint);
    // Add the third edge in reverse using two existing endpoints.
    let end = g.curves[1].1.ends().unwrap().1;
    let closing = d
        .sketch_add_path(
            s,
            [0., 0.],
            &[line([20., 10.])],
            &[DrawRelation::Shared(0, start), DrawRelation::Shared(1, end)],
        )
        .unwrap();
    assert_eq!(d.rail(s).unwrap().segments.len(), 3);
    assert_eq!(closing.len(), 1);
    assert_eq!(d.profile_of(s).unwrap().outlines.len(), 1);
    roundtrip(&d);
    let rev = d.revision();
    assert!(d.sketch_add_path(s, [0.; 2], &[], &[]).is_err());
    assert!(d.sketch_add_path(s, [0.; 2], &[line([0.; 2])], &[]).is_err());
    assert!(d
        .sketch_add_path(s, [0.; 2], &[line([1., 1.])], &[DrawRelation::Horizontal(2)])
        .is_err());
    assert_eq!(d.revision(), rev);
    d.sketch_add_path(s, [20., 0.], &[line([25., -5.])], &[DrawRelation::Shared(0, joint)])
        .unwrap();
    assert!(d.sketch_paths(s).is_empty());
    let profile = section(&mut d, Plane::Yz, [0.; 3], [0.; 3], circle(1.));
    assert!(d.sweep(profile, s).unwrap_err().contains("branch"));
}
#[test]
fn straight_mitered_and_quarter_circle_sweeps_have_area_times_length() {
    let mid = 20. / 2_f64.sqrt();
    for (segments, len) in [
        (vec![line([30., 0.])], 30.),
        (vec![line([30., 0.]), line([30., 12.])], 42.),
        (
            vec![Segment::Arc {
                through: [mid, 20. - mid],
                to: [20., 20.],
            }],
            10. * PI,
        ),
    ] {
        let mut d = Document::new();
        let (p, path, b) = pipe(&mut d, &segments);
        near(mesh(&d, b).volume, 4. * PI * len, 0.004 * 4. * PI * len);
        assert_eq!(d.item(b).unwrap().name, "Sweep 1");
        assert_eq!(d.volume_of(b), None);
        assert!(!d.set_suppressed(b, true));
        assert!(matches!(d.item(b).unwrap().kind,Kind::Sweep{profile,path:q} if profile==p && q==path));
        roundtrip(&d);
    }
}
#[test]
fn a_closed_path_joins_its_last_leg_to_its_first() {
    let mut d = Document::new();
    let (_, _, b) = pipe(&mut d, &[[20., 0.], [20., 20.], [0., 20.], [0., 0.]].map(line));
    near(mesh(&d, b).volume, 80. * 4. * PI, 4.);
}
#[test]
fn sweep_refuses_invalid_inputs_crossings_and_corners_that_fold_the_profile() {
    let mut d = Document::new();
    let s = section(&mut d, Plane::Yz, [0.; 3], [0.; 3], circle(2.));
    let p = d.add_sketch(Plane::Xy);
    let shape = d.add(ShapeKind::Sphere);
    for (a, b) in [(s, s), (shape, p), (s, shape), (s, p), (p, s)] {
        assert!(d.sweep(a, b).is_err());
    }
    d.sketch_add_path(p, [0.; 2], &[line([5., 0.])], &[]).unwrap();
    d.sketch_add_path(p, [15., 0.], &[line([25., 0.])], &[]).unwrap();
    assert_eq!(d.sketch_paths(p).len(), 2);
    assert!(d.sweep(s, p).is_err());
    for (segments, word) in [
        (vec![line([20., 20.]), line([0., 20.]), line([20., 0.])], "cross"),
        (vec![line([10., 0.]), line([0., 0.1])], "corner"),
    ] {
        let mut d = Document::new();
        let (p, q, b) = pipe(&mut d, &segments[..1]);
        let g = d.sketch_geometry(q).unwrap();
        let tip = g.curves[0].1.ends().unwrap().1;
        let start = g.points.iter().find(|(id, _)| *id == tip).unwrap().1;
        d.sketch_add_path(q, start, &segments[1..], &[DrawRelation::Shared(0, tip)])
            .unwrap();
        assert!(build_error(&d, b).contains(word));
        assert!(d.sweep(p, q).is_err());

        let mut d = Document::new();
        let p = section(&mut d, Plane::Yz, [0.; 3], [0.; 3], circle(2.));
        let path = d.add_sketch(Plane::Xy);
        d.sketch_add_path(path, [0.; 2], &segments, &[]).unwrap();
        let rev = d.revision();
        assert!(d.sweep(p, path).unwrap_err().contains(word));
        assert_eq!(d.revision(), rev);
    }
}
#[test]
fn the_sweep_obeys_the_placed_path_and_the_lateral_offset_drawn_on_the_profile() {
    for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
        let mut d = Document::new();
        let (u, v, n) = plane_axes(plane);
        let at = [18., 7., -9.];
        let p = section(
            &mut d,
            plane,
            at,
            [0.; 3],
            Outline::Rect {
                center: [3., 1.],
                size: [4., 2.],
            },
        );
        let (path_plane, end) = match plane {
            Plane::Xy => (Plane::Yz, [-10., 0.]),
            Plane::Xz => (Plane::Xy, [0., 10.]),
            Plane::Yz => (Plane::Xy, [10., 0.]),
        };
        let start = std::array::from_fn(|i| at[i] + n[i] * 7.);
        let q = d.add_sketch_placed(path_plane, start, [0.; 3]).unwrap();
        d.sketch_add_path(q, [0.; 2], &[line(end)], &[]).unwrap();
        let b = d.sweep(p, q).unwrap();
        let lo = std::array::from_fn(|i| start[i] + u[i].min(u[i] * 5.) + (v[i] * 2.).min(0.) + (n[i] * 10.).min(0.));
        let hi = std::array::from_fn(|i| start[i] + u[i].max(u[i] * 5.) + (v[i] * 2.).max(0.) + (n[i] * 10.).max(0.));
        bounds(&mesh(&d, b), lo, hi, 0.0001);
    }
    let mut d = Document::new();
    let p = section(&mut d, Plane::Xy, [10., 20., 30.], [0.; 3], rect(6., 4.));
    let q = d.add_sketch_placed(Plane::Xy, [10., 20., 30.], [0., 0., 90.]).unwrap();
    d.sketch_add_path(q, [0.; 2], &[line([12., 0.])], &[]).unwrap();
    let b = d.sweep(p, q).unwrap();
    bounds(&mesh(&d, b), [7., 20., 28.], [13., 32., 32.], 0.0001);
}
#[test]
fn a_driving_length_rebuilds_the_sweep_and_the_sweep_can_cut_a_box_and_take_a_fillet() {
    let mut d = Document::new();
    let (_, path, b) = pipe(&mut d, &[line([20., 0.])]);
    let edge = d.sketch_paths(path)[0][0];
    let dim = d.sketch_constrain(path, Constraint::Length(edge, 20.)).unwrap();
    d.sketch_set_dimension(path, dim, 30.).unwrap();
    near(mesh(&d, b).volume, 120. * PI, 1.);
    let copy = d.duplicate(&[b])[0];
    assert_ne!(d.inputs_of(copy)[0].id, d.inputs_of(b)[0].id);
    let f = d.fillet(copy, 0.3, vec![]).unwrap();
    let rounded = mesh(&d, f);
    assert!(rounded.volume > 0. && rounded.volume < mesh(&d, copy).volume);
    let block = d.add(ShapeKind::Box);
    d.set_shape(
        block,
        Shape::Box {
            width: 8.,
            height: 10.,
            depth: 10.,
        },
    );
    d.set_position(block, [10., 0., 0.]);
    let cut = d.combine(CombineMode::Cut, &[block, b]).unwrap();
    near(mesh(&d, cut).volume, 800. - 32. * PI, 0.5);
    step(&mut d, |d| d.remove(&[cut]));
    assert!(d.item(path).is_none());
}
#[test]
fn a_loft_follows_ordered_placed_sections_on_every_base_plane_in_either_direction() {
    for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
        for sign in [-1., 1.] {
            let mut d = Document::new();
            let (_, _, n) = plane_axes(plane);
            let at = [8., -5., 7.];
            let end = std::array::from_fn(|i| at[i] + n[i] * 40. * sign);
            let a = section(&mut d, plane, at, [0.; 3], rect(20., 20.));
            let b = section(&mut d, plane, end, [0.; 3], rect(10., 10.));
            let l = step(&mut d, |d| d.loft(&[a, b]).unwrap());
            let m = mesh(&d, l);
            near(m.volume, 40. * 700. / 3., 20.);
            bounds(
                &m,
                std::array::from_fn(|i| at[i].min(end[i]) - 10. * (1. - n[i].abs())),
                std::array::from_fn(|i| at[i].max(end[i]) + 10. * (1. - n[i].abs())),
                0.001,
            );
            assert_eq!(d.item(l).unwrap().name, "Loft 1");
            assert_eq!(d.volume_of(l), None);
            assert!(!d.set_suppressed(l, true));
            roundtrip(&d);
        }
    }
    let mut d = Document::new();
    let a = section(&mut d, Plane::Xy, [4., 5., 6.], [0., 90., 0.], rect(20., 8.));
    let b = section(&mut d, Plane::Yz, [24., 8., 9.], [0.; 3], rect(20., 8.));
    let l = d.loft(&[a, b]).unwrap();
    bounds(&mesh(&d, l), [4., 1., -4.], [24., 12., 19.], 0.001);
}
#[test]
fn three_sections_follow_a_radius_edit_and_can_be_patterned_and_mirrored() {
    let mut d = Document::new();
    let a = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], rect(20., 20.));
    let b = section(&mut d, Plane::Xy, [0., 0., 20.], [0.; 3], circle(6.));
    let c = section(&mut d, Plane::Xy, [0., 0., 40.], [0.; 3], circle(4.));
    let curve = d.sketch_geometry(b).unwrap().curves[0].0;
    let dim = d.sketch_constrain(b, Constraint::Radius(curve, 6.)).unwrap();
    let l = d.loft(&[a, b, c]).unwrap();
    let old = mesh(&d, l).volume;
    assert!(d.remove(&[b]).is_empty());
    d.sketch_set_dimension(b, dim, 8.).unwrap();
    assert!(mesh(&d, l).volume > old);
    let pat = d
        .pattern(
            l,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 40.,
                count: 2,
            },
        )
        .unwrap();
    let m = d.mirror(pat, Plane3::Yz, 80., false).unwrap();
    near(mesh(&d, m).volume, 2. * mesh(&d, l).volume, 0.1);
    let copy = d.duplicate(&[m])[0];
    step(&mut d, |d| d.remove(&[m]));
    assert!(d.item(a).is_none());
    assert!(mesh(&d, copy).volume > 0.);
}
#[test]
fn loft_refuses_missing_repeated_occupied_nonparallel_coincident_or_out_of_order_sections() {
    let mut d = Document::new();
    let a = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], rect(20., 20.));
    let b = section(&mut d, Plane::Xy, [0., 0., 10.], [0.; 3], circle(4.));
    let c = section(&mut d, Plane::Xy, [0., 0., 5.], [0.; 3], circle(6.));
    let side = section(&mut d, Plane::Yz, [0., 0., 10.], [0.; 3], circle(4.));
    let empty = d.add_sketch(Plane::Xy);
    let two = section(&mut d, Plane::Xy, [0., 0., 10.], [0.; 3], circle(6.));
    d.sketch_add(two, circle(4.)).unwrap();
    let coplanar = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], circle(4.));
    let block = d.add(ShapeKind::Box);
    for ids in [
        vec![],
        vec![a],
        vec![a, a],
        vec![a, 999],
        vec![a, block],
        vec![a, empty],
        vec![a, two],
        vec![a, b, c],
        vec![a, side],
        vec![a, coplanar],
    ] {
        let rev = d.revision();
        assert!(d.loft(&ids).is_err(), "{ids:?}");
        assert_eq!(d.revision(), rev);
    }
    d.loft(&[a, b]).unwrap();
    assert!(d.loft(&[a, c]).is_err());
}
#[test]
fn opening_checks_every_input_and_old_versions_keep_zero_draft() {
    let common = r#""position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true"#;
    let primitive =
        format!(r#"{{"id":1,"name":"Box","shape":{{"type":"box","width":4,"height":4,"depth":4}},{common}}}"#);
    for version in 1..=8 {
        let text = format!(r#"{{"format":"solid-document","version":{version},"units":"mm","items":[{primitive}]}}"#);
        let d = Document::from_json(&text).unwrap();
        assert_eq!(d.volume_of(1), Some(64.));
        assert!(!d.is_modified());
    }
    let mut d = Document::new();
    let p = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], rect(8., 8.));
    let e = d.extrude(p, 10.).unwrap();
    let legacy = d
        .to_json()
        .replace(r#""version": 10"#, r#""version": 8"#)
        .replace(r#", "draft": 0.0"#, "");
    assert_eq!(Document::from_json(&legacy).unwrap().items(), d.items());
    assert_eq!(d.volume_of(e), Some(640.));
    for tag in ["sweep", "loft"] {
        let mut d = Document::new();
        let a = d.add_sketch(Plane::Xy);
        let b = d.add_sketch(Plane::Xy);
        let block = d.add(ShapeKind::Box);
        for (input, word) in [(999, "does not exist"), (block, "not a sketch"), (a, "more than once")] {
            let payload = if tag == "sweep" {
                format!(r#""sweep":{{"profile":{a},"path":{input}}}"#)
            } else {
                format!(r#""loft":{{"sections":[{a},{input}]}}"#)
            };
            let json = d.to_json().replace(
                "\n  ]",
                &format!(",\n{{\"id\":8,\"name\":\"F\",{payload},{common}}}\n  ]"),
            );
            assert!(Document::from_json(&json).err().unwrap().contains(word));
        }
        let entry = |id, input| {
            let payload = if tag == "sweep" {
                format!(r#""sweep":{{"profile":{a},"path":{input}}}"#)
            } else {
                format!(r#""loft":{{"sections":[{a},{input}]}}"#)
            };
            format!(r#",{{"id":{id},"name":"F",{payload},{common}}}"#)
        };
        let json = d
            .to_json()
            .replace("\n  ]", &format!("{}{}\n  ]", entry(8, b), entry(9, b)));
        assert!(Document::from_json(&json)
            .err()
            .unwrap()
            .contains("more than one feature"));
    }
}
#[test]
fn the_three_demo_bodies_build_and_the_funnel_volume_lies_between_geometric_bounds() {
    let mut d = Document::new();
    let mid = 10. / 2_f64.sqrt();
    let (_, _, handle) = pipe(
        &mut d,
        &[
            line([20., 0.]),
            Segment::Arc {
                through: [20. + mid, 10. - mid],
                to: [30., 10.],
            },
            line([30., 30.]),
        ],
    );
    let a = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], rect(20., 20.));
    let b = section(&mut d, Plane::Xy, [0., 0., 40.], [0.; 3], circle(4.));
    let funnel = d.loft(&[a, b]).unwrap();
    let s = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], circle(10.));
    let boss = d.extrude(s, 20.).unwrap();
    d.set_extrude_draft(boss, 5.).unwrap();
    for (name, id) in [("handle", handle), ("funnel", funnel), ("boss", boss)] {
        let mut samples = Vec::new();
        let mut build = || {
            let start = Instant::now();
            let m = mesh(&d, id);
            samples.push(start.elapsed());
            m
        };
        let m = build();
        for _ in 1..7 {
            build();
        }
        samples.sort_unstable();
        println!(
            "{name} median {:?}, {} triangles, {:.3} mm³",
            samples[3],
            m.indices.len() / 3,
            m.volume
        );
        assert!(m.volume > 0.);
        if id == funnel {
            // At fraction t of the height, a side point is a blend of a point on the
            // square rim (distance >= 10) and one in the top disk (distance <= 4).
            // Thus the lower half encloses a circular frustum of radii 10 and 3.
            // Every triangle lies in the enclosing 20 x 20 x 40 box.
            let lower = PI * 20. * (100. + 30. + 9.) / 3.;
            assert!((lower..40. * 400.).contains(&m.volume));
        }
    }
}
#[test]
fn exhausted_item_ids_refuse_new_features_and_every_sketch_link_counts_toward_the_depth_limit() {
    let mut d = Document::new();
    let a = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], circle(3.));
    let b = section(&mut d, Plane::Xy, [0., 0., 10.], [0.; 3], circle(2.));
    let p = d.add_sketch(Plane::Xy);
    d.sketch_add_path(p, [0.; 2], &[line([10., 0.])], &[]).unwrap();
    let mut full = Document::from_json(
        &d.to_json()
            .replace(r#""next_id": 4"#, r#""next_id": 9223372036854775806"#),
    )
    .unwrap();
    assert!(full.sweep(a, p).is_err());
    assert!(full.loft(&[a, b]).is_err());
    assert!(full.extrude(a, 5.).is_none());
    let mut empty = Document::new();
    let sketch = empty.add_sketch(Plane::Xy);
    for next in ["[4294967295, 1, 1]", "[1, 4294967295, 1]", "[1, 1, 4294967296]"] {
        let file = empty
            .to_json()
            .replace(r#""next_ids": [1, 1, 1]"#, &format!(r#""next_ids": {next}"#));
        let mut limit = Document::from_json(&file).unwrap();
        assert!(limit
            .sketch_add_path(
                sketch,
                [0.; 2],
                &[line([10., 0.]), line([10., 5.])],
                &[DrawRelation::Horizontal(0)]
            )
            .unwrap_err()
            .contains("ids"));
        assert_eq!(limit.to_json(), file);
        assert!(!limit.can_undo());
    }
    for loft in [true, false] {
        let mut doc = Document::from_json(&d.to_json()).unwrap();
        let root = if loft {
            doc.loft(&[a, b]).unwrap()
        } else {
            doc.sweep(a, p).unwrap()
        };
        let mut text = doc.to_json();
        let pos = text.rfind("\n  ]").unwrap();
        let end = text.split_off(pos);
        let mut source = root;
        for _ in 0..2047 {
            text.push_str(&format!(r#",{{"id":{},"name":"F","shell":{{"source":{source},"thickness":1,"open":null}},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#,source+1));
            source += 1;
        }
        let mut limit = Document::from_json(&(text.clone() + &end)).unwrap();
        assert!(limit.fillet(source, 1., vec![]).is_none());
        let extra = limit.add_sketch(Plane::Xy);
        limit.sketch_add(extra, circle(2.)).unwrap();
        let tool = limit.extrude(extra, 10.).unwrap();
        assert!(limit.combine(CombineMode::Union, &[source, tool]).is_none());
        let copies = limit.duplicate(&[source]);
        assert_eq!(copies.len(), 1);
        assert!(Document::from_json(&limit.to_json()).is_ok());
        text.push_str(&format!(r#",{{"id":{},"name":"F","shell":{{"source":{source},"thickness":1,"open":null}},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#,source+1));
        assert!(Document::from_json(&(text + &end)).err().unwrap().contains("2048"));
    }
}
#[test]
fn describing_the_same_square_with_the_opposite_normal_keeps_the_loft_straight() {
    let mut d = Document::new();
    let a = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], rect(20., 20.));
    let b = section(&mut d, Plane::Xy, [0., 0., 40.], [0., 180., 0.], rect(20., 20.));
    let l = d.loft(&[a, b]).unwrap();
    near(mesh(&d, l).volume, 16000., 1.);
}

#[test]
fn both_caps_of_an_arc_are_square_to_the_drawn_endpoint_tangents() {
    let mut d = Document::new();
    let mid = 20. / 2_f64.sqrt();
    let (_, _, id) = pipe(
        &mut d,
        &[Segment::Arc {
            through: [mid, 20. - mid],
            to: [20., 20.],
        }],
    );
    bounds(&mesh(&d, id), [0., -2., -2.], [22., 20., 2.], 0.001);
}

#[test]
fn legacy_sweep_and_loft_files_require_the_sections_their_writer_guaranteed() {
    let mut d = Document::new();
    let p = section(&mut d, Plane::Yz, [0.; 3], [0.; 3], circle(2.));
    let empty = d.add_sketch(Plane::Xy);
    let q = d.add_sketch(Plane::Xy);
    d.sketch_add_path(q, [0.; 2], &[line([10., 0.])], &[]).unwrap();
    d.sweep(p, q).unwrap();
    // Version 10 wrote its loose rail without a drawing flag and refused edits that opened its profile.
    let file = d.to_json().replace(r#""version": 17"#, r#""version": 10"#).replace(r#", "drawing": true"#, "");
    for (field, id, reason) in [("profile", p, "closed outline"), ("path", q, "connected path")] {
        let bad = file.replace(&format!(r#""{field}": {id}"#), &format!(r#""{field}": {empty}"#));
        assert!(Document::from_json(&bad).err().unwrap().contains(reason));
    }
    let mut d = Document::new();
    let p = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], rect(5., 5.));
    let q = section(&mut d, Plane::Xy, [0., 0., 5.], [0.; 3], circle(2.));
    let empty = d.add_sketch(Plane::Xy);
    d.loft(&[p, q]).unwrap();
    let bad = d.to_json().replace(
        &format!(r#""sections": [{p}, {q}]"#),
        &format!(r#""sections": [{p}, {empty}]"#),
    );
    assert!(Document::from_json(&bad).err().unwrap().contains("one closed outline"));
}

#[test]
fn every_section_input_counts_inside_nested_patterns_and_mirrors() {
    for loft in [false, true] {
        let mut doc = Document::new();
        let root = if loft {
            let a = section(&mut doc, Plane::Xy, [0.; 3], [0.; 3], circle(2.));
            let b = section(&mut doc, Plane::Xy, [0., 0., 8.], [0.; 3], circle(1.));
            doc.loft(&[a, b]).unwrap()
        } else {
            pipe(&mut doc, &[line([10., 0.])]).2
        };
        let linear = |count| PatternKind::Linear { axis: Axis::X, count, spacing: 10. };
        let inner = doc.pattern(root, linear(128)).unwrap();
        let outer = doc.pattern(inner, linear(8)).unwrap();
        let mirror = doc.mirror(outer, Plane3::Yz, 0., true).unwrap();
        // 2 sketch leaves × 128 × 8 × 2 = 4,096.
        let file = doc.to_json();
        let revision = doc.revision();
        assert!(doc.check_copy_count(mirror, 2, true).unwrap_err().contains("4096"));
        assert!(doc.mirror(mirror, Plane3::Xy, 0., true).is_none());
        assert!(!doc.set_pattern(inner, linear(129)));
        assert_eq!(doc.revision(), revision);
        assert_eq!(Document::from_json(&file).unwrap().items(), doc.items());
        let excessive = file.replace(r#""count":128"#, r#""count":129"#)
            .replace(r#""count": 128"#, r#""count": 129"#);
        assert!(Document::from_json(&excessive).err().unwrap().contains("4096"));
    }
}

#[test]
fn path_entry_checks_new_coordinates_and_keeps_crossing_rails_editable() {
    let mut d = Document::new();
    let path = d.add_sketch(Plane::Xy);
    let rev = d.revision();
    for (start, segment) in [
        ([1e9, 0.], line([1., 0.])),
        ([0.; 2], line([1e9, 0.])),
        ([0.; 2], Segment::Arc { through: [0., 1e9], to: [2., 0.] }),
    ] {
        assert!(d.sketch_add_path(path, start, &[segment], &[]).unwrap_err().contains("coordinates"));
        assert_eq!(d.revision(), rev);
    }
    let edges = d.sketch_add_path(path, [0.; 2], &[[8., 8.], [0., 8.], [8., 0.]].map(line), &[]).unwrap();
    assert_eq!(d.sketch_paths(path), [edges]);
    roundtrip(&d);
    let profile = section(&mut d, Plane::Yz, [0.; 3], [0.; 3], circle(1.));
    assert!(d.sweep(profile, path).unwrap_err().contains("cross"));
}

#[test]
fn a_2000_link_mixed_history_opens_builds_on_the_worker_and_saves() {
    use solid_engine::{Job, Worker};
    let mut doc = Document::new();
    let (_, _, sweep) = pipe(&mut doc, &[line([10., 0.])]);
    let a = section(&mut doc, Plane::Xy, [30., 0., 0.], [0.; 3], rect(4., 4.));
    let b = section(&mut doc, Plane::Xy, [30., 0., 8.], [0.; 3], rect(2., 2.));
    let loft = doc.loft(&[a, b]).unwrap();
    let c = section(&mut doc, Plane::Xy, [60., 0., 0.], [0.; 3], rect(6., 6.));
    let tapered = doc.extrude(c, 4.).unwrap();
    doc.set_extrude_draft(tapered, 5.).unwrap();
    let union = doc.combine(CombineMode::Union, &[sweep, loft, tapered]).unwrap();
    let expected = mesh(&doc, union);
    let mut file = doc.to_json();
    let end = file.split_off(file.rfind("\n  ]").unwrap());
    let mut root = union;
    // Union -> feature -> sketch accounts for the other two links.
    for _ in 0..1998 {
        file.push_str(&format!(r#",{{"id":{},"name":"Shell","shell":{{"source":{root},"thickness":1,"open":null}},"suppressed":true,"position":[0.001,0,0],"rotation":[0,0,0],"color":[0,0,0],"visible":true}}"#,root+1));
        root += 1;
    }
    let place = crate::temp_place::TempPlace::new("mixed-history"); let path = place.join("mixed-history.solid");
    std::fs::write(&path, file + &end).unwrap();
    let mut opened = Document::open(&path).unwrap();
    let (done, wait) = std::sync::mpsc::channel();
    let worker = Worker::new(Box::new(MeshEngine::new()), Box::new(move || done.send(()).unwrap())).unwrap();
    worker.submit(Job { revision: opened.revision(), bodies: vec![(root, opened.solid_of(root).unwrap())] });
    wait.recv_timeout(crate::GATE_WAIT).unwrap();
    let built = worker.poll().unwrap().bodies.pop().unwrap().1.unwrap();
    near(built.volume, expected.volume, 1e-5);
    near(built.max[0] as f64, expected.max[0] as f64 + 1.997, 0.0001);
    opened.save(&path).unwrap();
    assert_eq!(Document::open(&path).unwrap().items(), opened.items());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn committing_a_worker_section_checks_its_revision_and_file_invariants() {
    let mut d = Document::new();
    let a = section(&mut d, Plane::Xy, [0.; 3], [0.; 3], circle(2.));
    let before = d.revision();
    let b = section(&mut d, Plane::Xy, [0., 0., 5.], [0.; 3], circle(1.));
    let revision = d.revision();
    let loft = Kind::Loft { sections: vec![a, b] };
    assert!(d.commit_built_section(before, &loft).is_err());
    for kind in [Kind::Loft { sections: vec![a] }, Kind::Loft { sections: vec![a, a] },
        Kind::Sweep { profile: a, path: b }, Kind::Sweep { profile: a, path: b + 1 }] {
        assert!(d.commit_built_section(revision, &kind).is_err());
    }
    assert_eq!(d.revision(), revision);
    let body = d.commit_built_section(revision, &loft).unwrap();
    assert_eq!(d.item(body).unwrap().kind, loft);
    assert!(d.commit_built_section(d.revision(), &loft).is_err());
    roundtrip(&d);
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
