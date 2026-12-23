use solid_engine::{
    rounded_within, shown_step, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Profile,
    Segment, Solid, P3,
};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::time::Duration;

const CPU_CAP: Duration = Duration::from_secs(120);

fn face(point: P3, axis: usize, sign: f64) -> FacePick {
    let mut normal = [0.; 3];
    normal[axis] = sign;
    FacePick { point, normal }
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

#[test]
fn supp_item3_20_far_triangle_shells_and_roundtrip() {
    println!("SECTION\tsupp_item3");
    println!("case\troute\twrittenV\thandV\tstepV\tinV\twrittenA\thandA\tstepA\tinA\topen\thits\tmsg");

    // Own stock: 40 x 30 x 20 box with Fillet r=3 on bottom edge [20, y, -10] (length 30),
    // wall t=2.0, open top z=+10.
    let (w, d, h, r, t) = (40.0_f64, 30.0_f64, 20.0_f64, 3.0_f64, 2.0_f64);
    let r_in = r - t;
    let s_out = w * h - (1. - PI / 4.) * r * r;
    let p_out = 2. * (w + h) - (2. - PI / 2.) * r;
    let v_out = s_out * d;
    let a_out = 2. * s_out + p_out * d;
    let s_in = (w - 2. * t) * (h - t) - (1. - PI / 4.) * r_in * r_in;
    let p_in = 2. * ((w - 2. * t) + (h - t)) - (2. - PI / 2.) * r_in;
    let v_in = s_in * (d - 2. * t);
    let a_in = 2. * s_in + p_in * (d - 2. * t);
    let mouth = (w - 2. * t) * (d - 2. * t);
    let hand_v = v_out - v_in;
    let hand_a = a_out + a_in - 2. * mouth;

    let base_box = Solid::Box { size: [w, d, h] };
    let base_fil = Solid::Fillet {
        solid: Box::new(base_box),
        radius: r,
        edges: vec![[w / 2., 0., -h / 2.]],
    };

    let dirs: [(&str, [f64; 3]); 5] = [
        ("X", [1., 0., 0.]),
        ("Y", [0., 1., 0.]),
        ("Z", [0., 0., 1.]),
        ("diagPPP", [1., 1., 1.]),
        ("diagNPN", [-1., 1., -1.]),
    ];
    for &dist in &[1e6_f64, 1e7, 1e8, -1e8] {
        for &(dname, dir) in &dirs {
            let at = [dir[0] * dist, dir[1] * dist, dir[2] * dist];
            let placed = Solid::Placed { solid: Box::new(base_fil.clone()), position: at, rotation: [0.; 3] };
            let pick = face([at[0], at[1], at[2] + h / 2.], 2, 1.);
            let sh = Solid::Shell { solid: Box::new(placed), thickness: t, open: vec![pick] };
            let label = format!("filbox_{dname}_{dist:e}");
            match MeshEngine::mesh_only().build(&sh) {
                Ok(m) => {
                    let v = m.shown_volume(0.);
                    let a = m.shown_area(0.);
                    let sv = shown_step(v.error);
                    let sa = shown_step(a.error);
                    let wv = rounded_within(v.value, v.error);
                    let wa = rounded_within(a.value, a.error);
                    let inv = (wv - hand_v).abs() <= sv + 1e-9;
                    let ina = (wa - hand_a).abs() <= sa + 1e-9;
                    let (ok, hits) = is_open_at(&m, pick, t);
                    println!(
                        "{label}\ttri\t{wv:.6}\t{hand_v:.6}\t{sv}\t{inv}\t{wa:.6}\t{hand_a:.6}\t{sa}\t{ina}\t{ok}\t{hits:?}\t"
                    );
                }
                Err(e) => {
                    println!("{label}\trefused\t\t{hand_v:.6}\t\tfalse\t\t{hand_a:.6}\t\tfalse\tfalse\t[]\t{}", e.message);
                }
            }
        }
    }

    // Round-trip: Move out (+at), Shell in triangles, Move back (-at)!
    for &(label, at) in &[
        ("roundtrip_1e6X", [1e6, 0., 0.]),
        ("roundtrip_1e7Y", [0., 1e7, 0.]),
        ("roundtrip_1e8Diag", [1e8, 1e8, 1e8]),
        ("roundtrip_neg1e8Z", [0., 0., -1e8]),
    ] {
        let out_s = Solid::Placed { solid: Box::new(base_fil.clone()), position: at, rotation: [0.; 3] };
        let pick_far = face([at[0], at[1], at[2] + h / 2.], 2, 1.);
        let sh = Solid::Shell { solid: Box::new(out_s), thickness: t, open: vec![pick_far] };
        let back = Solid::Placed {
            solid: Box::new(sh),
            position: [-at[0], -at[1], -at[2]],
            rotation: [0.; 3],
        };
        let pick0 = face([0., 0., h / 2.], 2, 1.);
        match MeshEngine::mesh_only().build(&back) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let sv = shown_step(v.error);
                let sa = shown_step(a.error);
                let wv = rounded_within(v.value, v.error);
                let wa = rounded_within(a.value, a.error);
                let inv = (wv - hand_v).abs() <= sv + 1e-9;
                let ina = (wa - hand_a).abs() <= sa + 1e-9;
                let (ok, hits) = is_open_at(&m, pick0, t);
                println!(
                    "{label}\ttri\t{wv:.6}\t{hand_v:.6}\t{sv}\t{inv}\t{wa:.6}\t{hand_a:.6}\t{sa}\t{ina}\t{ok}\t{hits:?}\t"
                );
            }
            Err(e) => {
                println!("{label}\trefused\t\t{hand_v:.6}\t\tfalse\t\t{hand_a:.6}\t\tfalse\tfalse\t[]\t{}", e.message);
            }
        }
    }
}

#[test]
fn supp_item6a_exact_shell_far_posts() {
    println!("SECTION\tsupp_item6a");
    println!("case\troute\tV\terrV\tA\terrA\topen\treason");
    for &(label, cx, cy) in &[
        ("Chamfer2_1e7", 1e7_f64, 0.),
        ("Chamfer2_5e7", 5e7, 0.),
        ("Chamfer2V_3.5e7", 0., 3.5e7),
        ("Chamfer2V_neg1e8", 0., -1e8),
    ] {
        let post = Solid::Extrude {
            profile: Profile { outlines: vec![Outline::Circle { center: [cx, cy], radius: 12. }] },
            plane: Plane::Xy,
            height: 20.,
            both: false,
        };
        let ch = Solid::Chamfer { solid: Box::new(post), size: 1.5, edges: vec![[cx + 12., cy, 20.]] };
        let pick = face([cx, cy, 0.], 2, -1.);
        let sh = Solid::Shell { solid: Box::new(ch), thickness: 2., open: vec![pick] };
        match MeshEngine::new().build_within(&sh, CPU_CAP) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let (ok, hits) = is_open_at(&m, pick, 2.);
                println!(
                    "{label}\t{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{ok}({hits:?})\t{:?}",
                    if m.exact { "exact" } else { "tri" },
                    v.value, v.error, a.value, a.error,
                    m.approximation_reason().unwrap_or("")
                );
            }
            Err(e) => println!("{label}\trefused\t\t\t\t\tfalse\t{}", e.message),
        }
    }
}

#[test]
fn supp_item6b_three_landing_rows() {
    println!("SECTION\tsupp_item6b");
    println!("case\thandV\trawV\twrittenV\terrV\tstepV");
    let rows = [
        ([15000., 18000., 9000.], 0.05_f64, 51usize, 13_500_000.0_f64),
        ([30000., 30000., 30000.], 0.05, 51, 90_000_000.0),
        ([70000., 84000., 42000.], 0.05, 51, 294_000_000.0),
    ];
    for (size, t, mask, hand_v) in rows {
        let open: Vec<FacePick> = (0..6)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| {
                let mut normal = [0.; 3];
                normal[i / 2] = if i % 2 == 0 { 1. } else { -1. };
                FacePick { point: normal.map(|x| x * size[i / 2] / 2.), normal }
            })
            .collect();
        let body = Solid::Shell { solid: Box::new(Solid::Box { size }), thickness: t, open };
        let m = MeshEngine::new().build_within(&body, CPU_CAP).unwrap();
        let r = m.shown_volume(0.);
        println!(
            "{size:?} wall {t} mask {mask}\t{hand_v:.6}\t{:.6}\t{:.6}\t{:.12}\t{}",
            r.value, r.shown(), r.error, shown_step(r.error)
        );
    }
}

#[test]
fn supp_item2_slit_ray_and_generate_win_docs() {
    // 1. Verify narrow open slits on pocket_rim4 & pocket_floor4 at t=1.8, 1.95
    println!("SECTION\tsupp_item2_slits");
    {
        let outer = Solid::Placed {
            solid: Box::new(Solid::Box { size: [40., 40., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let cut = Solid::Placed {
            solid: Box::new(Solid::Box { size: [32., 32., 12.] }),
            position: [0., 0., 16.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: solid_engine::BoolMode::Difference, a: Box::new(outer), tools: vec![cut] };
        let pick = face([18., 0., 20.], 2, 1.);
        for t in [1.8_f64, 1.95] {
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
            let m = MeshEngine::new().build_within(&sh, CPU_CAP).unwrap();
            let (ok, hits) = is_open_at(&m, pick, t);
            println!("pocket_rim4\tt={t}\topen={ok}\thits={hits:?}");
        }
    }
    {
        let outer = Solid::Placed {
            solid: Box::new(Solid::Box { size: [40., 40., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let cut = Solid::Placed {
            solid: Box::new(Solid::Box { size: [22., 32., 18.] }),
            position: [11., 0., 13.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: solid_engine::BoolMode::Difference, a: Box::new(outer), tools: vec![cut] };
        let pick = face([20., 0., 2.], 0, 1.);
        for t in [1.8_f64, 1.95] {
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
            let m = MeshEngine::new().build_within(&sh, CPU_CAP).unwrap();
            let (ok, hits) = is_open_at(&m, pick, t);
            println!("pocket_floor4\tt={t}\topen={ok}\thits={hits:?}");
        }
    }

    // 2. Print JSON of the two window documents (saved by caller to *.solid.unchecked)
    if std::env::var("PRINT_WIN_DOCS").is_ok() {
        // Doc 1: 40x40x20 box with 32x32x10 top pocket -> Cut 1
        let mut d1 = Document::new();
        let b1 = d1.add(ShapeKind::Box);
        d1.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
        d1.set_position(b1, [0., 10., 0.]);
        let b2 = d1.add(ShapeKind::Box);
        d1.set_shape(b2, Shape::Box { width: 32., height: 12., depth: 32. });
        d1.set_position(b2, [0., 16., 0.]);
        let _cut = d1.combine(CombineMode::Cut, &[b1, b2]).unwrap();
        println!("BEGIN_POCKET_DOC");
        println!("{}", d1.to_json());
        println!("END_POCKET_DOC");

        // Doc 2: Post r=12 h=20 sketched at (1e7, 0) on XZ (extrudes +Y from 0..20), Chamfer 1.5 on top rim y=20
        let mut d2 = Document::new();
        let sk = d2.add_sketch(Plane::Xz);
        d2.sketch_add(sk, Outline::Circle { center: [1e7, 0.], radius: 12. }).unwrap();
        let ext = d2.extrude(sk, 20.).unwrap();
        let _ch = d2.chamfer(ext, 1.5, vec![[1e7 + 12., 20., 0.]]).unwrap();
        println!("BEGIN_POST1E7_DOC");
        println!("{}", d2.to_json());
        println!("END_POST1E7_DOC");
    }
}

#[test]
fn supp_item4_z_displaced_fallback() {
    println!("SECTION\tsupp_item4_z");
    println!("case\tplace\tengine\troute\tvol\tstepV\topen\tmsg");
    let prof_bev = Profile {
        outlines: vec![Outline::Path {
            start: [-16., -15.],
            segments: [[20., -15.], [20., -3.], [-4., -3.], [-4., 15.], [-20., 15.], [-20., -11.]]
                .map(|to| Segment::Line { to })
                .to_vec(),
        }],
    };
    let l_bev = Solid::Extrude { profile: prof_bev, plane: Plane::Xy, height: 20., both: false };
    // Also a box with a 10x10 square through-hole (non-convex, rectilinear -> let's rotate 15 deg so direct::cells declines!)
    let box_hole = Solid::Boolean {
        mode: solid_engine::BoolMode::Difference,
        a: Box::new(Solid::Box { size: [40., 30., 20.] }),
        tools: vec![Solid::Box { size: [10., 10., 30.] }],
    };
    let t = 2.0_f64;
    for &(name, ref base_s, rot, pick_local) in &[
        ("beveled_L_Z", l_bev, [0., 0., 0.], face([-12., 0., 20.], 2, 1.)),
        ("box_hole_rotZ", box_hole, [0., 0., 15.], face([12., 0., 10.], 2, 1.)),
    ] {
        for &p in &[1e9_f64, 3e9, 8e9] {
            let at = [0., 0., p];
            let placed = Solid::Placed { solid: Box::new(base_s.clone()), position: at, rotation: rot };
            let pick = FacePick {
                point: [pick_local.point[0], pick_local.point[1], pick_local.point[2] + p],
                normal: pick_local.normal,
            };
            let sh = Solid::Shell { solid: Box::new(placed), thickness: t, open: vec![pick] };
            for eng in ["normal", "mesh_only"] {
                let res = if eng == "normal" {
                    MeshEngine::new().build_within(&sh, CPU_CAP)
                } else {
                    MeshEngine::mesh_only().build(&sh)
                };
                match res {
                    Ok(m) => {
                        let v = m.shown_volume(0.);
                        let (ok, hits) = is_open_at(&m, pick, t);
                        println!(
                            "{name}\t{p:e}\t{eng}\t{}\t{:.6}\t{}\t{ok}({hits:?})\t{}",
                            if m.exact { "exact" } else { "tri" },
                            v.value, shown_step(v.error), m.approximation_reason().unwrap_or("")
                        );
                    }
                    Err(e) => println!("{name}\t{p:e}\t{eng}\trefused\t\t\tfalse\t{}", e.message),
                }
            }
        }
    }
}
