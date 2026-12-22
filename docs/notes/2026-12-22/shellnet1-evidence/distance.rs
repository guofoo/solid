    // Isolate the distance cutoff from earlier refusals (building the
    // Chamfer or offset, or the midpoint). Move a finished stock bevel
    // and ask with two distance budgets and the same angular budget.
    #[test]
    fn law_v_cone_net_spacing_does_not_relax_distance() {
        run_guarded(|k| {
            for (x, y) in [(4e7, 0.), (0., 4e7), (4e7, 4e7)] {
                let (mut body, _, _, id, _) = bevel_at(k, 0.)?;
                ops::place_frame(k, &mut body, [x, y, 0.], [1., 0., 0.], [0., 1., 0.])?;
                let SurfaceKind::SurfOfRevolution(rev) = body.face(id)?.surface.as_ref().unwrap().kind()
                else { unreachable!() };
                let check = |distance| rev_bound_against_cone(
                    k, &body, id, rev, Point3::new(x, y, 18.5), Vec3::new(0., 0., 1.),
                    12., -1., 1., 0., distance, ANGLE,
                );
                assert!(check(DIST)?.is_none(), "({x},{y})");
                let (d, _) = check(2. * DIST)?.expect("same tilt, enough distance");
                assert!(d > DIST && d <= 2. * DIST, "({x},{y}) {d}");
            }
            Ok(())
        });
    }

