//! Flush stock from two sketches. The round wall, top ledge and volume are each
//! checked on the built union, including the off-origin and projected-centre cases.
use super::{PI, assert_volume, build};
use solid_engine::{Constraint, Outline, Plane, ProjectedCurve, Segment, SketchFrame};
use solid_model::{CombineMode, Document, DrawRelation, SketchDatum};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Section {
    Circle,
    Semicircle,
}
#[derive(Clone, Copy, Debug)]
enum Snap {
    Origin,
    Rim,
    Point,
}

fn draw(doc: &mut Document, sk: u64, shape: Section, at: [f64; 2], anchor: u32) {
    let [x, y] = at;
    let r = 12.;
    let curve = match shape {
        Section::Circle => {
            doc.sketch_add_with(
                sk,
                Outline::Circle {
                    center: at,
                    radius: r,
                },
                &[],
            )
            .unwrap();
            doc.sketch_geometry(sk).unwrap().curves.last().unwrap().0
        }
        Section::Semicircle => {
            let a = [x + r, y];
            doc.sketch_add_path(
                sk,
                a,
                &[
                    Segment::Arc {
                        through: [x, y + r],
                        to: [x - r, y],
                    },
                    Segment::Line { to: a },
                ],
                &[],
            )
            .unwrap()[0]
        }
    };
    let center = doc
        .sketch_geometry(sk)
        .unwrap()
        .curves
        .iter()
        .find(|(i, _)| *i == curve)
        .unwrap()
        .1
        .center()
        .unwrap();
    let dimension = match shape {
        Section::Circle => Constraint::Diameter(curve, r * 2.),
        Section::Semicircle => Constraint::Radius(curve, r),
    };
    doc.sketch_constrain_many(sk, &[Constraint::Coincident(center, anchor), dimension])
        .unwrap();
}

#[test]
fn flush_typed_sizes_on_snapped_centres() {
    use Section::*;
    for (first, second) in [
        (Circle, Semicircle),
        (Semicircle, Semicircle),
        (Circle, Circle),
    ] {
        for snap in [Snap::Origin, Snap::Rim, Snap::Point] {
            let mut doc = Document::new();
            let frame = SketchFrame {
                plane: Plane::Xz,
                position: [0.; 3],
                rotation: [0.; 3],
            };
            let at = if matches!(snap, Snap::Origin) {
                [0., 0.]
            } else {
                [23., -7.]
            };
            let mut extrudes = Vec::new();
            for (shape, height) in [(first, 3.), (second, 8.)] {
                let sk = doc.add_sketch(frame.plane);
                let anchor = match (snap, extrudes.first()) {
                    (Snap::Origin, _) => doc.sketch_datum(sk, SketchDatum::Origin).unwrap(),
                    (Snap::Rim, Some(&base)) => {
                        let mesh = build(&doc, base).unwrap();
                        let projected = mesh.project_part_edges(base, frame).unwrap();
                        let rim = projected
                            .iter()
                            .find(|e| {
                                e.name.faces.iter().any(|f| f.role == "top")
                                    && matches!(
                                        e.curve,
                                        Some(
                                            ProjectedCurve::Arc { .. }
                                                | ProjectedCurve::Circle { .. }
                                        )
                                    )
                            })
                            .unwrap();
                        let id = doc
                            .convert_edges(sk, std::slice::from_ref(rim), true)
                            .unwrap()[0];
                        doc.sketch_geometry(sk)
                            .unwrap()
                            .curves
                            .iter()
                            .find(|(i, _)| *i == id)
                            .unwrap()
                            .1
                            .center()
                            .unwrap()
                    }
                    _ => doc
                        .sketch_add_point(sk, at, &[DrawRelation::Fix(0)])
                        .unwrap(),
                };
                draw(&mut doc, sk, shape, at, anchor);
                let body = doc.extrude(sk, height).unwrap();
                doc.set_extrude(body, height, false);
                extrudes.push(body);
            }
            let joined = doc.combine(CombineMode::Union, &extrudes).unwrap();
            let mesh = build(&doc, joined).unwrap();
            let area = |shape| if shape == Circle { 144. * PI } else { 72. * PI };
            assert_volume(&mesh, 3. * area(first) + 5. * area(second));
            let ledges: Vec<_> = mesh
                .face_info
                .iter()
                .filter(|f| {
                    (f.middle[1] - 3.).abs() < 1e-7 && f.normal.is_some_and(|n| n[1] > 0.999999)
                })
                .collect();
            assert_eq!(
                ledges.len(),
                usize::from(first != second),
                "{first:?}/{second:?}/{snap:?}"
            );
            if let [ledge] = ledges.as_slice() {
                assert!((ledge.area - 72. * PI).abs() < 1e-6);
            }
            let walls: Vec<_> = (0..mesh.face_info.len())
                .filter_map(|i| mesh.round_face(i))
                .collect();
            assert!(!walls.is_empty());
            for wall in walls {
                assert!(
                    (wall.center[0] - at[0]).hypot(wall.center[2] + at[1]) < 1e-8
                        && (wall.diameter - 24.).abs() < 1e-8
                );
            }
        }
    }
}
