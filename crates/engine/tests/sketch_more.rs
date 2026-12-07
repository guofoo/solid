//! Native solver rows must describe the same finite curves and signed distances as the sketch.
use solid_engine::{Constraint::*, Curve, SketchGeometry};

#[test]
fn an_offset_radius_has_no_extra_freedom_and_rejects_a_different_centre() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(1, [10., 20.]), (2, [0., 0.])],
        curves: vec![
            (1, Curve::Circle { center: 1, radius: 10. }),
            (2, Curve::Circle { center: 1, radius: 7. }),
        ],
        constraints: vec![
            (1, Fix(1)),
            (2, Fix(2)),
            (3, Diameter(1, 20.)),
            (4, OffsetRadius(1, 2, -3.)),
        ],
    };
    let state = g.inspect(None).unwrap();
    assert_eq!(state.freedom, 0);
    assert_eq!(state.radii, [(1, 10.), (2, 7.)]);
    g.curves[1].1 = Curve::Circle { center: 2, radius: 7. };
    let error = g.inspect(None).unwrap_err();
    assert!(error.message.contains("share their centre"));
    assert_eq!(error.failing, [4]);
}

#[test]
fn retained_arc_contacts_check_both_sides_of_the_angular_seam() {
    for clockwise in [false, true] {
        let sign = if clockwise { -1. } else { 1. };
        for p in [[3., 4. * sign], [5., 0.], [3., -4. * sign], [-5., 0.]] {
            let g = SketchGeometry {
                origin: None,
                points: vec![(1, [0., 0.]), (2, [3., -4. * sign]), (3, [3., 4. * sign]), (4, p)],
                curves: vec![(
                    1,
                    Curve::Arc {
                        center: 1,
                        start: 2,
                        end: 3,
                        clockwise,
                    },
                )],
                constraints: vec![(1, ArcContact(4, 1))],
            };
            if p[0] > 0. {
                g.inspect(None).unwrap();
            } else {
                assert_eq!(g.inspect(None).unwrap_err().failing, [1]);
            }
        }
    }
}
