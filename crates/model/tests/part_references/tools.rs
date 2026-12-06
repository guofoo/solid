//! Sketch edits keep source-owned curves, their endpoint correspondence, and local datums valid.
use super::*;
use solid_engine::{Curve, ProjectedEdge, Segment, P2};
use solid_model::{DrawRelation, Kind, SketchDatum, SketchRowDirection};

fn line_edge(edges: &[ProjectedEdge], axis: usize, at: f64) -> &ProjectedEdge {
    edges.iter().find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line {a,b}) if a[axis] == at && b[axis] == at)).unwrap()
}

fn sketch(d: &Document, id: u64) -> &solid_model::Sketch {
    let Kind::Sketch(s) = &d.item(id).unwrap().kind else {
        panic!()
    };
    s
}

fn line(d: &mut Document, s: u64, a: P2, b: P2) -> u32 {
    d.sketch_add_path(s, a, &[Segment::Line { to: b }], &[])
        .unwrap()[0]
}

fn curve(d: &Document, s: u64, id: u32) -> Curve {
    sketch(d, s).curves.iter().find(|r| r.0 == id).unwrap().1
}

fn reopen(d: &mut Document) -> Document {
    let place = crate::temp_place::TempPlace::new("sketch-edit");
    let file = place.join(format!(
        "sketch-edit-{}.solid",
        std::thread::current()
            .name()
            .unwrap_or("test")
            .replace(':', "_")
    ));
    d.save(&file).unwrap();
    let opened = Document::open(&file);
    std::fs::remove_file(file).unwrap();
    opened.unwrap()
}

#[test]
fn trim_to_converted_edge_leaves_it_whole_and_follows_its_interior_after_resize() {
    let (mut d, stock, sk, mut engine, edges) = attached_box();
    let source = d
        .convert_edges(sk, std::slice::from_ref(line_edge(&edges, 1, 30.)), false)
        .unwrap()[0];
    let original = curve(&d, sk, source);
    let cut = line(&mut d, sk, [-24., 15.], [-24., 45.]);
    d.trim_checked(sk, cut, [-24., 40.]).unwrap();
    let mut d = reopen(&mut d);
    assert_eq!(curve(&d, sk, source), original);
    assert_eq!(sketch(&d, sk).curves.len(), 2);
    let (_, end) = curve(&d, sk, cut).ends().unwrap();
    for depth in [60., 72.] {
        d.set_shape(
            stock,
            Shape::Box {
                width: 80.,
                height: 10.,
                depth,
            },
        );
        let evaluated = engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();
        let pose = evaluated.sketch_geometry.as_ref().unwrap();
        let p = pose.points.iter().find(|r| r.0 == end).unwrap().1;
        assert!(
            (p[0] + 24.).abs() < 1e-6 && (p[1] - depth / 2.).abs() < 1e-6,
            "{p:?}"
        );
    }
}

#[test]
fn trim_at_converted_corner_keeps_the_source_point_even_if_drawn_endpoint_is_older() {
    let (mut d, _, sk, _, edges) = attached_box();
    // Convert first, with a separate coincident drawn endpoint that was allocated earlier.
    let old = line(&mut d, sk, [1., 2.], [40., 30.]);
    let c = d
        .convert_edges(sk, std::slice::from_ref(line_edge(&edges, 1, 30.)), true)
        .unwrap()[0];
    let pin = curve(&d, sk, c);
    let (a, b) = pin.ends().unwrap();
    let endpoint = [a, b]
        .into_iter()
        .find(|id| {
            sketch(&d, sk)
                .points
                .iter()
                .any(|r| r == &(*id, [40., 30.]))
        })
        .unwrap();
    let branch = d
        .sketch_add_path(
            sk,
            [40., 30.],
            &[Segment::Line { to: [50., 45.] }],
            &[DrawRelation::Shared(0, endpoint)],
        )
        .unwrap()[0];
    let drawn = curve(&d, sk, old).ends().unwrap().1;
    let trim = line(&mut d, sk, [30., 30.], [50., 30.]);
    d.trim_checked(sk, trim, [47., 30.]).unwrap();
    assert_eq!(curve(&d, sk, c), pin);
    assert_eq!(curve(&d, sk, branch).ends().unwrap().0, endpoint);
    // The cut ends at the source point; the drawn end that merely lies there is not joined to
    // it (trim2, round four, ruling 3: Trim joins nothing it did not cut; main welded it).
    assert!(curve(&d, sk, trim).ends().is_some_and(|(a, b)| a == endpoint || b == endpoint));
    assert_eq!(curve(&d, sk, old).ends().unwrap().1, drawn);
    reopen(&mut d);
}

#[test]
fn ring_with_materialized_origin_reopens_without_using_a_datum_as_a_curve_endpoint() {
    let (mut d, _, sk, _, _) = attached_box();
    let pivot = d.sketch_datum(sk, SketchDatum::Origin).unwrap();
    let circle = d
        .try_sketch_add(
            sk,
            Outline::Circle {
                center: [12., 3.],
                radius: 2.,
            },
        )
        .unwrap();
    let seed = sketch(&d, sk)
        .outlines
        .iter()
        .find(|r| r.0 == circle)
        .unwrap()
        .1[0];
    d.sketch_ring(sk, &[seed], 5, pivot).unwrap();
    reopen(&mut d);
}

#[test]
fn a_typed_size_cannot_move_a_converted_circle_or_a_shared_corner() {
    let (mut d, _, sk, _, edges) = attached_box();
    let mut edge = line_edge(&edges, 1, 30.).clone();
    edge.curve = Some(ProjectedCurve::Circle {
        center: [1., 2.],
        radius: 10.,
    });
    let source = d.convert_edges(sk, &[edge], false).unwrap()[0];
    let oid = sketch(&d, sk).outlines[0].0;
    let before = curve(&d, sk, source);
    assert!(d
        .try_sketch_set(
            sk,
            oid,
            Outline::Circle {
                center: [3., 4.],
                radius: 12.
            }
        )
        .is_err());
    assert!(d
        .try_sketch_set(
            sk,
            oid,
            Outline::Rect {
                center: [3., 4.],
                size: [9., 12.]
            }
        )
        .is_err());
    assert_eq!(curve(&reopen(&mut d), sk, source), before);

    let (mut d, _, sk, _, edges) = attached_box();
    let oid = d
        .try_sketch_add(
            sk,
            Outline::Rect {
                center: [35., 25.],
                size: [10., 10.],
            },
        )
        .unwrap();
    d.convert_edges(sk, std::slice::from_ref(line_edge(&edges, 1, 30.)), false)
        .unwrap();
    assert!(d
        .try_sketch_set(
            sk,
            oid,
            Outline::Rect {
                center: [35., 25.],
                size: [16., 10.]
            }
        )
        .is_err());
    reopen(&mut d);
}

#[test]
fn mirror_row_and_offset_keep_converted_and_snapped_geometry_owned_by_the_part() {
    for op in ["mirror", "row", "offset"] {
        for copy_converted in [true, false] {
            let (mut d, _, sk, mut engine, edges) = attached_box();
            let source = d
                .convert_edges(sk, std::slice::from_ref(line_edge(&edges, 1, 30.)), false)
                .unwrap()[0];
            let src_curve = curve(&d, sk, source);
            let src_point = src_curve.ends().unwrap().0;
            let [x, y] = sketch(&d, sk)
                .points
                .iter()
                .find(|r| r.0 == src_point)
                .unwrap()
                .1;
            let snapped = d
                .sketch_add_path(
                    sk,
                    [x, y],
                    &[Segment::Line {
                        to: [x + 7., y - 12.],
                    }],
                    &[DrawRelation::Shared(0, src_point)],
                )
                .unwrap()[0];
            let input = if copy_converted { source } else { snapped };
            let axis = d.sketch_datum(sk, SketchDatum::HorizontalAxis).unwrap();
            let copies = match op {
                "mirror" => d.sketch_mirror(sk, &[input], axis),
                "row" => d.sketch_row(sk, &[input], 3, 6., SketchRowDirection::Line(axis)),
                "offset" => d.sketch_offset(sk, &[input], 3.),
                _ => unreachable!(),
            }
            .unwrap();
            let loaded = reopen(&mut d);
            assert_eq!(curve(&loaded, sk, source), src_curve);
            assert_eq!(curve(&loaded, sk, snapped).ends().unwrap().0, src_point);
            assert_eq!(sketch(&loaded, sk).part_curves.len(), 1);
            assert!(copies
                .iter()
                .all(|&id| !sketch(&loaded, sk).is_part_curve(id)));
            assert!(engine
                .build(&loaded.sketch_plane_query(sk).unwrap())
                .unwrap()
                .sketch_error
                .is_none());
        }
    }
}

#[test]
fn outline_fillet_and_delete_keep_each_converted_end_and_its_name() {
    let (mut d, _, sk, mut engine, edges) = attached_box();
    let boundary: Vec<_> = edges.into_iter().filter(|e| e.boundary).collect();
    let curves = d.convert_edges(sk, &boundary, false).unwrap();
    let saved = reopen(&mut d);
    assert_eq!(sketch(&saved, sk).outlines.len(), 1);
    let (_, corner) = curve(&d, sk, curves[0]).ends().unwrap();
    let before = d.to_json();
    assert!(d
        .sketch_fillet(sk, corner, 3.)
        .unwrap_err()
        .contains("part"));
    assert_eq!(reopen(&mut d).to_json(), before);
    let axis = d.sketch_datum(sk, SketchDatum::VerticalAxis).unwrap();
    assert!(d.sketch_remove_curve(sk, axis).is_err());
    assert!(sketch(&reopen(&mut d), sk).outlines[0]
        .1
        .iter()
        .all(|id| curves.contains(id)));
    d.sketch_remove_curve(sk, curves[0]).unwrap();
    let open = reopen(&mut d);
    assert!(sketch(&open, sk).outlines.is_empty());
    assert_eq!(sketch(&open, sk).part_curves.len(), 3);
    for &cid in &curves[1..] {
        assert_eq!(curve(&open, sk, cid), curve(&saved, sk, cid));
    }
    let eval = engine.build(&open.sketch_plane_query(sk).unwrap()).unwrap();
    assert!(eval.sketch_error.is_none());
    assert!(d.undo());
    assert_eq!(sketch(&reopen(&mut d), sk).outlines.len(), 1);
}

#[test]
fn trim_at_a_converted_circle_or_arc_keeps_the_round_and_its_contact() {
    for round in [
        ProjectedCurve::Circle {
            center: [0., 0.],
            radius: 10.,
        },
        ProjectedCurve::Arc {
            center: [0., 0.],
            start: [10., 0.],
            end: [-10., 0.],
            clockwise: false,
        },
    ] {
        let (mut d, _, sk, _, edges) = attached_box();
        let mut edge = line_edge(&edges, 1, 30.).clone();
        edge.curve = Some(round);
        let source = d.convert_edges(sk, &[edge], false).unwrap()[0];
        let original = curve(&d, sk, source);
        let cut = line(&mut d, sk, [0., 3.], [0., 17.]);
        d.trim_checked(sk, cut, [0., 15.]).unwrap();
        let loaded = reopen(&mut d);
        assert_eq!(curve(&loaded, sk, source), original);
        let p = curve(&loaded, sk, cut).ends().unwrap().1;
        let links = sketch(&loaded, sk).part_links(Some(p), None);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].0, source);
    }
}
