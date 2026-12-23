
/// DQ. At these two offsets the difference on the 26-triangle Loft
/// leaves the full cap on an open mesh. Only a closed body can establish
/// that the selected face was unreachable.
#[test]
fn unclosed_loft_and_closed_short_arm_have_distinct_refusals() {
    let mut wrong = Vec::new();
    for k in [1., 2.] {
        for t in [1.1, 1.6] {
            let mut d = Document::new();
            let sections = [(0., 8.), (20., 11.5), (40., 15.)].map(|(y, r)| {
                let id = d.add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3]).unwrap();
                d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [2. * r * k, r * k] }).unwrap();
                id
            });
            let stock = d.loft(&sections).unwrap();
            let pick = face([3. * k, 40. * k, 2. * k], 1, 1.);
            let id = d.shell(stock, t * k, Some(pick)).unwrap();
            let err = MeshEngine::mesh_only()
                .build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
                .err()
                .expect("expected the Loft difference to leave open walls");
            if err.message != "The shell walls do not close. Change the thickness or choose another opening." {
                wrong.push(format!("Loft scale {k} wall {t}: {}", err.message));
            }
        }
    }
    // The 3 mm arm cannot fit two 2 mm walls. The leg still has a cavity.
    let (d, id, _) = recipe("L", "side", 2., 0., 0.).unwrap();
    let err = MeshEngine::mesh_only()
        .build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
        .err()
        .expect("expected the arm to stay covered");
    assert_eq!(err.message, COVERED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
