//! N-676. Round-trip the actual picks, including the two sides of the weld
//! transitions. The cap proof belongs to the builder. Here independent hand
//! figures and a line through a known interior point check what it built.
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, Plane, Segment, P3};
use solid_model::{Document, ItemId, LooseCurve, SketchPoint::At};
use std::f64::consts::{PI, SQRT_2};
use std::time::Duration;

const COVERED: &str =
    "A picked face is still covered. Try a thinner wall or choose another opening.";

fn face(point: P3, i: usize, s: f64) -> FacePick {
    let mut normal = [0.; 3];
    normal[i] = s;
    FacePick { point, normal }
}

fn recipe(k: &str, o: &str, t: f64, x: f64, y: f64) -> Option<(Document, ItemId, Vec<FacePick>)> {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    let (w, h, z) = match k {
        "small" => (20., 24., 12.),
        "big" => (96., 128., 64.),
        "L" => (40., 40., 20.),
        "lip" => (8., 6., 4.),
        "post" => (24., 24., 20.),
        "turn" => (20., 24., 20.),
        "box" | "hole" => (48., 56., 32.),
        _ => unreachable!(),
    };
    let outline = match k {
        "post" => Outline::Circle {
            center: [x, y],
            radius: 12.,
        },
        "L" => Outline::Path {
            start: [x - 20., y - 20.],
            segments: [
                [x + 20., y - 20.],
                [x + 20., y - 17.],
                [x, y - 17.],
                [x, y + 20.],
                [x - 20., y + 20.],
            ]
            .map(|to| Segment::Line { to })
            .to_vec(),
        },
        "turn" => Outline::Rect {
            center: [x + 5., y + 12.],
            size: [10., 24.],
        },
        _ => Outline::Rect {
            center: [x, y],
            size: [w, h],
        },
    };
    d.sketch_add(sk, outline)?;
    let id = if k == "turn" {
        let a = d
            .sketch_add_curve(
                sk,
                LooseCurve::Line {
                    a: At([x, y - 2.]),
                    b: At([x, y + 26.]),
                },
            )
            .ok()?;
        d.revolve_about(sk, a, 360.).ok()?
    } else {
        d.extrude(sk, z)?
    };
    let id = match k {
        "post" => d.chamfer(id, 1.5, vec![[x + 12., y, 20.]])?,
        "small" => d.fillet(id, 2., vec![[x - 10., y, 12.]])?,
        "big" => d.fillet(id, 16., vec![[x, y - 64., 64.]])?,
        "lip" => d.chamfer(
            id,
            1.2,
            vec![
                [x + 4., y - 3., 2.],
                [x, y - 3., 0.],
                [x - 4., y - 3., 2.],
                [x, y - 3., 4.],
            ],
        )?,
        "hole" => d.hole(id, 8., None, face([x, y, z], 2, 1.))?,
        _ => id,
    };
    let u = match k {
        "hole" => x + 14.,
        "L" => x - 10.,
        _ => x,
    };
    let (a, b) = match k {
        "turn" => (
            face([x + 0.8, y, 0.], 1, -1.),
            face([x + 0.8, y + 24., 0.], 1, 1.),
        ),
        "small" | "lip" => (
            face([x, y - h / 2., z / 2.], 1, -1.),
            face([x, y + h / 2., z / 2.], 1, 1.),
        ),
        "big" => (
            face([x - w / 2., y, z / 2.], 0, -1.),
            face([x + w / 2., y, z / 2.], 0, 1.),
        ),
        _ => (face([u, y, 0.], 2, -1.), face([u, y, z], 2, 1.)),
    };
    let open = match o {
        "lo" => vec![a],
        "hi" => vec![b],
        "both" => vec![a, b],
        "side" => vec![face(
            [x + w / 2., if k == "L" { y - 18.5 } else { y }, z / 2.],
            0,
            1.,
        )],
        _ => panic!(),
    };
    let root = d.shell_faces(id, t, open.clone())?;
    Some((Document::from_json(&d.to_json()).ok()?, root, open))
}

fn ray(m: &Mesh, f: FacePick, du: f64, dv: f64) -> Vec<f64> {
    let i = f.normal.iter().position(|x| x.abs() > 0.9).unwrap();
    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
    let x = f.point[j] + du;
    let y = f.point[k] + dv;
    let mut hits = vec![];
    for (_, [a, b, c]) in m.face_triangles() {
        let det = (b[j] - a[j]) * (c[k] - a[k]) - (b[k] - a[k]) * (c[j] - a[j]);
        if det.abs() < 1e-16 {
            continue;
        }
        let u = ((x - a[j]) * (c[k] - a[k]) - (y - a[k]) * (c[j] - a[j])) / det;
        let v = ((b[j] - a[j]) * (y - a[k]) - (b[k] - a[k]) * (x - a[j])) / det;
        if u >= -1e-10 && v >= -1e-10 && u + v <= 1. + 1e-10 {
            hits.push((f.point[i] - a[i] - u * (b[i] - a[i]) - v * (c[i] - a[i])) * f.normal[i]);
        }
    }
    hits.sort_by(f64::total_cmp);
    hits.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    hits
}

// Closed volume, closed area and the area to remove from BOTH skins at
// openings. Inset a section, then shorten its prism once per kept end.
fn layer(stock: &str, pick: &str, u: f64) -> (f64, f64, f64) {
    let n = if pick == "both" { 2. } else { 1. };
    let height = |h: f64| h - (2. - n) * u;
    let prism = |s: f64, p: f64, h: f64| (s * h, 2. * s + p * h, n * s);
    match stock {
        "post" => {
            let r = 12. - u;
            // The sloping plane moves sqrt(2) u, the cylinder u. Integrate
            // the frustum only to its tip if the wall reaches the axis.
            let c = (1.5 + (SQRT_2 - 1.) * u - if pick == "lo" { u } else { 0. }).max(0.);
            let b = (r - c).max(0.);
            let h = height(20.) - c;
            let mouth = if pick == "lo" { r * r } else { b * b };
            (
                PI * (r * r * h + (r * r * r - b * b * b) / 3.),
                PI * (2. * r * h + SQRT_2 * (r * r - b * b) + r * r + b * b),
                PI * mouth,
            )
        }
        "lip" => {
            let w = 8. - 2. * u;
            let d = 4. - 2. * u;
            let c = (1.2 + (SQRT_2 - 1.) * u - if pick == "hi" { u } else { 0. }).max(0.);
            let h = height(6.) - c;
            let g = c.min(d / 2.);
            let top = (w - 2. * g) * (d - 2. * g);
            let mouth = if pick == "lo" {
                top
            } else if pick == "hi" {
                w * d
            } else {
                top + w * d
            };
            // Integrate (w-2z)(d-2z) and the sloping perimeter.
            (
                w * d * (h + g) - (w + d) * g * g + 4. * g * g * g / 3.,
                2. * (w + d) * h + 2. * SQRT_2 * ((w + d) * g - 2. * g * g) + w * d + top,
                mouth,
            )
        }
        "turn" => prism(PI * (10. - u).powi(2), 2. * PI * (10. - u), height(24.)),
        "L" => {
            let w = 20. - 2. * u;
            let h = 40. - 2. * u;
            let neck = (3. - 2. * u).max(0.);
            let arm = if neck == 0. {
                0.
            } else if pick == "side" {
                20. + u
            } else {
                20.
            };
            let section = w * h + neck * arm;
            let perimeter = 2. * (w + h + arm);
            if pick == "side" {
                (section * w, 2. * section + w * perimeter, neck * w)
            } else {
                prism(section, perimeter, height(20.))
            }
        }
        _ => {
            let (w, d, h, r) = match stock {
                "small" => (20., 12., 24., 2.),
                "big" => (128., 64., 96., 16.),
                "box" if pick == "side" => (56., 32., 48., 0.),
                "box" | "hole" => (48., 56., 32., 0.),
                _ => unreachable!(),
            };
            let r = (r - u).max(0.);
            let bore = if stock == "hole" { 4. + u } else { 0. };
            let s = (w - 2. * u) * (d - 2. * u) - (1. - PI / 4.) * r * r - PI * bore * bore;
            let p = 2. * (w + d - 4. * u) - (2. - PI / 2.) * r + 2. * PI * bore;
            prism(s, p, height(h))
        }
    }
}

fn check(k: &str, o: &str, t: f64, x: f64, y: f64) {
    let case = format!("{k} {o} wall {t} at ({x},{y})");
    let (d, id, open) = recipe(k, o, t, x, y)
        .or_else(|| {
            // Sketch point creation stops at 1e8. Reopen legacy coordinates
            // at the limit, as in shell_documents::stock. Only the L and the
            // Revolve need this. The large numbers are sketch points and picks.
            if !matches!(k, "L" | "turn") || x.abs().max(y.abs()) != 1e8 {
                return None;
            }
            let (d, id, mut open) = recipe(k, o, t, x / 2., y / 2.)?;
            let mut text = d.to_json();
            for sign in [-1., 1.] {
                for delta in [
                    -20., -18.5, -17., -10., -2., 0., 0.8, 5., 10., 12., 20., 24., 26.,
                ] {
                    let p = sign * 5e7 + delta;
                    text = text.replace(&format!("{p:?}"), &format!("{:?}", p + sign * 5e7));
                }
            }
            for f in &mut open {
                f.point[0] += x / 2.;
                f.point[1] += y / 2.;
            }
            Some((Document::from_json(&text).ok()?, id, open))
        })
        .unwrap_or_else(|| panic!("{case}"));
    let built =
        MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120));
    if (k == "L" && o == "side" && t >= 1.5) || (k == "lip" && o != "hi" && t == 1.) {
        let Err(e) = built else {
            panic!("{case} returned a body")
        };
        assert_eq!(e.message, COVERED, "{case}");
        return;
    }
    if o == "both" && (k == "post" || (x != 0. && matches!(k, "hole" | "turn" | "small"))) {
        let Err(e) = built else {
            panic!("{case} gained support, check both mouths")
        };
        assert_eq!(
            e.message, "This curved multi-opening shell needs the exact kernel.",
            "{case}"
        );
        return;
    }
    let m = built.unwrap_or_else(|e| panic!("{case} {}", e.message));
    let (v, a, _) = layer(k, o, 0.);
    let (iv, ia, mouth) = layer(k, o, t);
    let miss = d.sketch_miss(id);
    for (r, hand) in [
        (m.shown_volume(miss), v - iv),
        (m.shown_area(miss), a + ia - 2. * mouth),
    ] {
        assert!((r.value - hand).abs() <= r.error, "{case} {r:?} vs {hand}");
    }
    for p in open {
        let depths = ray(&m, p, 0.0137, -0.0133);
        assert!(
            !depths.iter().any(|&d| d >= -1e-5 && d <= t * 1.1),
            "{case} {depths:?}"
        );
    }
}

#[test]
fn signed_placements_and_weld_transitions() {
    for (stock, pick, t) in [
        ("post", "lo", 2.),
        ("small", "hi", 1.),
        ("big", "hi", 8.),
        ("L", "side", 2.),
        ("lip", "lo", 1.),
        ("turn", "hi", 2.),
        ("box", "hi", 2.),
        ("hole", "hi", 2.),
    ] {
        check(stock, pick, t, 0., 0.);
        for p in [
            100_000.,
            1e6,
            3.5e6,
            3_582_578.5,
            3_582_579.,
            1e7,
            1.7e7,
            2e7,
            5e7,
            1e8,
        ] {
            for (x, y) in [(p, 0.), (0., p), (p, p), (-p, 0.), (0., -p), (-p, -p)] {
                check(stock, pick, t, x, y);
            }
        }
    }
    // The half-mm pair on X is already in the signed list above.
    for p in [19_898_159., 19_898_160.] {
        check("post", "lo", 2., p, 0.);
    }
    for p in [2_097_142., 2_097_143.] {
        for x in [0., p] {
            check("post", "lo", 2., x, p);
        }
    }
    for p in [1_255_154., 9_724_432., 23_036_133.] {
        for x in [p, p + 1.] {
            check("small", "hi", 1., x, 0.);
        }
    }
    for p in [15_989_868., 38_950_398., 17_959_834.] {
        for y in [p, p + 1.] {
            check("big", "hi", 8., 0., -y);
        }
    }
}

#[test]
fn openings_by_stock_and_wall() {
    for k in ["post", "small", "big", "box", "hole", "L", "lip", "turn"] {
        for x in [0., 1e7] {
            for t in [0.5, 2., 8.] {
                if (k == "small" && t == 8.) || (k == "lip" && t >= 2.) {
                    continue;
                }
                for o in ["lo", "hi", "both", "side"] {
                    if o == "side" && !matches!(k, "L" | "box") {
                        continue;
                    }
                    // The signed list already covers these at 0 and +1e7.
                    if matches!(
                        (k, o, t),
                        ("L", "side", 2.)
                            | ("post", "lo", 2.)
                            | ("big", "hi", 8.)
                            | ("box" | "turn" | "hole", "hi", 2.)
                    ) {
                        continue;
                    }
                    check(k, o, t, x, 0.);
                }
            }
        }
    }
    for x in [0., 1e7] {
        for o in ["hi", "both"] {
            check("lip", o, 1., x, 0.);
        }
        check("small", "both", 1., x, 0.);
    }
}
fn lean(g: f64, t: f64, p: f64) {
    let mut doc = Document::new();
    let (x, y, z) = (p, -p * 0.61803, p * 0.2971);
    let mut sections = Vec::new();
    for j in [0., 1.] {
        let at = [x + 10. * g * j, y, z + 25. * g * j];
        let sk = doc.add_sketch_placed(Plane::Xy, at, [0.; 3]).unwrap();
        let pts = [
            [-15., -15.],
            [15., -15.],
            [15., 5.],
            [5., 5.],
            [5., 15.],
            [-15., 15.],
        ]
        .map(|q| q.map(|c| c * g));
        doc.try_sketch_add(
            sk,
            Outline::Path {
                start: pts[0],
                segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
            },
        )
        .unwrap();
        sections.push(sk);
    }
    let loft = doc.loft(&sections).unwrap();
    let pick = FacePick {
        point: [x + 2.5 * g, y - 7.5 * g, z + 25. * g],
        normal: [0., 0., 1.],
    };
    let id = doc.shell(loft, t, Some(pick)).unwrap();
    let d = Document::from_json(&doc.to_json()).unwrap();
    let s = d.tagged_solid_of(id).unwrap();
    // Each horizontal slice is a square less the same 10g square notch.
    // The leaning walls travel sqrt(1 + (10/25)^2) per unit rise.
    let stretch = 1_f64.hypot(0.4);
    let side = 30. * g;
    let height = 25. * g;
    let area = 800. * g * g;
    let inner = (side - 2. * t * stretch) * (side - 2. * t) - 100. * g * g;
    let v = area * height - inner * (height - t);
    let walls = |u: f64| 2. * (side - 2. * u * stretch + stretch * (side - 2. * u));
    let a = 2. * area + height * walls(0.) + (height - t) * walls(t);
    let m = MeshEngine::new()
        .build_within(&s, Duration::from_secs(120))
        .unwrap();
    for (r, h) in [(m.shown_volume(0.), v), (m.shown_area(0.), a)] {
        assert!(
            (r.shown() - h).abs() <= solid_engine::shown_step(r.error),
            "{g} {t} {p} {h} {r:?}"
        );
    }
}
#[test]
fn equal_l_lofts_open_at_the_top() {
    for (g, t) in [(1., 0.5), (10., 0.05), (100., 0.05)] {
        for p in [0., 98_765_432.1] {
            lean(g, t, p);
        }
    }
}

#[test]
fn stock_and_shell_each_pay_for_the_trip_even_on_reuse() {
    let x = 90_000_000.;
    let t = 0.057;
    let (mut d, id, _) = recipe("box", "hi", t, x, 0.).unwrap();
    let back = d
        .mirror_with_mode(id, solid_engine::Plane3::Yz, x / 2., false, true)
        .unwrap();
    let d = Document::from_json(&d.to_json()).unwrap();
    let (v, a, _) = layer("box", "hi", 0.);
    let (iv, ia, mouth) = layer("box", "hi", t);
    let area = a + ia - 2. * mouth;
    let mut engine = MeshEngine::mesh_only();
    for root in [id, back, id] {
        let s = d.tagged_solid_of(root).unwrap();
        let m = engine.build_within(&s, Duration::from_secs(120)).unwrap();
        let volume = m.shown_volume(0.);
        // The stock goes there and the shell comes back. Each is at least
        // x-24 from zero at one end of its move (N-650).
        let rounding = 3_f64.sqrt() * f64::EPSILON / 2. * (x - 24.);
        assert!(volume.error >= rounding * (a + area), "{root:?} {volume:?}");
        for (r, hand) in [(volume, v - iv), (m.shown_area(0.), area)] {
            assert!(
                (r.shown() - hand).abs() <= solid_engine::shown_step(r.error),
                "{root:?} {r:?} vs {hand}"
            );
        }
    }
}

// Integrate rectangular sections between the two end planes. The
// middle Loft section is on the same four supports as both ends.
fn rectangular_loft(wall: f64) -> (f64, f64) {
    let x = (7_f64 / 40.).hypot(1.);
    let z = (3.5_f64 / 40.).hypot(1.);
    let dimensions = |y: f64| {
        let r = 8. + 7. * y / 40.;
        (2. * (r - wall * x), r - 2. * wall * z)
    };
    let h = 40. - wall;
    let (a, b) = dimensions(wall);
    let (c, d) = dimensions(40.);
    // Simpson's rule is exact for the quadratic cross-sectional area.
    let v = h * (a * b + (a + c) * (b + d) + c * d) / 6.;
    let sides = h * ((a + c) * z + (b + d) * x);
    // The inner top is a hole in the outer top.
    let area = a * b + sides + if wall == 0. { c * d } else { -c * d };
    (v, area)
}

/// DQ. The convex inset now opens the Loft. The short arm stays covered.
#[test]
fn rectangular_loft_opens_and_closed_short_arm_stays_covered() {
    let (volume, area) = rectangular_loft(0.);
    for k in [1., 2.] {
        for t in [1.1, 1.6] {
            let mut d = Document::new();
            let sections = [(0., 8.), (20., 11.5), (40., 15.)].map(|(y, r)| {
                let id = d.add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3]).unwrap();
                d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [2. * r * k, r * k] }).unwrap();
                id
            });
            let stock = d.loft(&sections).unwrap();
            let pick = face([3. * k, 40. * k, 2. * k], 1, 1.);
            let id = d.shell(stock, t * k, Some(pick)).unwrap();
            let mesh = MeshEngine::mesh_only()
                .build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
                .unwrap();
            let (air, inside) = rectangular_loft(t);
            let expected = [(volume - air) * k.powi(3), (area + inside) * k.powi(2)];
            let readings = [mesh.shown_volume(0.), mesh.shown_area(0.)];
            for (i, raw) in [mesh.volume, mesh.area].into_iter().enumerate() {
                let step = solid_engine::shown_step(readings[i].error);
                let shown = readings[i].readable(None).unwrap();
                let written = format!("{shown:.3}").parse::<f64>().unwrap();
                assert!((raw - expected[i]).abs() < 1e-6 && (written - expected[i]).abs() <= step,
                    "Loft scale {k} wall {t}: {raw}, wrote {written} at {step}, expected {expected:?}");
            }
            eprintln!("LOFT\t{k}\t{t}\t{}\t{}\t{}\t{}\t{:?}",mesh.volume,mesh.area,expected[0],expected[1],readings);
            let hits = ray(&mesh, pick, 0., 0.);
            assert_eq!(hits.len(), 2, "{hits:?}");
            assert!((hits[0] - (40. - t) * k).abs() < 1e-6 && (hits[1] - 40. * k).abs() < 1e-6);
        }
    }
    // The 3 mm arm cannot fit two 2 mm walls. The leg still has a cavity.
    let (d, id, _) = recipe("L", "side", 2., 0., 0.).unwrap();
    let err = MeshEngine::mesh_only()
        .build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
        .err()
        .expect("expected the arm to stay covered");
    assert_eq!(err.message, COVERED);
}
