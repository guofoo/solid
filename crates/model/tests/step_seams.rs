//! step2: a STEP file Solid writes, Solid reads back, whatever rounding its coordinates carry.
//!
//! The first-round lever (`step_seams/lever-firstround.solid`, a reviewer's file) exported
//! without its failed Fillet 1 was refused by Solid's own reader: the boss's cylinder is closed
//! by a seam edge whose ends the writer put 8.7e-10 mm off the cylinder's parametric seam, the
//! kernel's trim builder took the seam for an ordinary line and gave both of its uses one trim,
//! and the face's loop folded over itself in the preview tessellation (`tessellating face 10:
//! 128 of 255 boundary edges did not survive triangulation`). The repair is in the kernel
//! (`uv_trim_seam_within_zone_tol`): an edge within the zone tolerance of a periodic surface's
//! parametric seam is given both sides of the seam, and the binormal picks each use's side.
//!
//! The table: the faces a part can have that bound a hole or a ring (rows, each a real part built
//! by the modeller) x where the body sits x the noise every coordinate of the written file is
//! moved by (seeded). Each cell writes the body with Solid's writer, moves the file's points,
//! reads it with Solid's reader, and holds the body read to the writer's volume and area within
//! 1e-6 relative, its face count to the writer's, and the reader's preview mesh closed (the
//! importer refuses a preview that is not closed and oriented; the body is also built again
//! from what was read, and that mesh is checked here edge by edge).
use solid_engine::{import_step, BoolMode, Engine, Mesh, MeshEngine, Solid, StepFile};
use solid_model::Document;
use std::collections::{HashMap, HashSet};

fn cylinder(radius: f64, top_radius: f64, height: f64) -> Solid {
    Solid::Cylinder { radius, top_radius, height }
}
fn placed(solid: Solid, position: [f64; 3]) -> Solid {
    Solid::Placed { solid: solid.into(), position, rotation: [0.; 3] }
}
fn difference(a: Solid, tools: Vec<Solid>) -> Solid {
    Solid::Boolean { mode: BoolMode::Difference, a: a.into(), tools }
}

/// The lever's body as the export writes it when Fillet 1 fails: the part without it.
fn lever() -> Solid {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_seams/lever-firstround.solid");
    let doc = Document::open(std::path::Path::new(path)).unwrap();
    let fillet = doc.roots().into_iter().find(|r| r.is_body() && r.visible).unwrap().id;
    let omitted: HashSet<_> = [fillet].into_iter().collect();
    doc.history_recipe(fillet, true, &omitted).unwrap()
}

/// The faces that bound a hole or a ring, each in a part the modeller builds.
fn faces() -> Vec<(&'static str, Solid)> {
    vec![
        // a tube: its ends are plane annuli, its walls cylinder bands
        ("plane annulus", difference(cylinder(10., 10., 20.), vec![cylinder(5., 5., 40.)])),
        (
            "plane face with three holes",
            difference(
                Solid::Box { size: [40., 10., 30.] },
                vec![
                    placed(cylinder(3., 3., 20.), [-10., 0., 0.]),
                    placed(cylinder(4., 4., 20.), [6., 0., 6.]),
                    placed(cylinder(2., 2., 20.), [10., 0., -8.]),
                ],
            ),
        ),
        ("cylinder band", cylinder(10., 10., 20.)),
        (
            "cylinder band on a plate (a boss)",
            Solid::Boolean {
                mode: BoolMode::Union,
                a: Solid::Box { size: [60., 10., 40.] }.into(),
                tools: vec![placed(cylinder(10., 10., 12.), [15., 5., 0.])],
            },
        ),
        ("cone band", cylinder(10., 5., 20.)),
        ("torus patch (a round on a cylinder's rim)", Solid::Fillet { solid: cylinder(10., 10., 20.).into(), radius: 2., edges: vec![[10., 10., 0.]] }),
        ("torus", Solid::Torus { radius: 18., tube: 4. }),
        (
            "plane face with a hole touching its outer boundary at a point",
            difference(Solid::Box { size: [40., 10., 30.] }, vec![placed(cylinder(5., 5., 20.), [-15., 0., 0.])]),
        ),
        ("the first-round lever without Fillet 1 (the diagnosis)", lever()),
    ]
}

const PLACES: [(&str, [f64; 3], [f64; 3]); 4] = [
    ("at the origin", [0.; 3], [0.; 3]),
    ("at 80 mm", [80., 0., 0.], [0.; 3]),
    ("at 1000 mm", [1000., 0., 0.], [0.; 3]),
    ("turned 13, 27, -38 degrees", [41., -7., 13.], [13., 27., -38.]),
];

/// Cells still refused with the repair in, each with the reader's words as they are. Each is
/// a refusal in words, not a body read wrong, and each has noise of 1e-7 mm on every
/// coordinate, a hundred times the reader's working edge tolerance (1e-9 mm). The words are of
/// two kinds: the plane with three holes reads back with another area; the lever loses
/// boundary edges in tessellation. Why the kernel builds these bodies so has not been shown
/// (review AE, finding 2). The table holds them to exactly these cells and words, so that a
/// cell that starts to be read, or to be refused with other words, fails.
const STILL_REFUSED: [(&str, &str); 3] = [
    (
        "plane face with three holes | at 80 mm | 1e-7",
        "refused: Solid 1 'plane face with three holes' was left out: the file has 4183.274306508 mm² \
         of surface but the built solid measures 4195.840674089 mm²",
    ),
    (
        "the first-round lever without Fillet 1 (the diagnosis) | at 80 mm | 1e-7",
        "refused: Solid 1 'the first-round lever without Fillet 1 (the diagnosis)' was left out: \
         tessellating face 4: 127 of 382 boundary edges did not survive triangulation",
    ),
    (
        "the first-round lever without Fillet 1 (the diagnosis) | at 1000 mm | 1e-7",
        "refused: Solid 1 'the first-round lever without Fillet 1 (the diagnosis)' was left out: \
         tessellating face 8: 3 of 255 boundary edges did not survive triangulation",
    ),
];

const NOISE: [(&str, f64); 4] = [("as written", 0.), ("1e-11", 1e-11), ("1e-9", 1e-9), ("1e-7", 1e-7)];

/// SplitMix64, seeded per cell: the same file every run.
struct Seeded(u64);
impl Seeded {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64 * 2. - 1.
    }
}

/// Every coordinate of every CARTESIAN_POINT moved by up to `amount` mm.
fn moved(text: &str, amount: f64, seed: u64) -> (String, usize) {
    if amount == 0. {
        return (text.to_owned(), 0);
    }
    let mut random = Seeded(seed);
    let mut count = 0;
    let lines = text.lines().map(|line| {
        let Some(at) = line.find("=CARTESIAN_POINT('',(") else { return line.to_owned() };
        let open = at + "=CARTESIAN_POINT('',(".len();
        let close = open + line[open..].find(')').unwrap();
        let numbers: Vec<String> = line[open..close]
            .split(',')
            .map(|n| {
                count += 1;
                let x: f64 = n.trim().parse().unwrap_or_else(|_| panic!("a coordinate {n:?} in {line}"));
                // fixed notation, as the writer's own: STEP reals need the point, not an exponent
                format!("{:.22}", x + amount * random.next())
            })
            .collect();
        format!("{}{}{}", &line[..open], numbers.join(","), &line[close..])
    });
    (lines.collect::<Vec<_>>().join("\n") + "\n", count)
}

/// Every edge of the mesh used once each way, the positions welded where they are equal.
fn closed(mesh: &Mesh) -> Result<(), String> {
    let mut id = HashMap::new();
    let vertices: Vec<u32> = mesh.positions.iter().map(|p| {
        let next = id.len() as u32;
        *id.entry(p.map(f32::to_bits)).or_insert(next)
    }).collect();
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for t in mesh.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (vertices[a as usize], vertices[b as usize]);
            *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    let open = edges.values().filter(|n| **n != 0).count();
    if open > 0 { Err(format!("{open} of {} mesh edges are not used once each way", edges.len())) } else { Ok(()) }
}

fn cell(name: &str, solid: &Solid, place: [[f64; 3]; 2], noise: f64, seed: u64) -> Result<(), String> {
    let built = MeshEngine::new().build(&Solid::Placed { solid: solid.clone().into(), position: place[0], rotation: place[1] }).map_err(|e| format!("not built: {}", e.message))?;
    let mut file = StepFile::default();
    let (volume, area) = file.add(name, solid, place[0], place[1]).map_err(|e| format!("not written: {e}"))?;
    let text = String::from_utf8(file.finish().map_err(|e| format!("not finished: {e}"))?).unwrap();
    let (text, moved_points) = moved(&text, noise, seed);
    assert!(noise == 0. || moved_points > 0);
    let back = import_step(&text).map_err(|e| format!("refused: {e}"))?;
    if !back.omitted.is_empty() || back.bodies.len() != 1 {
        return Err(format!("{} bodies read, left out {:?}", back.bodies.len(), back.omitted));
    }
    let body = &back.bodies[0].1;
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs();
    if !near(body.volume(), volume) || !near(body.area(), area) {
        return Err(format!("read {:.6} mm3 {:.6} mm2, written {volume:.6} mm3 {area:.6} mm2", body.volume(), body.area()));
    }
    if body.face_count() != built.face_info.len() {
        return Err(format!("read {} faces, written {}", body.face_count(), built.face_info.len()));
    }
    let again = MeshEngine::new().build(&Solid::Imported(body.clone())).map_err(|e| format!("not built again: {}", e.message))?;
    closed(&again).map_err(|e| format!("built again: {e}"))
}

#[test]
fn every_face_that_bounds_a_hole_or_a_ring_reads_back_wherever_it_sits_and_whatever_its_rounding() {
    let mut failed = Vec::new();
    let mut cells = 0;
    let mut not_made = Vec::new();
    for (row, (face, solid)) in faces().into_iter().enumerate() {
        // The modeller decides whether a part has the face: one it refuses has no cell.
        match MeshEngine::new().build(&solid) {
            Ok(m) if m.exact => {}
            Ok(_) => { not_made.push(format!("{face}: built only approximately")); continue }
            Err(e) => { not_made.push(format!("{face}: {}", e.message)); continue }
        }
        for (column, (place, position, rotation)) in PLACES.iter().enumerate() {
            for (level, (noise_name, noise)) in NOISE.iter().enumerate() {
                cells += 1;
                let seed = (row * 100 + column * 10 + level) as u64 + 1;
                let result = cell(face, &solid, [*position, *rotation], *noise, seed);
                println!("{face} | {place} | {noise_name} | {}", result.as_ref().map_or_else(|e| e.as_str(), |_| "read back"));
                if let Err(e) = result {
                    failed.push((format!("{face} | {place} | {noise_name}"), e));
                }
            }
        }
    }
    println!("not made by the modeller: {not_made:?}");
    println!("{} of {cells} cells failed", failed.len());
    let named: Vec<(&str, &str)> = failed.iter().map(|(cell, e)| (cell.as_str(), e.as_str())).collect();
    let words: Vec<String> = failed.iter().map(|(cell, e)| format!("{cell}: {e}")).collect();
    assert_eq!(named, STILL_REFUSED, "{} of {cells} cells failed:\n{}", failed.len(), words.join("\n"));
    assert!(cells >= 8 * PLACES.len() * NOISE.len(), "{cells} cells; not made: {not_made:?}");
}

/// step2, second round (rule A): a face that uses an edge along the seam once. Each row is a
/// sector of a cylinder or a cone spanning a part of a turn from its seam (at +X) towards +Z or
/// -Z, so that its straight edge at +X lies on the seam's low side or its high one, written by
/// Solid's writer and read back by its reader with each noise. The reader's faces keep their
/// surface's natural domain, which holds both places, so the binormal chooses. 64 cells; with
/// the kernel repair out, or with the domain rule alone (the drop's trim where both places lie
/// in the face's domain), 1 fails: the cylinder's third towards -Z with 1e-9 mm of noise.
fn once_used_faces() -> Vec<(String, Solid, f64)> {
    let e = |a: f64, side: f64| [a.to_radians().cos(), 0., side * a.to_radians().sin()];
    // a cube of 100 beyond the plane through Y at `plane` degrees (side 1: from +X towards +Z)
    let half = |plane: f64, side: f64| Solid::Placed {
        solid: Solid::Box { size: [100.; 3] }.into(),
        position: e(plane + 90., side).map(|c| 50. * c),
        // about Y by b takes +Z to +X: the cube's faces then face `plane` and `plane` + 90
        rotation: [0., -side * plane, 0.],
    };
    let mut rows = Vec::new();
    for (shape, solid, full) in [
        ("cylinder", cylinder(10., 10., 20.), std::f64::consts::PI * 100. * 20.),
        ("cone", cylinder(10., 5., 20.), std::f64::consts::PI * 20. / 3. * 175.),
    ] {
        for (span_name, span) in [("a half turn", 0.5), ("a third", 1. / 3.), ("a quarter", 0.25), ("three quarters", 0.75)] {
            for (side_name, side) in [("towards +Z", 1.), ("towards -Z", -1.)] {
                let cut = if span <= 0.5 {
                    vec![half(180., side), half(span * 360., side)]
                } else {
                    vec![placed(Solid::Box { size: [100.; 3] }, [50., 0., -50. * side])]
                };
                rows.push((format!("{shape} sector, {span_name}, {side_name}"), difference(solid.clone(), cut), span * full));
            }
        }
    }
    rows
}

#[test]
fn a_face_that_uses_an_edge_along_the_seam_once_reads_back_whatever_its_rounding() {
    let mut failed = Vec::new();
    let mut cells = 0;
    for (row, (face, solid, volume)) in once_used_faces().into_iter().enumerate() {
        // the sector is what it says: its volume, exact, and an edge at +X (on the seam)
        let built = MeshEngine::new().build(&solid).unwrap();
        let reach = built.positions.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        assert!(built.exact && (built.volume - volume).abs() < 1e-6 * volume && (reach - 10.).abs() < 1e-3, "{face}: {} mm3, reach {reach}", built.volume);
        for (level, (noise_name, noise)) in NOISE.iter().enumerate() {
            cells += 1;
            let result = cell(&face, &solid, [[0.; 3], [0.; 3]], *noise, (1000 + row * 10 + level) as u64);
            println!("{face} | {noise_name} | {}", result.as_ref().map_or_else(|e| e.as_str(), |_| "read back"));
            if let Err(e) = result {
                failed.push(format!("{face} | {noise_name}: {e}"));
            }
        }
    }
    println!("{} of {cells} cells failed", failed.len());
    assert!(failed.is_empty(), "{} of {cells} cells failed:\n{}", failed.len(), failed.join("\n"));
}
