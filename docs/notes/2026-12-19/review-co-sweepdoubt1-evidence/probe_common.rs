use solid_engine::*;
use solid_model::{Axis, CombineMode, Document, FixedFace, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};
use std::fs;
use std::path::Path;

const BASE: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co";

fn frame(plane: Plane) -> SketchFrame {
    SketchFrame { plane, position: [0.; 3], rotation: [0.; 3] }
}
fn circle(radius: f64) -> Outline {
    Outline::Circle { center: [0.; 2], radius }
}
fn rect(center: [f64; 2], size: [f64; 2]) -> Outline {
    Outline::Rect { center, size }
}
fn dist2(a: P3, b: P3) -> f64 {
    (0..3).map(|j| (a[j] - b[j]).powi(2)).sum()
}
fn mid([a, b, c]: [P3; 3]) -> P3 {
    std::array::from_fn(|j| (a[j] + b[j] + c[j]) / 3.)
}
fn wall_pick(m: &Mesh, aim: P3) -> FacePick {
    let [a, b, c] = m
        .face_triangles()
        .map(|(_, t)| t)
        .min_by(|a, b| dist2(mid(*a), aim).total_cmp(&dist2(mid(*b), aim)))
        .unwrap();
    let u: P3 = std::array::from_fn(|i| b[i] - a[i]);
    let v: P3 = std::array::from_fn(|i| c[i] - a[i]);
    let n: P3 = std::array::from_fn(|j| u[(j + 1) % 3] * v[(j + 2) % 3] - u[(j + 2) % 3] * v[(j + 1) % 3]);
    let h = dist2(n, [0.; 3]).sqrt();
    FacePick { point: mid([a, b, c]), normal: n.map(|x| x / h) }
}
fn edge_pick(m: &Mesh, aim: P3) -> P3 {
    m.edges
        .iter()
        .map(|e| std::array::from_fn(|j| (e[0][j] as f64 + e[1][j] as f64) / 2.))
        .min_by(|a, b| dist2(*a, aim).total_cmp(&dist2(*b, aim)))
        .unwrap()
}

fn fmt_mesh_stats(m: &Mesh) -> String {
    let v = m.shown_volume(0.);
    let a = m.shown_area(0.);
    let (c, cerr) = m.shown_centre(0.);
    let vstep = shown_step(v.error);
    let astep = shown_step(a.error);
    let cstep = shown_step(cerr);
    let cshown = [
        rounded_within(c[0], cerr),
        rounded_within(c[1], cerr),
        rounded_within(c[2], cerr),
    ];
    format!(
        "exact={} tris={} faces={} edges={} rawV={:.9} showV={:.6}(val={:.6},err={:.6},step={}) rawA={:.9} showA={:.6}(val={:.6},err={:.6},step={}) rawC=({:.6},{:.6},{:.6}) showC=({:.6},{:.6},{:.6})(val=({:.6},{:.6},{:.6}),err={:.6},step={})",
        m.exact,
        m.indices.len() / 3,
        m.face_info.len(),
        m.edge_info.len(),
        m.volume,
        v.shown(), v.value, v.error, vstep,
        m.area,
        a.shown(), a.value, a.error, astep,
        m.centre[0], m.centre[1], m.centre[2],
        cshown[0], cshown[1], cshown[2],
        c[0], c[1], c[2], cerr, cstep
    )
}

fn hash_bytes(b: &[u8]) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn make_sweep_doc(prof_plane: Plane, outlines: Vec<Outline>, path_plane: Plane, start: P2, segs: &[Segment]) -> (Document, ItemId) {
    let mut d = Document::new();
    let a = d.add_sketch(prof_plane);
    for o in outlines {
        d.try_sketch_add(a, o).unwrap();
    }
    let b = d.add_sketch(path_plane);
    d.sketch_add_path(b, start, segs, &[]).unwrap();
    let id = d.sweep(a, b).unwrap();
    (d, id)
}

fn build_doc_item(d: &Document, id: ItemId) -> Result<std::sync::Arc<Mesh>, String> {
    let solid = d.tagged_solid_of(id).ok_or_else(|| "no solid".to_string())?;
    MeshEngine::new().build(&solid).map_err(|e| e.message)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let is_main = mode == "main";
    println!("=== PROBE MODE: {mode} ===");

    // --- SECTION A: Item 1 exact shown steps & numbers ---
    println!("\n[SECTION A: ITEM 1]");
    for (label, rel, target_name) in [
        ("sq20_r30", "parts/sq20_r30.solid.unchecked", "Sweep 1"),
        ("sq20_r30_tophole", "parts/sq20_r30_tophole.solid.unchecked", "Hole 1"),
        ("sq20_r30_wallhole", "parts/sq20_r30_wallhole.solid.unchecked", "Hole 1"),
        ("arc_sweep_hole", "parts/arc_sweep_hole.solid", "Feature 4"),
        ("handle_and_funnel", "parts/handle_and_funnel.solid", "Sweep 1"),
    ] {
        let txt = fs::read_to_string(format!("{BASE}/{rel}")).unwrap();
        let d = Document::from_json(&txt).unwrap();
        let id = d.items().iter().find(|it| it.name == target_name).unwrap().id;
        let m = build_doc_item(&d, id).unwrap();
        println!("A | {label} | {}", fmt_mesh_stats(&m));
    }

    // --- SECTION B: Item 3.1 Sweep on a path of lines alone ---
    println!("\n[SECTION B: STRAIGHT LINE SWEEPS]");
    let straight_cases: Vec<(&str, Vec<Outline>, P2, Vec<Segment>)> = vec![
        ("line_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.], vec![Segment::Line { to: [40., 0.] }]),
        ("line_round4", vec![circle(4.)], [0., 0.], vec![Segment::Line { to: [40., 0.] }]),
        ("line_tube", vec![circle(5.), circle(2.5)], [0., 0.], vec![Segment::Line { to: [40., 0.] }]),
        ("L90_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.], vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [30., 30.] }]),
        ("L90_round4", vec![circle(4.)], [0., 0.], vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [30., 30.] }]),
        ("L135_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.], vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [50., 20.] }]),
        ("U_sq8", vec![rect([0., 0.], [8., 8.])], [0., 0.], vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [30., 30.] }, Segment::Line { to: [0., 30.] }]),
        ("closed_rect_sq6", vec![rect([0., 0.], [6., 6.])], [0., 0.], vec![
            Segment::Line { to: [40., 0.] },
            Segment::Line { to: [40., 30.] },
            Segment::Line { to: [0., 30.] },
            Segment::Line { to: [0., 0.] },
        ]),
    ];
    for (name, prof, start, segs) in straight_cases {
        let (d, id) = make_sweep_doc(Plane::Yz, prof, Plane::Xy, start, &segs);
        let saved = d.to_json();
        let m = build_doc_item(&d, id).unwrap();
        println!("B | {name} | json_len={} json_hash={:016x} | {}", saved.len(), hash_bytes(saved.as_bytes()), fmt_mesh_stats(&m));
    }

    // --- SECTION C: Item 3.2 The ends on a bent Sweep ---
    println!("\n[SECTION C: THE ENDS]");
    let end_dir = format!("{BASE}/end_docs");
    fs::create_dir_all(&end_dir).unwrap();
    for (label, r, is_round, s, finish_sz) in [
        ("R30_sq20", 30.0, false, 20.0, 2.0),
        ("R20_round8", 20.0, true, 8.0, 1.0),
        ("R5_round2.5", 5.0, true, 2.5, 0.1),
    ] {
        let segs = vec![Segment::Arc { through: [r * FRAC_1_SQRT_2, r * (1. - FRAC_1_SQRT_2)], to: [r, r] }];
        let prof = if is_round { vec![circle(s / 2.)] } else { vec![rect([0., 0.], [s, s])] };
        let (d_base, sw) = make_sweep_doc(Plane::Yz, prof, Plane::Xy, [0., 0.], &segs);
        let m_base = build_doc_item(&d_base, sw).unwrap();
        // Check end face normals!
        let end_normals: Vec<String> = m_base.face_info.iter().filter_map(|f| {
            let n = f.normal?;
            if (n[0] + 1.).abs() < 0.05 || (n[1] - 1.).abs() < 0.05 {
                Some(format!("n=({:.9},{:.9},{:.9})@({:.3},{:.3},{:.3})", n[0], n[1], n[2], f.middle[0], f.middle[1], f.middle[2]))
            } else { None }
        }).collect();
        println!("C_ENDS | {label} | {}", end_normals.join("; "));

        let base_json = d_base.to_json();
        let end_edge_aim = [0., -s / 2., 0.];
        let ep = edge_pick(&m_base, end_edge_aim);
        let end_face = FacePick { point: [0., 0., 0.], normal: [-1., 0., 0.] };

        // 1. End Fillet
        {
            let mut d = Document::from_json(&base_json).unwrap();
            let id = d.fillet(sw, finish_sz, vec![ep]).unwrap();
            if !is_main && label == "R30_sq20" {
                fs::write(format!("{end_dir}/{label}_end_fillet.solid.unchecked"), d.to_json()).unwrap();
            }
            match build_doc_item(&d, id) {
                Ok(m) => println!("C | {label}_end_fillet | OK | {}", fmt_mesh_stats(&m)),
                Err(e) => println!("C | {label}_end_fillet | ERR | {e}"),
            }
        }
        // 2. End Chamfer
        {
            let mut d = Document::from_json(&base_json).unwrap();
            let id = d.chamfer(sw, finish_sz, vec![ep]).unwrap();
            if !is_main && label == "R30_sq20" {
                fs::write(format!("{end_dir}/{label}_end_chamfer.solid.unchecked"), d.to_json()).unwrap();
            }
            match build_doc_item(&d, id) {
                Ok(m) => println!("C | {label}_end_chamfer | OK | {}", fmt_mesh_stats(&m)),
                Err(e) => println!("C | {label}_end_chamfer | ERR | {e}"),
            }
        }
        // 3. Sketch on end face + Extrude Boss (height -0.25*s along -X outward)
        {
            let mut d = Document::from_json(&base_json).unwrap();
            let sk = d.add_face_sketch_placed(Plane::Yz, end_face.point, [0.; 3], Some((FixedFace::Triangles, sw))).unwrap();
            d.try_sketch_add(sk, circle(0.25 * s)).unwrap();
            let (id, _) = d.extrude_on_body(CombineMode::Union, sw, sk, -0.5 * s).unwrap();
            if !is_main && label == "R30_sq20" {
                fs::write(format!("{end_dir}/{label}_end_boss.solid.unchecked"), d.to_json()).unwrap();
            }
            match build_doc_item(&d, id) {
                Ok(m) => println!("C | {label}_end_boss | OK | {}", fmt_mesh_stats(&m)),
                Err(e) => println!("C | {label}_end_boss | ERR | {e}"),
            }
        }
        // 4. Sketch on end face + Extrude Cut (depth 0.25*s into body along +X)
        {
            let mut d = Document::from_json(&base_json).unwrap();
            let sk = d.add_face_sketch_placed(Plane::Yz, end_face.point, [0.; 3], Some((FixedFace::Triangles, sw))).unwrap();
            d.try_sketch_add(sk, circle(0.25 * s)).unwrap();
            let (id, _) = d.extrude_on_body(CombineMode::Cut, sw, sk, 0.25 * s).unwrap();
            match build_doc_item(&d, id) {
                Ok(m) => println!("C | {label}_end_cut | OK | {}", fmt_mesh_stats(&m)),
                Err(e) => println!("C | {label}_end_cut | ERR | {e}"),
            }
        }
    }

    // --- SECTION D: Item 3.3 Rows made on main, opened on trial ---
    println!("\n[SECTION D: MAIN-SAVED DOCS]");
    let saved_dir = format!("{BASE}/main_saved_docs");
    fs::create_dir_all(&saved_dir).unwrap();
    if is_main {
        let stocks: Vec<(&str, f64, Vec<Outline>, Vec<Segment>, f64)> = vec![
            ("90_R30_sq20", 30.0, vec![rect([0., 0.], [20., 20.])],
             vec![Segment::Arc { through: [30. * FRAC_1_SQRT_2, 30. * (1. - FRAC_1_SQRT_2)], to: [30., 30.] }], 20.0),
            ("90_R5_round2.5", 5.0, vec![circle(1.25)],
             vec![Segment::Arc { through: [5. * FRAC_1_SQRT_2, 5. * (1. - FRAC_1_SQRT_2)], to: [5., 5.] }], 2.5),
            ("LAL_R20_sq8", 20.0, vec![rect([0., 0.], [8., 8.])],
             vec![
                 Segment::Line { to: [20., 0.] },
                 Segment::Arc { through: [20. + 20. * FRAC_1_SQRT_2, 20. * (1. - FRAC_1_SQRT_2)], to: [40., 20.] },
                 Segment::Line { to: [40., 40.] },
             ], 8.0),
            ("S_R20_round6", 20.0, vec![circle(3.0)],
             vec![
                 Segment::Arc { through: [20. * FRAC_1_SQRT_2, 20. * (1. - FRAC_1_SQRT_2)], to: [20., 20.] },
                 Segment::Arc { through: [40. - 20. * FRAC_1_SQRT_2, 20. + 20. * FRAC_1_SQRT_2], to: [40., 40.] },
             ], 6.0),
        ];
        for (sname, r, prof, segs, s) in stocks {
            let is_lal = sname.starts_with("LAL");
            let x0 = if is_lal { r } else { 0. };
            let xy = |delta: f64, z: f64| {
                let q = (r - delta) * FRAC_1_SQRT_2;
                [x0 + q, r - q, z]
            };
            let (d0, b) = make_sweep_doc(Plane::Yz, prof, Plane::Xy, [0., 0.], &segs);
            let m0 = build_doc_item(&d0, b).unwrap();
            let base = d0.to_json();
            let end_fp = FacePick { point: [0., 0., 0.], normal: [-1., 0., 0.] };
            let wall_fp = wall_pick(&m0, xy(-s / 2., 0.));
            let end_ep = edge_pick(&m0, [0., -s / 2., 0.]);
            let wall_ep = edge_pick(&m0, xy(-s / 2., s / 2.));

            let ops: Vec<(&str, Box<dyn Fn(&mut Document) -> Option<ItemId>>)> = vec![
                ("shell", Box::new(move |d| d.shell(b, s * 0.05, Some(end_fp)))),
                ("end_fillet", Box::new(move |d| d.fillet(b, s * 0.04, vec![end_ep]))),
                ("wall_fillet", Box::new(move |d| d.fillet(b, s * 0.04, vec![wall_ep]))),
                ("end_chamfer", Box::new(move |d| d.chamfer(b, s * 0.04, vec![end_ep]))),
                ("wall_chamfer", Box::new(move |d| d.chamfer(b, s * 0.04, vec![wall_ep]))),
                ("end_hole", Box::new(move |d| d.hole(b, s * 0.15, Some(s * 0.2), end_fp))),
                ("wall_hole", Box::new(move |d| d.hole(b, s * 0.15, Some(s * 0.2), wall_fp))),
                ("end_cut", Box::new(move |d| {
                    let sk = d.add_face_sketch_placed(Plane::Yz, end_fp.point, [0.; 3], Some((FixedFace::Triangles, b)))?;
                    d.try_sketch_add(sk, circle(0.1 * s)).ok()?;
                    Some(d.extrude_on_body(CombineMode::Cut, b, sk, 0.2 * s).ok()?.0)
                })),
                ("box_cut", Box::new(move |d| {
                    let t = d.add(ShapeKind::Box);
                    d.set_shape(t, Shape::Box { width: 0.25 * s, height: 0.3 * s, depth: 2. * s });
                    d.set_position(t, xy(0., 0.));
                    d.combine(CombineMode::Cut, &[b, t])
                })),
                ("mirror", Box::new(move |d| d.mirror_with_mode(b, Plane3::Yz, 0., true, true))),
                ("lin_pattern", Box::new(move |d| {
                    let h = d.hole(b, s * 0.1, Some(s * 0.15), wall_fp)?;
                    d.pattern(h, PatternKind::Linear { axis: Axis::Z, spacing: s * 0.15, count: 2 })
                })),
                ("circ_pattern", Box::new(move |d| {
                    d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0., 0., 0.], count: 2, angle: 180. })
                })),
            ];
            for (op_name, f) in ops {
                let mut d = Document::from_json(&base).unwrap();
                let key = format!("{sname}__{op_name}");
                match f(&mut d) {
                    Some(id) => {
                        let json = d.to_json();
                        fs::write(format!("{saved_dir}/{key}.solid.unchecked"), &json).unwrap();
                        let res = build_doc_item(&d, id);
                        match res {
                            Ok(m) => println!("D | {key} | OK | json_hash={:016x} | {}", hash_bytes(json.as_bytes()), fmt_mesh_stats(&m)),
                            Err(e) => println!("D | {key} | BUILD_ERR | {e}"),
                        }
                    }
                    None => println!("D | {key} | ADD_ERR | None"),
                }
            }
        }
    } else {
        let mut files: Vec<_> = fs::read_dir(&saved_dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).collect();
        files.sort();
        for p in files {
            let key = p.file_name().unwrap().to_string_lossy().replace(".solid.unchecked", "");
            let json = fs::read_to_string(&p).unwrap();
            let d = Document::from_json(&json).unwrap();
            let id = d.items().last().unwrap().id;
            let resaved = d.to_json();
            match build_doc_item(&d, id) {
                Ok(m) => println!("D | {key} | OK | json_hash={:016x} | {}", hash_bytes(resaved.as_bytes()), fmt_mesh_stats(&m)),
                Err(e) => println!("D | {key} | BUILD_ERR | {e}"),
            }
        }
    }

    // --- SECTION E: Item 3.4 Who else reaches the change ---
    println!("\n[SECTION E: OTHER FEATURES WITH ARCS / CIRCLES]");
    // 1. Extrude of an arc-bounded outline (D-shape)
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sk, Outline::Path {
            start: [0., -10.],
            segments: vec![
                Segment::Arc { through: [10., 0.], to: [0., 10.] },
                Segment::Line { to: [0., -10.] },
            ],
        }).unwrap();
        let id = d.extrude(sk, 15.).unwrap();
        let m = build_doc_item(&d, id).unwrap();
        let m_mesh = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        println!("E | extrude_arc_exact | hash={:016x} | {}", hash_bytes(d.to_json().as_bytes()), fmt_mesh_stats(&m));
        println!("E | extrude_arc_mesh  | {}", fmt_mesh_stats(&m_mesh));
    }
    // 2. Revolve of an arc-bounded outline
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sk, Outline::Path {
            start: [10., -5.],
            segments: vec![
                Segment::Arc { through: [15., 0.], to: [10., 5.] },
                Segment::Line { to: [10., -5.] },
            ],
        }).unwrap();
        let id = d.revolve(sk, 270.).unwrap();
        let m = build_doc_item(&d, id).unwrap();
        let m_mesh = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        println!("E | revolve_arc_exact | hash={:016x} | {}", hash_bytes(d.to_json().as_bytes()), fmt_mesh_stats(&m));
        println!("E | revolve_arc_mesh  | {}", fmt_mesh_stats(&m_mesh));
    }
    // 3. Loft between circles
    {
        let mut d = Document::new();
        let s1 = d.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s1, circle(10.)).unwrap();
        let s2 = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        d.try_sketch_add(s2, circle(5.)).unwrap();
        let id = d.loft(&[s1, s2]).unwrap();
        let m = build_doc_item(&d, id).unwrap();
        let m_mesh = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        println!("E | loft_circles_exact | hash={:016x} | {}", hash_bytes(d.to_json().as_bytes()), fmt_mesh_stats(&m));
        println!("E | loft_circles_mesh  | {}", fmt_mesh_stats(&m_mesh));
    }
    // 4. Imported ph-spline.solid
    {
        let p = Path::new("/Users/edwardtan/git/solid-new/.worktrees/new/reviewL/docs/notes/2026-12-05/review-w-work/parts/ph-spline.solid");
        let d = Document::from_json(&fs::read_to_string(p).unwrap()).unwrap();
        let id = d.items()[0].id;
        let m = build_doc_item(&d, id).unwrap();
        println!("E | ph_spline_step | {}", fmt_mesh_stats(&m));
    }

    // --- SECTION F: Item 3.5 Paths the class did not have ---
    println!("\n[SECTION F: PATHS OUTSIDE THE CLASS]");
    let arc_from = |cx: f64, cy: f64, r: f64, a0_deg: f64, a1_deg: f64| -> (P2, Segment) {
        let a0 = a0_deg.to_radians();
        let a1 = a1_deg.to_radians();
        let am = 0.5 * (a0 + a1);
        (
            [cx + r * a0.cos(), cy + r * a0.sin()],
            Segment::Arc {
                through: [cx + r * am.cos(), cy + r * am.sin()],
                to: [cx + r * a1.cos(), cy + r * a1.sin()],
            },
        )
    };
    let mut run_engine_sweep = |label: &str, prof: Vec<Outline>, start: P2, segs: Vec<Segment>, closed: bool| {
        let solid = Solid::Sweep {
            profile: Box::new(ProfileSection { frame: frame(Plane::Yz), profile: Profile { outlines: prof } }),
            path: Box::new(SweepPath { frame: frame(Plane::Xy), start, segments: segs, closed }),
        };
        match MeshEngine::new().build(&solid) {
            Ok(m) => println!("F | {label} | BUILT | {}", fmt_mesh_stats(&m)),
            Err(e) => println!("F | {label} | REFUSED | {}", e.message),
        }
    };

    // 1a. Opposite arcs, tangent, unequal radii: R1=20 (90 deg CCW from -90 to 0 around (0,20)), then R2=40 (90 deg CW from 180 to 90 around (60,20))
    {
        let (st1, seg1) = arc_from(0., 20., 20., -90., 0.);
        let (_st2, seg2) = arc_from(60., 20., 40., 180., 90.);
        run_engine_sweep("opp_arcs_R20_R40_sq8", vec![rect([0., 0.], [8., 8.])], st1, vec![seg1.clone(), seg2.clone()], false);
        run_engine_sweep("opp_arcs_R20_R40_r3", vec![circle(3.)], st1, vec![seg1, seg2], false);
    }
    // 1b. Opposite arcs, tangent, unequal angles: R=30 (120 deg CCW from -90 to +30 around (0,30)), then R=30 (60 deg CW from 210 to 150 around (60*cos30, 30+60*sin30))
    {
        let (st1, seg1) = arc_from(0., 30., 30., -90., 30.);
        let c2x = 60. * 30f64.to_radians().cos();
        let c2y = 30. + 60. * 30f64.to_radians().sin();
        let (_st2, seg2) = arc_from(c2x, c2y, 30., 210., 150.);
        run_engine_sweep("opp_arcs_120_60_sq8", vec![rect([0., 0.], [8., 8.])], st1, vec![seg1, seg2], false);
    }
    // 1c. Opposite arcs, non-tangent kink: R=20 (60 deg CCW from -90 to -30 around (0,20)), then R=20 (60 deg CW starting at same point heading along +X -> center at (p.x, p.y - 20))
    {
        let (st1, seg1) = arc_from(0., 20., 20., -90., -30.);
        let px = 20. * (-30f64).to_radians().cos();
        let py = 20. + 20. * (-30f64).to_radians().sin();
        let (_st2, seg2) = arc_from(px, py - 20., 20., 90., 30.);
        run_engine_sweep("opp_arcs_kink_sq6", vec![rect([0., 0.], [6., 6.])], st1, vec![seg1, seg2], false);
    }
    // 2. Single arc > half turn: 210, 240, 300 deg
    for deg in [210., 240., 300.] {
        let (st, seg) = arc_from(0., 30., 30., -90., -90. + deg);
        run_engine_sweep(&format!("arc_{deg}_R30_sq10"), vec![rect([0., 0.], [10., 10.])], st, vec![seg.clone()], false);
        run_engine_sweep(&format!("arc_{deg}_R30_r4"), vec![circle(4.)], st, vec![seg], false);
    }
    // 3. Full circle: (a) 2x180 arcs, (b) 3x120 arcs, (c) single Circle outline in Document::sweep
    {
        let (st, s1) = arc_from(0., 30., 30., -90., 90.);
        let (_, s2) = arc_from(0., 30., 30., 90., 270.);
        run_engine_sweep("circle_2arcs_R30_sq10", vec![rect([0., 0.], [10., 10.])], st, vec![s1, s2], true);

        let (st3, a1) = arc_from(0., 30., 30., -90., 30.);
        let (_, a2) = arc_from(0., 30., 30., 30., 150.);
        let (_, a3) = arc_from(0., 30., 30., 150., 270.);
        run_engine_sweep("circle_3arcs_R30_sq10", vec![rect([0., 0.], [10., 10.])], st3, vec![a1, a2, a3], true);

        // Single Outline::Circle as path in Document::sweep
        let mut d = Document::new();
        let prof = d.add_sketch(Plane::Yz);
        d.try_sketch_add(prof, rect([0., 0.], [10., 10.])).unwrap();
        let path = d.add_sketch(Plane::Xy);
        d.try_sketch_add(path, Outline::Circle { center: [0., 30.], radius: 30. }).unwrap();
        match d.sweep(prof, path) {
            Ok(id) => match build_doc_item(&d, id) {
                Ok(m) => println!("F | circle_outline_doc | BUILT | {}", fmt_mesh_stats(&m)),
                Err(e) => println!("F | circle_outline_doc | BUILD_ERR | {e}"),
            },
            Err(e) => println!("F | circle_outline_doc | REFUSED | {e}"),
        }
    }
    // 4. Arc radius < half section width (and == half, and just above)
    for (r, s, lbl) in [
        (8., 20., "arc_R8_sq20_lt_half"),
        (10., 20., "arc_R10_sq20_eq_half"),
        (9.99, 20., "arc_R9.99_sq20_lt_half"),
        (10.5, 20., "arc_R10.5_sq20_gt_half"),
        (4., 10., "arc_R4_r5_lt_half"),
    ] {
        let (st, seg) = arc_from(0., r, r, -90., 0.);
        let prof = if lbl.contains("r5") { vec![circle(5.)] } else { vec![rect([0., 0.], [s, s])] };
        run_engine_sweep(lbl, prof, st, vec![seg], false);
    }
    // 5. Two lines meeting at a corner (90, 135, 45 sharp, hairpin, short leg)
    run_engine_sweep("corner_90_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.],
        vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [30., 30.] }], false);
    run_engine_sweep("corner_135_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.],
        vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [50., 20.] }], false);
    run_engine_sweep("corner_45_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.],
        vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [10., 20.] }], false);
    run_engine_sweep("corner_hairpin_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.],
        vec![Segment::Line { to: [30., 0.] }, Segment::Line { to: [0., 0.001] }], false);
    run_engine_sweep("corner_shortleg_sq20", vec![rect([0., 0.], [20., 20.])], [0., 0.],
        vec![Segment::Line { to: [8., 0.] }, Segment::Line { to: [8., 8.] }], false);
    // 6. Extra adversarial probes: very short arcs (1, 2, 3, 5 deg) and non-tangent line+arc
    for deg in [1., 2., 3., 5.] {
        let (st, seg) = arc_from(0., 30., 30., -90., -90. + deg);
        run_engine_sweep(&format!("shortarc_{deg}_R30_sq20"), vec![rect([0., 0.], [20., 20.])], st, vec![seg.clone()], false);
        run_engine_sweep(&format!("shortarc_{deg}_R30_r7.5"), vec![circle(7.5)], st, vec![seg], false);
    }
    // Non-tangent line + arc: line (0,0)->(30,0), then quarter arc centered at (30,30) starting from (30,0) -> tangent,
    // vs quarter arc centered at (50, 20) starting at (30,0)? Better: line (0,0)->(30,0), arc starting at (30,0) with tangent at 45 deg:
    // center at (30 - 30*sin45, 30*cos45), start angle -45 deg to +45 deg (90 deg arc with 45 deg kink at join!)
    {
        let cx = 30. - 30. * FRAC_1_SQRT_2;
        let cy = 30. * FRAC_1_SQRT_2;
        let (_st, seg) = arc_from(cx, cy, 30., -45., 45.);
        run_engine_sweep("kink_line_arc45_R30_sq10", vec![rect([0., 0.], [10., 10.])], [0., 0.],
            vec![Segment::Line { to: [30., 0.] }, seg], false);
    }
    // Tiny radius & huge radius
    {
        let (st, seg) = arc_from(0., 0.5, 0.5, -90., 0.);
        run_engine_sweep("tiny_R0.5_sq0.2", vec![rect([0., 0.], [0.2, 0.2])], st, vec![seg], false);
        let (st2, seg2) = arc_from(0., 1000., 1000., -90., 0.);
        run_engine_sweep("huge_R1000_sq200", vec![rect([0., 0.], [200., 200.])], st2, vec![seg2], false);
    }

    // --- SECTION G: Item 3.6 Area & centre outside half a step in the 270 class ---
    println!("\n[SECTION G: HALF-STEP OUTLIERS IN 270 BENT CASES]");
    let mut vol_half = 0usize;
    let mut area_half = 0usize;
    let mut cen_half = 0usize;
    let mut any_full = 0usize;
    for r in [5., 30., 200.] {
        for path in ["10", "30", "90", "180", "270", "350", "LAL", "S", "closed"] {
            for size in [0.1, 0.5] {
                for shape in ["square", "round", "in", "out", "tube"] {
                    let s = r * size;
                    let (segs, l, t) = match path {
                        "LAL" => (vec![
                            Segment::Line { to: [r, 0.] },
                            Segment::Arc { through: [1.6 * r, 0.2 * r], to: [2. * r, r] },
                            Segment::Line { to: [2. * r, 2. * r] },
                        ], (2. + PI / 2.) * r, PI / 2.),
                        "S" => (vec![
                            Segment::Arc { through: [0.6 * r, 0.2 * r], to: [r, r] },
                            Segment::Arc { through: [1.2 * r, 1.6 * r], to: [2. * r, 2. * r] },
                        ], PI * r, 0.),
                        "closed" => (vec![
                            Segment::Arc { through: [r, r], to: [0., 2. * r] },
                            Segment::Arc { through: [-r, r], to: [0., 0.] },
                        ], TAU * r, TAU),
                        _ => {
                            let a = path.parse::<f64>().unwrap().to_radians();
                            let xy = |u: f64| [r * u.sin(), r * (1. - u.cos())];
                            (vec![Segment::Arc { through: xy(a / 2.), to: xy(a) }], a * r, a)
                        }
                    };
                    let d = match shape { "in" => s / 4., "out" => -s / 4., _ => 0. };
                    let h = if d == 0. { s } else { 0.75 * s };
                    let (out, sec_a, perim, var) = match shape {
                        "round" => (vec![circle(s / 2.)], PI * s * s / 4., PI * s, s * s / 16.),
                        "tube" => (vec![circle(s / 2.), circle(s / 4.)], 3. * PI * s * s / 16., 1.5 * PI * s, 5. * s * s / 64.),
                        _ => (vec![rect([0., d], [s, h])], s * h, 2. * (s + h), h * h / 12.),
                    };
                    let length = l - d * t;
                    let hand_v = sec_a * length;
                    let hand_a = perim * length + if path == "closed" { 0. } else { 2. * sec_a };
                    let a_r = r - d;
                    let b_r = r + d;
                    let rho = a_r + var / a_r;
                    let quarter = rho / FRAC_PI_2;
                    let [hx, hy] = match path {
                        "closed" => [0., r],
                        "LAL" => {
                            let arc = a_r * FRAC_PI_2;
                            let x = (r * r / 2. + arc * (r + quarter) + r * (2. * r - d)) / length;
                            [x, 2. * r - x]
                        }
                        "S" => {
                            let other = (b_r + var / b_r) / FRAC_PI_2;
                            [(a_r * quarter + b_r * (2. * r - other)) / (a_r + b_r), (a_r * (r - quarter) + b_r * (r + other)) / (a_r + b_r)]
                        }
                        _ => {
                            let tt = path.parse::<f64>().unwrap().to_radians();
                            [rho * (1. - tt.cos()) / tt, r - rho * tt.sin() / tt]
                        }
                    };
                    let solid = Solid::Sweep {
                        profile: Box::new(ProfileSection { frame: frame(Plane::Yz), profile: Profile { outlines: out } }),
                        path: Box::new(SweepPath { frame: frame(Plane::Xy), start: [0.; 2], segments: segs, closed: path == "closed" }),
                    };
                    let m = MeshEngine::new().build(&solid).unwrap();
                    let name = format!("{path}_R{r}_{shape}_{size}");
                    let v = m.shown_volume(0.);
                    let vs = shown_step(v.error);
                    let vw = rounded_within(v.value, v.error);
                    if (vw - hand_v).abs() > 0.5 * vs {
                        vol_half += 1;
                        println!("G_VOL  | {name} | written={vw} hand={hand_v:.6} step={vs} val={:.6} err={:.6} ratio={:.4}", v.value, v.error, (vw - hand_v).abs() / vs);
                    }
                    if (vw - hand_v).abs() > vs { any_full += 1; }
                    let ar = m.shown_area(0.);
                    let as_ = shown_step(ar.error);
                    let aw = rounded_within(ar.value, ar.error);
                    if (aw - hand_a).abs() > 0.5 * as_ {
                        area_half += 1;
                        println!("G_AREA | {name} | written={aw} hand={hand_a:.6} step={as_} val={:.6} err={:.6} ratio={:.4}", ar.value, ar.error, (aw - hand_a).abs() / as_);
                    }
                    if (aw - hand_a).abs() > as_ { any_full += 1; }
                    let (cc, ce) = m.shown_centre(0.);
                    let cs = shown_step(ce);
                    let hc = [hx, hy, 0.];
                    let mut c_out = false;
                    for j in 0..3 {
                        let cw = rounded_within(cc[j], ce);
                        if (cw - hc[j]).abs() > 0.5 * cs {
                            c_out = true;
                            println!("G_CEN  | {name} axis={j} | written={cw} hand={:.6} step={cs} val={:.6} err={:.6} ratio={:.4}", hc[j], cc[j], ce, (cw - hc[j]).abs() / cs);
                        }
                        if (cw - hc[j]).abs() > cs { any_full += 1; }
                    }
                    if c_out { cen_half += 1; }
                }
            }
        }
    }
    println!("G_SUMMARY | vol_half={vol_half} area_half={area_half} cen_half={cen_half} any_full={any_full}");

    // --- SECTION H: Item 3.7 Corpus row loftnames/faces.txt ---
    println!("\n[SECTION H: LOFTNAMES CORPUS ROW]");
    {
        let segs = vec![
            Segment::Line { to: [20., 0.] },
            Segment::Arc { through: [20. + 10. * FRAC_1_SQRT_2, 10. - 10. * FRAC_1_SQRT_2], to: [30., 10.] },
        ];
        let (d, id) = make_sweep_doc(Plane::Yz, vec![rect([0., 0.], [4., 2.])], Plane::Xy, [0., 0.], &segs);
        let m = build_doc_item(&d, id).unwrap();
        for (i, f) in m.face_info.iter().enumerate() {
            let p = f.middle;
            let rad = (p[0] - 20.).hypot(p[1] - 10.);
            println!("H_FACE | {i} | normal={:?} | middle=({:.6}, {:.6}, {:.6}) | r_from_(20,10)={:.6} | area={:.6}", f.normal, p[0], p[1], p[2], rad, f.area);
        }
        // Check nearest triangle centroid for each curved face
        for (i, f) in m.face_info.iter().enumerate() {
            if f.normal.is_none() {
                let (best_d, best_tri) = m.face_triangles()
                    .filter(|(fi, _)| *fi as usize == i)
                    .map(|(_, tri)| (dist2(mid(tri), f.middle), tri))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap();
                let r_verts: Vec<f64> = best_tri.iter().map(|v| (v[0] - 20.).hypot(v[1] - 10.)).collect();
                println!("H_CURVED_CHECK | face={i} | dist_to_tri_centroid={:.9} | tri_verts={:?} | vert_radii={:?}", best_d.sqrt(), best_tri, r_verts);
            }
        }
    }

    // --- SECTION I: Item 4 Changelog still-open lines ---
    println!("\n[SECTION I: CHANGELOG CHECKS]");
    // 1. draftdoubt1: r=5 to r=2.5 over h=10 (draft = atan(2.5/10) = atan(0.25)), and 4x (r=20 to 10 over h=40)
    for k in [0.5_f64, 2.0_f64] {
        let r = 10. * k;
        let h = 2. * r;
        let body = Solid::DraftedExtrude {
            profile: Profile { outlines: vec![circle(r)] },
            plane: Plane::Xy,
            height: h,
            both: false,
            draft: 0.25_f64.atan().to_degrees(),
        };
        for (route, mut eng) in [("exact", MeshEngine::new()), ("command", MeshEngine::for_command()), ("mesh", MeshEngine::mesh_only())] {
            let m = eng.build(&body).unwrap();
            let v = m.shown_volume(0.);
            println!("I_DRAFT | k={k} r={r} h={h} route={route} | exact={} | shown={} val={:.6} err={:.6} step={}",
                m.exact, v.shown(), v.value, v.error, shown_step(v.error));
        }
    }
    // 2. sweepfaces1 Shell: hollowed round bar on 5 mm quarter bend (from counts.rs: r=5, path="90", shape="round", s=2.5, thickness=s*0.045)
    {
        let r = 5.0;
        let s = r / 2.;
        let segs = vec![Segment::Arc { through: [r * FRAC_1_SQRT_2, r * (1. - FRAC_1_SQRT_2)], to: [r, r] }];
        let (mut d, b) = make_sweep_doc(Plane::Yz, vec![circle(s / 2.)], Plane::Xy, [0., 0.], &segs);
        let end = FacePick { point: [0., 0., 0.], normal: [-1., 0., 0.] };
        let id = d.shell(b, s * 0.045, Some(end)).unwrap();
        let m = build_doc_item(&d, id).unwrap();
        println!("I_SWEEPFACES_SHELL | 90_R5_round | faces={} edges={} | {}", m.face_info.len(), m.edge_info.len(), fmt_mesh_stats(&m));
    }
    // 3. sweepfaces1 wall Fillet & Chamfer: off-centre rectangular section ("in") swept round full circle R=30
    {
        let r = 30.0;
        let s = r / 2.;
        let d_off = s / 4.;
        let h = 0.75 * s;
        let segs = vec![
            Segment::Arc { through: [r, r], to: [0., 2. * r] },
            Segment::Arc { through: [-r, r], to: [0., 0.] },
        ];
        let (d0, b) = make_sweep_doc(Plane::Yz, vec![rect([0., d_off], [s, h])], Plane::Xy, [0., 0.], &segs);
        let m0 = build_doc_item(&d0, b).unwrap();
        let outer = d_off - 0.375 * s;
        let q = (r - outer) * FRAC_1_SQRT_2;
        let ep = edge_pick(&m0, [q, r - q, s / 2.]);
        let base = d0.to_json();
        {
            let mut d = Document::from_json(&base).unwrap();
            let id = d.fillet(b, s * 0.04, vec![ep]).unwrap();
            let m = build_doc_item(&d, id).unwrap();
            println!("I_SWEEPFACES_FILLET  | closed_R30_in | faces={} edges={} | {}", m.face_info.len(), m.edge_info.len(), fmt_mesh_stats(&m));
        }
        {
            let mut d = Document::from_json(&base).unwrap();
            let id = d.chamfer(b, s * 0.04, vec![ep]).unwrap();
            let m = build_doc_item(&d, id).unwrap();
            println!("I_SWEEPFACES_CHAMFER | closed_R30_in | faces={} edges={} | {}", m.face_info.len(), m.edge_info.len(), fmt_mesh_stats(&m));
        }
    }
}
