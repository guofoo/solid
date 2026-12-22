    // Analytic cones also use rational derivatives. Exercise the bounded
    // parent route directly, with the same carrier before and after the
    // edit. The quick carrier comparison is a separate check.
    #[test]
    fn law_v_cone_checks_the_parent_net_including_a_cylinder() {
        run_guarded(|k| {
            for top in [12., 10.] {
                let mut b = makepad_csg_brep::primitive::api_primitives::create_cone(
                    k, Point3::ZERO, 12., top, 20.,
                )?;
                let id = p1::faces(&b, None)?.into_iter().find(|&id| {
                    matches!(b.face(id).unwrap().surface.as_ref().unwrap().kind(), SurfaceKind::Cone(_))
                }).unwrap();
                let c = Carrier::read(k, &b, id)?;
                assert!(build_parent_ref(k, &b, id, c)?.is_some(), "control {top}");
                let surface = b.face_mut(id)?.surface.as_mut().unwrap();
                let SurfaceKind::Cone(cone) = surface.kind_mut() else { unreachable!() };
                let net = cone.base_mut().get_or_create_gw_nurb()?;
                let p = net.cpt_mut(1, 0)?;
                p.x *= 1. + 1e-8;
                assert!(build_parent_ref(k, &b, id, c)?.is_none(), "edited {top}");
            }
            Ok(())
        });
    }

