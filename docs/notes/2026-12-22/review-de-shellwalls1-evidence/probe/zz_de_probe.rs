//! Review DE probe (copied temporarily into crates/model/tests/ when running, removed after).
use solid_engine::{
    rounded_within, shown_step, BoolMode, Engine, FacePick, Mesh, MeshEngine, Outline, Plane,
    Plane3, Profile, Segment, Solid,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

fn out(var: &str, line: &str) {
    let path = std::env::var(var).unwrap();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(f, "{line}").unwrap();
    f.flush().unwrap();
}

fn path(points: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: points[0],
            segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

fn engine(name: &str) -> MeshEngine {
    if name == "new" {
        MeshEngine::new()
    } else {
        MeshEngine::mesh_only()
    }
}

fn ask(e: &mut MeshEngine, s: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    e.build_within(s, Duration::from_secs(120))
}

fn fmt_figs(m: &Mesh, sketch_miss: f64) -> String {
    let v = m.shown_volume(sketch_miss);
    let a = m.shown_area(sketch_miss);
    let (c, ce) = m.shown_centre(sketch_miss);
    let sz = m.shown_size(sketch_miss);
    format!(
        "exact={} V={:?} Ve={:?} Vw={:?} Vs={:?} A={:?} Ae={:?} Aw={:?} As={:?} C={:?},{:?},{:?} Ce={:?} Cw={:?},{:?},{:?} Cs={:?} S={:?},{:?},{:?} Se={:?},{:?},{:?} tris={}",
        m.exact,
        v.value, v.error, rounded_within(v.value, v.error), shown_step(v.error),
        a.value, a.error, rounded_within(a.value, a.error), shown_step(a.error),
        c[0], c[1], c[2], ce,
        rounded_within(c[0], ce), rounded_within(c[1], ce), rounded_within(c[2], ce), shown_step(ce),
        sz[0].value, sz[1].value, sz[2].value,
        sz[0].error, sz[1].error, sz[2].error,
        m.face_triangles().count(),
    )
}

fn describe_with_sides(m: &Mesh, t: f64) -> String {
    let mut s = fmt_figs(m, 0.);
    let mut verts: Vec<[u64; 3]> = vec![];
    let mut tris = String::new();
    for (_, tri) in m.face_triangles() {
        let ids = tri.map(|pt| {
            let key = pt.map(|x| (x + 0.).to_bits());
            match verts.iter().position(|v| *v == key) {
                Some(i) => i,
                None => {
                    verts.push(key);
                    verts.len() - 1
                }
            }
        });
        tris += &format!("{},{},{};", ids[0], ids[1], ids[2]);
    }
    let _ = t;
    s += " verts=";
    for v in &verts {
        s += &format!(
            "{:?},{:?},{:?};",
            f64::from_bits(v[0]),
            f64::from_bits(v[1]),
            f64::from_bits(v[2])
        );
    }
    s += &format!(" tri={tris}");
    s
}

// ---------- Item 1: replay Review CW's cases (G3, G1) and combine document ----------

fn cw_stock(kind: &str, g: f64, arm: f64) -> (Solid, Vec<(&'static str, FacePick)>) {
    let f = |point: [f64; 3], normal: [f64; 3]| FacePick { point, normal };
    match kind {
        "Block" => {
            let s = [20. * g, 24. * g, 12. * g];
            let mut picks = vec![];
            for (i, name) in ["+x", "-x", "+y", "-y", "+z", "-z"].into_iter().enumerate() {
                let mut n = [0.; 3];
                n[i / 2] = if i % 2 == 0 { 1. } else { -1. };
                let mut p = [0.1 * s[0], 0.1 * s[1], 0.1 * s[2]];
                p[i / 2] = n[i / 2] * s[i / 2] / 2.;
                picks.push((name, f(p, n)));
            }
            (Solid::Box { size: s }, picks)
        }
        "L" => {
            let (x, y, h) = (40. * g, 30. * g, 20. * g);
            let c = arm * g;
            let profile = path(&[[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]]);
            (
                Solid::Extrude { profile, plane: Plane::Xy, height: 2. * h, both: true },
                vec![
                    ("+z", f([-x / 2., 0., h], [0., 0., 1.])),
                    ("-z", f([-x / 2., 0., -h], [0., 0., -1.])),
                    ("+x", f([x, -y + c / 2., 0.], [1., 0., 0.])),
                ],
            )
        }
        "edge" => {
            let (x, y, z) = (40. * g, 30. * g, 20. * g);
            let c = 10. * g;
            (
                Solid::Chamfer {
                    solid: Box::new(Solid::Box { size: [2. * x, 2. * y, 2. * z] }),
                    size: c,
                    edges: vec![[x, y, 0.]],
                },
                vec![
                    ("+z", f([-x / 2., 0., z], [0., 0., 1.])),
                    ("-z", f([-x / 2., 0., -z], [0., 0., -1.])),
                ],
            )
        }
        "draft" => {
            let (x, y, z) = (40. * g, 30. * g, 20. * g);
            let c = 10. * g;
            (
                Solid::DraftedExtrude {
                    profile: Profile {
                        outlines: vec![Outline::Rect { center: [0., 0.], size: [2. * x, 2. * y] }],
                    },
                    plane: Plane::Xy,
                    height: 2. * z,
                    both: false,
                    draft: (c / (2. * z)).atan().to_degrees(),
                },
                vec![
                    ("-z", f([0., 0., 0.], [0., 0., -1.])),
                    ("+z", f([0., 0., 2. * z], [0., 0., 1.])),
                ],
            )
        }
        _ => panic!("stock {kind}"),
    }
}

fn moved(p: FacePick, at: [f64; 3]) -> FacePick {
    FacePick { point: [0, 1, 2].map(|k| p.point[k] + at[k]), ..p }
}
fn mirrored(p: FacePick, o: f64) -> FacePick {
    FacePick {
        point: [2. * o - p.point[0], p.point[1], p.point[2]],
        normal: [-p.normal[0], p.normal[1], p.normal[2]],
    }
}

fn cw_recipe(
    form: &str,
    kind: &str,
    g: f64,
    arm: f64,
    t: f64,
    open: &[&str],
    at: [f64; 3],
    o: f64,
    keep: bool,
) -> Solid {
    let (s, picks) = cw_stock(kind, g, arm);
    let chosen: Vec<FacePick> = open
        .iter()
        .map(|name| picks.iter().find(|p| p.0 == *name).unwrap().1)
        .collect();
    let placed = Solid::Placed { solid: Box::new(s.clone()), position: at, rotation: [0.; 3] };
    match form {
        "in" => Solid::Shell {
            solid: Box::new(placed),
            thickness: t,
            open: chosen.iter().map(|&p| moved(p, at)).collect(),
        },
        "after" => Solid::Placed {
            solid: Box::new(Solid::Shell { solid: Box::new(s), thickness: t, open: chosen }),
            position: at,
            rotation: [0.; 3],
        },
        "mshell" => Solid::Mirror {
            solid: Box::new(Solid::Shell {
                solid: Box::new(placed),
                thickness: t,
                open: chosen.iter().map(|&p| moved(p, at)).collect(),
            }),
            plane: Plane3::Yz,
            offset: o,
            keep,
        },
        "smirror" => Solid::Shell {
            solid: Box::new(Solid::Mirror {
                solid: Box::new(placed),
                plane: Plane3::Yz,
                offset: o,
                keep: false,
            }),
            thickness: t,
            open: chosen.iter().map(|&p| mirrored(moved(p, at), o)).collect(),
        },
        _ => panic!("form {form}"),
    }
}

#[test]
fn de_cw_replay() {
    let Ok(cases) = std::env::var("DE_CW_CASES") else { return };
    for line in std::fs::read_to_string(cases).unwrap().lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let num = |i: usize| w[i].parse::<f64>().unwrap();
        let (id, en, form, kind) = (w[0], w[1], w[2], w[3]);
        let (g, arm, t) = (num(4), num(5), num(6));
        let open: Vec<&str> = if w[7] == "-" { vec![] } else { w[7].split(',').collect() };
        let at = [num(8), num(9), num(10)];
        let (o, keep) = (num(11), w[12] == "1");
        out("DE_OUT", &format!("CASE {line}"));
        let s = cw_recipe(form, kind, g, arm, t, &open, at, o, keep);
        let r = ask(&mut engine(en), &s);
        let res = match r {
            Ok(m) => format!("built {}", describe_with_sides(&m, t)),
            Err(e) => format!("refused msg={:?}", e.message),
        };
        out("DE_OUT", &format!("RES {id} {res}"));
    }
}

#[test]
fn de_cw_combine() {
    if std::env::var("DE_CW_COMBINE").is_err() {
        return;
    }
    for (g, p, t) in [
        (10., -334664010.61363024, 0.05),
        (10., -334664010.6, 0.05),
        (10., 458489695.77067345, 0.05),
        (10., 3.3e7, 0.05),
        (10., 1e7, 0.05),
        (1000., 4.5848969577067345e10, 0.05),
    ] {
        let mut d = Document::new();
        let i = d.add(ShapeKind::Box);
        d.set_shape(i, Shape::Box { width: 20. * g, height: 24. * g, depth: 12. * g });
        d.set_position(i, [0.; 3]);
        let faces = vec![
            FacePick { point: [2. * g, 12. * g, 2. * g], normal: [0., 1., 0.] },
            FacePick { point: [2. * g, -12. * g, 2. * g], normal: [0., -1., 0.] },
        ];
        let sh = d.shell_faces(i, t, faces).unwrap();
        d.set_position(sh, [p; 3]);
        let j = d.add(ShapeKind::Box);
        d.set_shape(j, Shape::Box { width: 1., height: 1., depth: 1. });
        d.set_position(j, [p + 10. * g + 2., p, p]);
        let both = d.combine(CombineMode::Union, &[sh, j]).unwrap();
        let saved = Document::from_json(&d.to_json()).unwrap();
        let solid = saved.tagged_solid_of(both).unwrap();
        for en in ["new", "mesh"] {
            let r = ask(&mut engine(en), &solid);
            let res = match r {
                Ok(m) => format!("built {}", fmt_figs(&m, saved.sketch_miss(both))),
                Err(e) => format!("refused msg={:?}", e.message),
            };
            out("DE_OUT", &format!("COMB g={g} p={p:?} t={t} {en} {res}"));
        }
    }
}

// ---------- Item 2: check if shown_centre floor is reachable alone ----------

#[test]
fn de_floor_check() {
    if std::env::var("DE_FLOOR").is_err() {
        return;
    }
    // Try an exact Extrude sketched far out (no Place, no Mirror) to see if exact builds it.
    for x in [1e5, 1e6, 1e7, 1e8, 1e10, 1e12, 4.398046511104e12, 8.796093022208e12] {
        for w in [20., 1e4, 1e5, 2e6] {
            let prof = Profile {
                outlines: vec![Outline::Rect { center: [x, 0.], size: [w, w] }],
            };
            let s = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 100., both: true };
            for en in ["new", "mesh"] {
                let r = ask(&mut engine(en), &s);
                let line = match r {
                    Ok(m) => {
                        let v = m.shown_volume(0.);
                        let (c, ce) = m.shown_centre(0.);
                        let apart = f64::EPSILON * c.iter().fold(0., |a: f64, b| a.max(b.abs()));
                        format!(
                            "x={x:?} w={w:?} {en} built exact={} V={:?} Ve={:?} C={:?} Ce={:?} apart={:?}",
                            m.exact, v.value, v.error, c, ce, apart
                        )
                    }
                    Err(e) => format!("x={x:?} w={w:?} {en} refused {:?}", e.message),
                };
                out("DE_OUT", &line);
            }
        }
    }
}

// ---------- Item 3: cells route 12 km L + side steps ----------

#[test]
fn de_cells_probe() {
    if std::env::var("DE_CELLS").is_err() {
        return;
    }
    let places: &[(&str, [f64; 3])] = &[
        ("origin", [0., 0., 0.]),
        ("12km", [12345.678, -2345.6, 777.7]),
        ("12km_neg", [-12345.678, 2345.6, -777.7]),
        ("pi_km", [31415.926535, -27182.81828, 14142.13562]),
        ("1e6_nonmult", [1234567.89, -987654.321, 555555.555]),
        ("1e8_nonmult", [123456789.123, -87654321.456, 33333333.789]),
        ("small_irr", [13.719, -7.311, 2.917]),
        ("1e5_diag", [100000.123, 100000.456, 100000.789]),
    ];
    let walls = [0.05, 0.052, 0.055, 0.057, 0.059, 0.06];
    // Shapes: L (standard 80x60x40 arm 20), L_sq (40x40x40 arm 20 so sides are exact squares!),
    // T (80x60x40 stem 20), U (80x60x40 notch 20x20), Block (20x24x12), six (hex bevel).
    let make_stock = |kind: &str, g: f64| -> (Solid, Vec<FacePick>) {
        match kind {
            "L" => {
                let (x, y, c, h) = (40. * g, 30. * g, 20. * g, 20. * g);
                let prof = path(&[[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]]);
                (
                    Solid::Extrude { profile: prof, plane: Plane::Xy, height: 2. * h, both: true },
                    vec![
                        FacePick { point: [-x / 2., 0., h], normal: [0., 0., 1.] },
                        FacePick { point: [-x / 2., 0., -h], normal: [0., 0., -1.] },
                    ],
                )
            }
            "L_sq" => {
                let (x, y, c, h) = (20. * g, 20. * g, 20. * g, 20. * g);
                let prof = path(&[[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]]);
                (
                    Solid::Extrude { profile: prof, plane: Plane::Xy, height: 2. * h, both: true },
                    vec![
                        FacePick { point: [-x / 2., 0., h], normal: [0., 0., 1.] },
                        FacePick { point: [-x / 2., 0., -h], normal: [0., 0., -1.] },
                    ],
                )
            }
            "T" => {
                let (x, y, c, h) = (40. * g, 30. * g, 20. * g, 20. * g);
                let prof = path(&[
                    [-x, -y], [0., -y], [0., -c / 2.], [x, -c / 2.],
                    [x, c / 2.], [0., c / 2.], [0., y], [-x, y],
                ]);
                (
                    Solid::Extrude { profile: prof, plane: Plane::Xy, height: 2. * h, both: true },
                    vec![
                        FacePick { point: [-x / 2., 0., h], normal: [0., 0., 1.] },
                        FacePick { point: [-x / 2., 0., -h], normal: [0., 0., -1.] },
                    ],
                )
            }
            "U" => {
                let (x, y, h) = (40. * g, 30. * g, 20. * g);
                let prof = path(&[
                    [-x, -y], [x, -y], [x, y], [10. * g, y],
                    [10. * g, 0.], [-10. * g, 0.], [-10. * g, y], [-x, y],
                ]);
                (
                    Solid::Extrude { profile: prof, plane: Plane::Xy, height: 2. * h, both: true },
                    vec![
                        FacePick { point: [-25. * g, 0., h], normal: [0., 0., 1.] },
                        FacePick { point: [-25. * g, 0., -h], normal: [0., 0., -1.] },
                    ],
                )
            }
            "Block" => {
                let (w, h, d) = (20. * g, 24. * g, 12. * g);
                (
                    Solid::Box { size: [w, h, d] },
                    vec![
                        FacePick { point: [2. * g, h / 2., 2. * g], normal: [0., 1., 0.] },
                        FacePick { point: [2. * g, -h / 2., 2. * g], normal: [0., -1., 0.] },
                    ],
                )
            }
            _ => unreachable!(),
        }
    };
    for kind in ["L", "L_sq", "T", "U", "Block"] {
        for g in [1., 10., 100.] {
            for &t in &walls {
                for nopen in [1usize, 2] {
                    for &(pname, place) in places {
                        // Keep the sweep focused: full grid for L/T/U at g=1,100; subset for others
                        if kind == "Block" && g == 10. { continue; }
                        if kind == "U" && g == 10. { continue; }
                        let (base, picks) = make_stock(kind, g);
                        let placed = if place == [0.; 3] {
                            base
                        } else {
                            Solid::Placed { solid: Box::new(base), position: place, rotation: [0.; 3] }
                        };
                        let open: Vec<FacePick> = picks[..nopen].iter().map(|&p| moved(p, place)).collect();
                        let s = Solid::Shell { solid: Box::new(placed), thickness: t, open };
                        let engines: &[&str] = if pname == "12km" || pname == "pi_km" || pname == "1e6_nonmult" {
                            &["mesh", "new"]
                        } else {
                            &["mesh"]
                        };
                        for &en in engines {
                            let r = ask(&mut engine(en), &s);
                            let res = match r {
                                Ok(m) => format!("built {}", fmt_figs(&m, 0.)),
                                Err(e) => format!("refused msg={:?}", e.message),
                            };
                            out("DE_OUT", &format!("CELLS kind={kind} g={g} t={t} n={nopen} place={pname} at={place:?} en={en} {res}"));
                        }
                    }
                }
            }
        }
    }
}

// ---------- Item 4: trying to break removed Pattern & Boolean counting ----------

fn make_box_or_shell(d: &mut Document, g: f64, t: f64, n: usize) -> ItemId {
    let i = d.add(ShapeKind::Box);
    d.set_shape(i, Shape::Box { width: 20. * g, height: 24. * g, depth: 12. * g });
    d.set_position(i, [0.; 3]);
    if n == 0 {
        return i;
    }
    let faces = [
        FacePick { point: [2. * g, 12. * g, 2. * g], normal: [0., 1., 0.] },
        FacePick { point: [2. * g, -12. * g, 2. * g], normal: [0., -1., 0.] },
        FacePick { point: [10. * g, -1. * g, 2. * g], normal: [1., 0., 0.] },
    ];
    d.shell_faces(i, t, faces[..n].to_vec()).unwrap()
}

#[test]
fn de_removed_probe() {
    if std::env::var("DE_REMOVED").is_err() {
        return;
    }
    let g = 10.; // 200 x 240 x 120
    let t = 0.05;
    for p in [3.35e8, 4.5848969577067345e10, 5.5e12] {
        for n in [2usize, 3] {
            let mut cases: Vec<(String, Document, ItemId)> = vec![];

            // 1a. Pattern of 2 copies (one copy far from seed at p along X)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                cases.push((format!("pat_lin_2 n={n} p={p:e}"), d, pat));
            }

            // 1b. Pattern of 2 copies, then CUT away the seed at origin -> ONLY copy 1 at p remains!
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                let eraser = d.add(ShapeKind::Box);
                d.set_shape(eraser, Shape::Box { width: 400., height: 400., depth: 400. });
                d.set_position(eraser, [0., 0., 0.]);
                let only_far = d.combine(CombineMode::Cut, &[pat, eraser]).unwrap();
                cases.push((format!("pat_cut_seed n={n} p={p:e}"), d, only_far));
            }

            // 1c. Circular Pattern of 2 copies about [p/2, 0, 0] (turn 90 deg) then Cut away seed!
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Circular { axis: Axis::Z, center: [p / 2., 0., 0.], angle: 90., count: 2 }).unwrap();
                let eraser = d.add(ShapeKind::Box);
                d.set_shape(eraser, Shape::Box { width: 400., height: 400., depth: 400. });
                d.set_position(eraser, [0., 0., 0.]);
                let only_far = d.combine(CombineMode::Cut, &[pat, eraser]).unwrap();
                cases.push((format!("pat_circ90_cut_seed n={n} p={p:e}"), d, only_far));
            }

            // 1d. Circular Pattern of 2 copies about [p/2, 0, 0] (turn 30 deg) then Cut away seed!
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Circular { axis: Axis::Z, center: [p / 2., 0., 0.], angle: 30., count: 2 }).unwrap();
                let eraser = d.add(ShapeKind::Box);
                d.set_shape(eraser, Shape::Box { width: 400., height: 400., depth: 400. });
                d.set_position(eraser, [0., 0., 0.]);
                let only_far = d.combine(CombineMode::Cut, &[pat, eraser]).unwrap();
                cases.push((format!("pat_circ30_cut_seed n={n} p={p:e}"), d, only_far));
            }

            // 2. Pattern whose seed (a feature Cut) is suppressed!
            {
                let mut d = Document::new();
                let base = make_box_or_shell(&mut d, g, t, n);
                let tool = d.add(ShapeKind::Box);
                d.set_shape(tool, Shape::Box { width: 10., height: 10., depth: 10. });
                d.set_position(tool, [0., 0., 0.]);
                let cut = d.combine(CombineMode::Cut, &[base, tool]).unwrap();
                let pat = d.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                d.set_suppressed(cut, true);
                cases.push((format!("pat_feat_suppressed n={n} p={p:e}"), d, pat));
            }

            // 3a. Combine of two bodies far apart: cube at p (STOCK) + shell at origin (TOOL)
            {
                let mut d = Document::new();
                let cube = d.add(ShapeKind::Box);
                d.set_shape(cube, Shape::Box { width: 1., height: 1., depth: 1. });
                d.set_position(cube, [p, 0., 0.]);
                let sh = make_box_or_shell(&mut d, g, t, n);
                let u = d.combine(CombineMode::Union, &[cube, sh]).unwrap();
                cases.push((format!("union_far_cube_first n={n} p={p:e}"), d, u));
            }

            // 3b. THE BOOLEAN-FRAME ROUND-TRIP ATTACK:
            // Union(cube_at_p, shell_at_0) shifts shell_at_0 to -p and back to 0 in boolean_in_stock_frame!
            // Then Cut(union, eraser_at_p) deletes cube_at_p, leaving ONLY shell at origin!
            {
                let mut d = Document::new();
                let cube = d.add(ShapeKind::Box);
                d.set_shape(cube, Shape::Box { width: 1., height: 1., depth: 1. });
                d.set_position(cube, [p, 0., 0.]);
                let sh = make_box_or_shell(&mut d, g, t, n);
                let u = d.combine(CombineMode::Union, &[cube, sh]).unwrap();
                let eraser = d.add(ShapeKind::Box);
                d.set_shape(eraser, Shape::Box { width: 4., height: 4., depth: 4. });
                d.set_position(eraser, [p, 0., 0.]);
                let back = d.combine(CombineMode::Cut, &[u, eraser]).unwrap();
                cases.push((format!("bool_frame_roundtrip n={n} p={p:e}"), d, back));
            }

            // 3c. Same attack on ALL 3 AXES [p, p, p]!
            {
                let mut d = Document::new();
                let cube = d.add(ShapeKind::Box);
                d.set_shape(cube, Shape::Box { width: 1., height: 1., depth: 1. });
                d.set_position(cube, [p, p, p]);
                let sh = make_box_or_shell(&mut d, g, t, n);
                let u = d.combine(CombineMode::Union, &[cube, sh]).unwrap();
                let eraser = d.add(ShapeKind::Box);
                d.set_shape(eraser, Shape::Box { width: 4., height: 4., depth: 4. });
                d.set_position(eraser, [p, p, p]);
                let back = d.combine(CombineMode::Cut, &[u, eraser]).unwrap();
                cases.push((format!("bool_frame_roundtrip_3d n={n} p={p:e}"), d, back));
            }

            // 3d. Combine(Union) of shell at 0 + cube at p (shell first)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let cube = d.add(ShapeKind::Box);
                d.set_shape(cube, Shape::Box { width: 1., height: 1., depth: 1. });
                d.set_position(cube, [p, 0., 0.]);
                let u = d.combine(CombineMode::Union, &[sh, cube]).unwrap();
                cases.push((format!("union_far_shell_first n={n} p={p:e}"), d, u));
            }

            // 4a. Cut whose tool stands far from the stock (stock=shell at 0, tool=cube at p)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let tool = d.add(ShapeKind::Box);
                d.set_shape(tool, Shape::Box { width: 10., height: 10., depth: 10. });
                d.set_position(tool, [p, 0., 0.]);
                let cut = d.combine(CombineMode::Cut, &[sh, tool]).unwrap();
                cases.push((format!("cut_far_tool n={n} p={p:e}"), d, cut));
            }

            // 4b. Cut whose stock is far (shell at p) and tool is at origin
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                d.set_position(sh, [p, p, p]);
                let tool = d.add(ShapeKind::Box);
                d.set_shape(tool, Shape::Box { width: 10., height: 10., depth: 10. });
                d.set_position(tool, [0., 0., 0.]);
                let cut = d.combine(CombineMode::Cut, &[sh, tool]).unwrap();
                cases.push((format!("cut_far_stock_origin_tool n={n} p={p:e}"), d, cut));
            }

            // 4c. Cut of shell at p by a small box beside it at p + 100 + 2 (disjoint)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                d.set_position(sh, [p, p, p]);
                let tool = d.add(ShapeKind::Box);
                d.set_shape(tool, Shape::Box { width: 1., height: 1., depth: 1. });
                d.set_position(tool, [p + 102., p, p]);
                let cut = d.combine(CombineMode::Cut, &[sh, tool]).unwrap();
                cases.push((format!("cut_far_both n={n} p={p:e}"), d, cut));
            }

            // 5a. Mirror of a Pattern (keep=false, plane at 0)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                let mir = d.mirror(pat, Plane3::Yz, 0., false).unwrap();
                cases.push((format!("mirror0_of_pat n={n} p={p:e}"), d, mir));
            }

            // 5b. Mirror of a Pattern (keep=false, plane at p/2 -> swaps 0 and p!)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                let mir = d.mirror(pat, Plane3::Yz, p / 2., false).unwrap();
                cases.push((format!("mirror_half_of_pat n={n} p={p:e}"), d, mir));
            }

            // 5c. Mirror of a Pattern (keep=true, plane at p/2)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                let mir = d.mirror(pat, Plane3::Yz, p / 2., true).unwrap();
                cases.push((format!("mirror_keep_of_pat n={n} p={p:e}"), d, mir));
            }

            // 5d. Pattern -> Cut seed -> Mirror at p/2 (brings copy from p back to 0!)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                let eraser = d.add(ShapeKind::Box);
                d.set_shape(eraser, Shape::Box { width: 400., height: 400., depth: 400. });
                d.set_position(eraser, [0., 0., 0.]);
                let only_far = d.combine(CombineMode::Cut, &[pat, eraser]).unwrap();
                let back = d.mirror(only_far, Plane3::Yz, p / 2., false).unwrap();
                cases.push((format!("pat_cut_seed_mirror_back n={n} p={p:e}"), d, back));
            }

            // 5e. Mirror(offset=0) of Circular Pattern (30 deg about [p/2, 0, 0]) -> Cut seed -> Mirror(0)
            {
                let mut d = Document::new();
                let sh = make_box_or_shell(&mut d, g, t, n);
                let pat = d.pattern(sh, PatternKind::Circular { axis: Axis::Z, center: [p / 2., 0., 0.], angle: 30., count: 2 }).unwrap();
                let mir = d.mirror(pat, Plane3::Yz, 0., false).unwrap();
                cases.push((format!("mirror0_of_circ_pat n={n} p={p:e}"), d, mir));
            }

            for (label, d, id) in cases {
                let saved = Document::from_json(&d.to_json()).unwrap();
                let solid = saved.tagged_solid_of(id).unwrap();
                for en in ["new", "mesh"] {
                    let r = ask(&mut engine(en), &solid);
                    let res = match r {
                        Ok(m) => format!("built {}", fmt_figs(&m, saved.sketch_miss(id))),
                        Err(e) => format!("refused msg={:?}", e.message),
                    };
                    out("DE_OUT", &format!("REM label={label} en={en} {res}"));
                }
            }
        }
    }
}

// ---------- Item 5: cost near the origin (main vs trial) ----------

#[test]
fn de_near_origin() {
    if std::env::var("DE_NEAR").is_err() {
        return;
    }
    // Distances: 0, 100 mm, 1 m, 10 m, 100 m, 1 km, 10 km (+ intermediate distances for digit-loss sweep)
    let dists: &[f64] = &[
        0., 100., 1e3, 1e4, 1e5, 3e5, 1e6, 3e6, 1e7,
    ];
    for &dist in dists {
        for mode in ["sketched", "moved_pos", "moved_placed"] {
            if dist == 0. && mode != "sketched" { continue; }
            for kind in ["Box", "Draft", "Fillet", "Shell005", "Shell1", "BoxBig", "ShellBig"] {
                let mut d = Document::new();
                let c = if mode == "sketched" { [dist, dist] } else { [0., 0.] };
                let id = match kind {
                    "Box" | "BoxBig" => {
                        let (w, h, dep) = if kind == "Box" { (200., 240., 120.) } else { (1000., 1200., 600.) };
                        if mode == "sketched" {
                            let s = d.add_sketch(Plane::Xy);
                            d.try_sketch_add(s, Outline::Rect { center: c, size: [w, h] }).unwrap();
                            d.extrude(s, dep).unwrap()
                        } else {
                            let b = d.add(ShapeKind::Box);
                            d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
                            d.set_position(b, [0.; 3]);
                            b
                        }
                    }
                    "Draft" => {
                        let s = d.add_sketch(Plane::Xy);
                        d.try_sketch_add(s, Outline::Rect { center: c, size: [80., 60.] }).unwrap();
                        let e = d.extrude(s, 40.).unwrap();
                        d.set_extrude_draft(e, 10.).unwrap();
                        e
                    }
                    "Fillet" => {
                        if mode == "sketched" {
                            let s = d.add_sketch(Plane::Xy);
                            d.try_sketch_add(s, Outline::Rect { center: c, size: [80., 60.] }).unwrap();
                            let e = d.extrude(s, 40.).unwrap();
                            d.fillet(e, 2., vec![[c[0] + 40., c[1] + 30., 20.]]).unwrap()
                        } else {
                            let b = d.add(ShapeKind::Box);
                            d.set_shape(b, Shape::Box { width: 80., height: 60., depth: 40. });
                            d.set_position(b, [0.; 3]);
                            d.fillet(b, 2., vec![[40., 30., 0.]]).unwrap()
                        }
                    }
                    "Shell005" | "Shell1" | "ShellBig" => {
                        let (w, h, dep, t) = match kind {
                            "Shell005" => (200., 240., 120., 0.05),
                            "Shell1" => (200., 240., 120., 1.0),
                            _ => (1000., 1200., 600., 0.05),
                        };
                        if mode == "sketched" {
                            let s = d.add_sketch(Plane::Xy);
                            d.try_sketch_add(s, Outline::Rect { center: c, size: [w, h] }).unwrap();
                            let e = d.extrude(s, dep).unwrap();
                            let faces = vec![
                                FacePick { point: [c[0] + 0.1 * w, c[1] + h / 2., dep / 2.], normal: [0., 1., 0.] },
                                FacePick { point: [c[0] + 0.1 * w, c[1] - h / 2., dep / 2.], normal: [0., -1., 0.] },
                            ];
                            d.shell_faces(e, t, faces).unwrap()
                        } else {
                            let b = d.add(ShapeKind::Box);
                            d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
                            d.set_position(b, [0.; 3]);
                            let faces = vec![
                                FacePick { point: [0.1 * w, h / 2., 0.1 * dep], normal: [0., 1., 0.] },
                                FacePick { point: [0.1 * w, -h / 2., 0.1 * dep], normal: [0., -1., 0.] },
                            ];
                            d.shell_faces(b, t, faces).unwrap()
                        }
                    }
                    _ => unreachable!(),
                };
                if mode == "moved_pos" {
                    d.set_position(id, [dist, dist, dist]);
                }
                let saved = Document::from_json(&d.to_json()).unwrap();
                let mut solid = saved.tagged_solid_of(id).unwrap();
                if mode == "moved_placed" {
                    solid = Solid::Placed { solid: Box::new(solid), position: [dist, dist, dist], rotation: [0.; 3] };
                }
                let miss = saved.sketch_miss(id);
                for en in ["new", "mesh"] {
                    let r = ask(&mut engine(en), &solid);
                    let res = match r {
                        Ok(m) => format!("built {}", fmt_figs(&m, miss)),
                        Err(e) => format!("refused msg={:?}", e.message),
                    };
                    out("DE_OUT", &format!("NEAR kind={kind} dist={dist} mode={mode} en={en} {res}"));
                }
            }
        }
    }
}
