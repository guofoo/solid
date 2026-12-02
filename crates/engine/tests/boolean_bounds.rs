use solid_engine::{BoolMode, Engine, MeshEngine, Solid};

#[test]
fn a_near_tangent_intersection_cannot_certify_a_whole_operand() {
    let radius = 0.05_f64;
    for separation in [0.09995, radius * (2. - 0.001), 0.09995000000000002] {
        let cylinder = Solid::Cylinder {
            radius,
            top_radius: radius,
            height: 5.,
        };
        let op = Solid::Boolean {
            mode: BoolMode::Intersection,
            a: cylinder.clone().into(),
            tools: vec![Solid::Placed {
                solid: cylinder.into(),
                position: [separation, 0., 0.],
                rotation: [0.; 3],
            }],
        };
        if let Ok(mesh) = MeshEngine::new().build(&op) {
            if mesh.exact {
                let expected = 5.
                    * (2. * radius.powi(2) * (separation / (2. * radius)).acos()
                        - separation / 2. * (4. * radius.powi(2) - separation.powi(2)).sqrt());
                assert!(
                    (mesh.volume - expected).abs() < 1e-8,
                    "spacing {separation:?}: {}",
                    mesh.volume
                );
                let [lo, hi] = mesh.exact_bounds.unwrap();
                assert!(lo[0] >= separation - radius - 1e-6 && hi[0] <= radius + 1e-6);
            }
        }
    }
}
