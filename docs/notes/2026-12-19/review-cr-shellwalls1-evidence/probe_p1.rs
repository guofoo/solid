use solid_engine::{
    shown_step, BoolMode, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, Segment,
    Solid,
};
use solid_model::{Document, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::io::Write;

fn box_face(size: [f64; 3], i: usize) -> FacePick {
    let mut point = [0.; 3];
    let mut normal = [0.; 3];
    normal[i / 2] = if i % 2 == 0 { 1. } else { -1. };
    point[i / 2] = normal[i / 2] * size[i / 2] / 2.;
    FacePick { point, normal }
}

fn poly_profile(pts: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

fn format_num(v: f64, err: f64) -> String {
    let m = solid_engine::Bounded { value: v, error: err };
    if m.readable(None).is_none() {
        return "UNAVAILABLE".to_string();
    }
    let s = format!("{:.3}", m.shown());
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

fn ray_hits_mesh(mesh: &Mesh, origin: [f64; 3], dir: [f64; 3]) -> Vec<f64> {
    let mut hits = Vec::new();
    for (_, [a, b, c]) in mesh.face_triangles() {
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let h = [
            dir[1] * e2[2] - dir[2] * e2[1],
            dir[2] * e2[0] - dir[0] * e2[2],
            dir[0] * e2[1] - dir[1] * e2[0],
        ];
        let det = e1[0] * h[0] + e1[1] * h[1] + e1[2] * h[2];
        if det.abs() < 1e-12 {
            continue;
        }
        let inv = 1.0 / det;
        let s = [origin[0] - a[0], origin[1] - a[1], origin[2] - a[2]];
        let u = inv * (s[0] * h[0] + s[1] * h[1] + s[2] * h[2]);
        if u < -1e-9 || u > 1.0 + 1e-9 {
            continue;
        }
        let q = [
            s[1] * e1[2] - s[2] * e1[1],
            s[2] * e1[0] - s[0] * e1[2],
            s[0] * e1[1] - s[1] * e1[0],
        ];
        let v = inv * (dir[0] * q[0] + dir[1] * q[1] + dir[2] * q[2]);
        if v < -1e-9 || u + v > 1.0 + 1e-9 {
            continue;
        }
        let t = inv * (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]);
        if t > 0.0 && !hits.iter().any(|&old: &f64| (old - t).abs() < 1e-7) {
            hits.push(t);
        }
    }
    hits.sort_by(f64::total_cmp);
    hits
}

/// Measure wall thickness along an inward ray starting slightly outside a kept face,
/// or verify opening is clear (hits == 0 on the open plane).
fn check_box_walls(mesh: &Mesh, size: [f64; 3], t: f64, mask: usize) -> String {
    let mut notes = Vec::new();
    for i in 0..6 {
        let axis = i / 2;
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let open = (mask & (1 << i)) != 0;
        let half = size[axis] / 2.0;
        let mut origin = [0.0; 3];
        let mut dir = [0.0; 3];
        // Slight off-center offset so ray avoids diagonals
        origin[(axis + 1) % 3] = 0.037 * size[(axis + 1) % 3];
        origin[(axis + 2) % 3] = -0.029 * size[(axis + 2) % 3];
        origin[axis] = sign * (half + 1.0);
        dir[axis] = -sign;
        let hits = ray_hits_mesh(mesh, origin, dir);
        // Translate hits to inward depth from outer plane `half`
        let depths: Vec<f64> = hits.into_iter().map(|h| h - 1.0).collect();
        if open {
            // There should be NO hit near depth 0 (the opening must be open)
            let covered = depths.iter().any(|&d| d.abs() < 0.5 * t);
            if covered {
                notes.push(format!("OPEN_COVERED(f{i},depths={depths:?})"));
            }
        } else {
            // First hit near 0 (outer skin), second hit near t (inner wall)
            let d0 = depths.first().copied();
            let d1 = depths.get(1).copied();
            match (d0, d1) {
                (Some(a), Some(b)) if a.abs() < 1e-4 && (b - t).abs() < 1e-4 => {}
                _ => notes.push(format!("WALL_BAD(f{i},d0={d0:?},d1={d1:?})")),
            }
        }
    }
    if notes.is_empty() {
        "WALLS_OK".to_string()
    } else {
        notes.join(";")
    }
}

fn run_case(
    out: &mut impl Write,
    section: &str,
    name: &str,
    solid: &Solid,
    hand_v: Option<f64>,
    hand_a: Option<f64>,
    wall_check: Option<([f64; 3], f64, usize)>,
) {
    for (rname, mut eng) in [
        ("mesh_only", MeshEngine::mesh_only()),
        ("for_command", MeshEngine::for_command()),
        ("new", MeshEngine::new()),
    ] {
        match eng.build(solid) {
            Ok(mesh) => {
                let sv = mesh.shown_volume(0.);
                let sa = mesh.shown_area(0.);
                let vstep = shown_step(sv.error);
                let astep = shown_step(sa.error);
                let vstr = format_num(sv.value, sv.error);
                let astr = format_num(sa.value, sa.error);
                let verr_rel = hand_v.map(|hv| (sv.value / hv - 1.).abs());
                let aerr_rel = hand_a.map(|ha| (sa.value / ha - 1.).abs());
                let v_in_step = hand_v.map(|hv| {
                    if sv.readable(None).is_none() {
                        true
                    } else {
                        (sv.shown() - hv).abs() <= vstep + 1e-9
                    }
                });
                let a_in_step = hand_a.map(|ha| {
                    if sa.readable(None).is_none() {
                        true
                    } else {
                        (sa.shown() - ha).abs() <= astep + 1e-9
                    }
                });
                let wcheck = wall_check
                    .map(|(sz, t, mask)| check_box_walls(&mesh, sz, t, mask))
                    .unwrap_or_else(|| "-".to_string());
                let reason = mesh.approximation_reason().unwrap_or("-");
                writeln!(
                    out,
                    "{section}\t{name}\t{rname}\tOK\texact={}\traw_v={:.9}\traw_a={:.9}\tshown_v={vstr}\tv_step={vstep}\tshown_a={astr}\ta_step={astep}\thand_v={}\thand_a={}\tv_rel={}\ta_rel={}\tv_step_ok={}\ta_step_ok={}\twalls={wcheck}\treason={reason}",
                    mesh.exact,
                    sv.value,
                    sa.value,
                    hand_v.map_or("-".to_string(), |x| format!("{x:.9}")),
                    hand_a.map_or("-".to_string(), |x| format!("{x:.9}")),
                    verr_rel.map_or("-".to_string(), |x| format!("{x:.3e}")),
                    aerr_rel.map_or("-".to_string(), |x| format!("{x:.3e}")),
                    v_in_step.map_or("-".to_string(), |x| x.to_string()),
                    a_in_step.map_or("-".to_string(), |x| x.to_string()),
                )
                .unwrap();
            }
            Err(e) => {
                writeln!(
                    out,
                    "{section}\t{name}\t{rname}\tERR\tmsg={}",
                    e.message.replace('\t', " ").replace('\n', " ")
                )
                .unwrap();
            }
        }
    }
}

fn box_hand(size: [f64; 3], t: f64, mask: usize) -> (f64, f64) {
    let open = |i: usize| mask & (1 << i) != 0;
    let kept = [0, 1, 2].map(|i| (2 * i..2 * i + 2).filter(|&j| !open(j)).count() as f64);
    let inner = [0, 1, 2].map(|i| size[i] - kept[i] * t);
    let v = t
        * (kept[0] * size[1] * size[2]
            + kept[1] * inner[0] * size[2]
            + kept[2] * inner[0] * inner[1]);
    let mut a = 0.;
    for i in 0..3 {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        a += 2. * (size[j] * size[k] + (kept[i] - 1.) * inner[j] * inner[k]);
    }
    (v, a)
}

fn regular_polygon(n: usize, r: f64) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * (i as f64) / (n as f64);
            [r * a.cos(), r * a.sin()]
        })
        .collect()
}

fn regular_prism_hand(n: usize, r: f64, h: f64, t: f64, open_ends: usize) -> (f64, f64) {
    let alpha = PI / (n as f64);
    let apothem = r * alpha.cos();
    let p0 = 2.0 * (n as f64) * r * alpha.sin();
    let a0 = 0.5 * p0 * apothem;
    let ap_in = apothem - t;
    let scale = ap_in / apothem;
    let p_in = p0 * scale;
    let a_in = a0 * scale * scale;
    let h_in = h - (2 - open_ends) as f64 * t;
    let vol = a0 * h - a_in * h_in;
    let area = p0 * h + p_in * h_in + 2.0 * a0 - 2.0 * (open_ends as f64 - 1.0) * a_in;
    (vol, area)
}

#[test]
fn run_probe_p1() {
    let out_path = std::env::var("PROBE_OUT").expect("PROBE_OUT");
    let save_dir = std::env::var("PROBE_SAVE_DIR").ok();
    let mut out = std::fs::File::create(&out_path).unwrap();

    // === ITEM 1: THE THREE CHANGELOG REPLAYS ===
    {
        // Case 1: Box 100000000 x 120000001 x 60000000, t=0.06, open +X (0), +Y (2), -Y (3) => mask = 1+4+8 = 13
        let sz1 = [100_000_000.0, 120_000_001.0, 60_000_000.0];
        let mask1 = 13usize;
        let mut doc1 = Document::new();
        let b1 = doc1.add(ShapeKind::Box);
        doc1.set_shape(b1, Shape::Box { width: sz1[0], height: sz1[1], depth: sz1[2] });
        let picks1 = [0, 2, 3].into_iter().map(|i| box_face(sz1, i)).collect();
        let sh1 = doc1.shell_faces(b1, 0.06, picks1).unwrap();
        if let Some(dir) = &save_dir {
            std::fs::write(format!("{dir}/case1_120km.solid.unchecked"), doc1.to_json()).unwrap();
        }
        let (hv1, ha1) = box_hand(sz1, 0.06, mask1);
        run_case(&mut out, "item1", "case1_120km", &doc1.tagged_solid_of(sh1).unwrap(), Some(hv1), Some(ha1), Some((sz1, 0.06, mask1)));

        // Case 2: Block 80 x 60 x 40, four top edges chamfered 1 mm, wall 1, bottom (-Y, idx 3) open
        let sz2 = [80.0, 60.0, 40.0];
        let mut doc2 = Document::new();
        let b2 = doc2.add(ShapeKind::Box);
        doc2.set_shape(b2, Shape::Box { width: sz2[0], height: sz2[1], depth: sz2[2] });
        let ch2 = doc2.chamfer(b2, 1.0, vec![
            [40., 30., 0.], [0., 30., -20.], [-40., 30., 0.], [0., 30., 20.]
        ]).unwrap();
        let sh2 = doc2.shell(ch2, 1.0, Some(box_face(sz2, 3))).unwrap();
        if let Some(dir) = &save_dir {
            std::fs::write(format!("{dir}/case2_chamfer4.solid.unchecked"), doc2.to_json()).unwrap();
        }
        let skin2 = |u: f64| {
            let (w, h, d) = (80. - 2. * u, 60. - u, 40. - 2. * u);
            let b = (1. - (2. - SQRT_2) * u).max(0.);
            let v = w * h * d - (w + d) * b * b + 4. * b * b * b / 3.;
            let a = 2. * (w + d) * (h - b) + 2. * SQRT_2 * b * (w + d - 2. * b) + (w - 2. * b) * (d - 2. * b);
            (v, a, w * d)
        };
        let (v0, a0, m0) = skin2(0.);
        let (vi, ai, mi) = skin2(1.);
        let (hv2, ha2) = (v0 - vi, a0 + ai + m0 - mi);
        run_case(&mut out, "item1", "case2_chamfer4", &doc2.tagged_solid_of(sh2).unwrap(), Some(hv2), Some(ha2), Some((sz2, 1.0, 1 << 3)));

        // Case 3a: Slab 1e6 x 1e6 x 1e4, t=0.05, open +Z (4) and -X (1) => mask = 18
        let sz3a = [1_000_000.0, 1_000_000.0, 10_000.0];
        let mask3a = 18usize;
        let mut doc3a = Document::new();
        let b3a = doc3a.add(ShapeKind::Box);
        doc3a.set_shape(b3a, Shape::Box { width: sz3a[0], height: sz3a[1], depth: sz3a[2] });
        let picks3a = [1, 4].into_iter().map(|i| box_face(sz3a, i)).collect();
        let sh3a = doc3a.shell_faces(b3a, 0.05, picks3a).unwrap();
        if let Some(dir) = &save_dir {
            std::fs::write(format!("{dir}/case3_slab1km_z.solid.unchecked"), doc3a.to_json()).unwrap();
        }
        let (hv3, ha3) = box_hand(sz3a, 0.05, mask3a);
        run_case(&mut out, "item1", "case3_slab1km_z", &doc3a.tagged_solid_of(sh3a).unwrap(), Some(hv3), Some(ha3), Some((sz3a, 0.05, mask3a)));

        // Case 3b: Slab 1e6 x 1e4 x 1e6 (Y-up 10m high), t=0.05, open +Y (2) and +X (0) => mask = 5
        let sz3b = [1_000_000.0, 10_000.0, 1_000_000.0];
        let mask3b = 5usize;
        let mut doc3b = Document::new();
        let b3b = doc3b.add(ShapeKind::Box);
        doc3b.set_shape(b3b, Shape::Box { width: sz3b[0], height: sz3b[1], depth: sz3b[2] });
        let picks3b = [0, 2].into_iter().map(|i| box_face(sz3b, i)).collect();
        let sh3b = doc3b.shell_faces(b3b, 0.05, picks3b).unwrap();
        if let Some(dir) = &save_dir {
            std::fs::write(format!("{dir}/case3_slab1km_y.solid.unchecked"), doc3b.to_json()).unwrap();
        }
        let (hv3b, ha3b) = box_hand(sz3b, 0.05, mask3b);
        run_case(&mut out, "item1", "case3_slab1km_y", &doc3b.tagged_solid_of(sh3b).unwrap(), Some(hv3b), Some(ha3b), Some((sz3b, 0.05, mask3b)));
    }

    // === ITEM 3a: DRAFTED EXTRUSION VIA DOCUMENT (TAGGED) vs BARE SOLID ===
    // Check whether Solid::Tagged wrapping Solid::DraftedExtrude bypasses A2 and V5!
    {
        for scale in [1.0, 0.1, 10.0] {
            let (w, h, d) = (80. * scale, 60. * scale, 40. * scale);
            for t in [0.5, 1.0, 2.0, 5.0] {
                for ratio in [0.2, 0.5, 0.6, 1.0, 1.5, 3.0] {
                    let c: f64 = t * ratio;
                    if c >= h / 2.0 || t >= d / 2.0 { continue; }
                    let deg: f64 = (c / d).atan().to_degrees();
                    // Hand formula for drafted rect frustum
                    let slope: f64 = c / d;
                    let slant = slope.hypot(1.0);
                    let layer = |u: f64, ends: f64| {
                        let x = w - 2. * u * slant;
                        let y = h - 2. * u * slant;
                        let z = (d - ends * u).min(y / (2. * slope));
                        let r = slope * z;
                        (
                            z * (x * y - (x + y) * r + 4. * r * r / 3.),
                            2. * slant * z * (x + y - 2. * r),
                            x * y,
                            (x - 2. * r) * (y - 2. * r),
                        )
                    };
                    for n in [1usize, 2] {
                        let ends = 2.0 - n as f64;
                        let (v0, a0, b0, f0) = layer(0., ends);
                        let (vi, ai, bi, fi) = layer(t, ends);
                        let hv = v0 - vi;
                        let ha = a0 + ai + b0 - bi + f0 + (2. * ends - 1.) * fi;
                        let mut open = vec![
                            FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
                            FacePick { point: [0., 0., d], normal: [0., 0., 1.] },
                        ];
                        open.truncate(n);
                        // 1. Bare DraftedExtrude
                        let bare = Solid::Shell {
                            solid: Box::new(Solid::DraftedExtrude {
                                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, h] }] },
                                plane: Plane::Xy,
                                height: d,
                                both: false,
                                draft: deg,
                            }),
                            thickness: t,
                            open: open.clone(),
                        };
                        run_case(&mut out, "draft_bare", &format!("s{scale}_t{t}_r{ratio}_n{n}"), &bare, Some(hv), Some(ha), None);

                        // 2. Real Document (tagged_solid_of wraps DraftedExtrude in Solid::Tagged!)
                        let mut doc = Document::new();
                        let sk = doc.add_sketch(Plane::Xy);
                        doc.sketch_centre_rectangle(sk, [0., 0.], [w, h], None, false, &[]).unwrap();
                        let ex = doc.extrude(sk, d).unwrap();
                        doc.set_extrude_draft(ex, deg).unwrap();
                        let sh = doc.shell_faces(ex, t, open.clone()).unwrap();
                        let tagged = doc.tagged_solid_of(sh).unwrap();
                        run_case(&mut out, "draft_doc", &format!("s{scale}_t{t}_r{ratio}_n{n}"), &tagged, Some(hv), Some(ha), None);
                        if scale == 1.0 && t == 1.0 && ratio == 1.0 && n == 1 {
                            if let Some(dir) = &save_dir {
                                std::fs::write(format!("{dir}/draft_doc_s1_t1_r1_n1.solid.unchecked"), doc.to_json()).unwrap();
                            }
                        }
                    }
                }
            }
        }
    }

    // === ITEM 3a: FLAT STOCKS OF OUR OWN ===
    // 1. L-shape (normal, narrow arm, open thin arm end, open inner step, multiple openings)
    {
        // L: [-20,20]x[-20,20] minus (0,20]x(0,20], height Z in [-10,10] (20 mm)
        let l_pts = [[-20., -20.], [20., -20.], [20., 0.], [0., 0.], [0., 20.], [-20., 20.]];
        let l_solid = Solid::Extrude { profile: poly_profile(&l_pts), plane: Plane::Xy, height: 20., both: true };
        // Area of L = 40*40 - 20*20 = 1200, Perim = 160
        // Inset by t (for t < 10): arms width 20 - 2t, area = (20-2t)*(40-2t) + (20-2t)*20 = 1200 - 160t + 4t^2?
        // Wait: L minus border of width t:
        // Vertical arm [-20+t, -t] x [-20+t, 20-t]: width (20-2t), height (40-2t)
        // Horizontal arm [-t, 20-t] x [-20+t, -t]: width 20, height (20-2t)
        // Total inset area = (20-2t)*(60-2t) = 1200 - 160t + 4t^2! Perim_in = 160 - 8t!
        for t in [0.001, 0.05, 1.0, 4.0, 9.95, 10.0, 10.5] {
            let a0 = 1200.0;
            let p0 = 160.0;
            let (hv, ha) = if t < 10.0 {
                let ai = (20. - 2. * t) * (60. - 2. * t);
                let pi = 160. - 8. * t;
                let hi = 20. - t;
                (a0 * 20. - ai * hi, p0 * 20. + pi * hi + 2. * a0)
            } else {
                (f64::NAN, f64::NAN)
            };
            let s1 = Solid::Shell {
                solid: Box::new(l_solid.clone()),
                thickness: t,
                open: vec![FacePick { point: [-10., 0., 10.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_L", &format!("L_top_t{t}"), &s1, hv.is_finite().then_some(hv), ha.is_finite().then_some(ha), None);

            // Both Z ends open
            let (hv2, ha2) = if t < 10.0 {
                let ai = (20. - 2. * t) * (60. - 2. * t);
                let pi = 160. - 8. * t;
                (a0 * 20. - ai * 20., p0 * 20. + pi * 20. + 2. * (a0 - ai))
            } else {
                (f64::NAN, f64::NAN)
            };
            let s2 = Solid::Shell {
                solid: Box::new(l_solid.clone()),
                thickness: t,
                open: vec![
                    FacePick { point: [-10., 0., 10.], normal: [0., 0., 1.] },
                    FacePick { point: [-10., 0., -10.], normal: [0., 0., -1.] },
                ],
            };
            run_case(&mut out, "side_L", &format!("L_bothZ_t{t}"), &s2, hv2.is_finite().then_some(hv2), ha2.is_finite().then_some(ha2), None);
        }
        // L open at inner step face x=0, y in [0,20] (normal +X)
        let s_step = Solid::Shell {
            solid: Box::new(l_solid.clone()),
            thickness: 2.0,
            open: vec![FacePick { point: [0., 10., 0.], normal: [1., 0., 0.] }],
        };
        run_case(&mut out, "side_L", "L_open_inner_step_t2", &s_step, None, None, None);

        // L with THIN horizontal arm (height 3 mm, t=2 => arm < 2t = 4), opening at +X end of thin arm!
        let l_thin = [[-20., -20.], [20., -20.], [20., -17.], [0., -17.], [0., 20.], [-20., 20.]];
        let l_thin_solid = Solid::Extrude { profile: poly_profile(&l_thin), plane: Plane::Xy, height: 20., both: true };
        let s_thin_arm = Solid::Shell {
            solid: Box::new(l_thin_solid),
            thickness: 2.0,
            open: vec![FacePick { point: [20., -18.5, 0.], normal: [1., 0., 0.] }],
        };
        run_case(&mut out, "side_L", "L_open_thin_arm_end_t2", &s_thin_arm, None, None, None);
    }

    // 2. T-shape
    {
        // Stem [-5,5]x[-20,0] (width 10), top bar [-20,20]x[0,10] (height 10), Z in [-10,10] (20)
        let t_pts = [[-5., -20.], [5., -20.], [5., 0.], [20., 0.], [20., 10.], [-20., 10.], [-20., 0.], [-5., 0.]];
        let t_solid = Solid::Extrude { profile: poly_profile(&t_pts), plane: Plane::Xy, height: 20., both: true };
        // Area = 10*20 + 40*10 = 600, Perim = 140.
        // For t < 5: inset stem [-5+t, 5-t]x[-20+t, t], inset bar [-20+t, 20-t]x[t, 10-t]:
        // Area_in = (10-2t)*(20) + (40-2t)*(10-2t) = 200 - 40t + 400 - 100t + 4t^2 = 600 - 140t + 4t^2; Perim_in = 140 - 8t
        for t in [0.5, 2.0, 4.95, 5.0, 5.5] {
            let (hv, ha) = if t < 5.0 {
                let ai = 600. - 140. * t + 4. * t * t;
                let pi = 140. - 8. * t;
                (600. * 20. - ai * (20. - t), 140. * 20. + pi * (20. - t) + 2. * 600.)
            } else {
                (f64::NAN, f64::NAN)
            };
            let sh = Solid::Shell {
                solid: Box::new(t_solid.clone()),
                thickness: t,
                open: vec![FacePick { point: [0., 5., 10.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_T", &format!("T_top_t{t}"), &sh, hv.is_finite().then_some(hv), ha.is_finite().then_some(ha), None);
        }
        // T with 3 openings: +Z, +Y (top bar), -Y (bottom of stem)
        let sh_t3 = Solid::Shell {
            solid: Box::new(t_solid.clone()),
            thickness: 1.5,
            open: vec![
                FacePick { point: [0., 5., 10.], normal: [0., 0., 1.] },
                FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
                FacePick { point: [0., -20., 0.], normal: [0., -1., 0.] },
            ],
        };
        run_case(&mut out, "side_T", "T_open3_t1.5", &sh_t3, None, None, None);
    }

    // 3. U-shape (and split coplanar cap at +Y!)
    {
        // U: [-20,20]x[-15,15] minus (-10,10)x(-5,15], Z in [-10,10] (height 20)
        // Base [-20,20]x[-15,-5] (40x10=400), two arms 10x20 each (400). Total area=800, Perim=180
        let u_pts = [
            [-20., -15.], [20., -15.], [20., 15.], [10., 15.],
            [10., -5.], [-10., -5.], [-10., 15.], [-20., 15.],
        ];
        let u_solid = Solid::Extrude { profile: poly_profile(&u_pts), plane: Plane::Xy, height: 20., both: true };
        for t in [0.5, 2.0, 4.95, 5.0, 5.5] {
            let (hv, ha) = if t < 5.0 {
                // Base inset [-20+t, 20-t]x[-15+t, -5-t] + 2 arms (10-2t)x(20):
                // Area_in = (40-2t)*(10-2t) + 2*(10-2t)*20 = 800 - 180t + 4t^2; Perim_in = 180 - 8t
                let ai = 800. - 180. * t + 4. * t * t;
                let pi = 180. - 8. * t;
                (800. * 20. - ai * (20. - t), 180. * 20. + pi * (20. - t) + 2. * 800.)
            } else {
                (f64::NAN, f64::NAN)
            };
            let sh = Solid::Shell {
                solid: Box::new(u_solid.clone()),
                thickness: t,
                open: vec![FacePick { point: [0., -10., 10.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_U", &format!("U_topZ_t{t}"), &sh, hv.is_finite().then_some(hv), ha.is_finite().then_some(ha), None);
        }
        // U open at ONE arm tip (+Y, left arm) — split coplanar cap!
        let sh_u_one_tip = Solid::Shell {
            solid: Box::new(u_solid.clone()),
            thickness: 1.5,
            open: vec![FacePick { point: [-15., 15., 0.], normal: [0., 1., 0.] }],
        };
        // Exact hand for opening ONLY left arm tip (+Y at x in [-20,-10]):
        // Cavity gains left arm tip slab of size (10-2t) * (20-2t) * t
        let t = 1.5;
        let ai = 800. - 180. * t + 4. * t * t;
        let pi = 180. - 8. * t;
        let tip_mouth = (10. - 2. * t) * (20. - 2. * t);
        let hv_one = 800. * 20. - (ai * (20. - 2. * t) + tip_mouth * t);
        let ha_one = 180. * 20. + pi * (20. - 2. * t) + 2. * 800. + 2. * ai - 2. * tip_mouth + 2. * ((10. - 2. * t) + (20. - 2. * t)) * t;
        run_case(&mut out, "side_U", "U_open_one_tip_t1.5", &sh_u_one_tip, Some(hv_one), Some(ha_one), None);

        // U open at BOTH arm tips (+Y, both left and right arms!)
        let sh_u_both_tips = Solid::Shell {
            solid: Box::new(u_solid.clone()),
            thickness: 1.5,
            open: vec![
                FacePick { point: [-15., 15., 0.], normal: [0., 1., 0.] },
                FacePick { point: [15., 15., 0.], normal: [0., 1., 0.] },
            ],
        };
        let hv_both = 800. * 20. - (ai * (20. - 2. * t) + 2. * tip_mouth * t);
        let ha_both = 180. * 20. + pi * (20. - 2. * t) + 2. * 800. + 2. * ai - 4. * tip_mouth + 4. * ((10. - 2. * t) + (20. - 2. * t)) * t;
        run_case(&mut out, "side_U", "U_open_both_tips_t1.5", &sh_u_both_tips, Some(hv_both), Some(ha_both), None);
    }

    // 4. Comb of 10 teeth (spine 10 mm high, 10 teeth each 6 mm wide, 4 mm gap, 15 mm tall, Z height 20 mm)
    {
        let mut pts = vec![[0., 0.], [96., 0.], [96., 25.]];
        // Teeth at x in [10*k, 10*k+6] for k=0..10 (last tooth ends at 96)
        for k in (0..10).rev() {
            let x0 = (k * 10) as f64;
            let x1 = x0 + 6.0;
            if k < 9 {
                pts.push([x1, 10.]);
                pts.push([x1, 25.]);
            }
            pts.push([x0, 25.]);
            if k > 0 {
                pts.push([x0, 10.]);
            }
        }
        let comb10 = Solid::Extrude { profile: poly_profile(&pts), plane: Plane::Xy, height: 20., both: true };
        // Area = 96*10 + 10*(6*15) = 960 + 900 = 1860; Perim = 96 + 25 + 25 + 96 + 18*15 = 512
        // For t < 3 (cavity enters every tooth):
        // Spine inset [t, 96-t]x[t, 10-t]: (96-2t)*(10-2t)
        // 10 teeth inset: 10 * (6-2t) * 15 (from y=10-t to 25-t)
        // Area_in = (96-2t)*(10-2t) + 150*(6-2t) = 1860 - 512t + 4t^2; Perim_in = 512 - 8t
        for t in [0.5, 1.5, 2.95, 3.0, 3.5] {
            let (hv, ha) = if t < 3.0 {
                let ai = 1860. - 512. * t + 4. * t * t;
                let pi = 512. - 8. * t;
                (1860. * 20. - ai * (20. - t), 512. * 20. + pi * (20. - t) + 2. * 1860.)
            } else {
                // For 3 <= t < 5, teeth are completely solid; cavity is only the spine [t, 96-t]x[t, 10-t]!
                let ai = (96. - 2. * t) * (10. - 2. * t);
                let pi = 2. * ((96. - 2. * t) + (10. - 2. * t));
                (1860. * 20. - ai * (20. - t), 512. * 20. + pi * (20. - t) + 2. * 1860.)
            };
            let sh = Solid::Shell {
                solid: Box::new(comb10.clone()),
                thickness: t,
                open: vec![FacePick { point: [48., 5., 10.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_comb10", &format!("comb10_topZ_t{t}"), &sh, Some(hv), Some(ha), None);
        }
    }

    // 5. Block with a through-slot (60x40x20 box with 20x10 through-slot along Z)
    {
        let blk = Solid::Box { size: [60., 40., 20.] };
        let slot = Solid::Box { size: [20., 10., 30.] };
        let slotted = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(blk), tools: vec![slot] };
        // Section area = 60*40 - 20*10 = 2200, Perim = 200 + 60 = 260
        // Outer inset: (60-2t)*(40-2t), inner slot expands to (20+2t)*(10+2t).
        // Fits while (40-2t) > (10+2t) => 4t < 30 => t < 7.5
        // Area_in = (60-2t)*(40-2t) - (20+2t)*(10+2t) = 2400 - 200t + 4t^2 - (200 + 60t + 4t^2) = 2200 - 260t
        // Perim_in = 2*((60-2t)+(40-2t)) + 2*((20+2t)+(10+2t)) = 260 (constant!)
        for t in [0.5, 2.0, 7.45, 7.5, 8.0] {
            let (hv, ha) = if t < 7.5 {
                let ai = 2200. - 260. * t;
                let pi = 260.0;
                (2200. * 20. - ai * (20. - t), 260. * 20. + pi * (20. - t) + 2. * 2200.)
            } else {
                (f64::NAN, f64::NAN)
            };
            let sh = Solid::Shell {
                solid: Box::new(slotted.clone()),
                thickness: t,
                open: vec![FacePick { point: [25., 0., 10.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_slot", &format!("slot_topZ_t{t}"), &sh, hv.is_finite().then_some(hv), ha.is_finite().then_some(ha), None);
        }
        // Through-slot open on BOTH Z ends
        let t = 2.0;
        let ai = 2200. - 260. * t;
        let sh2 = Solid::Shell {
            solid: Box::new(slotted.clone()),
            thickness: t,
            open: vec![
                FacePick { point: [25., 0., 10.], normal: [0., 0., 1.] },
                FacePick { point: [25., 0., -10.], normal: [0., 0., -1.] },
            ],
        };
        run_case(&mut out, "side_slot", "slot_bothZ_t2", &sh2, Some(2200. * 20. - ai * 20.), Some(260. * 20. + 260. * 20. + 2. * (2200. - ai)), None);

        // Through-slot open on an INNER slot face (x = -10, normal +X)!
        let sh_inner = Solid::Shell {
            solid: Box::new(slotted.clone()),
            thickness: 2.0,
            open: vec![FacePick { point: [-10., 0., 0.], normal: [1., 0., 0.] }],
        };
        run_case(&mut out, "side_slot", "slot_open_inner_face_t2", &sh_inner, None, None, None);
    }

    // 6. Prisms of 33 and 40 sides (over 32 planes!)
    for sides in [32usize, 33, 40] {
        let pts = regular_polygon(sides, 30.0);
        let p_solid = Solid::Extrude { profile: poly_profile(&pts), plane: Plane::Xy, height: 40., both: true };
        for (n_open, picks) in [
            (1usize, vec![FacePick { point: [0., 0., 20.], normal: [0., 0., 1.] }]),
            (2usize, vec![
                FacePick { point: [0., 0., 20.], normal: [0., 0., 1.] },
                FacePick { point: [0., 0., -20.], normal: [0., 0., -1.] },
            ]),
        ] {
            for t in [0.05, 1.0, 5.0] {
                let (hv, ha) = regular_prism_hand(sides, 30.0, 40.0, t, n_open);
                let sh = Solid::Shell { solid: Box::new(p_solid.clone()), thickness: t, open: picks.clone() };
                run_case(&mut out, "side_prism", &format!("gon{sides}_open{n_open}_t{t}"), &sh, Some(hv), Some(ha), None);
            }
        }
    }

    // 7. Wedge (right triangle prism, and sharp acute 20-deg wedge!)
    {
        // Right triangle: (0,0), (40,0), (0,30), height 20
        // Area = 600, Perim = 40+30+50 = 120, inradius r = 2*A/P = 10
        let w_pts = [[0., 0.], [40., 0.], [0., 30.]];
        let w_solid = Solid::Extrude { profile: poly_profile(&w_pts), plane: Plane::Xy, height: 20., both: true };
        for t in [0.5, 2.0, 9.95, 10.0, 10.5] {
            let (hv, ha) = if t < 10.0 {
                let s = 1.0 - t / 10.0;
                let ai = 600. * s * s;
                let pi = 120. * s;
                (600. * 20. - ai * (20. - t), 120. * 20. + pi * (20. - t) + 2. * 600.)
            } else {
                (f64::NAN, f64::NAN)
            };
            let sh = Solid::Shell {
                solid: Box::new(w_solid.clone()),
                thickness: t,
                open: vec![FacePick { point: [5., 5., 10.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_wedge", &format!("wedge345_t{t}"), &sh, hv.is_finite().then_some(hv), ha.is_finite().then_some(ha), None);
        }

        // Non-orthogonal re-entrant chevron / V-notch prism!
        // Sharp air spike of 50 deg sticking into solid (310 deg re-entrant solid corner -> mitre dist = t/sin(25 deg) = 2.366*t > 1.74*t!)
        let chev_pts = [
            [-30., -30.], [30., -30.], [30., 30.], [10., 30.],
            [0., 8.555], // spike tip: tan(25 deg) = 0.4663 -> dx=10 gives dy=21.445, y=30-21.445=8.555
            [-10., 30.], [-30., 30.],
        ];
        let chev_solid = Solid::Extrude { profile: poly_profile(&chev_pts), plane: Plane::Xy, height: 30., both: true };
        for t in [1.0, 2.0, 4.0] {
            // Exact hand by shoelace / offset of each line!
            // Actually let's check both open Z top and open both Z!
            let sh1 = Solid::Shell {
                solid: Box::new(chev_solid.clone()),
                thickness: t,
                open: vec![FacePick { point: [0., -20., 15.], normal: [0., 0., 1.] }],
            };
            run_case(&mut out, "side_chevron", &format!("chevron50_topZ_t{t}"), &sh1, None, None, None);
            let sh2 = Solid::Shell {
                solid: Box::new(chev_solid.clone()),
                thickness: t,
                open: vec![
                    FacePick { point: [0., -20., 15.], normal: [0., 0., 1.] },
                    FacePick { point: [0., -20., -15.], normal: [0., 0., -1.] },
                ],
            };
            run_case(&mut out, "side_chevron", &format!("chevron50_bothZ_t{t}"), &sh2, None, None, None);
        }
    }

    // 8. Box turned 30 degrees about two axes ([30, 30, 0])
    {
        let sz = [40., 30., 20.];
        let rot = [30., 30., 0.];
        let m = solid_engine::placement_matrix([0.; 3], rot);
        let xf_pt = |p: [f64; 3]| [
            m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2],
            m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2],
            m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2],
        ];
        let turned = Solid::Placed { solid: Box::new(Solid::Box { size: sz }), position: [0.; 3], rotation: rot };
        for (name, idxs, mask) in [
            ("open1_pY", vec![2], 1 << 2),
            ("open2_oppY", vec![2, 3], (1 << 2) | (1 << 3)),
            ("open2_adj", vec![0, 2], (1 << 0) | (1 << 2)),
            ("open3", vec![0, 2, 4], (1 << 0) | (1 << 2) | (1 << 4)),
            ("open5", vec![0, 1, 2, 3, 4], 31),
        ] {
            for t in [0.05, 1.0, 5.0] {
                let open = idxs.iter().map(|&i| {
                    let f = box_face(sz, i);
                    FacePick { point: xf_pt(f.point), normal: xf_pt(f.normal) }
                }).collect();
                let (hv, ha) = box_hand(sz, t, mask);
                let sh = Solid::Shell { solid: Box::new(turned.clone()), thickness: t, open };
                run_case(&mut out, "side_turned30", &format!("rot30_{name}_t{t}"), &sh, Some(hv), Some(ha), None);
            }
        }
    }

    // 9. Two boxes joined by Union (L-union, flush face split in two coplanar pieces!)
    {
        // Flush union: Box A [20,20,20] at [-10,0,0] + Box B [20,20,20] at [10,0,0] => 40x20x20 box with coplanar split faces!
        let a = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 20., 20.] }), position: [-10., 0., 0.], rotation: [0.; 3] };
        let b = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 20., 20.] }), position: [10., 0., 0.], rotation: [0.; 3] };
        let u_flush = Solid::Boolean { mode: BoolMode::Union, a: Box::new(a.clone()), tools: vec![b] };
        let (hv, ha) = box_hand([40., 20., 20.], 2.0, 1 << 2);
        let sh_flush = Solid::Shell {
            solid: Box::new(u_flush),
            thickness: 2.0,
            open: vec![FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }],
        };
        run_case(&mut out, "side_union", "union_flush_splitface_t2", &sh_flush, Some(hv), Some(ha), None);

        // Stepped L-union: Box A [20,40,20] at [-10,0,0] + Box B [20,20,20] at [10,-10,0]
        let a2 = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 40., 20.] }), position: [-10., 0., 0.], rotation: [0.; 3] };
        let b2 = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 20., 20.] }), position: [10., -10., 0.], rotation: [0.; 3] };
        let u_step = Solid::Boolean { mode: BoolMode::Union, a: Box::new(a2), tools: vec![b2] };
        let ai = (20. - 4.) * (60. - 4.);
        let pi = 160. - 16.;
        let hv_u = 1200. * 20. - ai * 18.;
        let ha_u = 160. * 20. + pi * 18. + 2. * 1200.;
        let sh_step = Solid::Shell {
            solid: Box::new(u_step),
            thickness: 2.0,
            open: vec![FacePick { point: [-10., 0., 10.], normal: [0., 0., 1.] }],
        };
        run_case(&mut out, "side_union", "union_L_step_t2", &sh_step, Some(hv_u), Some(ha_u), None);
    }

    // 10. Box after a Cut (corner notch cut, blind pocket cut)
    {
        // Corner notch: 40x30x20 minus [20,15,20] at [10,7.5,0] -> L-shape in XY!
        let base = Solid::Box { size: [40., 30., 20.] };
        let notch = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 15., 30.] }), position: [10., 7.5, 0.], rotation: [0.; 3] };
        let cut_l = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(base.clone()), tools: vec![notch] };
        // Area = 1200 - 300 = 900, Perim = 140
        // Inset t=2: (20-4)*(30-4) + 20*(15-4) = 16*26 + 20*11 = 416 + 220 = 636; Perim_in = 140 - 16 = 124
        let sh_cut = Solid::Shell {
            solid: Box::new(cut_l),
            thickness: 2.0,
            open: vec![FacePick { point: [-10., 0., 10.], normal: [0., 0., 1.] }],
        };
        run_case(&mut out, "side_cut", "cut_corner_notch_t2", &sh_cut, Some(900. * 20. - 636. * 18.), Some(140. * 20. + 124. * 18. + 2. * 900.), None);

        // Blind pocket cut in top of 40x30x20 box: pocket 16x10x8 at [0, 11, 0] (y from 7 to 15)
        let pocket = Solid::Placed { solid: Box::new(Solid::Box { size: [16., 10., 10.] }), position: [0., 12., 0.], rotation: [0.; 3] };
        let cut_p = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(base), tools: vec![pocket] };
        let sh_p = Solid::Shell {
            solid: Box::new(cut_p),
            thickness: 2.0,
            open: vec![FacePick { point: [0., -15., 0.], normal: [0., -1., 0.] }],
        };
        run_case(&mut out, "side_cut", "cut_blind_pocket_bottomOpen_t2", &sh_p, None, None, None);
    }

    // 11. Openings sweep: 1 to 5 openings (opp & adj) and ALL 6 faces open, and walls from 0.001 to >= half
    {
        let sz = [20., 20., 20.];
        let b = Solid::Box { size: sz };
        for (name, mask) in [
            ("open1", 1usize),
            ("open2_opp", 3),
            ("open2_adj", 5),
            ("open3_corner", 21),
            ("open3_u", 7),
            ("open4_tube", 15),
            ("open4_adj", 23),
            ("open5", 31),
            ("open6_all", 63),
        ] {
            let picks: Vec<_> = (0..6).filter(|&i| mask & (1 << i) != 0).map(|i| box_face(sz, i)).collect();
            for t in [0.001, 0.049, 0.05, 1.0, 9.95, 10.0, 10.5] {
                let kept = [0, 1, 2].map(|i| (2 * i..2 * i + 2).filter(|&j| mask & (1 << j) == 0).count());
                let fits = mask != 63 && t >= 0.05 && (0..3).all(|i| sz[i] > t * (kept[i] as f64));
                let (hv, ha) = if fits {
                    let (v, a) = box_hand(sz, t, mask);
                    (Some(v), Some(a))
                } else {
                    (None, None)
                };
                let wc = fits.then_some((sz, t, mask));
                let sh = Solid::Shell { solid: Box::new(b.clone()), thickness: t, open: picks.clone() };
                run_case(&mut out, "side_openings", &format!("cube20_{name}_t{t}"), &sh, hv, ha, wc);
            }
        }
    }

    // === ITEM 3c: 20 EXACT SHELLS ===
    {
        let exact_cases: Vec<(&str, Solid)> = vec![
            ("ex01_box_open1", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![box_face([40., 30., 20.], 2)] }),
            ("ex02_box_open2_opp", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![box_face([40., 30., 20.], 2), box_face([40., 30., 20.], 3)] }),
            ("ex03_box_open2_adj", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![box_face([40., 30., 20.], 0), box_face([40., 30., 20.], 2)] }),
            ("ex04_box_open3", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![box_face([40., 30., 20.], 0), box_face([40., 30., 20.], 2), box_face([40., 30., 20.], 4)] }),
            ("ex05_box_open4", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![box_face([40., 30., 20.], 0), box_face([40., 30., 20.], 1), box_face([40., 30., 20.], 2), box_face([40., 30., 20.], 3)] }),
            ("ex06_box_open5", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![box_face([40., 30., 20.], 0), box_face([40., 30., 20.], 1), box_face([40., 30., 20.], 2), box_face([40., 30., 20.], 3), box_face([40., 30., 20.], 4)] }),
            ("ex07_box_closed", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 2., open: vec![] }),
            ("ex08_box_thin005", Solid::Shell { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), thickness: 0.05, open: vec![box_face([40., 30., 20.], 2)] }),
            ("ex09_cyl_open_top", Solid::Shell { solid: Box::new(Solid::Cylinder { radius: 15., top_radius: 15., height: 30. }), thickness: 2., open: vec![FacePick { point: [0., 15., 0.], normal: [0., 1., 0.] }] }),
            ("ex10_cyl_open_both", Solid::Shell { solid: Box::new(Solid::Cylinder { radius: 15., top_radius: 15., height: 30. }), thickness: 2., open: vec![FacePick { point: [0., 15., 0.], normal: [0., 1., 0.] }, FacePick { point: [0., -15., 0.], normal: [0., -1., 0.] }] }),
            ("ex11_cone_frustum", Solid::Shell { solid: Box::new(Solid::Cylinder { radius: 15., top_radius: 8., height: 24. }), thickness: 1.5, open: vec![FacePick { point: [0., 12., 0.], normal: [0., 1., 0.] }] }),
            ("ex12_sphere_closed", Solid::Shell { solid: Box::new(Solid::Sphere { radius: 20. }), thickness: 2., open: vec![] }),
            ("ex13_torus_closed", Solid::Shell { solid: Box::new(Solid::Torus { radius: 25., tube: 8. }), thickness: 1.5, open: vec![] }),
            ("ex14_extrude_hex", Solid::Shell { solid: Box::new(Solid::Extrude { profile: poly_profile(&regular_polygon(6, 20.)), plane: Plane::Xy, height: 30., both: true }), thickness: 2., open: vec![FacePick { point: [0., 0., 15.], normal: [0., 0., 1.] }] }),
            ("ex15_extrude_L", Solid::Shell { solid: Box::new(Solid::Extrude { profile: poly_profile(&[[-20., -20.], [20., -20.], [20., 0.], [0., 0.], [0., 20.], [-20., 20.]]), plane: Plane::Xy, height: 20., both: true }), thickness: 2., open: vec![FacePick { point: [-10., 0., 10.], normal: [0., 0., 1.] }] }),
            ("ex16_extrude_circle", Solid::Shell { solid: Box::new(Solid::Extrude { profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 18. }] }, plane: Plane::Xy, height: 25., both: true }), thickness: 2., open: vec![FacePick { point: [0., 0., 12.5], normal: [0., 0., 1.] }] }),
            ("ex17_chamfer_one", Solid::Shell { solid: Box::new(Solid::Chamfer { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), size: 2., edges: vec![[20., 15., 0.]] }), thickness: 1.5, open: vec![box_face([40., 30., 20.], 3)] }),
            ("ex18_fillet_one", Solid::Shell { solid: Box::new(Solid::Fillet { solid: Box::new(Solid::Box { size: [40., 30., 20.] }), radius: 3., edges: vec![[20., 15., 0.]] }), thickness: 1.5, open: vec![box_face([40., 30., 20.], 3)] }),
            ("ex19_drafted_rect", Solid::Shell { solid: Box::new(Solid::DraftedExtrude { profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [40., 30.] }] }, plane: Plane::Xy, height: 20., both: false, draft: 5. }), thickness: 1.5, open: vec![FacePick { point: [0., 0., 20.], normal: [0., 0., 1.] }] }),
            ("ex20_box_cut_hole", Solid::Shell { solid: Box::new(Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [50., 40., 20.] }), tools: vec![Solid::Cylinder { radius: 6., top_radius: 6., height: 30. }] }), thickness: 2., open: vec![FacePick { point: [18., 0., 10.], normal: [0., 0., 1.] }] }),
        ];
        for (name, solid) in &exact_cases {
            run_case(&mut out, "exact20", name, solid, None, None, None);
        }
    }

    // === ITEM 3e: THE SENTENCE & ITEM 4: CHANGELOG CHECKS ===
    {
        // 1. Narrow bevel lip (changelog example: 8x6x4, 0.7 chamfer around bottom opening, wall 1)
        let bx8 = Solid::Box { size: [8., 6., 4.] };
        let lip_ch = Solid::Chamfer {
            solid: Box::new(bx8),
            size: 0.7,
            edges: vec![[4., -3., 0.], [0., -3., -2.], [-4., -3., 0.], [0., -3., 2.]],
        };
        let sh_lip_ch = Solid::Shell {
            solid: Box::new(lip_ch),
            thickness: 1.0,
            open: vec![FacePick { point: [0., -3., 0.], normal: [0., -1., 0.] }],
        };
        run_case(&mut out, "changelog", "lip_bevel_8x6x4_c07_t1", &sh_lip_ch, Some(134.615), None, None);

        // 2. Rounded lip (changelog example: 800x600x400, 0.75 round around bottom opening, wall 0.5)
        let bx800 = Solid::Box { size: [800., 600., 400.] };
        let lip_r = Solid::Fillet {
            solid: Box::new(bx800.clone()),
            radius: 0.75,
            edges: vec![[400., -300., 0.], [0., -300., -200.], [-400., -300., 0.], [0., -300., 200.]],
        };
        let sh_lip_r = Solid::Shell {
            solid: Box::new(lip_r),
            thickness: 0.5,
            open: vec![FacePick { point: [0., -300., 0.], normal: [0., -1., 0.] }],
        };
        run_case(&mut out, "changelog", "lip_round_800x600x400_r075_t05", &sh_lip_r, Some(878842.455), None, None);

        // 3. shellcurve1: 800x600x400, two adjacent top edges rounded 4 mm, bottom open, wall 2 mm
        let curve_f = Solid::Fillet {
            solid: Box::new(bx800.clone()),
            radius: 4.0,
            edges: vec![[400., 300., 0.], [0., 300., 200.]],
        };
        let sh_curve = Solid::Shell {
            solid: Box::new(curve_f),
            thickness: 2.0,
            open: vec![FacePick { point: [0., -300., 0.], normal: [0., -1., 0.] }],
        };
        run_case(&mut out, "changelog", "shellcurve1_800x600x400_r4_t2", &sh_curve, None, None, None);

        // 4. shellmass1: 800x600x400, all 4 top edges rounded 6 mm, wall 2 mm, bottom and front open
        let mass_f = Solid::Fillet {
            solid: Box::new(bx800),
            radius: 6.0,
            edges: vec![[400., 300., 0.], [0., 300., -200.], [-400., 300., 0.], [0., 300., 200.]],
        };
        let sh_mass = Solid::Shell {
            solid: Box::new(mass_f),
            thickness: 2.0,
            open: vec![
                FacePick { point: [0., -300., 0.], normal: [0., -1., 0.] },
                FacePick { point: [0., 0., 200.], normal: [0., 0., 1.] },
            ],
        };
        run_case(&mut out, "changelog", "shellmass1_800x600x400_r6_t2", &sh_mass, Some(2544886.463), None, None);

        // 5. Dropped sentences from "Thin walls with several faces open" & shellsay1:
        //    - 100x120x60 km block (100000000 x 120000000 x 60000000) with 3 faces open (+X, +Y, -Y), walls 0.05, 0.057, 0.06!
        let sz120 = [100_000_000.0, 120_000_000.0, 60_000_000.0];
        let picks120: Vec<_> = [0, 2, 3].into_iter().map(|i| box_face(sz120, i)).collect();
        for t in [0.05, 0.057, 0.06] {
            let (hv, ha) = box_hand(sz120, t, 13);
            let sh = Solid::Shell { solid: Box::new(Solid::Box { size: sz120 }), thickness: t, open: picks120.clone() };
            run_case(&mut out, "dropped", &format!("block120km_open3_t{t}"), &sh, Some(hv), Some(ha), Some((sz120, t, 13)));
        }
        //    - 120 km block with 1 face open (+X), walls 0.05, 0.057, 0.06
        for t in [0.05, 0.057, 0.06] {
            let (hv, ha) = box_hand(sz120, t, 1);
            let sh = Solid::Shell { solid: Box::new(Solid::Box { size: sz120 }), thickness: t, open: vec![box_face(sz120, 0)] };
            run_case(&mut out, "dropped", &format!("block120km_open1_t{t}"), &sh, Some(hv), Some(ha), Some((sz120, t, 1)));
        }
        //    - All 6 faces open on a box (shellsay1!)
        let sz_s = [40., 30., 20.];
        let sh_all6 = Solid::Shell {
            solid: Box::new(Solid::Box { size: sz_s }),
            thickness: 2.0,
            open: (0..6).map(|i| box_face(sz_s, i)).collect(),
        };
        run_case(&mut out, "sentence", "box_all6_open", &sh_all6, None, None, None);

        //    - Every combination of faces open on a rectangular block (masks 0..63, sample 64 combinations at t=2!)
        for mask in 0..64usize {
            let picks: Vec<_> = (0..6).filter(|&i| mask & (1 << i) != 0).map(|i| box_face(sz_s, i)).collect();
            let (hv, ha) = if mask < 63 {
                let (v, a) = box_hand(sz_s, 2.0, mask);
                (Some(v), Some(a))
            } else {
                (None, None)
            };
            let sh = Solid::Shell { solid: Box::new(Solid::Box { size: sz_s }), thickness: 2.0, open: picks };
            run_case(&mut out, "box_all_masks", &format!("mask_{mask:02}"), &sh, hv, ha, (mask < 63).then_some((sz_s, 2.0, mask)));
        }

        //    - Ways to trigger "The shell did not leave the requested walls and cavity. Try another thickness."
        //      Way 1: narrow bevel lip (lip_bevel_8x6x4_c07_t1 above, V5 reference check)
        //      Way 2: rounded lip (lip_round_800x600x400_r075_t05 above, V5 sampled deep-point check)
        //      Way 3: thick wall on non-box primitive/boolean where check_cavity doesn't reject early, e.g. Union of two boxes or sphere/cylinder/chamfered block with wall >= half!
        let thick_chamfer = Solid::Shell {
            solid: Box::new(Solid::Chamfer { solid: Box::new(Solid::Box { size: [10., 10., 10.] }), size: 1., edges: vec![[5., 5., 0.]] }),
            thickness: 5.5,
            open: vec![FacePick { point: [0., -5., 0.], normal: [0., -1., 0.] }],
        };
        run_case(&mut out, "sentence", "thick_chamfer_t5.5", &thick_chamfer, None, None, None);

        //      Way 4: non-convex boolean / cone where old check_volume said "The shell must leave a cavity and some material. Reduce its thickness."
        let thick_union = Solid::Shell {
            solid: Box::new(Solid::Boolean {
                mode: BoolMode::Union,
                a: Box::new(Solid::Box { size: [10., 10., 10.] }),
                tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [10., 10., 10.] }), position: [5., 0., 0.], rotation: [0.; 3] }],
            }),
            thickness: 5.5,
            open: vec![FacePick { point: [0., -5., 0.], normal: [0., -1., 0.] }],
        };
        run_case(&mut out, "sentence", "thick_union_t5.5", &thick_union, None, None, None);

        //      Way 5: Torus with wall >= tube radius!
        let thick_torus = Solid::Shell {
            solid: Box::new(Solid::Torus { radius: 20., tube: 5. }),
            thickness: 5.5,
            open: vec![],
        };
        run_case(&mut out, "sentence", "thick_torus_t5.5", &thick_torus, None, None, None);

        //      Way 6: Sphere with wall >= radius!
        let thick_sphere = Solid::Shell {
            solid: Box::new(Solid::Sphere { radius: 10. }),
            thickness: 10.5,
            open: vec![],
        };
        run_case(&mut out, "sentence", "thick_sphere_t10.5", &thick_sphere, None, None, None);

        //      Way 7: Cone 20 base, 12 top, 24 high, wall 0.06, top open (from changelog still-open!)
        let cone_ch = Solid::Shell {
            solid: Box::new(Solid::Cylinder { radius: 10., top_radius: 6., height: 24. }),
            thickness: 0.06,
            open: vec![FacePick { point: [0., 12., 0.], normal: [0., 1., 0.] }],
        };
        run_case(&mut out, "changelog", "cone_20_12_24_t006", &cone_ch, None, None, None);

        //      Way 8: exactdoubt1 (20000 cube, 0.1 wall, 3 sides open)
        let sz20k = [20000., 20000., 20000.];
        let (hv20k, ha20k) = box_hand(sz20k, 0.1, 21);
        let sh20k = Solid::Shell {
            solid: Box::new(Solid::Box { size: sz20k }),
            thickness: 0.1,
            open: [0, 2, 4].into_iter().map(|i| box_face(sz20k, i)).collect(),
        };
        run_case(&mut out, "changelog", "exactdoubt1_20k_t01", &sh20k, Some(hv20k), Some(ha20k), Some((sz20k, 0.1, 21)));

        //      Way 9: shallowarc1 (40x20 outline with 0.001 mm bow, 10 mm high, 2 mm wall, top open)
        //      Arc on top edge from (-20, 10) to (20, 10) with bulge 0.001 -> midpoint (0, 10.001)
        let bow = Profile {
            outlines: vec![Outline::Path {
                start: [-20., -10.],
                segments: vec![
                    Segment::Line { to: [20., -10.] },
                    Segment::Line { to: [20., 10.] },
                    Segment::Arc { through: [0., 10.001], to: [-20., 10.] },
                    Segment::Line { to: [-20., -10.] },
                ],
            }],
        };
        let sh_bow = Solid::Shell {
            solid: Box::new(Solid::Extrude { profile: bow, plane: Plane::Xy, height: 10., both: true }),
            thickness: 2.0,
            open: vec![FacePick { point: [0., 0., 5.], normal: [0., 0., 1.] }],
        };
        run_case(&mut out, "changelog", "shallowarc1_40x20x10_t2", &sh_bow, Some(3392.056427), None, None);
    }
}
