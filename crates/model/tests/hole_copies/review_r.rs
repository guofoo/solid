//! Round seats, indistinguishable bores and the regressions from review R.
use super::*;

/// Area of the accepted disks in one transverse section. Equilateral centres
/// enclose a triangle and three circular segments. Collinear centres add one
/// equal crescent per step.
fn bore_section(r: f64, spacing: f64, circular: bool, kept: u32) -> f64 {
    let rise = (r * r - spacing * spacing / 4.).sqrt();
    let crescent = 2. * r * r * (spacing / (2. * r)).asin() + spacing * rise;
    match kept {
        1 => PI * r * r,
        2 => PI * r * r + 2. * r * r * (spacing / r).asin() + 2. * spacing * (r * r - spacing * spacing).sqrt(),
        _ if circular => {
            let orbit = spacing / 3_f64.sqrt();
            let angle = 5. * PI / 3. - 2. * (spacing / (2. * r)).acos();
            3. * 3_f64.sqrt() * (rise + orbit / 2.).powi(2) / 4. + 1.5 * r * r * (angle - angle.sin())
        }
        _ => PI * r * r + 2. * crescent,
    }
}

/// Volume through the 90° countersink, whose radius grows one mm per mm of depth.
/// In each slice, a collinear row adds one crescent per accepted interval.
/// Three equilateral disks add 3/2 crescents and the triangle of their centres.
fn countersink_volume(inner: f64, outer: f64, spacing: f64, circular: bool, kept: u32) -> f64 {
    let cone = PI * (outer.powi(3) - inner.powi(3)) / 3.;
    if kept == 1 {
        return cone;
    }
    // The second accepted linear copy at the intermediate spacing is two steps away.
    let half = if kept == 2 { spacing } else { spacing / 2. };
    // Integral of the crescent area 2 r² asin(half/r) + 2 half sqrt(r² - half²).
    let primitive = |r: f64| {
        let chord = (r * r - half * half).sqrt();
        (2. * r.powi(3) * (half / r).asin() + 4. * half * r * chord
            - 2. * half.powi(3) * ((r + chord) / inner).ln()) / 3.
    };
    let crescent = primitive(outer) - primitive(inner);
    if circular {
        cone + 1.5 * crescent + 3_f64.sqrt() * half * half * (outer - inner)
    } else {
        cone + f64::from(kept - 1) * crescent
    }
}

pub(super) fn close_bores(table: &mut Table) {
    use solid_engine::HoleShape;
    use solid_model::{Axis, PatternKind};
    for spacing in [1e-3, 3e-4, 1e-4, 1e-5, 1e-6] {
        for shape in [
            HoleShape::Straight,
            HoleShape::Counterbore {
                diameter: 200.,
                depth: 50.,
            },
            HoleShape::Countersink {
                diameter: 200.,
                angle: 90.,
            },
        ] {
            for circular in [false, true] {
                table.cell(format!("close {spacing} {shape:?} circular={circular}"), || {
                    let mut doc = Document::new();
                    let plate = add_box(&mut doc, [400., 1000., 400.], [0.; 3]);
                    let orbit = spacing / 3_f64.sqrt();
                    let pick = solid_engine::FacePick { point: [orbit, 500., 0.], normal: [0., 1., 0.] };
                    let hole = doc.hole(plate, 100., None, pick).unwrap();
                    doc.set_hole_spec(hole, solid_model::HoleSpec { shape, tapped: false, size: None }, 100., None);
                    let pattern = if circular {
                        PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 3 }
                    } else {
                        linear(spacing, 3)
                    };
                    let row = doc.pattern(hole, pattern).unwrap();
                    let body = result(&mut MeshEngine::new(), &doc, row).unwrap();
                    let kept = if spacing >= 0.00015 {
                        3
                    } else if !circular && 2. * spacing >= 0.00015 {
                        2
                    } else {
                        1
                    };
                    assert_eq!(count(&body, row), (kept, 3));
                    assert_eq!(body.left_out.len(), (3 - kept) as usize);
                    for omitted in &body.left_out {
                        let distance = if circular { spacing } else { f64::from(omitted.slot) * spacing };
                        assert_eq!(omitted.reason, format!("is {distance} mm from copy 1, closer than two bores can be told apart: it is left out"));
                    }
                    let area = |r| bore_section(r, spacing, circular, kept);
                    let head = match shape {
                        HoleShape::Straight => 50. * area(50.),
                        HoleShape::Counterbore { .. } => 50. * area(100.),
                        _ => countersink_volume(50., 100., spacing, circular, kept),
                    };
                    let hand = 160000000. - 950. * area(50.) - head;
                    assert!(body.exact, "{:?}", body.approximation_reason());
                    let measured = body.shown_volume(0.);
                    println!("close {spacing} {shape:?} circular={circular} {kept}/3 {measured:?} vs {hand}");
                    assert!((measured.value - hand).abs() <= measured.error.max(0.0005), "{measured:?} vs {hand}");
                    assert_step_volume(&doc, row, hand, 0.0005);
                });
            }
        }
    }
}

#[test]
fn three_large_seats_retain_the_distinguishable_drills() {
    let mut table = Table::default();
    close_bores(&mut table);
    table.finish(30);
}

#[test]
fn a_holes_own_missed_point_says_how_to_fix_the_sketch() {
    let d = Document::from_json(include_str!(
        "../../../../docs/notes/2026-12-05/review-r-work/parts/three-points-seed.solid"
    ))
    .unwrap();
    let m = result(&mut MeshEngine::new(), &d, 3).unwrap();
    assert_eq!(count(&m, 3), (2, 3));
    assert!((m.volume - 23497.345).abs() < 0.001);
    assert_eq!(
        m.left_out[0].reason,
        "lands off the part and removes nothing: move the sketch point onto the part"
    );
}

pub(super) fn missed_sketch_point_in_a_pattern(table: &mut Table) {
    table.cell("three sketch points, one off the part, Linear 14 x 2".into(), || {
        let d = Document::from_json(include_str!(
            "../../../../docs/notes/2026-12-05/review-r-work/parts/three-points-one-off.solid"
        )).unwrap();
        let m = result(&mut MeshEngine::new(), &d, 4).unwrap();
        assert_eq!(count(&m, 4), (4, 6));
        assert!((m.volume - 22994.690).abs() < 0.001);
        assert_eq!(m.left_out.iter().filter(|c| c.owner == 4).map(|c| (c.slot, c.point, c.reason.as_str())).collect::<Vec<_>>(), [
            (0, Some(3), "lands off the part and removes nothing: move the sketch point onto the part"),
            (1, Some(3), "lands off the part and removes nothing: check the pattern's spacing, count or plane"),
        ]);
    });
}

#[test]
fn a_missed_sketch_point_in_a_pattern_names_the_edit_at_each_position() {
    let mut table = Table::default();
    missed_sketch_point_in_a_pattern(&mut table);
    table.finish(1);
}

#[test]
fn a_missing_nested_drill_names_the_point_inside_its_copy() {
    let d = Document::from_json(include_str!(
        "../fixtures/by-hand-5/cover-fresh-hole-timeout.solid"
    ))
    .unwrap();
    let mesh = result(&mut MeshEngine::new(), &d, 15).unwrap();
    let misses: Vec<_> = mesh.left_out.iter().filter(|miss| miss.owner == 15).collect();
    assert!(misses.iter().any(|miss| miss.slot == 1 &&
        miss.point_description().as_deref() == Some("the hole at point 1 of its seed row")));
    assert_eq!(count(&mesh, 15), (4, 8));
    assert_eq!(misses.len(), 4);
}

#[test]
fn a_translated_thin_pad_keeps_its_volume_without_a_hole() {
    let d = Document::from_json(include_str!(
        "../../../../docs/notes/2026-12-05/review-r-work/parts/nohole-pad-201000.solid"
    ))
    .unwrap();
    let m = result(&mut MeshEngine::mesh_only(), &d, 3).unwrap();
    let hand = 48000. + 8. * 8. * 0.0002;
    assert!((m.volume - hand).abs() < 0.001, "{} vs {hand}", m.volume);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SeatFace {
    Cylinder,
    Cone,
    Ball,
    Flat,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum SeatMove {
    Around,
    Along,
    Across,
    MirrorThrough,
    MirrorSquare,
    OverEdge,
    Into,
    Above,
    MirrorBeside,
    TiltedMirror,
    AroundOffset(i32),
}

/// Integrate the stock thickness above the drill's floor in the tangent plane.
/// The two rules have independent coordinates: concentric rings and parallel chords.
fn seat_figure(face: SeatFace, sink: bool, y: f64) -> (f64, f64, f64, P3) {
    let slope = -0.25_f64;
    let radius = match face {
        SeatFace::Cone => 15. + slope * y,
        SeatFace::Ball => (225. - y * y).sqrt(),
        _ => 15.,
    };
    let normal = match face {
        SeatFace::Cone => [
            1. / (1. + slope * slope).sqrt(),
            -slope / (1. + slope * slope).sqrt(),
            0.,
        ],
        SeatFace::Ball => [radius / 15., y / 15., 0.],
        _ => [1., 0., 0.],
    };
    let height = |u: f64, z: f64, floor: f64| {
        let sag = match face {
            SeatFace::Flat => 0.,
            SeatFace::Ball => -(u * u + z * z) / (15. + (225. - u * u - z * z).sqrt()),
            SeatFace::Cylinder => -z * z / (15. + (225. - z * z).sqrt()),
            SeatFace::Cone => {
                // x²+z² = (radius + slope*(Y-y))² along the tangent-plane normal.
                let x = radius - normal[1] * u;
                let r = radius + slope * normal[0] * u;
                let a = normal[0].powi(2) - (slope * normal[1]).powi(2);
                let b = x * normal[0] - r * slope * normal[1];
                let c = (x - r) * (x + r) + z * z;
                -c / (b + (b * b - a * c).sqrt())
            }
        };
        (sag - floor).max(0.)
    };
    let (mut rings, mut chords) = (0., 0.);
    for (radius, shaft) in [(4., false), (2., true)] {
        // The smaller disc contributes the extra shaft depth below the seat.
        let thickness = |u: f64, z: f64| {
            let floor = if sink { u.hypot(z).max(2.) - 4. } else { -2. };
            if shaft {
                height(u, z, -6.) - height(u, z, floor)
            } else {
                height(u, z, floor)
            }
        };
        let n = 640;
        let step = 1. / f64::from(n);
        for i in 0..n {
            let t = (f64::from(i) + 0.5) * step;
            let r = radius * t;
            let a = PI * (t - 0.5);
            let u = radius * a.sin();
            let half = radius * a.cos();
            for j in 0..n {
                let v = (f64::from(j) + 0.5) * step;
                let theta = 2. * PI * v;
                rings += thickness(r * theta.cos(), r * theta.sin()) * r * radius * 2. * PI * step * step;
                chords += thickness(u, (2. * v - 1.) * half) * 2. * half * half * PI * step * step;
            }
        }
    }
    assert!((rings - chords).abs() < 0.001, "polar {rings} vs chords {chords}");
    (rings, chords, radius, normal)
}

pub(super) fn round_seats(table: &mut Table) {
    use solid_engine::{FacePick, HoleShape};
    use solid_model::{Axis, PatternKind};
    use SeatFace::*;
    use SeatMove::*;
    for face in [Cylinder, Cone, Ball, Flat] {
        for sink in [false, true] {
            let y = -5.;

            for op in [
                Around, Along, Across, MirrorThrough, MirrorSquare, OverEdge, Into, Above,
                MirrorBeside, TiltedMirror, AroundOffset(3), AroundOffset(6), AroundOffset(9),
            ] {
                if matches!(op, OverEdge | Into | Above | MirrorBeside | TiltedMirror | AroundOffset(_)) && face != Cylinder {
                    continue;
                }
                table.cell(format!("seat {face:?} sink={sink} {op:?}"), || {
                    let (one, _, r, normal) = seat_figure(face, sink, y);
                    let mut d = Document::new();
                    let shape = match face {
                        Cylinder => Shape::Cylinder {
                            radius: 15.,
                            height: 40.,
                        },
                        Cone => Shape::Cone {
                            radius: 20.,
                            top_radius: 10.,
                            height: 40.,
                        },
                        Ball => Shape::Sphere { radius: 15. },
                        Flat => Shape::Box {
                            width: 30.,
                            depth: 30.,
                            height: 40.,
                        },
                    };
                    let stock = d.add(shape.kind());
                    let volume = shape.volume();
                    d.set_position(stock, [0.; 3]);
                    d.set_shape(stock, shape);
                    let mut pick = FacePick { point: [r, y, 0.], normal };
                    if op == TiltedMirror {
                        let (sin, cos) = 1_f64.to_radians().sin_cos();
                        d.set_rotation(stock, [0., 0., 1.]);
                        pick = FacePick { point: [r * cos, r * sin, 0.], normal: [cos, sin, 0.] };
                    }
                    let hole = d
                        .hole(
                            stock,
                            4.,
                            Some(6.),
                            pick,
                        )
                        .unwrap();
                    let seat = if sink {
                        HoleShape::Countersink {
                            diameter: 8.,
                            angle: 90.,
                        }
                    } else {
                        HoleShape::Counterbore {
                            diameter: 8.,
                            depth: 2.,
                        }
                    };
                    d.set_hole_spec(
                        hole,
                        solid_model::HoleSpec {
                            shape: seat,
                            tapped: false,
                            size: None,
                        },
                        4.,
                        Some(6.),
                    );
                    let row = match op {
                        Around | AroundOffset(_) => d.pattern(
                            hole,
                            PatternKind::Circular {
                                axis: Axis::Y,
                                center: [match op { AroundOffset(n) => 10_f64.powi(-n), _ => 0. }, 0., 0.],
                                angle: 360.,
                                count: 4,
                            },
                        ),
                        Along | OverEdge => d.pattern(
                            hole,
                            PatternKind::Linear {
                                axis: Axis::Y,
                                spacing: if op == OverEdge { 21.01 } else { 8.5 },
                                count: 2,
                            },
                        ),
                        Into | Above => d.pattern(hole, linear(if op == Into { -1. } else { 1. }, 2)),
                        MirrorBeside => d.mirror_with_mode(hole, Plane3::Yz, 1., true, false),
                        Across => d.pattern(
                            hole,
                            PatternKind::Linear {
                                axis: Axis::Z,
                                spacing: 8.5,
                                count: 2,
                            },
                        ),
                        MirrorThrough | TiltedMirror => d.mirror_with_mode(hole, Plane3::Yz, 0., true, false),
                        MirrorSquare => d.mirror_with_mode(hole, Plane3::Xz, 0., true, false),
                    }
                    .unwrap();
                    let total = if matches!(op, Around | AroundOffset(_)) { 4 } else { 2 };
                    // On the cone solve x = 15 - y/4 on the moved drill line.
                    // On the ball the axial move offsets the line by 8.5 * sqrt(200)/15.
                    let reason = |slot| match (op, face) {
                        (OverEdge, _) => Some("would have a seat that is not whole on the round face: its ring crosses the edge of that face"),
                        (Across, Cylinder | Cone | Ball) => Some("meets the round face 8.5 mm off the seed's line"),
                        (Along, Ball) => Some("meets the round face 8.013876853 mm off the seed's line"),
                        (Along, Cone) => Some("meets the cone at radius 14.25 mm (seed radius 16.25 mm)"),
                        (MirrorSquare, Cone) => Some("meets the cone at radius 13.583333333 mm (seed radius 16.25 mm)"),
                        (Into, _) => Some("begins inside the part, 1 mm below the round face along its axis"),
                        (Above, _) => Some("begins 1 mm above the round face along its axis"),
                        (TiltedMirror, _) => Some("meets the round face at a different angle from the seed"),
                        (MirrorBeside, _) => Some("begins inside the part, 2 mm below the round face along its axis"),
                        (AroundOffset(3), _) if slot == 2 => Some("begins inside the part, 0.002 mm below the round face along its axis"),
                        (AroundOffset(3), _) => Some("meets the round face 0.001 mm off the seed's line"),
                        (AroundOffset(6), _) if slot == 2 => Some("begins inside the part, 0.000002 mm below the round face along its axis"),
                        (AroundOffset(6), _) => Some("meets the round face 0.000001 mm off the seed's line"),
                        _ => None,
                    };
                    let cut = if reason(1).is_some() { 1 } else { total };
                    let mut e = MeshEngine::new();
                    let (m, counts, left) = match e.build_within(&d.tagged_solid_of(row).unwrap(), CPU) {
                        Ok(m) => {
                            let c = count(&m, row);
                            let left = m.left_out.clone();
                            (m, c, left)
                        }
                        Err(e1) => {
                            let (c, l) = e1.hole_failure.as_deref().unwrap_or_else(|| panic!("{e1}"));
                            let seed = result(&mut e, &d, hole).unwrap();
                            (seed, (c.cut, c.of), l.clone())
                        }
                    };
                    assert_eq!(counts, (cut, total), "{left:?}");
                    assert_eq!(left.len(), (total - cut) as usize);
                    for (slot, omission) in (1..total).zip(left) {
                        assert_eq!(omission.slot, slot);
                        assert_eq!(omission.reason, format!("{}: it is left out", reason(slot).unwrap()), "{omission:?}");
                    }
                    let hand = volume - f64::from(cut) * one;
                    let measured = m.shown_volume(0.);
                    println!("{face:?} {op:?} sink={sink} {cut}/{total} measured {measured:?} hand {hand}");
                    assert!(
                        (measured.value - hand).abs() <= measured.error.max(0.002),
                        "{measured:?} vs {hand}"
                    );
                });
            }
        }
    }
}

#[test]
fn seats_on_surfaces_of_revolution() {
    let mut table = Table::default();
    round_seats(&mut table);
    table.finish(56);
}

#[test]
fn a_round_seat_compares_only_the_stock_beneath_its_own_ring() {
    use solid_engine::{FacePick, HoleShape};
    use solid_model::{Axis, PatternKind};
    for groove in [false, true] {
        let mut d = Document::new();
        let (stock, y, spacing, volume) = if groove {
            let a = cylinder(&mut d, 15., 16.);
            d.set_position(a, [0., -12., 0.]);
            let neck = cylinder(&mut d, 13., 8.);
            let b = cylinder(&mut d, 15., 16.);
            d.set_position(b, [0., 12., 0.]);
            (
                d.combine(CombineMode::Union, &[a, neck, b]).unwrap(),
                -12.,
                24.,
                PI * (225. * 32. + 169. * 8.),
            )
        } else {
            let body = cylinder(&mut d, 15., 40.);
            let prior = d
                .hole(
                    body,
                    6.,
                    Some(2.),
                    FacePick {
                        point: [-15., 5., 0.],
                        normal: [-1., 0., 0.],
                    },
                )
                .unwrap();
            (prior, -5., 10., PI * 225. * 40. - s(15., 3.) + 13. * 9. * PI)
        };
        let hole = d
            .hole(
                stock,
                4.,
                Some(6.),
                FacePick {
                    point: [15., y, 0.],
                    normal: [1., 0., 0.],
                },
            )
            .unwrap();
        d.set_hole_spec(
            hole,
            solid_model::HoleSpec {
                shape: HoleShape::Counterbore {
                    diameter: 8.,
                    depth: 2.,
                },
                tapped: false,
                size: None,
            },
            4.,
            Some(6.),
        );
        let row = d
            .pattern(
                hole,
                PatternKind::Linear {
                    axis: Axis::Y,
                    spacing,
                    count: 2,
                },
            )
            .unwrap();
        let body = result(&mut MeshEngine::new(), &d, row).unwrap_or_else(|e| panic!("groove={groove}: {e}"));
        assert_eq!(count(&body, row), (2, 2));
        let hand = volume - 2. * (s(15., 4.) - 13. * 16. * PI + 16. * PI);
        let m = body.shown_volume(0.);
        assert!((m.value - hand).abs() <= m.error.max(0.002), "{m:?} vs {hand}");
    }
}

#[test]
fn distinct_bore_positions_at_a_large_coordinate_still_name_their_distance() {
    let x = 10000.;
    let mut d = Document::new();
    // The combined body's frame is the document frame; the two boxes use
    // local coordinates. A lateral translation cannot enlarge the equality
    // tolerance until these distinct mirror positions compare equal.
    let a = add_box(&mut d, [50., 20., 40.], [x - 25., 0., 0.]);
    let b = add_box(&mut d, [50., 20., 40.], [x + 25., 0., 0.]);
    let stock = d.combine(CombineMode::Union, &[a, b]).unwrap();
    let hole = d
        .hole(
            stock,
            4.,
            Some(6.),
            solid_engine::FacePick {
                point: [x, 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let plane = x + 1e-10;
    let row = d.mirror_with_mode(hole, Plane3::Yz, plane, true, false).unwrap();
    let m = result(&mut MeshEngine::new(), &d, row).unwrap();
    assert!(m.exact);
    assert_eq!(count(&m, row), (1, 2));
    assert_eq!(m.left_out[0].kind, LeftOutKind::TooClose);
    let distance = m.left_out[0]
        .reason
        .strip_prefix("is ")
        .unwrap()
        .split_once(" mm")
        .unwrap()
        .0
        .parse::<f64>()
        .unwrap();
    let hand = 2. * (plane - x);
    assert_eq!(distance, format!("{hand:.9e}").parse::<f64>().unwrap());
}
