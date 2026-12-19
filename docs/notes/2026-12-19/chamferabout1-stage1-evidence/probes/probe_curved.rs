use solid_engine::{
    BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment,
    SketchFrame, Solid, SweepPath, P3, shown_step,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs::File;
use std::io::Write;

fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if v.abs() < 0.0005 { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn non_manifold_edges(mesh: &Mesh) -> usize {
    let mut edge_cnt: HashMap<([i64;3],[i64;3]), i32> = HashMap::new();
    let key = |p: [f64;3]| [(p[0]*1e5).round() as i64, (p[1]*1e5).round() as i64, (p[2]*1e5).round() as i64];
    for (_, [a,b,c]) in mesh.face_triangles() {
        let ka = key(a); let kb = key(b); let kc = key(c);
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            if u == v { continue; }
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edge_cnt.entry(k).or_insert(0) += s;
        }
    }
    edge_cnt.values().filter(|&&v| v != 0).count()
}

// Composite Simpson integration on [a, b] with n (even) subintervals
fn simpson(a: f64, b: f64, n: usize, f: impl Fn(f64) -> f64) -> f64 {
    let h = (b - a) / n as f64;
    let mut sum = f(a) + f(b);
    for i in 1..n {
        let x = a + i as f64 * h;
        sum += if i % 2 == 1 { 4.0 } else { 2.0 } * f(x);
    }
    sum * h / 3.0
}

// 1. Cylinder R=20, L=40 cut at x <= h, chamfer Size s on (h, 0, r)
fn hand_cylinder(h: f64, s: f64) -> f64 {
    let r = (400.0 - h * h).sqrt();
    let t = s / 20.0;
    40.0 * (400.0 * (PI / 2.0 + (h / 20.0).asin()) + h * r
        - (s * (h * (1.0 - t.cos()) + r * t.sin()) + 400.0 * (t - t.sin())) / 2.0)
}

// 2. Frustum R_bot=20, R_top=10, H=40 (y in [-20, 20]) cut at x <= 0, chamfer Size s on straight generator (x=0, z=R(y))
// Computed by exact horizontal slicing of the equal-distance ruled bevel surface (cone unrolled flat -> exact geodesic distance s).
fn hand_frustum_x0(r_bot: f64, r_top: f64, h: f64, s: f64, n_slices: usize) -> f64 {
    let tan_a = (r_bot - r_top) / h;
    let sin_a = tan_a / (1.0 + tan_a * tan_a).sqrt();
    let cos_a = 1.0 / (1.0 + tan_a * tan_a).sqrt();
    let y_apex = h / 2.0 + r_top / tan_a; // for 20,10,40: 20 + 10/0.25 = 60

    // Ruling at generator parameter rho (distance from apex along generator):
    // P1(rho) on flat face x=0: (0, y_apex - rho*cos_a - s*sin_a, rho*sin_a - s*cos_a)
    // P2(rho) on cone surface: rho2 = sqrt(rho^2 + s^2), phi = atan(s/rho)/sin_a,
    //   (-rho2*sin_a*sin(phi), y_apex - rho2*cos_a, rho2*sin_a*cos(phi))
    let p1 = |rho: f64| -> [f64; 3] {
        [0.0, y_apex - rho * cos_a - s * sin_a, rho * sin_a - s * cos_a]
    };
    let p2 = |rho: f64| -> [f64; 3] {
        let rho2 = (rho * rho + s * s).sqrt();
        let phi = (s / rho).atan() / sin_a;
        [-rho2 * sin_a * phi.sin(), y_apex - rho2 * cos_a, rho2 * sin_a * phi.cos()]
    };

    // In horizontal slice Y = y (y in [-h/2, h/2]):
    // Stock is half-disk x <= 0, x^2 + z^2 <= R(y)^2 where R(y) = (y_apex - y) * tan_a.
    // The bevel surface crosses Y = y along a curve (x(rho), z(rho)) for rho in [rho_a, rho_b]:
    //   At rho_a: P1_y(rho_a) = y  =>  rho_a = (y_apex - y - s*sin_a) / cos_a
    //   At rho_b: P2_y(rho_b) = y  =>  rho2_b = (y_apex - y) / cos_a => rho_b = sqrt(rho2_b^2 - s^2)
    // Wait: check order: y_apex - rho_a*cos_a = y + s*sin_a, so rho_a < rho_b? Let's check!
    // At rho = rho_a, P1_y = y and P2_y = y_apex - sqrt(rho_a^2 + s^2)*cos_a < y_apex - rho_a*cos_a.
    // Specifically for any rho between rho_a and rho_b, P1_y(rho) and P2_y(rho) straddle y!
    // Let's compute the exact 2D area removed in slice Y = y!
    let slice_dv = |y: f64| -> f64 {
        let ry = (y_apex - y) * tan_a;
        let rho_a = (y_apex - y - s * sin_a) / cos_a;
        let rho2_b = (y_apex - y) / cos_a;
        let rho_b = (rho2_b * rho2_b - s * s).max(1e-18).sqrt();
        // Sample the intersection curve (x(u), z(u)) from P1(rho_a) to P2(rho_b)
        // Note: on the bevel segment P(rho, lam) = (1-lam)*P1(rho) + lam*P2(rho),
        // lam(rho) = (y - P1_y(rho)) / (P2_y(rho) - P1_y(rho)) in [0, 1].
        let m = 64usize;
        let mut pts = Vec::with_capacity(m + 1);
        for i in 0..=m {
            let u = i as f64 / m as f64;
            let rho = rho_a + u * (rho_b - rho_a);
            let a = p1(rho);
            let b = p2(rho);
            let lam = if i == 0 { 0.0 } else if i == m { 1.0 } else {
                ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)
            };
            pts.push([a[0] + lam * (b[0] - a[0]), a[2] + lam * (b[2] - a[2])]);
        }
        // Removed region in slice Y = y is bounded by:
        //  1. curve pts[0..=m] from (0, z_1) to (x_2, z_2) on circle radius ry (x_2 < 0)
        //  2. circular arc from (x_2, z_2) back to (0, ry) on circle radius ry
        //  3. flat segment along x = 0 from (0, ry) down to (0, z_1)
        // Compute signed area by Green's theorem: 0.5 * integral (x dz - z dx)
        // Note: going (0, z1) -> curve -> (x2, z2) -> arc -> (0, ry) -> (0, z1) is clockwise in (x,z), so take abs!
        let mut twice_a = 0.0;
        for w in pts.windows(2) {
            twice_a += w[0][0] * w[1][1] - w[0][1] * w[1][0];
        }
        // Circular arc from angle theta2 = atan2(z2, x2) to pi/2 (point (0, ry))
        let last = pts[m];
        let phi = (-last[0]).atan2(last[1]); // angle from +z axis toward -x axis, in (0, pi/2)
        // Along arc from (-ry sin phi, ry cos phi) to (0, ry), x dz - z dx = -ry^2 dphi (Wait: check sign!)
        // At (0, ry) -> (0, z1): x=0 so x dz - z dx = 0!
        // For curve going from (0, z1) (x=0, z>0) to (-x, z2) (x<0): x dz - z dx > 0 (since dx < 0, -z dx > 0)!
        // For arc returning from (-ry sin phi, ry cos phi) to (0, ry) (dx > 0, dz > 0):
        //   param by t from phi down to 0: x = -ry sin t, z = ry cos t, dx = -ry cos t dt, dz = -ry sin t dt
        //   x dz - z dx = ry^2 (sin^2 t + cos^2 t) dt = +ry^2 dt; integrating from t=phi to t=0 gives -ry^2 * phi!
        // Wait: check if region is positive: for small s, pts goes (0, r-s) -> (-s, r):
        //   twice_a_curve = 0*r - (r-s)*(-s) = s*(r-s).
        //   arc from (-s, r) to (0, r) with phi ~ s/r gives -r^2 * (s/r) = -r*s.
        //   sum = s*r - s^2 - r*s = -s^2 => abs/2 = s^2/2! YES!!
        twice_a -= ry * ry * phi;
        (twice_a.abs()) * 0.5
    };
    let v_stock = 0.5 * (PI * h / 3.0) * (r_bot * r_bot + r_bot * r_top + r_top * r_top);
    let dv = simpson(-h / 2.0, h / 2.0, n_slices, slice_dv);
    v_stock - dv
}

// 3. Sphere R=20 cut at y <= h, chamfer Size s on circular rim at y = h
fn hand_sphere(h: f64, s: f64) -> f64 {
    let r_sph = 20.0_f64;
    let phi = (h / r_sph).asin();
    let r_rim = (r_sph * r_sph - h * h).sqrt();
    let t = s / r_sph;
    let y2 = r_sph * (phi - t).sin();
    let r2 = r_sph * (phi - t).cos();
    let r1 = r_rim - s;
    let v_cap = PI * (r_sph * r_sph * (y2 + r_sph) - (y2.powi(3) + r_sph.powi(3)) / 3.0);
    let v_frust = (PI / 3.0) * (h - y2) * (r1 * r1 + r1 * r2 + r2 * r2);
    v_cap + v_frust
}

// 4. Torus R=20, a=8 cut at y <= 0, chamfer Size s on outer (outer=true) or inner rim
fn hand_torus(r_maj: f64, a: f64, s: f64, outer: bool, n: usize) -> f64 {
    let v_stock = PI * PI * r_maj * a * a;
    let t = s / a;
    let y2 = -a * t.sin();
    let (r1, r2) = if outer {
        (r_maj + a - s, r_maj + a * t.cos())
    } else {
        (r_maj - a + s, r_maj - a * t.cos())
    };
    let dv = PI * simpson(y2, 0.0, n, |y| {
        let rt = if outer {
            r_maj + (a * a - y * y).max(0.0).sqrt()
        } else {
            r_maj - (a * a - y * y).max(0.0).sqrt()
        };
        let rb = r1 + (r2 - r1) * (y / y2);
        if outer { rt * rt - rb * rb } else { rb * rb - rt * rt }
    });
    v_stock - dv
}

// 5. Bent Sweep cap: 20x20 square swept 90 deg around R=30 (R_in=20, R_out=40, H=20)
fn hand_sweep_cap(s: f64, outer: bool) -> f64 {
    let r_in = 20.0_f64;
    let r_out = 40.0_f64;
    let h = 20.0_f64;
    let v_stock = (PI / 4.0) * (r_out * r_out - r_in * r_in) * h;
    let dv = if outer {
        let t = s / r_out;
        0.5 * h * r_out * (r_out * t - (r_out - s) * t.sin())
    } else {
        let t = s / r_in;
        0.5 * h * r_in * ((r_in + s) * t.sin() - r_in * t)
    };
    v_stock - dv
}

// 6. Circle-to-square Loft: circle R=12 at y=0 to square 20x20 at y=20, chamfer Size s on top straight edge x=10, y=20, z in [-10, 10]
// Exact ruled loft surface S(f, t) = ((1-t)*12*cos(2pi*f) + 10*t, 20*t, (1-t)*12*sin(2pi*f) + 80*f*t) for f in [-1/8, 1/8], t in [0, 1].
fn hand_loft_cs_top(s: f64, n_z: usize) -> f64 {
    let r_c = 12.0_f64;
    let a = 10.0_f64;
    let h = 20.0_f64;
    let a0 = PI * r_c * r_c;
    let a1 = 4.0 * a * a;
    let a01 = (8.0 * a * r_c * 2.0_f64.sqrt()) / PI; // 4 * 0.5 * 10 * 12 * 80 * (sqrt(2)/(2pi)) = 960*sqrt(2)/pi
    let v_stock = (h / 3.0) * (a0 + a1 + a01);

    // At a slice Z = z in [-10, 10], solve (1-t)*r_c*sin(2pi*f) + 8*a*f*t = z for f(t), then x(t) = (1-t)*r_c*cos(2pi*f) + a*t.
    let curve_x = |z: f64, t: f64| -> f64 {
        let mut f = z / (8.0 * a);
        for _ in 0..20 {
            let th = 2.0 * PI * f;
            let val = (1.0 - t) * r_c * th.sin() + 8.0 * a * f * t - z;
            let dval = (1.0 - t) * r_c * 2.0 * PI * th.cos() + 8.0 * a * t;
            f -= val / dval;
        }
        (1.0 - t) * r_c * (2.0 * PI * f).cos() + a * t
    };

    // For a slice Z = z, integrate arc length from t=1 downward until arc_len = s -> (x2, y2).
    // Then removed 2D area between (a, h), (a-s, h), (x2, y2), and curve (x(t), h*t) for t in [t2, 1].
    let slice_dv = |z: f64| -> f64 {
        let steps = 400usize;
        let mut arc = 0.0;
        let mut t_prev = 1.0;
        let mut x_prev = curve_x(z, 1.0);
        let mut y_prev = h;
        let dt = 0.5 / steps as f64; // t goes from 1 down to 0.5 (enough for s <= 10)
        let mut t2 = 1.0;
        let mut x2 = x_prev;
        let mut y2 = y_prev;
        // Also accumulate area under curve x(t) dy from y2 to h
        let mut curve_pts = vec![(x_prev, y_prev)];
        for step in 1..=steps {
            let t_cur = 1.0 - step as f64 * dt;
            let x_cur = curve_x(z, t_cur);
            let y_cur = h * t_cur;
            let ds = (x_cur - x_prev).hypot(y_cur - y_prev);
            if arc + ds >= s {
                let frac = (s - arc) / ds;
                t2 = t_prev + frac * (t_cur - t_prev);
                x2 = curve_x(z, t2);
                y2 = h * t2;
                curve_pts.push((x2, y2));
                break;
            }
            arc += ds;
            curve_pts.push((x_cur, y_cur));
            t_prev = t_cur; x_prev = x_cur; y_prev = y_cur;
        }
        // Removed polygon: (a-s, h) -> (a, h) -> curve_pts -> (x2, y2) -> (a-s, h)
        // Area = integral_{y2}^{h} (x_curve(y) - x_bevel(y)) dy
        // where x_bevel(y) is linear from (x2, y2) to (a-s, h):
        let mut area_curve = 0.0;
        for w in curve_pts.windows(2) {
            // y decreases along curve_pts: dy = w[0].1 - w[1].1 > 0
            area_curve += 0.5 * (w[0].0 + w[1].0) * (w[0].1 - w[1].1);
        }
        let area_bevel = 0.5 * (x2 + (a - s)) * (h - y2);
        let _ = t2;
        area_curve - area_bevel
    };
    let dv = simpson(-a, a, n_z, slice_dv);
    v_stock - dv
}

// Prism with one corner of angle `deg` degrees (60, 120, 150) at origin, height 20
fn prism_solid_and_vol(deg: f64) -> (Solid, f64) {
    // Quadrilateral in XZ with vertex at (0,0), sides of length 20 along +u and at angle deg from +u
    let a = deg.to_radians();
    let p1 = [20.0, 0.0];
    let p2 = [20.0 * a.cos(), 20.0 * a.sin()];
    // Fourth vertex: p1 + p2 (rhombus of side 20, area = 400 * sin(a)!)
    let p3 = [p1[0] + p2[0], p1[1] + p2[1]];
    let profile = Profile {
        outlines: vec![Outline::Path {
            start: [0.0, 0.0],
            segments: vec![
                Segment::Line { to: p1 },
                Segment::Line { to: p3 },
                Segment::Line { to: p2 },
            ],
        }],
    };
    let solid = Solid::Extrude { profile, plane: Plane::Xz, height: 20.0, both: false };
    let v_stock = 400.0 * a.sin() * 20.0;
    (solid, v_stock)
}

fn main() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1";
    // First check quadrature convergence on frustum, torus, loft
    let f_diff = (hand_frustum_x0(20., 10., 40., 4., 200) - hand_frustum_x0(20., 10., 40., 4., 400)).abs();
    let t_diff = (hand_torus(20., 8., 4., true, 200) - hand_torus(20., 8., 4., true, 400)).abs();
    let l_diff = (hand_loft_cs_top(4., 100) - hand_loft_cs_top(4., 200)).abs();
    println!("QUAD_CHECK frustum_diff={f_diff:.2e} torus_diff={t_diff:.2e} loft_diff={l_diff:.2e}");

    let mut f = File::create(format!("{out_dir}/stage1_curved.tsv")).unwrap();
    writeln!(f, "group\tcell\tsize\ttrue_vol\ttrue_method\texact_status\texact_vol\texact_err_vs_true\texact_reason\tmesh_raw_vol\tmesh_corr_vol\tmesh_err\tmesh_step\twritten\tmiss\tin_est\tin_half_step\tnm_edges").unwrap();

    let mut cases: Vec<(String, String, f64, Solid, f64, String)> = Vec::new();

    // 1. Reviewer's 35 cylinder cells
    for h in [-15, -10, -5, 0, 5, 10, 15] {
        let hf = h as f64;
        let cyl = Solid::Cylinder { radius: 20., top_radius: 20., height: 40. };
        let cut = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(cyl),
            tools: vec![Solid::Placed {
                solid: Box::new(Solid::Box { size: [40., 60., 60.] }),
                position: [hf + 20., 0., 0.],
                rotation: [0., 0., 0.],
            }],
        };
        let r = (400.0 - hf * hf).sqrt();
        for s in [1., 2., 4., 6., 8.] {
            let ch = Solid::Chamfer { solid: Box::new(cut.clone()), size: s, edges: vec![[hf, 0., r]] };
            cases.push(("cyl_flat".into(), format!("cyl_h{h}_s{}", s as i32), s, ch, hand_cylinder(hf, s), "closed-form".into()));
        }
    }

    // 2. Cone's flat (frustum R20->10 H40 cut at x<=0)
    let frust = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 10., height: 40. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [20., 0., 0.], rotation: [0.,0.,0.] }],
    };
    for s in [1., 2., 4., 6.] {
        let ch = Solid::Chamfer { solid: Box::new(frust.clone()), size: s, edges: vec![[0., 0., 15.]] };
        let hv = hand_frustum_x0(20., 10., 40., s, 400);
        cases.push(("cone_flat".into(), format!("frustum_x0_s{}", s as i32), s, ch, hv, format!("simpson400(err<{:.1e})", f_diff)));
    }

    // 3. Sphere cut by a plane (R=20, y <= h)
    for h in [-5, 0, 5] {
        let hf = h as f64;
        let sph = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Sphere { radius: 20. }),
            tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [60., 40., 60.] }), position: [0., hf + 20., 0.], rotation: [0.,0.,0.] }],
        };
        let r = (400.0 - hf * hf).sqrt();
        for s in [1., 2., 4., 6.] {
            let ch = Solid::Chamfer { solid: Box::new(sph.clone()), size: s, edges: vec![[r, hf, 0.]] };
            cases.push(("sphere_cut".into(), format!("sphere_h{h}_s{}", s as i32), s, ch, hand_sphere(hf, s), "closed-form".into()));
        }
    }

    // 4. Torus cut by a plane (R=20, a=8, y <= 0, outer and inner rims)
    let tor = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Torus { radius: 20., tube: 8. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [80., 40., 80.] }), position: [0., 20., 0.], rotation: [0.,0.,0.] }],
    };
    for (lbl, pk, outer, sizes) in [
        ("outer", [28., 0., 0.], true, vec![1., 2., 4., 6.]),
        ("inner", [12., 0., 0.], false, vec![1., 2., 4.]),
    ] {
        for s in sizes {
            let ch = Solid::Chamfer { solid: Box::new(tor.clone()), size: s, edges: vec![pk] };
            let hv = hand_torus(20., 8., s, outer, 400);
            cases.push(("torus_cut".into(), format!("torus_{lbl}_s{}", s as i32), s, ch, hv, format!("simpson400(err<{:.1e})", t_diff)));
        }
    }

    // 5. Bent Sweep's cap (outer convex wall R=40 and inner concave wall R=20)
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let sweep = Solid::Sweep {
        profile: Box::new(ProfileSection {
            frame: SketchFrame { plane: Plane::Xy, position: [0., 0., 0.], rotation: [0., 0., 0.] },
            profile: Profile { outlines: vec![Outline::Rect { center: [30., 0.], size: [20., 20.] }] },
        }),
        path: Box::new(SweepPath {
            frame: SketchFrame { plane: Plane::Xz, position: [0., 0., 0.], rotation: [0., 0., 0.] },
            start: [30., 0.],
            segments: vec![Segment::Arc { through: [30.*c, 30.*c], to: [0., 30.] }],
            closed: false,
        }),
    };
    for (lbl, pk, outer) in [("outer", [40., 0., 0.], true), ("inner", [20., 0., 0.], false)] {
        for s in [1., 2., 4., 6.] {
            let ch = Solid::Chamfer { solid: Box::new(sweep.clone()), size: s, edges: vec![pk] };
            cases.push(("sweep_cap".into(), format!("sweep_cap_{lbl}_s{}", s as i32), s, ch, hand_sweep_cap(s, outer), "closed-form".into()));
        }
    }

    // 6. Loft's side (circle R=12 at y=0 to square 20x20 at y=20, top edge x=10, y=20)
    let loft_cs = Solid::Loft {
        sections: vec![
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0., 0., 0.], rotation: [0., 0., 0.] },
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 12. }] },
            },
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0., 20., 0.], rotation: [0., 0., 0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
            },
        ],
    };
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(loft_cs.clone()), size: s, edges: vec![[10., 20., 0.]] };
        let hv = hand_loft_cs_top(s, 200);
        cases.push(("loft_side".into(), format!("loft_cs_top_s{}", s as i32), s, ch, hv, format!("simpson200(err<{:.1e})", l_diff)));
    }

    // 7. Controls (nothing curves across the bevel)
    let bx = Solid::Box { size: [20., 20., 20.] };
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(bx.clone()), size: s, edges: vec![[10., 10., 0.]] };
        cases.push(("ctrl_box".into(), format!("ctrl_box_s{}", s as i32), s, ch, 8000.0 - 10.0 * s * s, "closed-form".into()));
    }
    for deg in [60.0, 120.0, 149.0, 150.0] {
        let (pr, v0) = prism_solid_and_vol(deg);
        for s in [2., 4.] {
            let ch = Solid::Chamfer { solid: Box::new(pr.clone()), size: s, edges: vec![[0., 10., 0.]] };
            let hv = v0 - 10.0 * s * s * deg.to_radians().sin();
            cases.push(("ctrl_prism".into(), format!("ctrl_prism_{}_s{}", deg as i32, s as i32), s, ch, hv, "closed-form".into()));
        }
    }
    let whole_cyl = Solid::Cylinder { radius: 20., top_radius: 20., height: 40. };
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(whole_cyl.clone()), size: s, edges: vec![[20., 20., 0.]] };
        let hv = 40.0 * PI * 400.0 - PI * s * s * (20.0 - s / 3.0);
        cases.push(("ctrl_cyl_rim".into(), format!("ctrl_cyl_rim_s{}", s as i32), s, ch, hv, "closed-form".into()));
    }

    let mut ex_eng = MeshEngine::new();
    let mut tr_eng = MeshEngine::mesh_only();

    let mut curved_total = 0usize;
    let mut curved_out_est = 0usize;
    let mut curved_out_half = 0usize;
    let mut cyl_out_est = 0usize;
    let mut cyl_out_half = 0usize;
    let mut ctrl_total = 0usize;
    let mut ctrl_out_est = 0usize;
    let mut ctrl_out_half = 0usize;
    let mut wrong_exacts = Vec::new();

    for (group, cell, size, solid, true_vol, method) in &cases {
        let is_ctrl = group.starts_with("ctrl_");
        let ex_res = ex_eng.build(solid);
        let (ex_status, ex_vol_s, ex_err_s, ex_reason) = match &ex_res {
            Ok(m) if m.exact => {
                let d = m.volume - true_vol;
                if d.abs() > 0.01 {
                    wrong_exacts.push(format!("{cell}: exact={:.6} true={:.6} diff={:+.6}", m.volume, true_vol, d));
                }
                ("exact", format!("{:.6}", m.volume), format!("{d:+.6}"), "none".into())
            }
            Ok(m) => ("approx", format!("{:.6}", m.shown_volume(0.).value), "NA".into(), m.approximation_reason().unwrap_or("unknown").to_string()),
            Err(e) => ("failed", "NA".into(), "NA".into(), e.message.clone()),
        };

        let tr_res = tr_eng.build(solid);
        match &tr_res {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                let step = shown_step(sv.error);
                let shown = sv.shown();
                let written = format!("about {}", show_number(shown));
                let miss = sv.value - true_vol;
                let in_est = miss.abs() <= sv.error;
                let in_half = (shown - true_vol).abs() <= step / 2.0 + 1e-12;
                let nm = non_manifold_edges(m);
                if is_ctrl {
                    ctrl_total += 1;
                    if !in_est { ctrl_out_est += 1; }
                    if !in_half { ctrl_out_half += 1; }
                } else {
                    curved_total += 1;
                    if !in_est { curved_out_est += 1; }
                    if !in_half { curved_out_half += 1; }
                    if group == "cyl_flat" {
                        if !in_est { cyl_out_est += 1; }
                        if !in_half { cyl_out_half += 1; }
                    }
                }
                writeln!(f, "{group}\t{cell}\t{size}\t{true_vol:.6}\t{method}\t{ex_status}\t{ex_vol_s}\t{ex_err_s}\t{ex_reason}\t{:.6}\t{:.6}\t{:.6}\t{step}\t{written}\t{miss:+.6}\t{in_est}\t{in_half}\t{nm}",
                    m.volume, sv.value, sv.error).unwrap();
            }
            Err(e) => {
                writeln!(f, "{group}\t{cell}\t{size}\t{true_vol:.6}\t{method}\t{ex_status}\t{ex_vol_s}\t{ex_err_s}\t{ex_reason}\tFAILED\tNA\tNA\tNA\tfailed({})\tNA\tNA\tNA\tNA", e.message).unwrap();
            }
        }
    }

    println!("CURVED_TOTAL={curved_total} out_est={curved_out_est} out_half={curved_out_half}");
    println!("  CYL_35: out_est={cyl_out_est}/35 out_half={cyl_out_half}/35");
    println!("CTRL_TOTAL={ctrl_total} out_est={ctrl_out_est} out_half={ctrl_out_half}");
    println!("WRONG_EXACTS={}", wrong_exacts.len());
    for w in &wrong_exacts {
        println!("  WRONG_EXACT: {w}");
    }
}
