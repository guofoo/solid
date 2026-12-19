#[path = "support/display.rs"]
mod display;
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

#[test]
fn closed_ball_shell_is_exact_and_exchangeable() {
    check(
        Solid::Sphere { radius: 12. },
        3.,
        4. * PI * (12_f64.powi(3) - 9_f64.powi(3)) / 3.,
    );
}

#[test]
fn closed_torus_shell_is_exact_and_exchangeable() {
    check(
        Solid::Torus {
            radius: 15.,
            tube: 5.,
        },
        2.,
        2. * PI * PI * 15. * (25. - 9.),
    );
}

fn check(stock: Solid, t: f64, volume: f64) {
    let shell = Solid::Shell {
        solid: Box::new(stock),
        thickness: t,
        open: vec![],
    };
    let m = MeshEngine::new().build(&shell).unwrap();
    assert!(
        m.exact && (m.volume - volume).abs() < 0.0005,
        "{:?} {} vs {volume}",
        m.approximation_reason(),
        m.volume
    );
    let mut step = StepFile::default();
    step.add("Hollow", &shell, [0.; 3], [0.; 3]).unwrap();
    let text = String::from_utf8(step.finish().unwrap()).unwrap();
    assert!(text.contains("BREP_WITH_VOIDS"));
    let imported = import_step(&text).unwrap();
    assert!(imported.omitted.is_empty() && imported.bodies.len() == 1);
    assert!((imported.bodies[0].1.volume() - volume).abs() < 0.0005);
}

#[test]
fn round_shell_keeps_outer_and_inner_face_owners_after_placement() {
    for primitive in [
        Solid::Sphere { radius: 12. },
        Solid::Torus {
            radius: 15.,
            tube: 5.,
        },
    ] {
        let outer = primitive.tagged(NodeTag::new(19, "Stock"));
        let shell = Solid::Shell {
            solid: Box::new(outer),
            thickness: 2.,
            open: vec![],
        }
        .tagged(NodeTag::new(20, "Shell"));
        let placed = Solid::Placed {
            solid: Box::new(shell),
            position: [19., -4., 3.],
            rotation: [30., 15., 0.],
        };
        let mesh = MeshEngine::new().build_within(&placed, hang()).unwrap();
        assert!(mesh.exact, "{:?}", mesh.approximation_reason());
        let faces = mesh
            .face_names
            .iter()
            .flatten()
            .flat_map(|f| &f.faces)
            .collect::<Vec<_>>();
        assert!(faces.iter().any(|f| f.item == 19 && f.role == "wall"));
        assert!(faces.iter().any(|f| f.item == 20
            && f.role == "inner face"
            && f.parents.iter().any(|p| p.item == 19)));
        assert!((mesh.centre[0] - 19.).abs() < 1e-6);
    }
}

#[test]
fn a_pointed_cone_ends_its_cavity_at_the_displaced_apex() {
    let slope = 12_f64 / 30.;
    let base = 12. - 2. * slope.hypot(1.) - 2. * slope;
    let expected = PI * (12. * 12. * 30. - base.powi(3) / slope) / 3.;
    let cone = Solid::Cylinder {
        radius: 12.,
        top_radius: 0.,
        height: 30.,
    };
    let shell = Solid::Shell {
        solid: Box::new(cone),
        thickness: 2.,
        open: vec![],
    };
    let m = display::final_mesh(shell);
    assert!(
        m.exact && (m.volume - expected).abs() < 0.0005,
        "{} {:?}",
        m.volume,
        m.approximation_reason()
    );
}

#[test]
fn a_horn_or_vanished_cavity_cannot_report_positive_exact_air() {
    for (solid, t) in [
        (Solid::Sphere { radius: 12. }, 12.),
        (
            Solid::Torus {
                radius: 15.,
                tube: 5.,
            },
            5.,
        ),
    ] {
        let shell = Solid::Shell {
            solid: Box::new(solid),
            thickness: t,
            open: vec![],
        };
        if let Ok(mesh) = MeshEngine::new().build(&shell) {
            assert!(!mesh.exact)
        }
    }
}
