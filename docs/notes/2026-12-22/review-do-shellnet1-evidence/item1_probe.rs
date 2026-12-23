use super::*;

struct Diag {
    verify_verdict: Option<String>,
    fast_carrier_match: bool,
    mid_ok: bool,
    gen_ok: bool,
    cone_net_bound: Option<(f64, f64, f64, f64)>, // dist, angle, spacing, charge
    budget_d: f64,
    budget_a: f64,
}

fn diagnose_candidate(
    k: &mut Kernel,
    src: &mut Body,
    open: &[FaceId],
    out: &mut Body,
    parent: FaceId,
    cand: FaceId,
    wall: f64,
) -> Result<Diag, BrepError> {
    let p_car = Carrier::read(k, src, parent)?;
    let c_car = Carrier::read(k, out, cand)?;
    let fast_carrier_match = match (p_car, c_car) {
        (Some(p), Some(c)) => p.matches(c, wall, 0.),
        _ => false,
    };
    let pref = build_parent_ref(k, src, parent, p_car)?.expect("parent ref");
    let budget_d = DIST - pref.dist_bound;
    let budget_a = ANGLE - pref.ang_bound;

    let mat_sign = if crate::tess::material_use(out, cand)?.1 { 1. } else { -1. };
    let mid_uv = out.face(cand)?.uv_domain.mid();
    let mid_sample = face_point_normal(k, out, cand, mid_uv, mat_sign)?;
    let mid_ok = mid_sample
        .map(|(p, n)| pref.surface.point_within(p, n, wall))
        .unwrap_or(false);

    let RefSurface::Cone { origin, axis, radius, slope, sign } = pref.surface else {
        panic!("expected cone parent ref");
    };
    let dom = out.face(cand)?.uv_domain;
    let net = face_nurb(k, out, cand)?.expect("cand net");
    let cn = cone_net::ConeNet { origin, axis, radius, slope, sign, wall, material: mat_sign };
    let cone_net_bound = cn
        .bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
        .map(|b| (b.distance, b.angle, b.spacing_angle, b.charge()));

    let rev = match out.face(cand)?.surface.as_ref().unwrap().kind() {
        SurfaceKind::SurfOfRevolution(r) => r.as_ref(),
        SurfaceKind::Cone(c) => c.rev(),
        _ => panic!("expected rev/cone"),
    };
    let gen_ok = rev_bound_against_cone(
        k, out, cand, rev, origin, axis, radius, slope, sign, wall, budget_d, budget_a,
    )?
    .is_some();

    let verify_verdict = verify(k, src, open, out, wall)?;
    Ok(Diag {
        verify_verdict,
        fast_carrier_match,
        mid_ok,
        gen_ok,
        cone_net_bound,
        budget_d,
        budget_a,
    })
}

fn save_cpts(out: &mut Body, cand: FaceId) -> Result<Vec<Vec<CPoint>>, BrepError> {
    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
    let net = rev.base_mut().get_or_create_gw_nurb()?;
    let mut grid = Vec::new();
    for i in 0..=net.n() {
        let mut row = Vec::new();
        for j in 0..=net.m() {
            row.push(net.cpt(i, j)?);
        }
        grid.push(row);
    }
    Ok(grid)
}

fn restore_cpts(out: &mut Body, cand: FaceId, grid: &[Vec<CPoint>]) -> Result<(), BrepError> {
    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
    let net = rev.base_mut().get_or_create_gw_nurb()?;
    for (i, row) in grid.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            *net.cpt_mut(i, j)? = c;
        }
    }
    Ok(())
}

fn wide_bevel_at(
    k: &mut Kernel,
    y: f64,
    r: f64,
    h: f64,
    c: f64,
    wall: f64,
) -> Result<(Body, Vec<FaceId>, Body, FaceId, FaceId), BrepError> {
    let mut src = makepad_csg_brep::primitive::api_primitives::create_cylinder(
        k,
        Point3::new(0., y, 0.),
        r,
        h,
    )?;
    let top_edge = p1::edges(&src, None)?
        .into_iter()
        .find(|&e| {
            crate::query::sampled(k, &src, e, 4)
                .ok()
                .flatten()
                .is_some_and(|pts| pts.iter().all(|p| (p[2] - h).abs() < 1e-2))
        })
        .expect("top circular edge");
    ops::chamfer(k, &mut src, &[top_edge], c)?;
    let mut open = Vec::new();
    for f in p1::faces(&src, None)? {
        if face_internal_point(k, &mut src, f)?.z.abs() < 1e-2 {
            open.push(f);
        }
    }
    let mut out = ops::shell(k, &src, wall, &open)?;
    let parent_bevel = p1::faces(&src, None)?
        .into_iter()
        .find(|&f| {
            matches!(
                src.face(f).unwrap().surface.as_ref().unwrap().kind(),
                SurfaceKind::SurfOfRevolution(_)
            )
        })
        .expect("parent bevel cone");
    // Pick the inner bevel: the SurfOfRevolution face with the SMALLEST z!
    let mut rev_faces = Vec::new();
    for f in p1::faces(&out, None)? {
        if matches!(
            out.face(f).unwrap().surface.as_ref().unwrap().kind(),
            SurfaceKind::SurfOfRevolution(_)
        ) {
            let p = face_internal_point(k, &mut out, f)?;
            rev_faces.push((p.z, f));
        }
    }
    rev_faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let cand_bevel = rev_faces.first().expect("inner bevel").1;
    Ok((src, open, out, parent_bevel, cand_bevel))
}

fn format_diag(label: &str, d: &Diag) -> String {
    let pass = d.verify_verdict.is_none();
    let why = d.verify_verdict.as_deref().unwrap_or("PASS");
    let cn_str = match d.cone_net_bound {
        Some((dist, ang, sp, chg)) => {
            format!(
                "dist={dist:.4e} (bud={:.4e}), ang={ang:.4e}, sp={sp:.4e}, chg={chg:.4e} (bud={:.4e})",
                d.budget_d, d.budget_a
            )
        }
        None => "None".to_string(),
    };
    format!(
        "{label}\tpass={pass}\tfast={}\tmid={}\trev_ok={}\tcone_net=[{cn_str}]\tverdict={why}",
        d.fast_carrier_match, d.mid_ok, d.gen_ok
    )
}

#[test]
fn review_do_item1_wrong_nets() {
    run_guarded(|k| {
        let leg = 1.5 - 2. * (2. - 2f64.sqrt());

        for y in [0.0f64, 262_160.0f64] {
            let (mut src, open, mut out, parent, cand) = bevel_at(k, y)?;
            let orig = save_cpts(&mut out, cand)?;
            let d0 = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
            println!("{}", format_diag(&format!("Y={y}\tbaseline"), &d0));
            let (_, base_ang, sp_ang, _) = d0.cone_net_bound.expect("baseline cone_net");
            let ang_limit = d0.budget_a + sp_ang;
            let dist_limit = d0.budget_d;
            println!(
                "# Y={y}: ang_limit={ang_limit:.6e} (budget_a={:.6e} + sp={sp_ang:.6e}, base_ang={base_ang:.6e}), dist_limit={dist_limit:.6e}",
                d0.budget_a
            );

            let pref = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?.expect("parent ref");
            let RefSurface::Cone { origin, axis, radius, slope, sign } = pref.surface else { panic!("cone") };
            let mat_sign = if crate::tess::material_use(&out, cand)?.1 { 1. } else { -1. };
            let dom = out.face(cand)?.uv_domain;
            let cn = cone_net::ConeNet { origin, axis, radius, slope, sign, wall: 2., material: mat_sign };
            let cn_pass = |k: &Kernel, out: &mut Body| -> Result<bool, BrepError> {
                let net = face_nurb(k, out, cand)?.expect("net");
                Ok(cn.bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
                    .is_some_and(|b| b.distance <= d0.budget_d && b.charge() <= d0.budget_a))
            };

            // 1a. Meridian tilt at non-seam control row i=2 (u=0.25, w=1.0).
            // Use -dz at Y=262160 (adds to baseline error) or +dz at Y=0; bisect exact threshold!
            let sign_1a = if y == 0.0 { 1.0 } else { -1.0 };
            let mut lo = 0.0f64;
            let mut hi = 4.0 * ang_limit * (2. * leg / 3.);
            for _ in 0..35 {
                let mid = 0.5 * (lo + hi);
                restore_cpts(&mut out, cand, &orig)?;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    net.cpt_mut(2, 1)?.z += sign_1a * mid;
                }
                if cn_pass(k, &mut out)? { lo = mid; } else { hi = mid; }
            }
            let thresh_1a = 0.5 * (lo + hi);
            for (tag, mult) in [("under_0.98", 0.98), ("over_1.02", 1.02)] {
                restore_cpts(&mut out, cand, &orig)?;
                let dz = sign_1a * mult * thresh_1a;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    net.cpt_mut(2, 1)?.z += dz;
                    // Measure actual meridian tangent sine at (i=2, j=0..1)
                    let p0 = net.cpt(2, 0)?.to_euclid();
                    let p1 = net.cpt(2, 1)?.to_euclid();
                    let t = p1 - p0;
                    let n = Vec3::new(0., 1., 1.) * (1. / 2f64.sqrt());
                    let sine = t.dot(n).abs() / t.length();
                    print!("# 1a_i2_{tag} dz={dz:.4e} actual_corner_sine={sine:.6e} ");
                }
                let d = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
                println!("{}", format_diag(&format!("Y={y}\t1a_tilt_i2_{tag}"), &d));
            }

            // 1b. Twist about the axis: rotate row j=1 (i=0..=8) by theta around (0, y, z).
            let mut lo = 0.0f64;
            let mut hi = 6e-6_f64;
            for _ in 0..35 {
                let mid = 0.5 * (lo + hi);
                restore_cpts(&mut out, cand, &orig)?;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let (st, ct) = mid.sin_cos();
                    for i in 0..=net.n() {
                        let c = net.cpt_mut(i, 1)?;
                        let w = c.w;
                        let dx = c.x / w;
                        let dy = c.y / w - y;
                        c.x = (dx * ct - dy * st) * w;
                        c.y = (dx * st + dy * ct + y) * w;
                    }
                }
                if cn_pass(k, &mut out)? { lo = mid; } else { hi = mid; }
            }
            let thresh_1b = 0.5 * (lo + hi);
            for (tag, mult) in [("under_0.98", 0.98), ("over_1.02", 1.02)] {
                restore_cpts(&mut out, cand, &orig)?;
                let th = mult * thresh_1b;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let (st, ct) = th.sin_cos();
                    for i in 0..=net.n() {
                        let c = net.cpt_mut(i, 1)?;
                        let w = c.w;
                        let dx = c.x / w;
                        let dy = c.y / w - y;
                        c.x = (dx * ct - dy * st) * w;
                        c.y = (dx * st + dy * ct + y) * w;
                    }
                }
                let d = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
                println!("{}", format_diag(&format!("Y={y}\t1b_twist_j1_{tag}_th={th:.4e}"), &d));
            }

            // 1c. One weight changed: scale homogeneous (x,y,z,w) of (1,1) by (1 + eps).
            let mut lo = 0.0f64;
            let mut hi = 1e-10_f64;
            for _ in 0..35 {
                let mid = 0.5 * (lo + hi);
                restore_cpts(&mut out, cand, &orig)?;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let c = net.cpt_mut(1, 1)?;
                    let f = 1.0 + mid;
                    c.x *= f; c.y *= f; c.z *= f; c.w *= f;
                }
                if cn_pass(k, &mut out)? { lo = mid; } else { hi = mid; }
            }
            let thresh_1c = 0.5 * (lo + hi);
            for (tag, mult) in [("under_0.98", 0.98), ("over_1.02", 1.02)] {
                restore_cpts(&mut out, cand, &orig)?;
                let eps = mult * thresh_1c;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let c = net.cpt_mut(1, 1)?;
                    let f = 1.0 + eps;
                    c.x *= f; c.y *= f; c.z *= f; c.w *= f;
                }
                let d = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
                println!("{}", format_diag(&format!("Y={y}\t1c_weight_1_1_{tag}_eps={eps:.4e}"), &d));
            }

            // 1d-A. Narrow bevel (bevel_at): uniform normal shift so ONLY distance is over (angle ~ baseline).
            // Note: midpoint also moves by delta, so if delta > DIST midpoint rejects too; test both just under/over dist_limit.
            for (tag, mult) in [("under_0.98", 0.98), ("over_1.02", 1.02)] {
                restore_cpts(&mut out, cand, &orig)?;
                let delta = mult * dist_limit;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let dz = delta * 2f64.sqrt(); // shifting entire 45° cone along +Z shifts normal distance by dz / sqrt(2) = delta!
                    for i in 0..=net.n() {
                        for j in 0..=net.m() {
                            let c = net.cpt_mut(i, j)?;
                            c.z += dz * c.w;
                        }
                    }
                }
                let d = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
                println!("{}", format_diag(&format!("Y={y}\t1dA_uniform_z_dist_{tag}"), &d));
            }

            // 1e. Reversed orientation
            {
                restore_cpts(&mut out, cand, &orig)?;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let n = net.n();
                    let m = net.m();
                    for i in 0..=n {
                        for j in 0..=m / 2 {
                            let a = net.cpt(i, j)?;
                            let b = net.cpt(i, m - j)?;
                            *net.cpt_mut(i, j)? = b;
                            *net.cpt_mut(i, m - j)? = a;
                        }
                    }
                }
                let d = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
                println!("{}", format_diag(&format!("Y={y}\t1e_reversed_orient"), &d));
            }

            // 1f. NaN, zero weight, negative weight
            for (tag, kind) in [("nan_z", 0), ("zero_w", 1), ("neg_w", 2)] {
                restore_cpts(&mut out, cand, &orig)?;
                {
                    let s = out.face_mut(cand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let c = net.cpt_mut(2, 1)?;
                    match kind {
                        0 => c.z = f64::NAN,
                        1 => c.w = 0.0,
                        2 => c.w = -1.0,
                        _ => unreachable!(),
                    }
                }
                let d = diagnose_candidate(k, &mut src, &open, &mut out, parent, cand, 2.)?;
                println!("{}", format_diag(&format!("Y={y}\t1f_{tag}"), &d));
            }

            // 1d-B. Wide bevel (r=60_000, h=100_000, c=30_000, wall=5_000) built ONCE per Y,
            // push ONE inner control point (2,1) normal to cone so distance crosses 1e-6 while angle stays < 1e-10!
            let (mut wsrc, wopen, mut wout, wparent, wcand) =
                wide_bevel_at(k, y, 60_000., 100_000., 30_000., 5_000.)?;
            let worig = save_cpts(&mut wout, wcand)?;
            let wd0 = diagnose_candidate(k, &mut wsrc, &wopen, &mut wout, wparent, wcand, 5_000.)?;
            println!("{}", format_diag(&format!("Y={y}\t1dB_wide_baseline"), &wd0));
            let wpref = build_parent_ref(k, &wsrc, wparent, Carrier::read(k, &wsrc, wparent)?)?.expect("wpref");
            let RefSurface::Cone { origin: wo, axis: wa, radius: wr, slope: ws, sign: wsg } = wpref.surface else { panic!("wcone") };
            let wmat = if crate::tess::material_use(&wout, wcand)?.1 { 1. } else { -1. };
            let wdom = wout.face(wcand)?.uv_domain;
            let wcn = cone_net::ConeNet { origin: wo, axis: wa, radius: wr, slope: ws, sign: wsg, wall: 5_000., material: wmat };
            // Bisect delta for single inner control point (2, 1) pushed normal to cone using ConeNet directly
            let mut lo = 0.0f64;
            let mut hi = 4e-6_f64;
            for _ in 0..35 {
                let mid = 0.5 * (lo + hi);
                restore_cpts(&mut wout, wcand, &worig)?;
                {
                    let s = wout.face_mut(wcand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let c = net.cpt_mut(2, 1)?;
                    let w = c.w;
                    let step = mid / 2f64.sqrt();
                    c.y += step * w;
                    c.z += step * w;
                }
                let net = face_nurb(k, &wout, wcand)?.expect("wnet");
                let ok = wcn.bound(&net, [wdom.min().x, wdom.max().x, wdom.min().y, wdom.max().y])
                    .is_some_and(|b| b.distance <= wd0.budget_d && b.charge() <= wd0.budget_a);
                if ok { lo = mid; } else { hi = mid; }
            }
            let thresh_1d = 0.5 * (lo + hi);
            for (tag, mult) in [("under_0.98", 0.98), ("over_1.02", 1.02), ("surf_over", 1.05 * 9. / 4. * 1e-6 / thresh_1d.max(1e-12))] {
                restore_cpts(&mut wout, wcand, &worig)?;
                let delta = mult * thresh_1d;
                {
                    let s = wout.face_mut(wcand)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    let c = net.cpt_mut(2, 1)?;
                    let w = c.w;
                    let step = delta / 2f64.sqrt();
                    c.y += step * w;
                    c.z += step * w;
                }
                let d = diagnose_candidate(k, &mut wsrc, &wopen, &mut wout, wparent, wcand, 5_000.)?;
                println!("{}", format_diag(&format!("Y={y}\t1dB_wide_push_2_1_{tag}_delta={delta:.4e}"), &d));
            }
        }
        Ok(())
    });
}
