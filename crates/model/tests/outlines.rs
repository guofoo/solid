use solid_engine::{Constraint, Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::{Document, DrawRelation::Shared, ItemId, Kind};

fn plate() -> (Document, ItemId, ItemId) {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xz);
    doc.sketch_add(
        sketch,
        Outline::Rect {
            center: [0., 0.],
            size: [60., 40.],
        },
    )
    .unwrap();
    let body = doc.extrude(sketch, 10.).unwrap();
    (doc, sketch, body)
}
fn sketch(doc: &Document, id: ItemId) -> &solid_model::Sketch {
    let Kind::Sketch(s) = &doc.item(id).unwrap().kind else {
        panic!("expected a sketch")
    };
    s
}
fn line(to: [f64; 2]) -> Segment {
    Segment::Line { to }
}

#[test]
fn repairing_any_side_in_either_direction_keeps_only_its_surviving_face_names() {
    for side in 1..=4 {
        for reverse in [false, true] {
            let (mut d, sk, body) = plate();
            let mut engine = MeshEngine::new();
            let mesh = engine.build(&d.tagged_solid_of(body).unwrap()).unwrap();
            let g = d.sketch_geometry(sk).unwrap();
            let (p, q) = g.curves[(side - 1) as usize].1.ends().unwrap();
            let (p, q) = if reverse { (q, p) } else { (p, q) };
            let xy = |p| g.points.iter().find(|(id, _)| *id == p).unwrap().1;
            let faces = [
                ([0., 10., 0.], [0., 1., 0.]),
                ([0., 5., 20.], [0., 0., 1.]),
                ([30., 5., 0.], [1., 0., 0.]),
                ([0., 5., -20.], [0., 0., -1.]),
                ([-30., 5., 0.], [-1., 0., 0.]),
            ];
            let names: Vec<_> = faces
                .iter()
                .map(|&(pos, n)| {
                    mesh.face_name(mesh.face_at(pos, n).unwrap() as usize)
                        .unwrap()
                        .clone()
                })
                .collect();
            d.sketch_remove_curve(sk, side).unwrap();
            assert!(d
                .undo_description()
                .unwrap()
                .contains(&format!("Line {side}")));
            assert_eq!(sketch(&d, sk).outline_marks().0.len(), 2);
            assert!(engine
                .build(&d.tagged_solid_of(body).unwrap())
                .unwrap_err()
                .message
                .contains("Sketch 1 has no closed outline"));
            // Open another island first, so closure changes the first cap's discovery order.
            d.sketch_add(
                sk,
                Outline::Rect {
                    center: [100., 0.],
                    size: [10., 8.],
                },
            )
            .unwrap();
            let mut d = Document::from_json(&d.to_json()).unwrap();
            d.sketch_add_path(sk, xy(p), &[line(xy(q))], &[Shared(0, p), Shared(1, q)])
                .unwrap();
            let mesh = engine.build(&d.tagged_solid_of(body).unwrap()).unwrap();
            assert!(mesh.exact);
            assert!((mesh.volume - 24800.).abs() < 1e-5);
            for (i, (&(point, normal), name)) in faces.iter().zip(&names).enumerate() {
                if i == side as usize {
                    assert!(mesh
                        .named_face_index(name)
                        .unwrap_err()
                        .message
                        .contains("gone"));
                } else {
                    assert_eq!(
                        mesh.named_face_index(name).unwrap(),
                        mesh.face_at(point, normal).unwrap() as usize,
                        "side {side}, reversed {reverse}, picked {name:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn an_ambiguous_chord_removes_only_its_block_and_a_spur_keeps_the_unique_ring() {
    let (mut d, sk, body) = plate();
    let cap = sketch(&d, sk).outlines[0].0;
    let other = d
        .sketch_add(
            sk,
            Outline::Circle {
                center: [80., 1.],
                radius: 2.,
            },
        )
        .unwrap();
    d.sketch_add_path(sk, [30., 20.], &[line([45., 30.])], &[Shared(0, 3)])
        .unwrap();
    assert_eq!(sketch(&d, sk).outline_marks(), (vec![6], vec![3]));
    assert_eq!(sketch(&d, sk).outlines.len(), 2);
    let chord = d
        .sketch_add_path(
            sk,
            [-30., -20.],
            &[line([30., 20.])],
            &[Shared(0, 1), Shared(1, 3)],
        )
        .unwrap()[0];
    assert_eq!(sketch(&d, sk).outlines, [(other, vec![5])]);
    assert_eq!(sketch(&d, sk).outline_marks(), (vec![6], vec![1, 3]));
    let saved = d.to_json();
    let mut d = Document::from_json(&saved).unwrap();
    assert_eq!(d.to_json(), saved);
    d.sketch_remove_curve(sk, chord).unwrap();
    assert!(sketch(&d, sk).outlines.iter().any(|(id, _)| *id == cap));
    let volume = d.volume_of(body).unwrap();
    assert!((volume - 24000. - 40. * std::f64::consts::PI).abs() < 1e-5);
    d.undo();
    assert_eq!(d.to_json(), saved);
}

#[test]
fn two_arcs_share_a_lens_but_equal_coordinates_alone_do_not_close_it() {
    for share in [false, true] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let a = [-10., 0.];
        let b = [10., 0.];
        d.sketch_add_path(
            s,
            a,
            &[Segment::Arc {
                through: [0., -10.],
                to: b,
            }],
            &[],
        )
        .unwrap();
        let shared = [Shared(0, 1), Shared(1, 2)];
        d.sketch_add_path(
            s,
            a,
            &[Segment::Arc {
                through: [0., 10.],
                to: b,
            }],
            if share { &shared } else { &[] },
        )
        .unwrap();
        if share {
            assert!(sketch(&d, s).outline_marks().0.is_empty());
            let cap = d.extrude(s, 2.).unwrap();
            let m = MeshEngine::new().build(&d.solid_of(cap).unwrap()).unwrap();
            assert!((m.volume - 200. * std::f64::consts::PI).abs() < 0.02);
        } else {
            assert_eq!(sketch(&d, s).outline_marks().0.len(), 4);
            assert!(d.extrude(s, 2.).is_none());
        }
    }
}

#[test]
fn deleting_a_side_removes_only_constraints_that_reference_it_or_an_orphan() {
    let (mut d, s, _) = plate();
    assert!(d.sketch_unconstrain(s, 2));
    let length = d.sketch_constrain(s, Constraint::Length(2, 40.)).unwrap();
    let angle = d.sketch_constrain(s, Constraint::Angle(1, 2, 90.)).unwrap();
    let distance = d
        .sketch_constrain(s, Constraint::Distance(1, 2, 60.))
        .unwrap();
    let before = d.items().to_vec();
    d.sketch_remove_curve(s, 2).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    assert_eq!(g.points.len(), 4);
    assert!(g.constraints.iter().any(|(id, _)| *id == distance));
    assert!(!g
        .constraints
        .iter()
        .any(|(id, _)| *id == length || *id == angle));
    d.undo();
    assert_eq!(d.items(), before);
    d.redo();
    assert_eq!(d.sketch_geometry(s).unwrap(), g);
}

#[test]
fn a_v10_closed_rail_stays_a_rail_and_a_loose_circle_stays_construction() {
    let (mut d, s, body) = plate();
    d.sketch_add_path(
        s,
        [60., 0.],
        &[[70., 0.], [70., 10.], [60., 0.]].map(line),
        &[],
    )
    .unwrap();
    d.sketch_add(
        s,
        Outline::Circle {
            center: [90., 0.],
            radius: 3.,
        },
    )
    .unwrap();
    let text = d.to_json();
    let start = text.find(r#", {"id": 2, "curves": [5, 6, 7]}"#).unwrap();
    let end = text[start..].find("]}]").unwrap() + start;
    let mut legacy = text.clone();
    legacy.replace_range(start..end + 2, "");
    let mut opened = Document::from_json(&legacy).unwrap();
    assert_eq!(opened.volume_of(body), Some(24000.));
    assert!(opened.rail(s).unwrap().closed);
    assert_eq!(sketch(&opened, s).outline_marks(), (vec![], vec![]));
    opened
        .sketch_add(
            s,
            Outline::Circle {
                center: [0., 0.],
                radius: 2.,
            },
        )
        .unwrap();
    assert_eq!(sketch(&opened, s).outlines.len(), 2);
    assert!((opened.volume_of(body).unwrap() - (24000. - 40. * std::f64::consts::PI)).abs() < 1e-5);
}
