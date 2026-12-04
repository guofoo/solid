//! By-hand session 8 on v0.34: a plain bore read 44,575.223 for 54,000 - 3,000 pi = 44,575.22204.
//! The bore was a circle extruded downward (a negative height, as a Cut from a face is), and an
//! extrusion downward was built upward and mirrored through its plane. The body was right (its
//! triangles are the same as the upward one's), but the kernel integrates a round face it has
//! mirrored wrong: a circle of radius 10 extruded -10 held 3,141.5905 mm3 for 3,141.5927,
//! however finely integrated. It is now built upward and turned over (a half turn about the
//! plane's u axis, the profile mirrored in v), and holds its closed form on every plane.
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}


fn build(solid: &Solid) -> std::sync::Arc<Mesh> {
    let mesh = MeshEngine::new().build_within(solid, hang()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

#[test]
fn an_extrusion_downward_holds_its_closed_form_on_every_plane() {
    // A D: a line and a half circle of radius 4 about (5, 6), and a circle; areas by formula.
    let d = Profile { outlines: vec![Outline::Path { start: [5., 2.], segments: vec![Segment::Arc { through: [9., 6.], to: [5., 10.] }] }] };
    let circle = Profile { outlines: vec![Outline::Circle { center: [3., 14.], radius: 10. }] };
    for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
        for (what, profile, area) in [("a D", d.clone(), PI * 16. / 2.), ("a circle", circle.clone(), PI * 100.)] {
            for height in [10., -10., 2.5, -2.5] {
                let solid = Solid::Extrude { profile: profile.clone(), plane, height, both: false };
                let mesh = build(&solid);
                let truth = area * height.abs();
                let error = mesh.volume_error().unwrap();
                eprintln!("{what} on {plane:?}, {height}: {:.9} for {truth:.9}, off {:.1e} of {error:.1e}", mesh.volume, mesh.volume - truth);
                assert!((mesh.volume - truth).abs() <= error, "{what} on {plane:?} extruded {height}: {} for {truth}", mesh.volume);
                // And where it was drawn: the same box as the triangles of the mesh engine.
                let facets = MeshEngine::mesh_only().build(&solid).unwrap();
                let [lo, hi] = mesh.exact_bounds.unwrap();
                for k in 0..3 {
                    assert!((lo[k] - f64::from(facets.min[k])).abs() < 1e-5 && (hi[k] - f64::from(facets.max[k])).abs() < 1e-5,
                        "{what} on {plane:?} extruded {height}: {:?} against {:?} {:?}", [lo, hi], facets.min, facets.max);
                }
            }
        }
    }
}

#[test]
fn a_bore_cut_downward_through_a_block_holds_its_closed_form() {
    // The clamp: a block 50 x 36 x 30 and a bore of 20 through its 30, cut from its front face.
    let block = Solid::Box { size: [50., 36., 30.] };
    let bore = Solid::Extrude { profile: Profile { outlines: vec![Outline::Circle { center: [0., -4.], radius: 10. }] }, plane: Plane::Xy, height: -40., both: false };
    let solid = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(block), tools: vec![Solid::Placed { solid: Box::new(bore), position: [0., 0., 20.], rotation: [0.; 3] }] };
    let mesh = build(&solid);
    let truth = 54000. - PI * 100. * 30.;
    let error = mesh.volume_error().unwrap();
    assert!((mesh.volume - truth).abs() <= error, "{} for {truth}", mesh.volume);
    assert_eq!(format!("{:.3}", rounded_within(mesh.volume, error)), "44575.222");
}
