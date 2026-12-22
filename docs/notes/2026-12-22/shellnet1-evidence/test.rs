    // Keep the generator, its axis, both end circles and the middle
    // unchanged. Change only the cubic net's first derivative at the
    // seam. For a 45 degree line of leg h the turn is 3 dz / (2 h)
    // to first order. Both copies of the seam must agree.
    #[test]
    fn law_v_cone_holds_the_net_on_both_sides_of_the_spacing_limit() {
        run_guarded(|k| {
            let leg = 1.5 - 2. * (2. - 2f64.sqrt());
            let mut wrong = Vec::new();
            for y in [0f64, 262_160.] {
                for ratio in [0.98, 1.02] {
                    let (mut src, open, mut out, parent, candidate) = bevel_at(k, y)?;
                    assert_eq!(verify(k, &mut src, &open, &mut out, 2.)?, None);
                    let reference = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?
                        .expect("parent bevel");
                    let place = y.max(18.);
                    let limit = ANGLE - reference.ang_bound + (place.next_up() - place) / leg;
                    let s = out.face_mut(candidate)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    assert_eq!((net.n(), net.m(), net.degrees()), (8, 3, (2, 3)));
                    for i in [0, 8] {
                        net.cpt_mut(i, 1)?.z += ratio * limit * (2. * leg / 3.);
                    }
                    let verdict = verify(k, &mut src, &open, &mut out, 2.)?;
                    if verdict.is_some() != (ratio > 1.) {
                        wrong.push((y, ratio, limit, verdict));
                    }
                }
            }
            assert!(wrong.is_empty(), "net tilt (Y, factor, rad, refusal): {wrong:?}");
            Ok(())
        });
    }

