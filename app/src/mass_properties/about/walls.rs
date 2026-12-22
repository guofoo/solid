//! N-443. Real documents on each evaluator, including BU's three disjoint stocks.
use super::*;
use self::Stock::*;
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stock {
    Block,
    Loft,
    Turn,
    Cone,
    Soft,
    Copies,
}
const CASES: [(Stock, usize); 11] = [
    (Block, 1),
    (Block, 2),
    (Block, 3),
    (Loft, 2),
    (Loft, 3),
    (Turn, 1),
    (Cone, 1),
    (Soft, 1),
    (Copies, 1),
    (Copies, 2),
    (Copies, 3),
];

fn part(stock: Stock, n: usize, k: f64, t: f64) -> (Document, ItemId) {
    let mut d = Document::new();
    let p = |x, y, z| [x * k, y * k, z * k];
    let body = match stock {
        Loft => {
            let (doc, i) = digits::loft(p(20., 24., 12.), false);
            d = doc;
            i
        }
        Turn => {
            let s = d.add_sketch(Plane::Xy);
            d.sketch_add(
                s,
                Outline::Rect {
                    center: [5. * k, 12. * k],
                    size: [10. * k, 24. * k],
                },
            )
            .unwrap();
            d.revolve(s, 360.).unwrap()
        }
        Cone => {
            let i = d.add(ShapeKind::Cone);
            d.set_shape(
                i,
                Shape::Cone {
                    radius: 10. * k,
                    top_radius: 6. * k,
                    height: 24. * k,
                },
            );
            d.set_position(i, p(0., 12., 0.));
            i
        }
        _ => {
            let i = d.add(ShapeKind::Box);
            d.set_shape(
                i,
                Shape::Box {
                    width: 20. * k,
                    height: 24. * k,
                    depth: 12. * k,
                },
            );
            if stock == Soft {
                let f = d.fillet(i, 2. * k, vec![p(-10., 0., 6.)]).unwrap();
                d.set_position(f, p(0., 12., 0.));
                f
            } else {
                d.set_position(i, p(0., 12., 0.));
                if stock == Copies {
                    let row = d
                        .pattern(
                            i,
                            PatternKind::Linear {
                                axis: Axis::X,
                                spacing: 32. * k,
                                count: 3,
                            },
                        )
                        .unwrap();
                    d.set_whole_body(row, true);
                    row
                } else {
                    i
                }
            }
        }
    };
    let offset = if matches!(stock, Block | Cone | Soft) {
        12.
    } else {
        0.
    };
    let top = FacePick {
        point: p(2., 24. - offset, 2.),
        normal: [0., 1., 0.],
    };
    let faces = if stock == Copies {
        [
            top,
            FacePick {
                point: p(34., 24., 2.),
                ..top
            },
            FacePick {
                point: p(66., 24., 2.),
                ..top
            },
        ]
    } else {
        [
            top,
            FacePick {
                point: p(2., -offset, 2.),
                normal: [0., -1., 0.],
            },
            FacePick {
                point: p(10., 11. - offset, 2.),
                normal: [1., 0., 0.],
            },
        ]
    };
    let id = d.shell_faces(body, t, faces[..n].to_vec()).unwrap();
    (d, id)
}

fn check_range(stock: Stock, n: usize, k: f64, t: f64) {
    let (d, id) = part(stock, n, k, t);
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
        let result = engine.build(&d.tagged_solid_of(id).unwrap());
        let Err(e) = result else {
            panic!("{stock:?} {n} scale {k} built wall {t}")
        };
        assert_eq!(
            e.message,
            format!("A Shell wall must be 0.05 to 100000 mm. This wall is {t} mm.")
        );
    }
}
#[test]
fn outside_the_shell_range() {
    for k in [0.01, 1., 100.] {
        for (stock, n) in CASES {
            for t in [
                0.049, 0.01, 0.001, 0.00042, 0.0000001, 0.00000006, 100000.01,
            ] {
                check_range(stock, n, k, t);
            }
        }
    }
    // BU's W-k-n-j family, with the same rounding of the stored wall.
    for (k, n, js) in [
        (1., 3, &[1.2, 3., 6., 12., 16., 200.][..]),
        (2., 3, &[1.2, 3., 6., 12., 16., 200.]),
        (5., 2, &[1.2, 3., 9., 20., 25., 60.]),
        (10., 2, &[1.2, 3., 9., 20., 25., 60.]),
        (5., 3, &[1.2, 9., 11., 20., 25., 60.]),
        (10., 3, &[1.2, 9., 11., 20., 25., 60.]),
        (100., 2, &[20.]),
        (100., 3, &[1.2]),
        (1000., 2, &[1.2, 4., 10., 200.]),
        (1000., 3, &[1.2, 10., 200.]),
    ] {
        for j in js {
            check_range(Block, n, k, k * j * 1e-8)
        }
    }
}

// Unit stock. Subtract the cavity's first moments as well as its volume.
fn hand(stock: Stock, n: usize, t: f64) -> [f64; 5] {
    match stock {
        Turn | Cone => {
            // Frustum from y to 24. Radius falls by m per mm; offset normal to the slope.
            let frustum = |y: f64, r: f64, s: f64| {
                let h = 24. - y;
                let v = PI * h * (r * r + r * s + s * s) / 3.;
                (
                    v,
                    y * v + PI * h * h * (r * r + 2. * r * s + 3. * s * s) / 12.,
                    PI * (r + s) * h.hypot(r - s),
                )
            };
            let b = if stock == Turn { 10. } else { 6. };
            let m: f64 = (10. - b) / 24.;
            let w = b - t * m.hypot(1.);
            let u = 10. - t * m.hypot(1.) - t * m;
            let (outer, y, l) = frustum(0., 10., b);
            let (inner, z, q) = frustum(t, u, w);
            [
                outer - inner,
                l + q + PI * (100. + b * b + u * u - w * w),
                0.,
                (y - z) / (outer - inner),
                0.,
            ]
        }
        Soft => {
            // Section minus a square less a quarter disc at (-8,4). Once the
            // inset reaches the fillet centre the inner section is rectangular.
            let profile = |d: f64| {
                let r = (2. - d).max(0.);
                let lost = (1. - PI / 4.) * r * r;
                let moment = r.powi(3) / 6.;
                (
                    (20. - 2. * d) * (12. - 2. * d) - lost,
                    64. - 8. * d - (2. - PI / 2.) * r,
                    8. * lost + moment,
                    -4. * lost - moment,
                )
            };
            let (s, p, x, z) = profile(0.);
            let (a, q, u, w) = profile(t);
            let h = 24. - t;
            let v = 24. * s - h * a;
            [
                v,
                24. * p + h * q + 2. * s,
                (24. * x - h * u) / v,
                12. - t * h * a / (2. * v),
                (24. * z - h * w) / v,
            ]
        }
        Copies => {
            // Only the first n tops open. The other cavities have two floors.
            let s = (20. - 2. * t) * (12. - 2. * t);
            let (mut v, mut area, mut x, mut y) = (0., 0., 0., 0.);
            for i in 0..3 {
                let h = 24. - if i < n { t } else { 2. * t };
                let left = 5760. - h * s;
                v += left;
                area += 2016. + (64. - 8. * t) * h + if i < n { 0. } else { 2. * s };
                x += left * 32. * i as f64;
                y += left * 12. - if i < n { h * s * t / 2. } else { 0. };
            }
            [v, area, x / v, y / v, 0.]
        }
        Block | Loft => {
            let inner = (20. - if n == 3 { t } else { 2. * t })
                * (24. - if n == 1 { t } else { 0. })
                * (12. - 2. * t);
            let v = 5760. - inner;
            let shift = inner * t / (2. * v);
            let area = match n {
                1 => 3552. - 256. * t + 8. * t * t,
                2 => 3072. - 64. * t - 8. * t * t,
                _ => 2496. + 56. * t - 4. * t * t,
            };
            [
                v,
                area,
                if n == 3 { -shift } else { 0. },
                if n == 1 { 12. - shift } else { 12. },
                0.,
            ]
        }
    }
}

#[test]
fn ordinary_shell_walls() {
    let mut count = 0;
    for (stock, n) in CASES {
        for k in [0.01, 1., 100.] {
            for t in [0.05, 0.06, 0.1, 0.2, 0.5, 1., 2., 5.] {
                if t >= k * if stock == Turn { 10. } else { 6. } {
                    continue;
                }
                let truth = hand(stock, n, t / k);
                let (d, id) = part(stock, n, k, t);
                for forced in [false, true] {
                    count += 1;
                    let label = format!("{stock:?} {n} scale {k} wall {t} forced {forced}");
                    let mut engine = if forced {
                        MeshEngine::mesh_only()
                    } else {
                        MeshEngine::new()
                    };
                    let result = engine.build_within(
                        &d.tagged_solid_of(id).unwrap(),
                        crate::worker_failures::GATE_WAIT,
                    );
                    // The sampled cone at .06 had 25 unpaired uses: not a deliverable wall.
                    // (The Block open at both Y ends with a 5 mm wall, forced, was refused
                    // here until `shellmesh1` cut its cavity as a block; it is now held to
                    // its hand figures below like every other row, N-495.)
                    if k == 1. && stock == Cone && t == 0.06 {
                        let Err(e) = result else {
                            panic!("unexpected build {label}")
                        };
                        assert_eq!(
                            e.message,
                            "The shell walls do not close. Change the thickness or choose another opening."
                        );
                        continue;
                    }
                    let m = result.unwrap_or_else(|e| panic!("{label}: {}", e.message));
                    let miss = d.sketch_miss(id);
                    let c = shown_step(m.shown_centre(miss).1);
                    let steps = [
                        shown_step(m.shown_volume(miss).error),
                        shown_step(m.shown_area(miss).error),
                        c,
                        c,
                        c,
                    ];
                    let [line, _, note] = read(Document::from_json(&d.to_json()).unwrap(), id, m);
                    // Coordinates stand or fall together for these particular stocks.
                    let volume = line.split(", ").last().unwrap();
                    let area = note.split(',').next().unwrap();
                    let centre = note.split_once("centre (").map_or("", |x| x.1);
                    let nums = |s: &str| {
                        s.split([' ', ')', ','])
                            .filter_map(|v| v.parse::<f64>().ok())
                            .collect::<Vec<_>>()
                    };
                    let numbers = [nums(volume), nums(area), nums(centre)];
                    let mut got = [None; 5];
                    for (slot, values) in [0, 1, 2].into_iter().zip(numbers) {
                        for (j, value) in values.into_iter().enumerate() {
                            got[slot + j] = Some(value)
                        }
                    }
                    let keep = match stock {
                        Soft if k == 0.01 => [true, false, false, false, false],
                        // shelldrop1 (N-587): the exact route holds the filleted Block's
                        // walls at scale 1 and 100 with every wall here, so every figure is
                        // shown and held to the hand figures below.
                        Soft if !forced => [true; 5],
                        Soft if k == 100. && t < 5. => [false, true, false, false, false],
                        Soft if k == 100. || t <= 0.06 || forced && (t == 0.1 || t == 5.) => {
                            [true, true, false, false, false]
                        }
                        Cone if k == 0.01 || k == 100. && t == 0.05 => [false; 5],
                        Cone if k == 100. && t < 0.5 || k == 1. && t == 5. => {
                            [false, true, false, false, false]
                        }
                        Cone if k == 1. && t == 2. => [true, true, false, false, false],
                        _ => [true; 5],
                    };
                    assert_eq!(got.map(|x| x.is_some()), keep, "{label} {line} {note}");
                    for j in 0..5 {
                        if let Some(value) = got[j] {
                            let hand = truth[j] * [k * k * k, k * k, k, k, k][j];
                            assert!(
                                (hand - value).abs() <= steps[j],
                                "{label} {} {value} vs {hand} step {}",
                                ["volume", "area", "centre X", "centre Y", "centre Z"][j],
                                steps[j]
                            );
                        }
                    }
                }
            }
        }
    }
    assert_eq!(count, 376);
}

/// N-473, review BU's third read, the fourth refusal: `flat_3K500100T0.05`, the three-section
/// Loft of 10002000 x 12002400 x 6001200 mm open at both Y ends and +X with a 0.05 mm wall.
/// The Boolean leaves two triangles whose corners meet at one position; the display drops
/// them, and closure is asked of what the display keeps. Built on both routes, its volume and
/// area are within their written step of the hand figures (U section S = WD - (W-t)(D-2t),
/// volume HS, area 2S + H(4W + 2D - 2t)), where the branch said the walls did not close.
#[test]
fn a_right_shell_with_collapsed_triangles_is_built() {
    let (k, t): (f64, f64) = (500100., 0.05);
    let (w, h, d) = (20. * k, 24. * k, 12. * k);
    // WD - (W-t)(D-2t), expanded so that nothing cancels.
    let s = t * (2. * w + d - 2. * t);
    let truth: [f64; 2] = [h * s, 2. * s + h * (4. * w + 2. * d - 2. * t)];
    assert!((truth[0] - 15606240563988.).abs() < 1. && (truth[1] - 624249626360279.99).abs() < 1.);
    let (doc, id) = part(Loft, 3, k, t);
    let mut bad = vec![];
    for forced in [false, true] {
        let mut engine = if forced { MeshEngine::mesh_only() } else { MeshEngine::new() };
        let m = match engine.build_within(&doc.tagged_solid_of(id).unwrap(), crate::worker_failures::GATE_WAIT) {
            Ok(m) => m,
            Err(e) => {
                bad.push(format!("forced {forced}: {}", e.message));
                continue;
            }
        };
        let miss = doc.sketch_miss(id);
        let steps = [shown_step(m.shown_volume(miss).error), shown_step(m.shown_area(miss).error)];
        let [line, _, note] = read(Document::from_json(&doc.to_json()).unwrap(), id, m);
        let number = |s: &str| s.split([' ', ',']).find_map(|v| v.parse::<f64>().ok());
        let got = [number(line.split(", ").last().unwrap()), number(note.split(',').next().unwrap())];
        for j in 0..2 {
            match got[j] {
                Some(value) if (value - truth[j]).abs() <= steps[j] => {}
                _ => bad.push(format!("forced {forced} {} {:?} vs {} step {}: {line} | {note}",
                    ["volume", "area"][j], got[j], truth[j], steps[j])),
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// N-495. The named documents of review BU's third read, findings 1 and 3, held on both
/// routes: the three Boxes of 100000000 x 120000000 x 60000000 mm (they once wrote sides moved
/// by twice the wall) are refused in the cut's own words, or their volume, area and centre are
/// written within their step of the hand figures with every side where the document puts it
/// (round 3 of `shellwalls1`, N-635: the flat route builds them, "about", to two digits), and the
/// three-section Lofts `flat_3K4000T0.49` (once the whole stock, no cavity) and `flat_3K37T0.5`
/// (once 3 per cent too much area) write their volume and area within the written step of the
/// hand figures (open at both Y ends and +X: S = t(2W + D - 2t), volume HS, area
/// 2S + H(4W + 2D - 2t)).
#[test]
fn the_named_thin_shells_are_refused_or_right() {
    let mut bad = vec![];
    for (n, t) in [(2, 0.057), (3, 0.057), (3, 0.05)] {
        let k: f64 = 5_000_000.;
        let (w, h, d) = (20. * k, 24. * k, 12. * k);
        // Open at both Y ends: S = 2t(W + D) - 4t², area 2S + H(4W + 4D - 8t). Open at +X as
        // well: S = t(2W + D - 2t), area 2S + H(4W + 2D - 2t), the centre moved to -X by
        // (t/2)(W - t)(D - 2t)/S. Expanded so that nothing cancels.
        let (s, round, x) = if n == 2 {
            (2. * t * (w + d) - 4. * t * t, 4. * w + 4. * d - 8. * t, 0.)
        } else {
            let s = t * (2. * w + d - 2. * t);
            (s, 4. * w + 2. * d - 2. * t, -(t / 2.) * (w - t) * (d - 2. * t) / s)
        };
        let truth = [h * s, 2. * s + h * round, x, 12. * k, 0.];
        // The document's sides in the body's own frame, the Box about its middle.
        let inner_x = if n == 2 { vec![w / 2. - t] } else { vec![] };
        let sides = [
            [vec![-w / 2., -w / 2. + t, w / 2.], inner_x].concat(),
            vec![-h / 2., h / 2.],
            vec![-d / 2., -d / 2. + t, d / 2. - t, d / 2.],
        ];
        let (doc, id) = part(Block, n, k, t);
        for forced in [false, true] {
            let label = format!("Box {n} wall {t} forced {forced}");
            let mut engine = if forced { MeshEngine::mesh_only() } else { MeshEngine::new() };
            let m = match engine.build_within(&doc.tagged_solid_of(id).unwrap(), crate::worker_failures::GATE_WAIT) {
                Err(e) if e.message == format!("The body could not be hollowed with {t} mm walls. Try a thinner wall.") => continue,
                Err(e) => {
                    bad.push(format!("{label}: {}", e.message));
                    continue;
                }
                Ok(m) => m,
            };
            // Every face square to an axis stands on one of the document's sides, and every
            // side carries one.
            let mut carried = sides.clone().map(|v| vec![false; v.len()]);
            for (_, [a, b, c]) in m.face_triangles() {
                let [u, v] = [[0, 1, 2].map(|i| b[i] - a[i]), [0, 1, 2].map(|i| c[i] - a[i])];
                let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let length = normal.iter().map(|x| x * x).sum::<f64>().sqrt();
                let Some(i) = (0..3).find(|&i| normal[i].abs() > (1. - 1e-9) * length) else { continue };
                match sides[i].iter().position(|&side| [a, b, c].iter().all(|p| (p[i] - side).abs() < t / 100.)) {
                    Some(j) => carried[i][j] = true,
                    None => bad.push(format!("{label}: a face at {} = {}, {}, {} is on no side of {:?}", ["x", "y", "z"][i], a[i], b[i], c[i], sides[i])),
                }
            }
            for i in 0..3 {
                if carried[i].contains(&false) {
                    bad.push(format!("{label}: sides {:?} on {} carry faces {:?}", sides[i], ["x", "y", "z"][i], carried[i]));
                }
            }
            let miss = doc.sketch_miss(id);
            let c = shown_step(m.shown_centre(miss).1);
            let steps = [shown_step(m.shown_volume(miss).error), shown_step(m.shown_area(miss).error), c, c, c];
            let [line, _, note] = read(Document::from_json(&doc.to_json()).unwrap(), id, m);
            let nums = |s: &str| s.split([' ', ')', ',']).filter_map(|v| v.parse::<f64>().ok()).collect::<Vec<_>>();
            let volume = nums(line.split(", ").last().unwrap());
            let area = nums(note.split(',').next().unwrap());
            let centre = nums(note.split_once("centre (").map_or("", |x| x.1));
            let got: Vec<Option<f64>> = [volume.first(), area.first(), centre.first(), centre.get(1), centre.get(2)].map(|v| v.copied()).to_vec();
            for j in 0..5 {
                match got[j] {
                    Some(value) if (value - truth[j]).abs() <= steps[j] => {}
                    _ => bad.push(format!("{label} {} {:?} vs {} step {}: {line} | {note}",
                        ["volume", "area", "centre X", "centre Y", "centre Z"][j], got[j], truth[j], steps[j])),
                }
            }
        }
    }
    for (k, t) in [(4000., 0.49), (37., 0.5)] {
        let (w, h, d): (f64, f64, f64) = (20. * k, 24. * k, 12. * k);
        let s = t * (2. * w + d - 2. * t);
        let truth = [h * s, 2. * s + h * (4. * w + 2. * d - 2. * t)];
        let (doc, id) = part(Loft, 3, k, t);
        for forced in [false, true] {
            let mut engine = if forced { MeshEngine::mesh_only() } else { MeshEngine::new() };
            let m = match engine.build_within(&doc.tagged_solid_of(id).unwrap(), crate::worker_failures::GATE_WAIT) {
                Ok(m) => m,
                Err(e) => {
                    bad.push(format!("Loft scale {k} wall {t} forced {forced}: {}", e.message));
                    continue;
                }
            };
            let miss = doc.sketch_miss(id);
            let steps = [shown_step(m.shown_volume(miss).error), shown_step(m.shown_area(miss).error)];
            let [line, _, note] = read(Document::from_json(&doc.to_json()).unwrap(), id, m);
            let number = |s: &str| s.split([' ', ',']).find_map(|v| v.parse::<f64>().ok());
            let got = [number(line.split(", ").last().unwrap()), number(note.split(',').next().unwrap())];
            for j in 0..2 {
                match got[j] {
                    Some(value) if (value - truth[j]).abs() <= steps[j] => {}
                    _ => bad.push(format!("Loft scale {k} wall {t} forced {forced} {} {:?} vs {} step {}: {line} | {note}",
                        ["volume", "area"][j], got[j], truth[j], steps[j])),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// N-650, round 4 of `shellwalls1`: a part placed and turned in the document is written where
/// it stands, within its step and never finer than the doubles there are apart. Placed 1e13 mm
/// out, the centre was written to 0.001 where the doubles are 0.002 apart.
#[test]
fn a_shell_placed_far_and_turned_is_written_within_its_step_where_it_stands() {
    let mut bad = vec![];
    let (k, t) = (10., 0.05);
    let (w, h, d) = (20. * k, 24. * k, 12. * k);
    // Open at both Y ends and +X: the centre (t/2)(W - t)(D - 2t)/S to -X, S = t(2W + D - 2t).
    let s = t * (2. * w + d - 2. * t);
    let local = [-(t / 2.) * (w - t) * (d - 2. * t) / s, 0., 0.];
    for (place, turn) in [(0., 30.), (1e13, 0.), (1e13, 90.), (-3e13, 30.)] {
        let mut doc = Document::new();
        let i = doc.add(ShapeKind::Box);
        doc.set_shape(i, Shape::Box { width: w, height: h, depth: d });
        doc.set_position(i, [0.; 3]);
        let faces = vec![
            FacePick { point: [2. * k, h / 2., 2. * k], normal: [0., 1., 0.] },
            FacePick { point: [2. * k, -h / 2., 2. * k], normal: [0., -1., 0.] },
            FacePick { point: [w / 2., -k, 2. * k], normal: [1., 0., 0.] },
        ];
        let id = doc.shell_faces(i, t, faces).unwrap();
        doc.set_position(id, [place; 3]);
        doc.set_rotation(id, [0., 0., turn]);
        let (sin, cos) = turn.to_radians().sin_cos();
        let truth = [cos * local[0] - sin * local[1] + place, sin * local[0] + cos * local[1] + place, local[2] + place];
        for forced in [false, true] {
            let mut engine = if forced { MeshEngine::mesh_only() } else { MeshEngine::new() };
            let label = format!("placed {place} turned {turn} forced {forced}");
            let m = match engine.build_within(&doc.tagged_solid_of(id).unwrap(), crate::worker_failures::GATE_WAIT) {
                Ok(m) => m,
                Err(e) => {
                    bad.push(format!("{label}: {}", e.message));
                    continue;
                }
            };
            // The centre as the window writes it, read from its text as the first test here reads
            // it, and each coordinate's step from the same bound the writer used.
            let doubt = BodyMeasures::from_mesh(&m, doc.sketch_miss(id)).world_centre(&doc.world_matrix(id));
            let [_, _, note] = read(Document::from_json(&doc.to_json()).unwrap(), id, m);
            let written: Vec<f64> = note.split_once("centre (").map_or("", |x| x.1)
                .split([' ', ')', ',']).filter_map(|v| v.parse::<f64>().ok()).collect();
            if written.len() != 3 {
                bad.push(format!("{label}: the centre is not written in full: {note}"));
                continue;
            }
            for j in 0..3 {
                let step = shown_step(doubt[j].0.error);
                let apart = f64::from_bits(truth[j].abs().to_bits() + 1) - truth[j].abs();
                if !((written[j] - truth[j]).abs() <= step) || step < apart {
                    bad.push(format!("{label}: centre {} written {} vs {} step {step}, doubles {apart} apart: {note}", ["X", "Y", "Z"][j], written[j], truth[j]));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
