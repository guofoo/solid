#[test]
    fn law_v_cylinder_class_refuses_hidden_bumps() {
        use makepad_csg_brep::{
            curve::curve::Curve,
            geom::extent2d::Extent2d,
            nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
            surface::surf_of_extrusion::SurfOfExtrusion,
        };

        run_guarded(|k| {
            let cases = [
                ("mid_40_1e-3", 40.0, 20.0, 10.0, 0.001, 2.0),
                ("shallowest_40_1e-5", 40.0, 20.0, 10.0, 1e-5, 2.0),
            ];
            let sides = [("candidate", false), ("parent", true)];
            let elevs = [("native_deg", 0_usize), ("deg4",2),("cap",6),("past",7)];
            let heights = [0.0_f64, 2e-6, 1e-5, 1e-3, 0.08];

            let mut bumped_tested = 0usize;
            let mut control_tested = 0usize;

            for &(case_name, w, h, d, sag, t) in &cases {
                for &(side_name, on_parent) in &sides {
                    for &(deg_name, elev) in &elevs {
                        for &height in &heights {
                            eprintln!("START {case_name} {side_name} {deg_name} {height}"); let mut src = shallow_arc_stock(k, w, h, d, sag)?;
                            let open = open_z_top(k, &mut src, d)?;
                            let mut out = ops::shell(k, &src, t, &open)?;

                            let body = if on_parent { &mut src } else { &mut out };
                            let fid = p1::faces(body, None)?
                                .into_iter()
                                .find(|&f| {
                                    let face = body.face(f).unwrap();
                                    let s = face.surface.as_ref().unwrap();
                                    if matches!(s.kind(), SurfaceKind::Plane(_)) {
                                        return false;
                                    }
                                    let pt = s.evaluate_point(k, face.uv_domain.mid()).unwrap();
                                    if on_parent { pt.y > h - 0.5 } else { pt.y < h - 0.5 }
                                })
                                .expect("target curved shallow-arc face");

                            let dom = body.face(fid)?.uv_domain;
                            let (u0, u1) = (dom.min().x, dom.max().x);
                            let (v0, v1) = (dom.min().y, dom.max().y);
                            let orig_surf = body.face(fid)?.surface.as_ref().unwrap().clone();
                            let orig_nurb = face_nurb(k, body, fid)?.expect("nurb");
                            let (p0, q0) = orig_nurb.degrees();
                            let rat = orig_nurb.is_rational();
                            let uk = orig_nurb.u_knots();
                            let vk = orig_nurb.v_knots();
                            let (n_idx, m_idx, _, _) = orig_nurb.array_sizes();
                            let (u_lo, u_hi) = (uk[p0], uk[n_idx + 1]);
                            let (v_lo, v_hi) = (vk[q0], vk[m_idx + 1]);
                            let su0 = ((u0 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let su1 = ((u1 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let sv0 = ((v0 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);
                            let sv1 = ((v1 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);

                            // Peak UV sits inside span [0.10, 0.15] (between 0 and 0.25).
                            let (a, b) = (0.317,0.347);
                            let peak_uv = Point2::new(
                                u0 + (u1 - u0) * (0.5 * (a + b)),
                                v0 + (v1 - v0) * 0.5,
                            );
                            let mat_sign = if crate::tess::material_use(body, fid)?.1 {
                                1.0
                            } else {
                                -1.0
                            };
                            let (orig_peak_pt, orig_peak_n) =
                                face_point_normal(k, body, fid, peak_uv, mat_sign)?
                                    .expect("peak point normal");
                            let owner = orig_surf.owner().or_else(|| {
                                p1::faces(body, None)
                                    .ok()?
                                    .into_iter()
                                    .find_map(|f| body.face(f).ok()?.surface.as_ref()?.owner())
                            });
                            let tol = body.face(fid)?.tolerance;

                            let mut repl = if on_parent {
                                // Rebuild SurfOfExtrusion with 3-span bumped generator curve.
                                let SurfaceKind::SurfOfExtrusion(ext) = orig_surf.kind() else {
                                    panic!("expected SurfOfExtrusion parent");
                                };
                                let ev = ext.extrusion_vector();
                                let mut pts_u = Vec::with_capacity(p0 + 1);
                                let mut ws_u = Vec::with_capacity(p0 + 1);
                                for i in 0..=p0 {
                                    let cp = orig_nurb.cpt(i, 0)?;
                                    let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                    pts_u.push(cp.to_euclid());
                                    ws_u.push(wi);
                                }
                                // Clip original 1D U curve to [su0, su1], then build 3-span curve on [u0, u1].
                                let hx = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.x * w).collect::<Vec<_>>(), su0, su1);
                                let hy = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.y * w).collect::<Vec<_>>(), su0, su1);
                                let hz = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.z * w).collect::<Vec<_>>(), su0, su1);
                                let hw = bern1_clip(&ws_u, su0, su1);
                                let clip_pts: Vec<Vec3> = (0..hw.len())
                                    .map(|i| Vec3::new(hx[i] / hw[i], hy[i] / hw[i], hz[i] / hw[i]))
                                    .collect();
                                let gen = make_3span_bumped_curve(
                                    u0,
                                    u1,
                                    &clip_pts,
                                    &hw,
                                    rat,
                                    a,
                                    b,
                                    elev,
                                    orig_peak_n,
                                    height,
                                )?;
                                let anal_dom = Extent2d::from_bounds(u0, v0, u1, v1);
                                let mut new_ext = SurfOfExtrusion::new(
                                    k,
                                    Curve::from(gen),
                                    ext.origin(),
                                    ev,
                                    anal_dom,
                                    false,
                                )?;
                                new_ext.make_nurb(k)?;
                                Surface::from(new_ext)
                            } else {
                                // Rebuild candidate as 3-span U BSplineSurface clipped to [su0..su1] x [sv0..sv1].
                                let count = (p0 + 1) * (q0 + 1);
                                let mut wc = Vec::with_capacity(count);
                                let mut xc = Vec::with_capacity(count);
                                let mut yc = Vec::with_capacity(count);
                                let mut zc = Vec::with_capacity(count);
                                for i in 0..=p0 {
                                    for j in 0..=q0 {
                                        let cp = orig_nurb.cpt(i, j)?;
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        let pt = cp.to_euclid();
                                        wc.push(wi);
                                        xc.push(pt.x * wi);
                                        yc.push(pt.y * wi);
                                        zc.push(pt.z * wi);
                                    }
                                }
                                let wb = Bern2::new(p0, q0, wc).clip(su0, su1, sv0, sv1);
                                let xb = Bern2::new(p0, q0, xc).clip(su0, su1, sv0, sv1);
                                let yb = Bern2::new(p0, q0, yc).clip(su0, su1, sv0, sv1);
                                let zb = Bern2::new(p0, q0, zc).clip(su0, su1, sv0, sv1);
                                // For each V column j, build the 3-span bumped U curve.
                                let mut col_curves = Vec::with_capacity(q0 + 1);
                                for j in 0..=q0 {
                                    let pts_u: Vec<Vec3> = (0..=p0)
                                        .map(|i| {
                                            let w = wb.get(i, j);
                                            Vec3::new(xb.get(i, j) / w, yb.get(i, j) / w, zb.get(i, j) / w)
                                        })
                                        .collect();
                                    let ws_u: Vec<f64> = (0..=p0).map(|i| wb.get(i, j)).collect();
                                    col_curves.push(make_3span_bumped_curve(
                                        u0,
                                        u1,
                                        &pts_u,
                                        &ws_u,
                                        rat,
                                        a,
                                        b,
                                        elev,
                                        orig_peak_n,
                                        height,
                                    )?);
                                }
                                let new_p = p0 + elev;
                                let nu = 3 * new_p + 1;
                                let mut cpts = Vec::with_capacity(nu * (q0 + 1));
                                let mut ws = Vec::with_capacity(nu * (q0 + 1));
                                for i in 0..nu {
                                    for j in 0..=q0 {
                                        let cp = col_curves[j].gw_nurb().unwrap().cpts()[i];
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        cpts.push(cp.to_euclid());
                                        ws.push(wi);
                                    }
                                }
                                let uk_new = [u0, u0 + (u1 - u0) * a, u0 + (u1 - u0) * b, u1];
                                let mult_u = [new_p + 1, new_p, new_p, new_p + 1];
                                let surf = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                                    u_degree: new_p,
                                    v_degree: q0,
                                    control_points: &cpts,
                                    weights: if rat { Some(&ws) } else { None },
                                    u_knots: &uk_new,
                                    v_knots: &[v0, v1],
                                    u_multiplicities: &mult_u,
                                    v_multiplicities: &[q0 + 1, q0 + 1],
                                    form: Default::default(),
                                    knot_type: Default::default(),
                                    uv_domain: None,
                                })?;
                                Surface::from(surf)
                            };
                            if let Some(o) = owner {
                                let _ = repl.set_owner(Some(o));
                            }
                            repl.set_owner_zone_tol_3d(Some(tol));
                            body.face_mut(fid)?.surface = Some(repl);

                            let cls = face_classify_uv(k, body, fid, peak_uv)?;
                            assert_eq!(
                                cls,
                                PointClassType::Face,
                                "{case_name} {side_name} {deg_name} h={height:e}: peak must be on Face"
                            );
                            let new_peak = body
                                .face(fid)?
                                .surface
                                .as_ref()
                                .unwrap()
                                .evaluate_point(k, peak_uv)?;
                            let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n);
                            assert!(
                                (measured_h - height).abs() <= 1e-8,
                                "{case_name} {side_name} {deg_name}: expected bump {height:e}, measured {measured_h:e}"
                            );

                            let verdict = verify(k, &mut src, &open, &mut out, t)?;
eprintln!("CYL\t{case_name}\t{side_name}\t{}\t{height:e}\t{measured_h:e}\t{}",p0+elev,verdict.is_none());
 }}}} Ok(()) }); }
#[test] fn review_cq2_depth(){
 use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface,CanonicalSurfaceData};
 run_guarded(|k|{ for f in [0.99,0.994,0.998,1.002] {eprintln!("START depth {f}");
             let mut bsrc = ops::make_box(k, [1000., 1000., 10.])?;
            let bopen = open_z_top(k, &mut bsrc, 5.)?;
            let mut bout = ops::shell(k, &bsrc, 2., &bopen)?;
            let floor_id = p1::faces(&bout, None)?
                .into_iter()
                .find(|&fid| {
                    face_internal_point(k, &mut bout, fid)
                        .map(|p| (p.z + 3.).abs() < 1e-6)
                        .unwrap_or(false)
                })
                .expect("cavity floor");
            let dom = bout.face(floor_id)?.uv_domain;
            let (lo, hi) = (dom.min(), dom.max());
            let (origin, du, dv) = bout
                .face(floor_id)?
                .surface
                .as_ref()
                .unwrap()
                .evaluate_1st_derivatives(k, lo, false, false)?;
            let u_len = (du * (hi.x - lo.x)).length();
            let alpha = f*1e-10 * u_len;
            // Cubic f(s) = s - 0.75*(s - 1/3)^3 - 1/36 = 0.75*s + 0.75*s^2 - 0.75*s^3,
            // so f'(s) = 1 - 2.25*(s - 1/3)^2 <= 1 with peak 1 at s = 1/3.
            // In degree-3 Bernstein form on [0, 1]: [0, 0.25, 0.75, 0.75].
            let b_u = [0.0, 0.25, 0.75, 0.75];
            let mut cp = Vec::with_capacity(8);
            for i in 0..=3 {
                let su = i as f64 / 3.0;
                for j in 0..=1 {
                    let tv = j as f64;
                    let mut p = origin + du * ((hi.x - lo.x) * su) + dv * ((hi.y - lo.y) * tv);
                    p.z += alpha * b_u[i];
                    cp.push(p);
                }
            }
            let wave = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                u_degree: 3,
                v_degree: 1,
                control_points: &cp,
                weights: None,
                u_knots: &[lo.x, hi.x],
                v_knots: &[lo.y, hi.y],
                u_multiplicities: &[4, 4],
                v_multiplicities: &[2, 2],
                form: Default::default(),
                knot_type: Default::default(),
                uv_domain: None,
            })?;
            let owner = bout.face(floor_id)?.surface.as_ref().unwrap().owner().unwrap();
            let mut repl = Surface::from(wave);
            let _ = repl.set_owner(Some(owner));
            repl.set_owner_zone_tol_3d(Some(bout.face(floor_id)?.tolerance));
            bout.face_mut(floor_id)?.surface = Some(repl);
let h=bout.face(floor_id)?.surface.as_ref().unwrap().evaluate_point(k,hi)?.z+3.;
 let ok=verify(k,&mut bsrc,&bopen,&mut bout,2.)?.is_none();
 for depth in 3..=6 {            let proven_d5 = nurb_bound_against_cylinder_with_depth(
                k,
                &bout,
                floor_id,
                Point3::new(0., 0., -5.),
                Vec3::new(0., 0., -1.),
                Vec3::ZERO,
                0.0,
                2.0,
                DIST,
                ANGLE,
                depth,
            )?;
eprintln!("DEPTH\t{f}\t{h:e}\t{depth}\t{}\t{ok}",proven_d5.is_some());}} Ok(()) }); }
