    fn install_surface(body: &mut Body, f: FaceId, surface: Surface) -> Result<(), BrepError> {
        let owner = body.face(f)?.surface.as_ref().unwrap().owner();
        let tol = body.face(f)?.tolerance;
        let mut s = surface;
        if let Some(o) = owner {
            let _ = s.set_owner(Some(o));
        }
        s.set_owner_zone_tol_3d(Some(tol));
        body.face_mut(f)?.surface = Some(s);
        Ok(())
    }

    /// The face of `body` whose interior point is at height `z` (within 1e-5).
    fn face_at_z(k: &Kernel, body: &mut Body, z: f64) -> Result<FaceId, BrepError> {
        let mut found = Vec::new();
        for fid in p1::faces(body, None)? {
            if (face_internal_point(k, body, fid)?.z - z).abs() < 1e-5 {
                found.push(fid);
            }
        }
        assert_eq!(found.len(), 1, "one face at z = {z}");
        Ok(found[0])
    }

    /// Replace the planar face `f` by a biquadratic spline over its own UV box: every control
    /// point raised by `rise` in z and the middle one by `4 * centre` more (the surface's
    /// middle then moves by `rise + centre`, its corners by `rise`).
    fn biquadratic_floor(
        k: &Kernel,
        body: &mut Body,
        f: FaceId,
        rise: f64,
        centre: f64,
    ) -> Result<(), BrepError> {
        use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
        let dom = body.face(f)?.uv_domain;
        let (lo, hi) = (dom.min(), dom.max());
        let (o, du, dv) = body
            .face(f)?
            .surface
            .as_ref()
            .unwrap()
            .evaluate_1st_derivatives(k, lo, false, false)?;
        let mut cp = Vec::new();
        for i in 0..3 {
            for j in 0..3 {
                let mut p = o
                    + du * ((hi.x - lo.x) * i as f64 / 2.)
                    + dv * ((hi.y - lo.y) * j as f64 / 2.);
                p.z += rise;
                if i == 1 && j == 1 {
                    p.z += 4. * centre;
                }
                cp.push(p);
            }
        }
        let spline = BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: 2,
            v_degree: 2,
            control_points: &cp,
            weights: None,
            u_knots: &[lo.x, hi.x],
            v_knots: &[lo.y, hi.y],
            u_multiplicities: &[3, 3],
            v_multiplicities: &[3, 3],
            form: Default::default(),
            knot_type: Default::default(),
            uv_domain: None,
        })?;
        install_surface(body, f, Surface::from(spline))
    }

