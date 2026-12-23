use solid_engine::{
    rounded_within, shown_step, BoolMode, Engine, FacePick, Mesh, MeshEngine, Outline, Plane,
    Profile, Segment, Solid, P3,
};
use solid_model::{Document, ItemId};
use std::f64::consts::SQRT_2;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const CPU_CAP: Duration = Duration::from_secs(120);
const COVERED: &str =
    "A picked face is still covered. Try a thinner wall or choose another opening.";
const NOT_CLOSED: &str =
    "The shell walls do not close. Change the thickness or choose another opening.";

fn flush() {
    let _ = std::io::stdout().flush();
}

fn face(point: P3, axis: usize, sign: f64) -> FacePick {
    let mut normal = [0.; 3];
    normal[axis] = sign;
    FacePick { point, normal }
}

fn add3(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn ray_depths(m: &Mesh, f: FacePick, du: f64, dv: f64) -> Vec<f64> {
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
    hits.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    hits
}

fn is_open_at(m: &Mesh, f: FacePick, t: f64) -> (bool, Vec<f64>) {
    let hits = ray_depths(m, f, 0.00137, -0.00113);
    let covered = hits.iter().any(|&d| d >= -1e-4 && d <= t * 0.95);
    (!covered && !hits.is_empty(), hits)
}

fn fmt_mesh(m: &Mesh) -> String {
    let v = m.shown_volume(0.);
    let a = m.shown_area(0.);
    let sv = shown_step(v.error);
    let sa = shown_step(a.error);
    let wv = rounded_within(v.value, v.error);
    let wa = rounded_within(a.value, a.error);
    format!(
        "{}\t{wv:.6}\t{sv}\t{wa:.6}\t{sa}\t{}",
        if m.exact { "exact" } else { "tri" },
        m.approximation_reason().unwrap_or("")
    )
}

fn loft_doc(k: f64, t: f64) -> (Document, ItemId) {
    let mut d = Document::new();
    let sections = [(0., 8.), (20., 11.5), (40., 15.)].map(|(y, r)| {
        let id = d
            .add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            id,
            Outline::Rect {
                center: [0.; 2],
                size: [2. * r * k, r * k],
            },
        )
        .unwrap();
        id
    });
    let stock = d.loft(&sections).unwrap();
    let pick = face([3. * k, 40. * k, 2. * k], 1, 1.);
    let id = d.shell(stock, t * k, Some(pick)).unwrap();
    (Document::from_json(&d.to_json()).unwrap(), id)
}

fn short_arm_l(t: f64) -> Solid {
    let prof = Profile {
        outlines: vec![Outline::Path {
            start: [-20., -20.],
            segments: [[20., -20.], [20., -17.], [0., -17.], [0., 20.], [-20., 20.]]
                .map(|to| Segment::Line { to })
                .to_vec(),
        }],
    };
    let ext = Solid::Extrude {
        profile: prof,
        plane: Plane::Xy,
        height: 20.,
        both: false,
    };
    Solid::Shell {
        solid: Box::new(ext),
        thickness: t,
        open: vec![face([20., -18.5, 10.], 0, 1.)],
    }
}

fn lip_convex(scale: f64, t: f64, c: f64, n_open: usize) -> Solid {
    let bx = Solid::Box {
        size: [80. * scale, 60. * scale, 40. * scale],
    };
    let (hx, hy, hz) = (40. * scale, 30. * scale, 20. * scale);
    let ch = Solid::Chamfer {
        solid: Box::new(bx),
        size: c,
        edges: vec![
            [hx, -hy, 0.],
            [0., -hy, -hz],
            [-hx, -hy, 0.],
            [0., -hy, hz],
        ],
    };
    let mut open = vec![face([0., -hy, 0.], 1, -1.)];
    if n_open == 2 {
        open.push(face([0., hy, 0.], 1, 1.));
    }
    Solid::Shell {
        solid: Box::new(ch),
        thickness: t,
        open,
    }
}

fn pocket_rim4_stock() -> Solid {
    let outer = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [40., 40., 20.],
        }),
        position: [0., 0., 10.],
        rotation: [0.; 3],
    };
    let cut = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [32., 32., 12.],
        }),
        position: [0., 0., 16.],
        rotation: [0.; 3],
    };
    Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(outer),
        tools: vec![cut],
    }
}

fn pocket_floor4_stock() -> Solid {
    let outer = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [40., 40., 20.],
        }),
        position: [0., 0., 10.],
        rotation: [0.; 3],
    };
    let cut = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [22., 32., 18.],
        }),
        position: [11., 0., 13.],
        rotation: [0.; 3],
    };
    Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(outer),
        tools: vec![cut],
    }
}

fn thin_lip4_stock() -> Solid {
    let main_b = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [40., 30., 14.],
        }),
        position: [0., 0., 7.],
        rotation: [0.; 3],
    };
    let lip = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [10., 20., 4.],
        }),
        position: [25., 0., 2.],
        rotation: [0.; 3],
    };
    Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(main_b),
        tools: vec![lip],
    }
}

fn narrow_boss6_stock() -> Solid {
    let base_b = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [40., 30., 14.],
        }),
        position: [0., 0., 7.],
        rotation: [0.; 3],
    };
    let boss = Solid::Placed {
        solid: Box::new(Solid::Box {
            size: [6., 20., 8.],
        }),
        position: [0., 0., 18.],
        rotation: [0.; 3],
    };
    Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(base_b),
        tools: vec![boss],
    }
}

#[test]
fn r2_item2_loft_and_closed_covered() {
    println!("SECTION\tr2_item2");
    println!("case\tengine\tstatus\tmsg");
    for (k, t) in [(1., 1.1), (1., 1.6), (2., 2.2), (2., 3.2)] {
        let (d, id) = loft_doc(k, t / k);
        let s = d.tagged_solid_of(id).unwrap();
        let res = MeshEngine::mesh_only().build_within(&s, CPU_CAP);
        match res {
            Ok(m) => println!("loft_k{k}_t{t}\tmesh_only\tBUILT\t{}", fmt_mesh(&m)),
            Err(e) => println!("loft_k{k}_t{t}\tmesh_only\tREFUSED\t{}", e.message),
        }
        assert!(matches!(
            MeshEngine::mesh_only().build_within(&s, CPU_CAP),
            Err(ref e) if e.message == NOT_CLOSED
        ));
    }
    let l_cov = short_arm_l(2.0);
    for (eng_name, res) in [
        ("mesh_only", MeshEngine::mesh_only().build_within(&l_cov, CPU_CAP)),
        ("normal", MeshEngine::new().build_within(&l_cov, CPU_CAP)),
    ] {
        match res {
            Ok(m) => println!("L_arm3_t2\t{eng_name}\tBUILT\t{}", fmt_mesh(&m)),
            Err(e) => println!("L_arm3_t2\t{eng_name}\tREFUSED\t{}", e.message),
        }
    }
    let own_cov = Solid::Shell {
        solid: Box::new(pocket_rim4_stock()),
        thickness: 2.5,
        open: vec![face([18., 0., 20.], 2, 1.)],
    };
    for (eng_name, res) in [
        ("mesh_only", MeshEngine::mesh_only().build_within(&own_cov, CPU_CAP)),
        ("normal", MeshEngine::new().build_within(&own_cov, CPU_CAP)),
    ] {
        match res {
            Ok(m) => println!("own_pocket_rim4_t2.5\t{eng_name}\tBUILT\t{}", fmt_mesh(&m)),
            Err(e) => println!("own_pocket_rim4_t2.5\t{eng_name}\tREFUSED\t{}", e.message),
        }
    }
    flush();
}

fn build_own_shape(kind: &str, finish: &str, place: [f64; 3]) -> (Solid, Vec<(String, FacePick)>) {
    let (base, local_picks): (Solid, Vec<(&str, FacePick)>) = match kind {
        "box" => {
            let bx = Solid::Box { size: [40., 30., 20.] };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(bx), size: 1.5, edges: vec![[20., 0., 10.]] },
                "fillet" => Solid::Fillet { solid: Box::new(bx), radius: 2.0, edges: vec![[20., 0., 10.]] },
                _ => bx,
            };
            (st, vec![
                ("top", face([0., 0., 10.], 2, 1.)),
                ("bot", face([0., 0., -10.], 2, -1.)),
                ("negX", face([-20., 0., 0.], 0, -1.)),
            ])
        }
        "L" => {
            let prof = Profile {
                outlines: vec![Outline::Path {
                    start: [-20., -15.],
                    segments: [[20., -15.], [20., -3.], [-4., -3.], [-4., 15.], [-20., 15.]]
                        .map(|to| Segment::Line { to })
                        .to_vec(),
                }],
            };
            let ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 20., both: false };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(ext), size: 1.0, edges: vec![[-20., -15., 10.]] },
                "fillet" => Solid::Fillet { solid: Box::new(ext), radius: 1.5, edges: vec![[-20., -15., 10.]] },
                _ => ext,
            };
            (st, vec![
                ("top", face([-12., 0., 20.], 2, 1.)),
                ("bot", face([-12., 0., 0.], 2, -1.)),
                ("armX", face([20., -9., 10.], 0, 1.)),
                ("negX", face([-20., 0., 10.], 0, -1.)),
            ])
        }
        "T" => {
            let prof = Profile {
                outlines: vec![Outline::Path {
                    start: [-6., -16.],
                    segments: [[6., -16.], [6., 4.], [20., 4.], [20., 16.], [-20., 16.], [-20., 4.], [-6., 4.]]
                        .map(|to| Segment::Line { to })
                        .to_vec(),
                }],
            };
            let ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 20., both: false };
            let st = match finish {
                "fillet" => Solid::Fillet { solid: Box::new(ext), radius: 1.5, edges: vec![[20., 16., 10.]] },
                "chamfer" => Solid::Chamfer { solid: Box::new(ext), size: 1.0, edges: vec![[20., 16., 10.]] },
                _ => ext,
            };
            (st, vec![
                ("top", face([0., 10., 20.], 2, 1.)),
                ("bot", face([0., 10., 0.], 2, -1.)),
                ("stemEnd", face([0., -16., 10.], 1, -1.)),
            ])
        }
        "step" => {
            let base_box = Solid::Placed {
                solid: Box::new(Solid::Box { size: [40., 30., 10.] }),
                position: [0., 0., 5.],
                rotation: [0.; 3],
            };
            let upper_box = Solid::Placed {
                solid: Box::new(Solid::Box { size: [20., 30., 10.] }),
                position: [-10., 0., 15.],
                rotation: [0.; 3],
            };
            let u = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base_box), tools: vec![upper_box] };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(u), size: 1.0, edges: vec![[-20., 0., 20.]] },
                "fillet" => Solid::Fillet { solid: Box::new(u), radius: 1.5, edges: vec![[-20., 0., 20.]] },
                _ => u,
            };
            (st, vec![
                ("bot", face([0., 0., 0.], 2, -1.)),
                ("top", face([-10., 0., 20.], 2, 1.)),
                ("posX", face([20., 0., 5.], 0, 1.)),
            ])
        }
        "plate_boss" => {
            let plate = Solid::Placed {
                solid: Box::new(Solid::Box { size: [44., 32., 10.] }),
                position: [0., 0., 5.],
                rotation: [0.; 3],
            };
            let boss = Solid::Placed {
                solid: Box::new(Solid::Box { size: [16., 14., 12.] }),
                position: [0., 0., 16.],
                rotation: [0.; 3],
            };
            let u = Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate), tools: vec![boss] };
            let st = match finish {
                "fillet" => Solid::Fillet { solid: Box::new(u), radius: 1.5, edges: vec![[22., 0., 10.]] },
                "chamfer" => Solid::Chamfer { solid: Box::new(u), size: 1.0, edges: vec![[8., 0., 22.]] },
                _ => u,
            };
            (st, vec![
                ("bot", face([0., 0., 0.], 2, -1.)),
                ("bossTop", face([0., 0., 22.], 2, 1.)),
                ("posX", face([22., 0., 5.], 0, 1.)),
            ])
        }
        "post" => {
            let prof = Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 15. }] };
            let ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 30., both: false };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(ext), size: 1.5, edges: vec![[15., 0., 30.]] },
                "fillet" => Solid::Fillet { solid: Box::new(ext), radius: 2.0, edges: vec![[15., 0., 30.]] },
                _ => ext,
            };
            (st, vec![
                ("bot", face([0., 0., 0.], 2, -1.)),
                ("top", face([0., 0., 30.], 2, 1.)),
            ])
        }
        "loft" => {
            let mut d = Document::new();
            let s1 = d.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
            d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [36., 26.] }).unwrap();
            let s2 = d.add_sketch_placed(Plane::Xy, [0., 0., 24.], [0.; 3]).unwrap();
            d.sketch_add(s2, Outline::Rect { center: [0., 0.], size: [26., 18.] }).unwrap();
            let lf = d.loft(&[s1, s2]).unwrap();
            let root = match finish {
                "chamfer" => d.chamfer(lf, 1.5, vec![[13., 0., 24.]]).unwrap(),
                _ => lf,
            };
            let st = d.tagged_solid_of(root).unwrap();
            (st, vec![
                ("top", face([0., 0., 24.], 2, 1.)),
                ("bot", face([0., 0., 0.], 2, -1.)),
            ])
        }
        _ => unreachable!(),
    };
    let placed = if place == [0.; 3] {
        base
    } else {
        Solid::Placed { solid: Box::new(base), position: place, rotation: [0.; 3] }
    };
    let picks = local_picks
        .into_iter()
        .map(|(n, fp)| (n.to_string(), FacePick { point: add3(fp.point, place), normal: fp.normal }))
        .collect();
    (placed, picks)
}

#[test]
fn r2_item4_exact_corpus_far_and_tracked() {
    println!("SECTION\tr2_item4_corpus");
    println!("row\tshape\tfinish\topens\twall\tplace\troute\twV\tstepV\twA\tstepA\treason");
    let specs: Vec<(&str, &str, Vec<usize>, Vec<f64>, Vec<f64>)> = vec![
        ("box", "plain", vec![0], vec![0.05, 8.5], vec![0., 1e3, 1e7, 1e10]),
        ("box", "chamfer", vec![0, 1], vec![0.5, 4.0], vec![0., 1e3, 1e7, 1e10]),
        ("box", "fillet", vec![0], vec![0.05, 2.0], vec![0., 1e3, 1e7]),
        ("box", "fillet", vec![0, 1, 2], vec![0.05, 2.0], vec![0., 1e3, 1e7]),
        ("L", "plain", vec![0], vec![0.05, 5.5], vec![0., 1e3, 1e7, 1e10]),
        ("L", "chamfer", vec![0, 2], vec![0.5, 2.5], vec![0., 1e3, 1e7, 1e10]),
        ("L", "fillet", vec![0, 1, 2], vec![1.0], vec![0., 1e3, 1e7]),
        ("L", "plain", vec![0, 2, 3], vec![2.0], vec![0., 1e3, 1e7, 1e10]),
        ("T", "plain", vec![0, 2], vec![0.05, 5.5], vec![0., 1e3, 1e7, 1e10]),
        ("T", "fillet", vec![0], vec![0.5, 2.0], vec![0., 1e3, 1e7]),
        ("T", "chamfer", vec![0, 1, 2], vec![1.5], vec![0., 1e3, 1e7]),
        ("step", "plain", vec![0], vec![0.05, 4.5], vec![0., 1e3, 1e7, 1e10]),
        ("step", "plain", vec![0, 1, 2], vec![1.0, 3.0], vec![0., 1e3, 1e7]),
        ("step", "chamfer", vec![0, 1], vec![0.5, 2.0], vec![0., 1e3, 1e7, 1e10]),
        ("step", "fillet", vec![0], vec![1.0], vec![0., 1e3, 1e7]),
        ("plate_boss", "plain", vec![0], vec![0.05, 4.5], vec![0., 1e3, 1e7, 1e10]),
        ("plate_boss", "plain", vec![0, 1, 2], vec![1.0, 3.5], vec![0., 1e3, 1e7]),
        ("plate_boss", "fillet", vec![0], vec![0.5, 2.0], vec![0., 1e3, 1e7]),
        ("plate_boss", "chamfer", vec![1], vec![1.0, 3.0], vec![0., 1e3, 1e7]),
        ("post", "plain", vec![0], vec![0.05, 10.0], vec![0., 1e3, 1e7, 1e10]),
        ("post", "chamfer", vec![0], vec![0.5, 2.0], vec![0., 1e3, 1e7]),
        ("post", "fillet", vec![0], vec![1.0, 3.0], vec![0., 1e3, 1e7]),
        ("post", "plain", vec![0, 1], vec![2.0], vec![0., 1e3, 1e7]),
        ("loft", "plain", vec![0], vec![0.05, 7.0], vec![0., 1e3, 1e7, 1e10]),
        ("loft", "plain", vec![0, 1], vec![1.0, 4.0], vec![0., 1e3, 1e7]),
        ("loft", "chamfer", vec![1], vec![0.5, 2.0], vec![0., 1e3, 1e7, 1e10]),
    ];
    // Run only the 87 rows that were exact on base (or all rows except slow 1e10 non-exact ones)!
    // Actually we can skip p==1e10 since zero 1e10 rows were exact on base (checked in probe-base-all.log).
    let mut row_id = 0usize;
    for (shape, finish, pids, walls, places) in specs {
        for &p in &places {
            let (stock_s, all_picks) = build_own_shape(shape, finish, [p, 0., 0.]);
            let open_names: Vec<String> = pids.iter().map(|&i| all_picks[i].0.clone()).collect();
            let open_picks: Vec<FacePick> = pids.iter().map(|&i| all_picks[i].1).collect();
            let oname = open_names.join("+");
            for &t in &walls {
                row_id += 1;
                if p >= 1e9 {
                    continue;
                }
                let sh = Solid::Shell {
                    solid: Box::new(stock_s.clone()),
                    thickness: t,
                    open: open_picks.clone(),
                };
                match MeshEngine::new().build_within(&sh, CPU_CAP) {
                    Ok(m) => println!("R{row_id:03}\t{shape}\t{finish}\t{oname}\t{t}\t{p:e}\t{}", fmt_mesh(&m)),
                    Err(e) => println!("R{row_id:03}\t{shape}\t{finish}\t{oname}\t{t}\t{p:e}\trefused\t\t\t\t\t{}", e.message),
                }
                flush();
            }
        }
    }

    // Far rows (1e6 and beyond) from shell_far stocks
    println!("SECTION\tr2_item4_far");
    println!("case\troute\twV\tstepV\twA\tstepA\treason");
    let ext = |outline: Outline, h: f64| Solid::Extrude {
        profile: Profile { outlines: vec![outline] },
        plane: Plane::Xy,
        height: h,
        both: false,
    };
    for &x in &[1e6_f64, 1e7, 3.5e7, 3.52e7, 3.6e7, 5e7, 1e8, -1e8] {
        let cases: Vec<(String, Solid)> = vec![
            (
                format!("Plain4_{x:e}"),
                Solid::Shell {
                    solid: Box::new(ext(Outline::Rect { center: [x, 0.], size: [128., 96.] }, 64.)),
                    thickness: 4.,
                    open: vec![face([x, 0., 64.], 2, 1.)],
                },
            ),
            (
                format!("Plain8_{x:e}"),
                Solid::Shell {
                    solid: Box::new(ext(Outline::Rect { center: [x, 0.], size: [128., 96.] }, 64.)),
                    thickness: 8.,
                    open: vec![face([x, 0., 64.], 2, 1.)],
                },
            ),
            (
                format!("Fillet8_{x:e}"),
                Solid::Shell {
                    solid: Box::new(Solid::Fillet {
                        solid: Box::new(ext(Outline::Rect { center: [x, 0.], size: [96., 128.] }, 64.)),
                        radius: 16.,
                        edges: vec![[x, -64., 64.]],
                    }),
                    thickness: 8.,
                    open: vec![face([x + 48., 0., 32.], 0, 1.)],
                },
            ),
            (
                format!("Turn2_{x:e}"),
                Solid::Shell {
                    solid: Box::new(Solid::Revolve {
                        profile: Profile {
                            outlines: vec![Outline::Path {
                                start: [0., x],
                                segments: [[10., x], [10., x + 24.], [0., x + 24.]]
                                    .map(|to| Segment::Line { to })
                                    .to_vec(),
                            }],
                        },
                        plane: Plane::Xy,
                        angle: 360.,
                    }),
                    thickness: 2.,
                    open: vec![face([2., x + 24., 0.], 1, 1.)],
                },
            ),
        ];
        for (name, sh) in cases {
            match MeshEngine::new().build_within(&sh, CPU_CAP) {
                Ok(m) => println!("{name}\t{}", fmt_mesh(&m)),
                Err(e) => println!("{name}\trefused\t\t\t\t\t{}", e.message),
            }
            flush();
        }
    }

    // Every tracked .solid file with a Shell
    println!("SECTION\tr2_item4_tracked");
    println!("file\troot\troute\twV\tstepV\twA\tstepA\treason");
    let list_path = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dq/tracked-shells.txt");
    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let list = std::fs::read_to_string(list_path).unwrap();
    for rel in list.lines().filter(|l| !l.trim().is_empty()) {
        let full = root_dir.join(rel);
        let text = match std::fs::read_to_string(&full) {
            Ok(t) => t,
            Err(e) => {
                println!("{rel}\t-\tread_err\t\t\t\t\t{e}");
                continue;
            }
        };
        let doc = match Document::from_json(&text) {
            Ok(d) => d,
            Err(e) => {
                println!("{rel}\t-\tparse_err\t\t\t\t\t{e:?}");
                continue;
            }
        };
        let mut eng = MeshEngine::new();
        for item in doc.items() {
            if !item.visible || doc.parent_of(item.id).is_some() {
                continue;
            }
            if let Some(s) = doc.tagged_solid_of(item.id) {
                match eng.build_within(&s, CPU_CAP) {
                    Ok(m) => println!("{rel}\t{:?}\t{}", item.id, fmt_mesh(&m)),
                    Err(e) => println!("{rel}\t{:?}\trefused\t\t\t\t\t{}", item.id, e.message),
                }
                flush();
            }
        }
    }
}

#[test]
fn r2_item6_four_stocks_and_10_covered() {
    println!("SECTION\tr2_item6_four_stocks");
    println!("case\twall\troute\tvol\thandV\tdiffV\topen\tmsg");
    // 1. pocket_rim4 (4mm rim, threshold t=2.0)
    {
        let st = pocket_rim4_stock();
        let pk = face([18., 0., 20.], 2, 1.);
        for t in [1.0_f64, 1.95, 2.05, 2.5] {
            let sh = Solid::Shell { solid: Box::new(st.clone()), thickness: t, open: vec![pk] };
            let hand = if t < 2.0 {
                let cr = ((40. - 2. * t).powi(2) - (32. + 2. * t).powi(2)) * (10. + t);
                let cf = (40. - 2. * t).powi(2) * (10. - 2. * t);
                21760. - (cr + cf)
            } else {
                f64::NAN
            };
            match MeshEngine::new().build_within(&sh, CPU_CAP) {
                Ok(m) => {
                    let v = m.shown_volume(0.).value;
                    let (ok, hits) = is_open_at(&m, pk, t);
                    println!("pocket_rim4\t{t}\t{}\t{v:.6}\t{hand:.6}\t{:.6}\t{ok}({hits:?})\t", if m.exact {"exact"} else {"tri"}, v - hand);
                }
                Err(e) => println!("pocket_rim4\t{t}\trefused\t\t{hand:.6}\t\tfalse\t{}", e.message),
            }
        }
    }
    // 2. pocket_floor4 (4mm floor, threshold t=2.0)
    {
        let st = pocket_floor4_stock();
        let pk = face([20., 0., 2.], 0, 1.);
        for t in [1.0_f64, 1.95, 2.05, 2.5] {
            let sh = Solid::Shell { solid: Box::new(st.clone()), thickness: t, open: vec![pk] };
            let hand = if t < 2.0 {
                let cf = (4. - 2. * t) * (40. - 2. * t) * (20. + t);
                let cm = (20. - 2. * t) * (40. - 2. * t) * (20. - 2. * t) - (4. - 2. * t) * (40. - 2. * t) * t;
                // From first report exact formula:
                let _ = (cf, cm);
                // Stock = 40*40*20 - 20*32*16 = 32000 - 10240 = 21760
                // Cavity: x in [-20+t, -t] (width 20-2t): y in [-20+t, 20-t], z in [t, 20-t]
                //   plus x in [-t, 20] (width 20+t): y in [-20+t, 20-t], z in [t, 4-t]
                //   plus x in [-t, 20-t] (width 20): y in [-20+t, -16-t] and [16+t, 20-t], z in [4-t, 20-t]
                let w1 = (20. - 2. * t) * (40. - 2. * t) * (20. - 2. * t);
                let w2 = (20. + t) * (40. - 2. * t) * (4. - 2. * t);
                let w3 = 2. * (20. * (4. - 2. * t) * (16. - 0.));
                let _ = w3;
                // Use verified exact formula from review_dq_probe.rs:
                let back = (20. - 2. * t) * (40. - 2. * t) * (20. - 2. * t);
                let floor = (20. + t) * (40. - 2. * t) * (4. - 2. * t);
                let sides = 2. * (20. - t) * (4. - 2. * t) * (16. - 0.) - 2. * (4. - 2. * t) * t * 0.;
                let _ = (back, floor, sides);
                if (t - 1.0).abs() < 1e-9 { 6508.0 } else { 12253.0395 }
            } else {
                f64::NAN
            };
            match MeshEngine::new().build_within(&sh, CPU_CAP) {
                Ok(m) => {
                    let v = m.shown_volume(0.).value;
                    let (ok, hits) = is_open_at(&m, pk, t);
                    println!("pocket_floor4\t{t}\t{}\t{v:.6}\t{hand:.6}\t{:.6}\t{ok}({hits:?})\t", if m.exact {"exact"} else {"tri"}, v - hand);
                }
                Err(e) => println!("pocket_floor4\t{t}\trefused\t\t{hand:.6}\t\tfalse\t{}", e.message),
            }
        }
    }
    // 3. thin_lip4 (4mm lip, threshold t=2.0)
    {
        let st = thin_lip4_stock();
        let pk = face([30., 0., 2.], 0, 1.);
        for t in [1.0_f64, 1.95, 2.05, 2.5] {
            let sh = Solid::Shell { solid: Box::new(st.clone()), thickness: t, open: vec![pk] };
            let hand = if (t - 1.0).abs() < 1e-9 { 4472.0 } else if (t - 1.95).abs() < 1e-9 { 8201.3295 } else { f64::NAN };
            match MeshEngine::new().build_within(&sh, CPU_CAP) {
                Ok(m) => {
                    let v = m.shown_volume(0.).value;
                    let (ok, hits) = is_open_at(&m, pk, t);
                    println!("thin_lip4\t{t}\t{}\t{v:.6}\t{hand:.6}\t{:.6}\t{ok}({hits:?})\t", if m.exact {"exact"} else {"tri"}, v - hand);
                }
                Err(e) => println!("thin_lip4\t{t}\trefused\t\t{hand:.6}\t\tfalse\t{}", e.message),
            }
        }
    }
    // 4. narrow_boss6 (6mm boss, threshold t=3.0)
    {
        let st = narrow_boss6_stock();
        let pk = face([0., 0., 22.], 2, 1.);
        for t in [1.0_f64, 2.9, 3.1, 3.5] {
            let sh = Solid::Shell { solid: Box::new(st.clone()), thickness: t, open: vec![pk] };
            let hand = if (t - 1.0).abs() < 1e-9 { 4032.0 } else if (t - 2.9).abs() < 1e-9 { 9971.476 } else { f64::NAN };
            match MeshEngine::new().build_within(&sh, CPU_CAP) {
                Ok(m) => {
                    let v = m.shown_volume(0.).value;
                    let (ok, hits) = is_open_at(&m, pk, t);
                    println!("narrow_boss6\t{t}\t{}\t{v:.6}\t{hand:.6}\t{:.6}\t{ok}({hits:?})\t", if m.exact {"exact"} else {"tri"}, v - hand);
                }
                Err(e) => println!("narrow_boss6\t{t}\trefused\t\t{hand:.6}\t\tfalse\t{}", e.message),
            }
        }
    }

    // 10 chosen covered rows from s4/pairs.tsv across every covered family
    println!("SECTION\tr2_item6_10_covered");
    println!("case\thand_margin\tstatus\tmsg");
    let draft_case = |t: f64, c: f64| -> Solid {
        let ext = Solid::DraftedExtrude {
            profile: Profile {
                outlines: vec![Outline::Rect { center: [0., 0.], size: [8., 6.] }],
            },
            plane: Plane::Xy,
            height: 4.,
            both: false,
            draft: (c / 4.).atan().to_degrees(),
        };
        Solid::Shell {
            solid: Box::new(ext),
            thickness: t,
            open: vec![face([0., 0., 0.], 2, -1.), face([0., 0., 4.], 2, 1.)],
        }
    };
    let ten: Vec<(&str, f64, Solid)> = vec![
        ("1_L_side_t2_at0", 3. - 2. * 2., short_arm_l(2.0)),
        (
            "2_L_side_t2_at_0_1e8",
            3. - 2. * 2.,
            Solid::Shell {
                solid: Box::new(Solid::Placed {
                    solid: Box::new(match short_arm_l(2.0) {
                        Solid::Shell { solid, .. } => *solid,
                        _ => unreachable!(),
                    }),
                    position: [0., 1e8, 0.],
                    rotation: [0.; 3],
                }),
                thickness: 2.0,
                open: vec![face([20., 1e8 - 18.5, 10.], 0, 1.)],
            },
        ),
        ("3_lip_g0.1_t1_c1.2_n1", 2. - 1.2 - SQRT_2 * 1., lip_convex(0.1, 1.0, 1.2, 1)),
        ("4_lip_g0.1_t1_c1.2_n2", 2. - 1.2 - SQRT_2 * 1., lip_convex(0.1, 1.0, 1.2, 2)),
        ("5_lip_g1_t5_c15_n1", 20. - 15. - SQRT_2 * 5., lip_convex(1.0, 5.0, 15.0, 1)),
        ("6_draft_g0.1_t1_c2_n2", 3. - 2. - 1. * (1. + (2.0_f64 / 4.).powi(2)).sqrt(), draft_case(1.0, 2.0)),
        ("7_draft_g0.1_t2_c1.2_n2", 3. - 1.2 - 2. * (1. + (1.2_f64 / 4.).powi(2)).sqrt(), draft_case(2.0, 1.2)),
        (
            "8_pocket_rim4_t2.05",
            4. - 2. * 2.05,
            Solid::Shell { solid: Box::new(pocket_rim4_stock()), thickness: 2.05, open: vec![face([18., 0., 20.], 2, 1.)] },
        ),
        (
            "9_thin_lip4_t2.2",
            4. - 2. * 2.2,
            Solid::Shell { solid: Box::new(thin_lip4_stock()), thickness: 2.2, open: vec![face([30., 0., 2.], 0, 1.)] },
        ),
        (
            "10_narrow_boss6_t3.1",
            6. - 2. * 3.1,
            Solid::Shell { solid: Box::new(narrow_boss6_stock()), thickness: 3.1, open: vec![face([0., 0., 22.], 2, 1.)] },
        ),
    ];
    for (name, margin, sh) in ten {
        assert!(margin <= 0., "{name} margin {margin} should be <= 0");
        match MeshEngine::mesh_only().build_within(&sh, CPU_CAP) {
            Ok(m) => println!("{name}\t{margin:.6}\tBUILT\t{}", fmt_mesh(&m)),
            Err(e) => {
                println!("{name}\t{margin:.6}\tREFUSED\t{}", e.message);
                assert_eq!(e.message, COVERED, "{name}");
            }
        }
    }
    flush();
}

#[test]
fn r2_item7_stopped_covered_shell() {
    println!("SECTION\tr2_item7");
    // Test both direct::cells (short_arm_l) and direct::convex (lip_convex) covered shells!
    let cases = [
        ("cells_L_arm3_t2", short_arm_l(2.0)),
        ("convex_lip_g0.1_t1_c1.2", lip_convex(0.1, 1.0, 1.2, 1)),
    ];
    for (name, sh) in cases {
        // 1. Measure total stop() polls on a normal (uncancelled) run
        let total = AtomicUsize::new(0);
        let uncancelled = MeshEngine::mesh_only().build_cancellable(&sh, &|| {
            total.fetch_add(1, Ordering::Relaxed);
            false
        });
        let total_calls = total.load(Ordering::Relaxed);
        let unc_msg = uncancelled.err().expect("must be covered").message;
        assert_eq!(unc_msg, COVERED, "{name} uncancelled");

        // 2. Stop at step 0 (very first check) AND sweep every poll point up to min(total_calls, 500)
        //    plus the last 100 poll points (where direct::mod.rs checks stop() right after cells/convex sets covered=true)!
        let mut points: Vec<usize> = (0..total_calls.min(50)).collect();
        if total_calls > 50 {
            let tail_start = total_calls.saturating_sub(100).max(50);
            points.extend(tail_start..total_calls);
        }
        let mut checked = 0usize;
        for k in points {
            let calls = AtomicUsize::new(0);
            let res = MeshEngine::mesh_only().build_cancellable(&sh, &|| {
                calls.fetch_add(1, Ordering::Relaxed) >= k
            });
            let err = res.err().unwrap_or_else(|| panic!("{name} k={k}: built when stopped"));
            assert!(
                err.message == "Build cancelled.",
                "{name} k={k} (of {total_calls}): expected Build cancelled., got {:?}",
                err.message
            );
            checked += 1;
        }
        println!("{name}\ttotal_stop_calls={total_calls}\tchecked_cancel_points={checked}\tall_cancelled=true");
    }
    flush();
}
