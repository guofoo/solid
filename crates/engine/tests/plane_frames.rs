//! The Right plane's frame is a half turn about y, given to the kernel as a turn and never as a
//! scale (review K: the kernel measures and writes to STEP the faces it builds through any
//! scale wrong, even one that is a turn). Every kind of solid lowered from a sketch, on each of
//! the three base planes, against its closed form, and written to STEP and read back by the
//! independent reader to the same volume. The table is the product of the two lists, so a new
//! kind cannot be added without its three planes. Each cell also prints the corners of its
//! box and a digest of its built vertices, so that a build on `main` can be compared with it.
#[path = "../../model/tests/support/temp_place.rs"]
mod temp_place;
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

const PLANES: [Plane; 3] = [Plane::Xy, Plane::Xz, Plane::Yz];

fn circle(at: [f64; 2], r: f64) -> Profile {
    Profile { outlines: vec![Outline::Circle { center: at, radius: r }] }
}

fn rectangle(lo: [f64; 2], hi: [f64; 2]) -> Profile {
    Profile { outlines: vec![Outline::Path { start: lo, segments: vec![Segment::Line { to: [hi[0], lo[1]] }, Segment::Line { to: hi }, Segment::Line { to: [lo[0], hi[1]] }] }] }
}

/// A D: a line and a half circle of radius 4 about (5, 6). Its area is 8 pi.
fn d() -> Profile {
    Profile { outlines: vec![Outline::Path { start: [5., 2.], segments: vec![Segment::Arc { through: [9., 6.], to: [5., 10.] }] }] }
}

fn frame(plane: Plane, offset: f64) -> SketchFrame {
    let n = plane_axes(plane).2;
    SketchFrame { plane, position: n.map(|v| v * offset), rotation: [0.; 3] }
}

/// Each kind of solid on `plane`, with its closed form.
fn kinds(plane: Plane) -> Vec<(&'static str, Solid, f64)> {
    let (u, v, n) = plane_axes(plane);
    let frustum = |r1: f64, r2: f64, h: f64| PI * h / 3. * (r1 * r1 + r1 * r2 + r2 * r2);
    let top = 10. - 20. * 5f64.to_radians().tan();
    // The plate the Cut and the Hole go through: a rectangle 40 x 30 extruded 12 upward.
    let plate = || Solid::Extrude { profile: rectangle([-20., -15.], [20., 15.]), plane, height: 12., both: false };
    // A sweep along the plane's normal: its path lies on the base plane that holds the normal,
    // along whichever of that plane's axes is the normal.
    let (path_plane, along) = PLANES.iter().filter(|&&p| p != plane).find_map(|&p| {
        let (pu, pv, _) = plane_axes(p);
        let d = |a: [f64; 3]| a.iter().zip(n).map(|(x, y)| x * y).sum::<f64>();
        if d(pu).abs() > 0.5 { Some((p, [d(pu) * 25., 0.])) } else if d(pv).abs() > 0.5 { Some((p, [0., d(pv) * 25.])) } else { None }
    }).unwrap();
    let _ = (u, v);
    vec![
        ("an Extrude up", Solid::Extrude { profile: d(), plane, height: 7.5, both: false }, 8. * PI * 7.5),
        ("an Extrude down", Solid::Extrude { profile: d(), plane, height: -7.5, both: false }, 8. * PI * 7.5),
        ("an Extrude both ways", Solid::Extrude { profile: d(), plane, height: 7.5, both: true }, 8. * PI * 7.5),
        ("a drafted Extrude up", Solid::DraftedExtrude { profile: circle([3., 4.], 10.), plane, height: 20., both: false, draft: 5. }, frustum(10., top, 20.)),
        ("a drafted Extrude down", Solid::DraftedExtrude { profile: circle([3., 4.], 10.), plane, height: -20., both: false, draft: 5. }, frustum(10., top, 20.)),
        ("a Revolve", Solid::Revolve { profile: rectangle([2., 0.], [10., 20.]), plane, angle: 360. }, PI * (100. - 4.) * 20.),
        ("a Revolve about a line", Solid::RevolveAbout { profile: rectangle([2., 0.], [10., 20.]), plane, axis: [[-1., 0.], [-1., 1.]], angle: 360. }, PI * (121. - 9.) * 20.),
        ("a Loft", Solid::Loft { sections: vec![ProfileSection { frame: frame(plane, 0.), profile: circle([0., 0.], 10.) }, ProfileSection { frame: frame(plane, 20.), profile: circle([0., 0.], 5.) }] }, frustum(10., 5., 20.)),
        ("a Sweep", Solid::Sweep { profile: Box::new(ProfileSection { frame: frame(plane, 0.), profile: d() }), path: Box::new(SweepPath { frame: frame(path_plane, 0.), start: [0., 0.], segments: vec![Segment::Line { to: along }], closed: false }) }, 8. * PI * 25.),
        ("a Cut down through a plate", Solid::Boolean { mode: BoolMode::Difference, a: Box::new(plate()), tools: vec![Solid::Placed { solid: Box::new(Solid::Extrude { profile: circle([4., 3.], 5.), plane, height: -30., both: false }), position: n.map(|x| x * 20.), rotation: [0.; 3] }] }, 40. * 30. * 12. - PI * 25. * 12.),
        // Mirrored across a plane the D does not touch, and kept: two Ds.
        ("a Mirror of an Extrude, kept", Solid::Mirror { solid: Box::new(Solid::Extrude { profile: d(), plane, height: 7.5, both: false }),
            plane: if plane == Plane::Xy { Plane3::Yz } else { Plane3::Xy }, offset: 0., keep: true }, 2. * 8. * PI * 7.5),
        ("a Hole through a plate", Solid::Hole { solid: Box::new(plate()), shape: HoleShape::Straight, diameter: 6., depth: None, at: FacePick { point: n.map(|x| x * 12.), normal: n } }, 40. * 30. * 12. - PI * 9. * 12.),
    ]
}

fn reader(text: &str) -> f64 {
    let dir = temp_place::TempPlace::new("plane-frames");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cell.step");
    std::fs::write(&path, text).unwrap();
    let out = std::process::Command::new("python3").args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_readback/check.py")]).arg(&path).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    std::fs::remove_dir_all(&dir).unwrap();
    // One volume per solid in the file (two disjoint bodies are two solids): their sum.
    String::from_utf8_lossy(&out.stdout).split("\"volume\": ").skip(1)
        .map(|v| v.split([',', '}']).next().unwrap().trim().parse::<f64>().unwrap()).sum()
}

/// What was built, independent of how its faces were cut into triangles: each face's area and,
/// for a flat one, its normal, and each sharp edge's length, sorted, to 1e-6. With the box, the
/// same on two builds that make the same faces in the same place.
fn faces(mesh: &Mesh) -> String {
    let r = |x: f64| format!("{:.6}", x + 0.);
    let mut faces: Vec<String> = mesh.face_info.iter().map(|f| format!("{}{}", r(f.area), f.normal.map_or(String::new(), |n| format!("@{},{},{}", r(n[0]), r(n[1]), r(n[2]))))).collect();
    faces.sort();
    let mut edges: Vec<String> = mesh.edge_info.iter().map(|e| r(e.length)).collect();
    edges.sort();
    format!("{} faces [{}] {} edges [{}]", faces.len(), faces.join(" "), edges.len(), edges.join(" "))
}

#[test]
fn every_kind_of_solid_on_every_base_plane_holds_its_closed_form_and_reads_back() {
    let mut failed = Vec::new();
    for plane in PLANES {
        for (what, solid, truth) in kinds(plane) {
            let mesh = match MeshEngine::new().build_within(&solid, hang()) {
                Ok(mesh) => mesh,
                Err(e) => { failed.push(format!("{what} on {plane:?}: {}", e.message)); continue; }
            };
            if !mesh.exact {
                failed.push(format!("{what} on {plane:?}: approximate ({:?})", mesh.approximation_reason()));
                continue;
            }
            let mut step = StepFile::default();
            step.add(what, &solid, [0.; 3], [0.; 3]).unwrap();
            let read = reader(&String::from_utf8(step.finish().unwrap()).unwrap());
            println!("CELL {what} on {plane:?}: {:.9} for {truth:.9}, read back {read:.9}; box {:?}; {}",
                mesh.volume, mesh.exact_bounds.map(|b| b.map(|p| p.map(|c| (c * 1e6).round() / 1e6 + 0.))), faces(&mesh));
            if (mesh.volume - truth).abs() > 1e-6 { failed.push(format!("{what} on {plane:?}: {} for {truth}", mesh.volume)); }
            // Where it was drawn: the box of the triangles the mesh engine builds from the same
            // recipe by its own route (its round faces' chords fall inside by under 0.25 here).
            let facets = MeshEngine::mesh_only().build(&solid).unwrap();
            let [lo, hi] = mesh.exact_bounds.unwrap();
            if (0..3).any(|k| (lo[k] - f64::from(facets.min[k])).abs() > 0.25 || (hi[k] - f64::from(facets.max[k])).abs() > 0.25) {
                failed.push(format!("{what} on {plane:?}: placed at {:?}, the mesh engine at {:?} {:?}", [lo, hi], facets.min, facets.max));
            }
            // A prism of the D: its two Ds and its side, 2 x 8 pi + (8 + 4 pi) 7.5, held to the
            // area's bound (a D built through a scale read 25.132724 for 8 pi = 25.132741).
            let prism = 16. * PI + (8. + 4. * PI) * 7.5;
            let area = if what.starts_with("an Extrude") { Some(prism) } else if what.starts_with("a Mirror") { Some(2. * prism) }
                // Its two discs and the frustum's side, pi (R + r) times its slant.
                else if what == "a Loft" { Some(PI * 125. + PI * 15. * (400f64 + 25.).sqrt()) } else { None };
            if let Some(area) = area {
                if (mesh.area - area).abs() > mesh.area_error().unwrap() { failed.push(format!("{what} on {plane:?}: area {} for {area}", mesh.area)); }
            }
            if (read - truth).abs() > 1e-6 { failed.push(format!("{what} on {plane:?}: its STEP file reads {read} for {truth}")); }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
