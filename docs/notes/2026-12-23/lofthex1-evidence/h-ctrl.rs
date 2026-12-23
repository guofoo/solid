use super::*;
use solid_engine::FacePick;

// At a wall of 2 the 4 mm arm fills. The remaining chamber is
// rectangular. Opening its end at x=40 prevents a cap-only prism cut.
#[test]
fn arm() {
    for scale in [0.1_f64, 1., 10.] {
        for (x, angle) in [(0., 0.), (1000., 0.), (0., 17.)] {
            for wall in [0.05_f64, 0.5, 2., 3. * scale, 9.9 * scale] {
                let t = wall / scale;
                if t >= 10. {
                    continue;
                }
                for opening in [Opening::Top, Opening::Bottom, Opening::Both, Opening::Side] {
                    let mut doc = Document::new();
                    let ids = [0., 30.].map(|z| {
                        let sk = doc
                            .add_sketch_placed(Plane::Xy, [0., 0., z * scale], [0.; 3])
                            .unwrap();
                        let vertices = [[40., 0.], [40., 20.], [4., 20.], [4., 32.], [0., 32.]];
                        doc.sketch_add(
                            sk,
                            Outline::Path {
                                start: [0.; 2],
                                segments: vertices
                                    .map(|p| Segment::Line {
                                        to: p.map(|c| c * scale),
                                    })
                                    .to_vec(),
                            },
                        )
                        .unwrap();
                        sk
                    });
                    let id = doc.loft(&ids).unwrap();
                    let mut picks = vec![];
                    if opening == Opening::Side {
                        picks.push(FacePick {
                            point: [40., 10., 15.],
                            normal: [1., 0., 0.],
                        });
                    }
                    if matches!(opening, Opening::Top | Opening::Both) {
                        picks.push(FacePick {
                            point: [15., 10., 30.],
                            normal: [0., 0., 1.],
                        });
                    }
                    if matches!(opening, Opening::Bottom | Opening::Both) {
                        picks.push(FacePick {
                            point: [15., 10., 0.],
                            normal: [0., 0., -1.],
                        });
                    }
                    move_picks(&mut picks, scale, [x, 0., 0.], [angle, 0., 0.]);
                    let shell = doc.shell_faces(id, wall, picks).unwrap();
                    doc.set_position(id, [x, 0., 0.]);
                    doc.set_rotation(id, [angle, 0., 0.]);
                    let dx = 40. - if opening == Opening::Side { t } else { 2. * t };
                    let dy = 20. - 2. * t;
                    let dz = 30.
                        - match opening {
                            Opening::Both => 0.,
                            Opening::Side => 2. * t,
                            _ => t,
                        };
                    let a = dx * dy + 12. * (4. - 2. * t).max(0.);
                    let perimeter = 2. * (dx + dy + if t < 2. { 12. } else { 0. });
                    let open = match opening {
                        Opening::Both => 2. * a,
                        Opening::Side => dy * dz,
                        _ => a,
                    };
                    let v = 848. * 30. - a * dz;
                    let area = 2. * 848. + 144. * 30. + 2. * a + perimeter * dz - 2. * open;
                    check(
                        format!("arm/{wall}/{opening:?}/{scale}/{x}/{angle}"),
                        doc.tagged_solid_of(shell).unwrap(),
                        [v * scale.powi(3), area * scale.powi(2)],
                        scale,
                    );
                }
            }
        }
    }
}
// 32 side planes plus two caps exceed the direct builder's 32 planes.
#[test]
fn many() {
    let stock = Stock {
        n: 32,
        radii: &[40., 32.],
        height: 50.,
        lean: [0.; 2],
    };
    for opening in [Opening::Top, Opening::Bottom, Opening::Both, Opening::Side] {
        let planes = planes::supports(&stock, opening);
        let limit = planes::near_fill(&planes);
        for scale in [0.1_f64, 1., 10.] {
            for (x, angle) in [(0., 0.), (1000., 0.), (0., 17.)] {
                for t in [0.05, 0.5, 2., limit * scale] {
                    let mut doc = Document::new();
                    let sk = doc.add_sketch(Plane::Xy);
                    let p = &stock.rings()[0];
                    doc.sketch_add(
                        sk,
                        Outline::Path {
                            start: [40. * scale, 0.],
                            segments: p[1..]
                                .iter()
                                .map(|q| Segment::Line {
                                    to: [q[0] * scale, q[1] * scale],
                                })
                                .collect(),
                        },
                    )
                    .unwrap();
                    let id = doc.extrude(sk, 50. * scale).unwrap();
                    doc.set_extrude_draft(
                        id,
                        (8. * (std::f64::consts::PI / 32.).cos() / 50.)
                            .atan()
                            .to_degrees(),
                    )
                    .unwrap();
                    let mut picks: Vec<_> =
                        planes.iter().filter(|p| p.open).map(|p| p.pick).collect();
                    move_picks(&mut picks, scale, [x, 0., 0.], [angle, 0., 0.]);
                    let shell = doc.shell_faces(id, t, picks).unwrap();
                    doc.set_position(id, [x, 0., 0.]);
                    doc.set_rotation(id, [angle, 0., 0.]);
                    check(
                        format!("many/{t}/{opening:?}/{scale}/{x}/{angle}"),
                        doc.tagged_solid_of(shell).unwrap(),
                        planes::figures(&planes, t, scale),
                        scale,
                    );
                }
            }
        }
    }
}
