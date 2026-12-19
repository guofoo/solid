use solid_engine::{
    BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment,
    SketchFrame, Solid, SweepPath, P3, shown_step,
};
use makepad_csg_cad as cad;
use makepad_csg_mesh::bvh::Bvh;
use std::collections::HashMap;
use std::f64::consts::PI;

fn to_trimesh(m: &Mesh) -> makepad_csg_mesh::TriMesh {
    let mut tm = makepad_csg_mesh::TriMesh::new();
    for p in &m.positions {
        tm.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64));
    }
    for tri in m.indices.chunks_exact(3) {
        tm.add_triangle(tri[0], tri[1], tri[2]);
    }
    tm
}

// Compute the across-bevel curvature bound directly from stock mesh + picked edge + size s!
// Returns (is_curved_across, max_delta, bound_vol_mm3)
fn measure_curved_bevel_bound(stock: &Mesh, picks: &[P3], s: f64) -> (bool, f64, f64) {
    let tm = to_trimesh(stock);
    let bvh = Bvh::build(&tm);
    let chains = cad::feature_edges(&tm, 30.0);
    if chains.is_empty() { return (false, 0.0, 0.0); }

    let mut chosen = vec![picks.is_empty(); chains.len()];
    for &p in picks {
        let pv = makepad_csg_math::dvec3(p[0], p[1], p[2]);
        let (best_i, _) = chains.iter().enumerate().map(|(i, c)| {
            let d2 = c.points.iter().zip(c.points.iter().cycle().skip(1)).take(c.segment_normals.len()).map(|(&a, &b)| {
                let ab = b - a;
                let k = ((pv - a).dot(ab) / ab.length_sq().max(1e-30)).clamp(0., 1.);
                (pv - (a + ab * k)).length_sq()
            }).fold(f64::INFINITY, f64::min);
            (i, d2)
        }).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        chosen[best_i] = true;
    }

    let mut max_delta = 0.0f64;
    let mut bound = 0.0f64;
    for (ci, c) in chains.iter().enumerate() {
        if !chosen[ci] { continue; }
        let segs = c.points.iter().zip(c.points.iter().cycle().skip(1)).take(c.segment_normals.len());
        for ((&a, &b), &(n1, n2)) in segs.zip(&c.segment_normals) {
            let ab = b - a;
            let seg_len = ab.length();
            if seg_len < 1e-9 { continue; }
            let e = ab / seg_len;
            let mid = (a + b) * 0.5;
            let d1 = n1.cross(e).normalize();
            let d2 = e.cross(n2).normalize();
            let sin_th = (1.0 - n1.dot(n2).clamp(-1., 1.).powi(2)).max(0.0).sqrt().max(0.1);
            let mut seg_delta = 0.0f64;
            for dir in [d1, d2] {
                let rail_pt = mid + dir * s;
                if let Some((dist, _, _)) = bvh.closest(rail_pt) {
                    if dist > seg_delta { seg_delta = dist; }
                }
            }
            if seg_delta > max_delta { max_delta = seg_delta; }
            if seg_delta > 1e-3 * s.max(1.0) {
                bound += 2.0 * seg_len * seg_delta * s / sin_th;
            }
        }
    }
    (max_delta > 1e-3 * s.max(1.0), max_delta, bound)
}

fn simpson(a: f64, b: f64, n: usize, f: impl Fn(f64) -> f64) -> f64 {
    let h = (b - a) / n as f64;
    let mut sum = f(a) + f(b);
    for i in 1..n {
        let x = a + i as f64 * h;
        sum += if i % 2 == 1 { 4.0 } else { 2.0 } * f(x);
    }
    sum * h / 3.0
}

fn hand_cylinder(h: f64, s: f64) -> f64 {
    let r = (400.0 - h * h).sqrt();
    let t = s / 20.0;
    40.0 * (400.0 * (PI / 2.0 + (h / 20.0).asin()) + h * r
        - (s * (h * (1.0 - t.cos()) + r * t.sin()) + 400.0 * (t - t.sin())) / 2.0)
}

fn hand_frustum_x0(r_bot: f64, r_top: f64, h: f64, s: f64) -> f64 {
    let tan_a = (r_bot - r_top) / h;
    let sin_a = tan_a / (1.0 + tan_a * tan_a).sqrt();
    let cos_a = 1.0 / (1.0 + tan_a * tan_a).sqrt();
    let y_apex = h / 2.0 + r_top / tan_a;
    let p1 = |rho: f64| [0.0, y_apex - rho * cos_a - s * sin_a, rho * sin_a - s * cos_a];
    let p2 = |rho: f64| {
        let rho2 = (rho * rho + s * s).sqrt();
        let phi = (s / rho).atan() / sin_a;
        [-rho2 * sin_a * phi.sin(), y_apex - rho2 * cos_a, rho2 * sin_a * phi.cos()]
    };
    let slice_dv = |y: f64| -> f64 {
        let ry = (y_apex - y) * tan_a;
        let rho_a = (y_apex - y - s * sin_a) / cos_a;
        let rho2_b = (y_apex - y) / cos_a;
        let rho_b = (rho2_b * rho2_b - s * s).max(1e-18).sqrt();
        let m = 64usize;
        let mut pts = Vec::with_capacity(m + 1);
        for i in 0..=m {
            let u = i as f64 / m as f64;
            let rho = rho_a + u * (rho_b - rho_a);
            let a = p1(rho); let b = p2(rho);
            let lam = if i == 0 { 0.0 } else if i == m { 1.0 } else { ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0) };
            pts.push([a[0] + lam * (b[0] - a[0]), a[2] + lam * (b[2] - a[2])]);
        }
        let mut twice_a = 0.0;
        for w in pts.windows(2) { twice_a += w[0][0] * w[1][1] - w[0][1] * w[1][0]; }
        let last = pts[m];
        let phi = (-last[0]).atan2(last[1]);
        twice_a -= ry * ry * phi;
        twice_a.abs() * 0.5
    };
    0.5 * (PI * h / 3.0) * (r_bot * r_bot + r_bot * r_top + r_top * r_top) - simpson(-h / 2.0, h / 2.0, 200, slice_dv)
}

fn hand_sphere(h: f64, s: f64) -> f64 {
    let r_sph = 20.0_f64;
    let phi = (h / r_sph).asin();
    let r_rim = (r_sph * r_sph - h * h).sqrt();
    let t = s / r_sph;
    let y2 = r_sph * (phi - t).sin();
    let r2 = r_sph * (phi - t).cos();
    let r1 = r_rim - s;
    PI * (r_sph * r_sph * (y2 + r_sph) - (y2.powi(3) + r_sph.powi(3)) / 3.0)
        + (PI / 3.0) * (h - y2) * (r1 * r1 + r1 * r2 + r2 * r2)
}

fn hand_torus(r_maj: f64, a: f64, s: f64, outer: bool) -> f64 {
    let v_stock = PI * PI * r_maj * a * a;
    let t = s / a;
    let y2 = -a * t.sin();
    let (r1, r2) = if outer { (r_maj + a - s, r_maj + a * t.cos()) } else { (r_maj - a + s, r_maj - a * t.cos()) };
    let dv = PI * simpson(y2, 0.0, 200, |y| {
        let rt = if outer { r_maj + (a * a - y * y).max(0.0).sqrt() } else { r_maj - (a * a - y * y).max(0.0).sqrt() };
        let rb = r1 + (r2 - r1) * (y / y2);
        if outer { rt * rt - rb * rb } else { rb * rb - rt * rt }
    });
    v_stock - dv
}

fn hand_sweep_cap(s: f64, outer: bool) -> f64 {
    let (r_in, r_out, h) = (20.0_f64, 40.0_f64, 20.0_f64);
    let v_stock = (PI / 4.0) * (r_out * r_out - r_in * r_in) * h;
    let dv = if outer {
        let t = s / r_out; 0.5 * h * r_out * (r_out * t - (r_out - s) * t.sin())
    } else {
        let t = s / r_in; 0.5 * h * r_in * ((r_in + s) * t.sin() - r_in * t)
    };
    v_stock - dv
}

fn hand_loft_cs_top(s: f64) -> f64 {
    let (r_c, a, h) = (12.0_f64, 10.0_f64, 20.0_f64);
    let v_stock = (h / 3.0) * (PI * r_c * r_c + 4.0 * a * a + (8.0 * a * r_c * 2.0_f64.sqrt()) / PI);
    let curve_x = |z: f64, t: f64| -> f64 {
        let mut f = z / (8.0 * a);
        for _ in 0..20 {
            let th = 2.0 * PI * f;
            f -= ((1.0 - t) * r_c * th.sin() + 8.0 * a * f * t - z) / ((1.0 - t) * r_c * 2.0 * PI * th.cos() + 8.0 * a * t);
        }
        (1.0 - t) * r_c * (2.0 * PI * f).cos() + a * t
    };
    let slice_dv = |z: f64| -> f64 {
        let steps = 400usize;
        let (mut arc, mut t_prev, mut x_prev, mut y_prev) = (0.0, 1.0, curve_x(z, 1.0), h);
        let dt = 0.5 / steps as f64;
        let (mut x2, mut y2) = (x_prev, y_prev);
        let mut curve_pts = vec![(x_prev, y_prev)];
        for step in 1..=steps {
            let t_cur = 1.0 - step as f64 * dt;
            let x_cur = curve_x(z, t_cur);
            let y_cur = h * t_cur;
            let ds = (x_cur - x_prev).hypot(y_cur - y_prev);
            if arc + ds >= s {
                let frac = (s - arc) / ds;
                let t2 = t_prev + frac * (t_cur - t_prev);
                x2 = curve_x(z, t2); y2 = h * t2;
                curve_pts.push((x2, y2));
                break;
            }
            arc += ds; curve_pts.push((x_cur, y_cur));
            t_prev = t_cur; x_prev = x_cur; y_prev = y_cur;
        }
        let mut area_curve = 0.0;
        for w in curve_pts.windows(2) { area_curve += 0.5 * (w[0].0 + w[1].0) * (w[0].1 - w[1].1); }
        area_curve - 0.5 * (x2 + (a - s)) * (h - y2)
    };
    v_stock - simpson(-a, a, 100, slice_dv)
}

fn main() {
    let mut tr = MeshEngine::mesh_only();
    let mut items: Vec<(String, String, Solid, P3, f64, f64)> = Vec::new();

    // Build all 69 curved + 12 built controls
    for h in [-15, -10, -5, 0, 5, 10, 15] {
        let hf = h as f64;
        let cut = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }),
            tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [hf + 20., 0., 0.], rotation: [0.,0.,0.] }],
        };
        let r = (400.0 - hf*hf).sqrt();
        for s in [1., 2., 4., 6., 8.] {
            items.push(("cyl_flat".into(), format!("cyl_h{h}_s{}", s as i32), cut.clone(), [hf, 0., r], s, hand_cylinder(hf, s)));
        }
    }
    let frust = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 10., height: 40. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [20., 0., 0.], rotation: [0.,0.,0.] }],
    };
    for s in [1., 2., 4., 6.] {
        items.push(("cone_flat".into(), format!("frustum_x0_s{}", s as i32), frust.clone(), [0., 0., 15.], s, hand_frustum_x0(20., 10., 40., s)));
    }
    for h in [-5, 0, 5] {
        let hf = h as f64;
        let sph = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Sphere { radius: 20. }),
            tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [60., 40., 60.] }), position: [0., hf + 20., 0.], rotation: [0.,0.,0.] }],
        };
        let r = (400.0 - hf*hf).sqrt();
        for s in [1., 2., 4., 6.] {
            items.push(("sphere_cut".into(), format!("sphere_h{h}_s{}", s as i32), sph.clone(), [r, hf, 0.], s, hand_sphere(hf, s)));
        }
    }
    let tor = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Torus { radius: 20., tube: 8. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [80., 40., 80.] }), position: [0., 20., 0.], rotation: [0.,0.,0.] }],
    };
    for (lbl, pk, outer, sizes) in [("outer", [28.,0.,0.], true, vec![1.,2.,4.,6.]), ("inner", [12.,0.,0.], false, vec![1.,2.,4.])] {
        for s in sizes {
            items.push(("torus_cut".into(), format!("torus_{lbl}_s{}", s as i32), tor.clone(), pk, s, hand_torus(20., 8., s, outer)));
        }
    }
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let sweep = Solid::Sweep {
        profile: Box::new(ProfileSection {
            frame: SketchFrame { plane: Plane::Xy, position: [0.,0.,0.], rotation: [0.,0.,0.] },
            profile: Profile { outlines: vec![Outline::Rect { center: [30.,0.], size: [20.,20.] }] },
        }),
        path: Box::new(SweepPath {
            frame: SketchFrame { plane: Plane::Xz, position: [0.,0.,0.], rotation: [0.,0.,0.] },
            start: [30.,0.], segments: vec![Segment::Arc { through: [30.*c, 30.*c], to: [0.,30.] }], closed: false,
        }),
    };
    for (lbl, pk, outer) in [("outer", [40.,0.,0.], true), ("inner", [20.,0.,0.], false)] {
        for s in [1., 2., 4., 6.] {
            items.push(("sweep_cap".into(), format!("sweep_cap_{lbl}_s{}", s as i32), sweep.clone(), pk, s, hand_sweep_cap(s, outer)));
        }
    }
    let loft_cs = Solid::Loft {
        sections: vec![
            ProfileSection { frame: SketchFrame { plane: Plane::Xz, position: [0.,0.,0.], rotation: [0.,0.,0.] }, profile: Profile { outlines: vec![Outline::Circle { center: [0.,0.], radius: 12. }] } },
            ProfileSection { frame: SketchFrame { plane: Plane::Xz, position: [0.,20.,0.], rotation: [0.,0.,0.] }, profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] } },
        ],
    };
    for s in [1., 2., 4.] {
        items.push(("loft_side".into(), format!("loft_cs_top_s{}", s as i32), loft_cs.clone(), [10.,20.,0.], s, hand_loft_cs_top(s)));
    }
    // Controls
    let bx = Solid::Box { size: [20.,20.,20.] };
    for s in [1., 2., 4.] {
        items.push(("ctrl_box".into(), format!("ctrl_box_s{}", s as i32), bx.clone(), [10.,10.,0.], s, 8000. - 10.*s*s));
    }
    for deg in [60.0_f64, 120.0, 149.0] {
        let a = deg.to_radians();
        let p1 = [20.,0.]; let p2 = [20.*a.cos(), 20.*a.sin()]; let p3 = [p1[0]+p2[0], p1[1]+p2[1]];
        let pr = Solid::Extrude {
            profile: Profile { outlines: vec![Outline::Path { start: [0.,0.], segments: vec![Segment::Line { to: p1 }, Segment::Line { to: p3 }, Segment::Line { to: p2 }] }] },
            plane: Plane::Xz, height: 20., both: false,
        };
        let v0 = 400.*a.sin()*20.;
        for s in [2., 4.] {
            items.push(("ctrl_prism".into(), format!("ctrl_prism_{}_s{}", deg as i32, s as i32), pr.clone(), [0.,10.,0.], s, v0 - 10.*s*s*a.sin()));
        }
    }
    let wcyl = Solid::Cylinder { radius: 20., top_radius: 20., height: 40. };
    for s in [1., 2., 4.] {
        items.push(("ctrl_cyl_rim".into(), format!("ctrl_cyl_rim_s{}", s as i32), wcyl.clone(), [20.,20.,0.], s, 40.*PI*400. - PI*s*s*(20. - s/3.)));
    }

    let mut stock_cache: HashMap<String, std::sync::Arc<Mesh>> = HashMap::new();
    let (mut o2_w2r, mut o2_still_w, mut o2_r2f) = (0, 0, 0);
    let (mut o3a_w2f, mut o3a_r2f, mut o3a_still_w) = (0, 0, 0);
    let (mut o3b_w2f, mut o3b_r2f, mut o3b_still_w) = (0, 0, 0);
    let mut o2_missed = Vec::new();
    let mut o3b_missed = Vec::new();
    let mut o3b_lost = Vec::new();
    let mut ctrl_flagged = Vec::new();

    for (group, cell, stock, pick, s, true_v) in &items {
        let skey = format!("{group}_{}", cell.split("_s").next().unwrap());
        let sm = stock_cache.entry(skey).or_insert_with(|| tr.build(stock).unwrap()).clone();
        let ch = Solid::Chamfer { solid: Box::new(stock.clone()), size: *s, edges: vec![*pick] };
        let cm = tr.build(&ch).unwrap();
        let sv = cm.shown_volume(0.);
        let miss = (sv.value - true_v).abs();
        let right_today = miss <= sv.error;

        let (curved_across, max_d, cbound) = measure_curved_bevel_bound(&sm, &[*pick], *s);
        if group.starts_with("ctrl_") && curved_across {
            ctrl_flagged.push(format!("{cell}: max_d={max_d:.5} cbound={cbound:.4}"));
        }

        // Option (ii): add cbound to error
        let new_err = sv.error + cbound;
        let right_o2 = miss <= new_err;
        if !right_today && right_o2 { o2_w2r += 1; }
        else if !right_today && !right_o2 { o2_still_w += 1; o2_missed.push(format!("{cell}: miss={miss:.2} old_err={:.2} cbound={cbound:.2} new_err={new_err:.2}", sv.error)); }

        // Option (iii-a): fail whenever curved_across
        if curved_across {
            if !right_today { o3a_w2f += 1; } else { o3a_r2f += 1; }
        } else if !right_today {
            o3a_still_w += 1;
        }

        // Option (iii-b): fail whenever curved_across AND cbound > sv.error (cannot hold its existing doubt)
        let fails_3b = curved_across && cbound > sv.error;
        if fails_3b {
            if !right_today { o3b_w2f += 1; } else { o3b_r2f += 1; o3b_lost.push(format!("{cell}: miss={miss:.2} err={:.2} cbound={cbound:.2}", sv.error)); }
        } else if !right_today {
            o3b_still_w += 1;
            o3b_missed.push(format!("{cell}: miss={miss:.2} err={:.2} cbound={cbound:.2}", sv.error));
        }
    }

    println!("TABLE 2 (81 built = 69 curved + 12 controls; 2 prism_150 already failed):");
    println!("  CTRL_FLAGGED_CURVED={}: {:?}", ctrl_flagged.len(), ctrl_flagged);
    println!("  OPT(ii)  curved bound: wrong->right={o2_w2r}, still_wrong={o2_still_w}, right->failed={o2_r2f}");
    for m in &o2_missed { println!("    o2_still_wrong: {m}"); }
    println!("  OPT(iii-a) blanket curved-across refusal: wrong->failed={o3a_w2f}, right->failed={o3a_r2f}, still_wrong={o3a_still_w}");
    println!("  OPT(iii-b) fail when cbound > err:        wrong->failed={o3b_w2f}, right->failed={o3b_r2f}, still_wrong={o3b_still_w}");
    for m in &o3b_missed { println!("    o3b_still_wrong: {m}"); }
    for l in &o3b_lost { println!("    o3b_right_lost: {l}"); }

    // Also verify curved_across on Table 1's 4 clean stocks (slot, rounded_rect, plate_fillet, cube_fillet)!
    println!("\nTABLE 1 CURVED_ACROSS CHECK:");
    let cube = Solid::Placed { solid: Box::new(Solid::Box { size: [20.,20.,20.] }), position: [10.,10.,10.], rotation: [0.,0.,0.] };
    let fil2 = Solid::Fillet { solid: Box::new(cube), radius: 2., edges: vec![[10.,0.,20.]] };
    let sm_f2 = tr.build(&fil2).unwrap();
    let (ca, md, cb) = measure_curved_bevel_bound(&sm_f2, &[[20.,10.,20.]], 1.0);
    println!("  cube_fillet_R2 s=1: curved_across={ca} max_delta={md:.6} cbound={cb:.6}");
}
