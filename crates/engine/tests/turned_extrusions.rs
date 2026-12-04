//! By-hand session 8 on v0.34: a plain bore read 44,575.223 for 54,000 - 3,000 pi = 44,575.22204.
//! The bore was a circle extruded downward (a negative height, as a Cut from a face is), and an
//! extrusion downward was built upward and mirrored through its plane. The body was right (its
//! triangles are the same as the upward one's), but the kernel integrates a round face it has
//! mirrored wrong: a circle of radius 10 extruded -10 held 3,141.5905 mm3 for 3,141.5927,
//! however finely integrated. It is now built upward and turned over (a half turn about the
//! plane's u axis, the profile mirrored in v), and holds its closed form on every plane.
#[path = "../../model/tests/support/temp_place.rs"]
mod temp_place;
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

/// By-hand session 8's bracket: an L drawn on the Right plane (whose frame the kernel took as a
/// scale of (-1, 1, -1)) and extruded both ways, less a slot through its upright or holes
/// through its foot. As a scale, the kernel measured the faces it made 3.7e-4 mm3 off, and the
/// STEP file it wrote read 1.8e-4 off per hole; as a half turn about y, both are exact.
#[test]
fn an_l_on_the_right_plane_less_a_slot_or_holes_holds_its_closed_form_and_reads_back() {
    let l = Profile { outlines: vec![Outline::Path { start: [-25., 0.], segments: vec![Segment::Line { to: [25., 0.] }, Segment::Line { to: [25., 65.] }, Segment::Line { to: [17., 65.] }, Segment::Line { to: [17., 10.] }, Segment::Line { to: [-25., 10.] }] }] };
    let ext = Solid::Extrude { profile: l, plane: Plane::Yz, height: 100., both: true };
    let obround = Profile { outlines: vec![Outline::Path { start: [-5.5, 27.5], segments: vec![Segment::Line { to: [5.5, 27.5] }, Segment::Arc { through: [10., 32.], to: [5.5, 36.5] }, Segment::Line { to: [-5.5, 36.5] }, Segment::Arc { through: [-10., 32.], to: [-5.5, 27.5] }] }] };
    let slot = Solid::Placed { solid: Box::new(Solid::Extrude { profile: obround, plane: Plane::Xy, height: -10., both: false }), position: [0., 0., -17.], rotation: [0.; 3] };
    let hole = |x: f64, z: f64| Solid::Placed { solid: Box::new(Solid::Cylinder { radius: 3.3, top_radius: 3.3, height: 30. }), position: [x, 5., z], rotation: [0.; 3] };
    // The L is 50 x 10 and 8 x 55 in section, 100 long: 94,000; the slot 11 x 9 with round
    // ends of 4.5 through the upright's 8; the holes of 6.6 through the foot's 10.
    for (what, tools, truth) in [
        ("a slot through the upright", vec![slot], 94000. - (99. + PI * 4.5 * 4.5) * 8.),
        ("four holes through the foot", vec![hole(12., 15.), hole(12., -3.), hole(-12., 15.), hole(-12., -3.)], 94000. - 4. * PI * 3.3 * 3.3 * 10.),
    ] {
        let solid = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(ext.clone()), tools };
        let mesh = build(&solid);
        let error = mesh.volume_error().unwrap();
        assert!((mesh.volume - truth).abs() <= error, "{what}: {} for {truth}, beyond {error}", mesh.volume);
        let mut step = StepFile::default();
        step.add(what, &solid, [0.; 3], [0.; 3]).unwrap();
        let text = String::from_utf8(step.finish().unwrap()).unwrap();
        // The independent reader of the file (the same integral as the importer's own).
        let dir = temp_place::TempPlace::new("right-plane-l");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("l.step");
        std::fs::write(&path, &text).unwrap();
        let out = std::process::Command::new("python3").args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_readback/check.py")]).arg(&path).output().unwrap();
        let out = String::from_utf8_lossy(&out.stdout);
        let reader: f64 = out[out.find("\"volume\": ").unwrap() + 10..].split([',', '}']).next().unwrap().trim().parse().unwrap();
        assert!((reader - truth).abs() < 1e-6, "{what}: the file reads {reader} for {truth}");
        std::fs::remove_dir_all(&dir).unwrap();
        let back = import_step(&text).unwrap();
        let read = build(&Solid::Imported(back.bodies[0].1.clone()));
        eprintln!("{what}: {:.9}, read back {:.9}, for {truth:.9}", mesh.volume, read.volume);
        assert!((read.volume - truth).abs() <= read.volume_error().unwrap(), "{what}: read back {} for {truth}", read.volume);
    }
}
