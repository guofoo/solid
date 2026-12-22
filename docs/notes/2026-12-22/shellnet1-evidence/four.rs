    // Review CQ's four real sketches. Compare the interval bound with
    // one spacing over the hand leg, independently of the net's hull.
    // None of the four can be proved within the base angle alone.
    #[test]
    fn law_v_cone_charges_one_spacing_over_the_surviving_leg() {
        run_guarded(|k| {
            let leg = 1.5 - 2. * (2. - 2f64.sqrt());
            for y in [262_144f64, 262_160., 500_000., 3_500_000.] {
                let sketch = Sketch::new(vec![Shape::Circle { center: [0., y], r: 12. }]);
                let body = ops::extrude(k, &sketch, &xy_frame(), [0., 0., 1.], 20.)?;
                let (src, _, out, parent, id) = bevel_on(k, body)?;
                let reference = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?
                    .expect("stock cone");
                let RefSurface::Cone { origin, axis, radius, slope, sign } = reference.surface
                else { panic!("expected a cone") };
                let material = if crate::tess::material_use(&out, id)?.1 { 1. } else { -1. };
                let check = cone_net::ConeNet { origin, axis, radius, slope, sign, wall: 2., material };
                let d = out.face(id)?.uv_domain;
                let net = face_nurb(k, &out, id)?.expect("stored inner bevel");
                let b = check.bound(&net, [d.min().x, d.max().x, d.min().y, d.max().y]).unwrap();
                let spacing = (y.next_up() - y) / leg;
                assert!((b.spacing_angle / spacing - 1.).abs() < 1e-6, "Y={y}");
                assert!(b.angle > ANGLE && b.angle + reference.ang_bound <= ANGLE + spacing, "Y={y} angle {}", b.angle);
                assert!(b.distance + reference.dist_bound <= DIST, "Y={y} wall");
            }
            Ok(())
        });
    }

