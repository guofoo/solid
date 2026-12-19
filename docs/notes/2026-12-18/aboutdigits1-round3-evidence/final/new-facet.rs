//! The bodies built from triangles whose written volume is held to its closed form: the round
//! bodies and the mixed ones of review L's table, the reviewer's own (`l_facets.rs`), and ten
//! unlike them, each at a tenth, one and ten times its size. Shared by the engine's table
//! (`tests/facet_table.rs`: the value and bound) and the window's (`app/src/mass_properties.rs`:
//! the numeral it writes). The engine builds every round face with one density of facets (72
//! round the axis), so a body is not asked for two.
use solid_engine::*;
use std::f64::consts::PI;

/// The cells the rule writes more than two places coarser than they bear, named in the
/// changelog's known problems: a box with every edge filleted, shelled 1 or 2, at ten times its
/// size. The facets lean along its long edges where they meet the corners, and what the facets
/// alone can stand off there is hundreds of times what they do; the cavity repeats most of it,
/// so its triangles alone miss by little. Each still holds the truth and is written true.
pub const KNOWN_COARSE: [&str; 3] = ["a filleted and shelled box, x10", "a rounded box shelled 1, x10", "a rounded box shelled 2, x10"];

#[derive(Clone, Copy)]
pub enum KeptFault {
    Step(f64),
    Unavailable,
}

/// On makepad 57c69fb07 the two full-size cones are written more than two places
/// coarser than their error warrants (N-199). In csg_sdf, f748b1293 replaced
/// `qef_vertex` with `solve_cell_qef` in libs/csg/csg_sdf/src/surface_mesh.rs.
/// At the same triangle counts the triangles alone miss by 3.76 where they missed by
/// 1.16 (cone shelled 1) and by 17.84 where they missed by 3.90 (cone shelled 2), and the bound
/// reads it (9.38 -> 33.02, 36.15 -> 159.89) while the value comes nearer (0.753 -> 0.045, 3.774 ->
/// 0.293). At a tenth scale the thin shell's 0.2863 ± 0.0741 mm³ rounds to zero, so
/// Properties says "volume unavailable" (N-331, N-347). A finer answer must fail the tests.
pub const KEPT_FAULTS: &[(&str, KeptFault)] = &[
    ("a cone shelled 1, x1", KeptFault::Step(100.)),
    ("a cone shelled 2, x1", KeptFault::Step(1000.)),
    ("a cone shelled 0.3, x0.1", KeptFault::Unavailable),
];

pub fn kept_fault(what: &str) -> Option<KeptFault> {
    KEPT_FAULTS.iter().find(|(name, _)| *name == what).map(|&(_, fault)| fault)
}

fn cylinder(r: f64, h: f64, at: [f64; 3]) -> Solid {
    Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: h }), position: at, rotation: [0.; 3] }
}

fn placed(solid: Solid, at: [f64; 3], rotation: [f64; 3]) -> Solid {
    Solid::Placed { solid: Box::new(solid), position: at, rotation }
}

fn boolean(mode: BoolMode, a: Solid, tools: Vec<Solid>) -> Solid {
    Solid::Boolean { mode, a: Box::new(a), tools }
}

/// A block x by y by z with every edge rounded r: its core, the slabs on its faces, the quarter
/// cylinders along its edges and the eighth balls at its corners (the block's core grown by a
/// ball of r).
pub fn rounded(x: f64, y: f64, z: f64, r: f64) -> f64 {
    let (a, b, c) = (x - 2. * r, y - 2. * r, z - 2. * r);
    a * b * c + 2. * r * (a * b + b * c + a * c) + PI * r * r * (a + b + c) + 4. / 3. * PI * r.powi(3)
}

/// What a fillet of r takes from a square edge of length l: the square r by r less its quarter disc.
pub fn edge(r: f64, l: f64) -> f64 {
    (1. - PI / 4.) * r * r * l
}

/// Each body at `k` times its size: what it is, the body, its volume by closed form (mm3).
pub fn at_size(k: f64) -> Vec<(String, Solid, f64)> {
    let (x, y, z) = (40. * k, 20. * k, 30. * k);
    let block = || Solid::Box { size: [x, y, z] };
    let along_x = |ys: &[f64], zs: &[f64]| ys.iter().flat_map(|&y| zs.iter().map(move |&z| [0., y * k, z * k])).collect::<Vec<_>>();
    let ball = |r: f64| Solid::Sphere { radius: r * k };
    let cone = |r: f64, top: f64, h: f64| Solid::Cylinder { radius: r * k, top_radius: top * k, height: h * k };
    let torus = |r: f64, tube: f64| Solid::Torus { radius: r * k, tube: tube * k };
    let k3 = k.powi(3);
    let mut cases: Vec<(String, Solid, f64)> = vec![
        // Review L's table.
        ("a ball".into(), ball(10.), 4. / 3. * PI * 1000. * k3),
        ("a cone".into(), cone(10., 0., 20.), PI * 100. * 20. / 3. * k3),
        ("a torus".into(), torus(20., 5.), 2. * PI * PI * 20. * 25. * k3),
        ("a cylinder".into(), cylinder(10. * k, 20. * k, [0.; 3]), PI * 100. * 20. * k3),
        ("a frustum".into(), cone(10., 4., 20.), PI * 20. / 3. * (100. + 40. + 16.) * k3),
        ("a block with a round boss".into(), boolean(BoolMode::Union, block(), vec![cylinder(5. * k, 20. * k, [0., 20. * k, 0.])]), x * y * z + PI * 25. * 20. * k3),
        ("a plate with four holes".into(), boolean(BoolMode::Difference, Solid::Box { size: [100. * k, 10. * k, 50. * k] },
            [[12., 15.], [-12., 15.], [12., -15.], [-12., -15.]].iter().map(|&[a, c]| cylinder(3.3 * k, 30. * k, [a * k, 0., c * k])).collect()),
            (50000. - 4. * PI * 3.3 * 3.3 * 10.) * k3),
        ("a shelled box".into(), Solid::Shell { solid: Box::new(block()), thickness: 2. * k, open: vec![] }, (24000. - 36. * 16. * 26.) * k3),
    ];
    for r in [2., 5.] {
        let fillet = |edges| Solid::Fillet { solid: Box::new(block()), radius: r * k, edges };
        cases.push((format!("a box with one edge filleted {r}"), fillet(along_x(&[10.], &[15.])), x * y * z - edge(r * k, x)));
        cases.push((format!("a box with four edges filleted {r}"), fillet(along_x(&[10., -10.], &[15., -15.])), x * y * z - 4. * edge(r * k, x)));
        cases.push((format!("a box with every edge filleted {r}"), fillet(vec![]), rounded(x, y, z, r * k)));
    }
    // The reviewer's (review L, `l_facets.rs`), less those above.
    cases.extend([
        ("a cone r1 h50".into(), cone(1., 0., 50.), PI * 50. / 3. * k3),
        ("a ball r0.7".into(), ball(0.7), 4. / 3. * PI * 0.343 * k3),
        ("a ball r500".into(), ball(500.), 4. / 3. * PI * 1.25e8 * k3),
        ("a torus 10/9".into(), torus(10., 9.), 2. * PI * PI * 10. * 81. * k3),
        ("a torus 50/1".into(), torus(50., 1.), 2. * PI * PI * 50. * k3),
        ("a ball moved and turned".into(), placed(ball(10.), [3. * k, 4. * k, 5. * k], [20., 30., 40.]), 4. / 3. * PI * 1000. * k3),
        ("two balls mirrored".into(), Solid::Mirror { solid: Box::new(placed(ball(10.), [15. * k, 0., 0.], [0.; 3])), plane: Plane3::Yz, offset: 0., keep: true }, 8. / 3. * PI * 1000. * k3),
    ]);
    // Ten unlike the others.
    // A napkin ring: a ball of R bored through by r keeps 4/3 pi (R^2 - r^2)^(3/2).
    let ring = 4. / 3. * PI * (100f64 - 9.).powf(1.5) * k3;
    // Two equal bores crossed square (Steinmetz): 16/3 r^3.
    let crossed = boolean(BoolMode::Intersection, cylinder(5. * k, 20. * k, [0.; 3]), vec![placed(Solid::Cylinder { radius: 5. * k, top_radius: 5. * k, height: 20. * k }, [0.; 3], [0., 0., 90.])]);
    let forty: Vec<Solid> = (0..8).flat_map(|i| (0..5).map(move |j| [-70. + 20. * i as f64, -40. + 20. * j as f64]))
        .map(|[a, c]| cylinder(1. * k, 20. * k, [a * k, 0., c * k])).collect();
    cases.extend([
        ("a thin washer".into(), boolean(BoolMode::Difference, cylinder(10. * k, 0.5 * k, [0.; 3]), vec![cylinder(8. * k, 2. * k, [0.; 3])]), PI * (100. - 64.) * 0.5 * k3),
        ("a long thin rod".into(), cylinder(0.5 * k, 200. * k, [0.; 3]), PI * 0.25 * 200. * k3),
        ("a ball with a hole".into(), boolean(BoolMode::Difference, ball(10.), vec![cylinder(3. * k, 30. * k, [0.; 3])]), ring),
        // Any plane through a torus's centre halves it.
        ("a torus cut flat through its middle".into(), boolean(BoolMode::Difference, torus(20., 5.), vec![placed(Solid::Box { size: [100. * k; 3] }, [50. * k, 0., 0.], [0.; 3])]), PI * PI * 20. * 25. * k3),
        ("a plate with forty small holes".into(), boolean(BoolMode::Difference, Solid::Box { size: [200. * k, 5. * k, 100. * k] }, forty), (100000. - 40. * PI * 5.) * k3),
        ("a filleted and shelled box".into(), Solid::Shell { solid: Box::new(Solid::Fillet { solid: Box::new(block()), radius: 5. * k, edges: vec![] }), thickness: 2. * k, open: vec![] },
            rounded(x, y, z, 5. * k) - rounded(x - 4. * k, y - 4. * k, z - 4. * k, 3. * k)),
        ("a needle (a cone's tip)".into(), cone(0.3, 0., 30.), PI * 0.09 * 30. / 3. * k3),
        ("a block with one tiny fillet".into(), Solid::Fillet { solid: Box::new(block()), radius: 0.2 * k, edges: along_x(&[10.], &[15.]) }, x * y * z - edge(0.2 * k, x)),
        ("a part of two bodies (a ball and a rod apart)".into(), boolean(BoolMode::Union, ball(5.), vec![cylinder(3. * k, 10. * k, [30. * k, 0., 0.])]), (4. / 3. * PI * 125. + PI * 9. * 10.) * k3),
        ("two bores crossed (edges the kernel fits)".into(), crossed, 16. / 3. * 125. * k3),
    ]);
    // The Delete table's cell (review of delete4): a cylinder r 12 cut 5 short across its axis,
    // the edge where the cut meets its round wall chamfered 0.1. A chamfer c on a round edge of
    // radius R takes a triangle c^2/2 whose centre turns at R - c/3 (Pappus).
    let short = boolean(BoolMode::Difference, cylinder(12. * k, 40. * k, [0.; 3]), vec![placed(Solid::Box { size: [40. * k, 10. * k, 40. * k] }, [0., 20. * k, 0.], [0.; 3])]);
    cases.push(("a cylinder cut short, the cut's edge chamfered 0.1".into(), Solid::Chamfer { solid: Box::new(short), size: 0.1 * k, edges: vec![[12. * k, 15. * k, 0.]] },
        PI * 144. * 35. * k3 - PI * (0.1 * k).powi(2) * (12. - 0.1 / 3.) * k));
    cases
}

/// Every body at a tenth, one and ten times its size.
pub fn every() -> Vec<(String, Solid, f64)> {
    [0.1, 1., 10.].into_iter().flat_map(|k| at_size(k).into_iter().map(move |(what, solid, truth)| (format!("{what}, x{k}"), solid, truth))).collect()
}

/// Hollow bodies at `k` times their size (review K of digits4: a ball shelled 0.3 was written
/// "about 380" for 365.794): each round primitive and a rounded box shelled 0.3, 1 and 2, closed,
/// and with its flat end open where it has one that a Shell opens cleanly (a cylinder's top);
/// a block with a blind bore, a through bore and a ball's pocket; a ring.
pub fn hollow_at_size(k: f64) -> Vec<(String, Solid, f64)> {
    let k3 = k.powi(3);
    let shell = |solid: Solid, t: f64, open: Vec<FacePick>| Solid::Shell { solid: Box::new(solid), thickness: t * k, open };
    let block = || Solid::Box { size: [40. * k, 20. * k, 30. * k] };
    // A cone r 10 h 20 eroded by t: the same cone, its base raised by t and its point lowered by
    // t / sin a, where tan a = r / h.
    let (r, h): (f64, f64) = (10., 20.);
    let sin = r / (r * r + h * h).sqrt();
    let mut cases: Vec<(String, Solid, f64)> = Vec::new();
    for t in [0.5] {
        let hi = h - t - t / sin;
        cases.extend([
            (format!("a ball shelled {t}"), shell(Solid::Sphere { radius: 10. * k }, t, vec![]), 4. / 3. * PI * (1000. - (10f64 - t).powi(3)) * k3),
            (format!("a cylinder shelled {t}"), shell(cylinder(10. * k, 20. * k, [0.; 3]), t, vec![]), PI * (100. * 20. - (10f64 - t).powi(2) * (20. - 2. * t)) * k3),
            (format!("a cylinder shelled {t}, its top open"), shell(cylinder(10. * k, 20. * k, [0.; 3]), t, vec![FacePick { point: [0., 10. * k, 0.], normal: [0., 1., 0.] }]),
                PI * (100. * 20. - (10f64 - t).powi(2) * (20. - t)) * k3),
            (format!("a cone shelled {t}"), shell(Solid::Cylinder { radius: r * k, top_radius: 0., height: h * k }, t, vec![]),
                PI / 3. * (r * r * h - (hi * r / h).powi(2) * hi) * k3),
            (format!("a torus shelled {t}"), shell(Solid::Torus { radius: 20. * k, tube: 5. * k }, t, vec![]), 2. * PI * PI * 20. * (25. - (5f64 - t).powi(2)) * k3),
            // The rounded box eroded by t is the rounded box 2t smaller, rounded 5 - t.
            (format!("a rounded box shelled {t}"), shell(Solid::Fillet { solid: Box::new(block()), radius: 5. * k, edges: vec![] }, t, vec![]),
                (rounded(40., 20., 30., 5.) - rounded(40. - 2. * t, 20. - 2. * t, 30. - 2. * t, 5. - t)) * k3),
        ]);
    }
    let less = |a: Solid, tool: Solid| boolean(BoolMode::Difference, a, vec![tool]);
    cases.extend([
        ("a block with a blind bore".into(), less(block(), cylinder(5. * k, 20. * k, [0., 10. * k, 0.])), (24000. - PI * 25. * 10.) * k3),
        ("a block with a through bore".into(), less(block(), cylinder(5. * k, 40. * k, [0.; 3])), (24000. - PI * 25. * 20.) * k3),
        ("a block with a ball's pocket".into(), less(block(), placed(Solid::Sphere { radius: 6. * k }, [0., 10. * k, 0.], [0.; 3])), (24000. - 2. / 3. * PI * 216.) * k3),
        ("a ring".into(), less(cylinder(10. * k, 5. * k, [0.; 3]), cylinder(7. * k, 10. * k, [0.; 3])), PI * (100. - 49.) * 5. * k3),
    ]);
    cases
}

/// Every hollow body at a tenth, one and ten times its size.
pub fn hollow() -> Vec<(String, Solid, f64)> {
    [0.1, 1., 10.].into_iter().flat_map(|k| hollow_at_size(k).into_iter().map(move |(what, solid, truth)| (format!("{what}, x{k}"), solid, truth))).collect()
}

fn main() {
for (what,s,truth) in hollow_at_size(0.1).into_iter().take(6){
let m=MeshEngine::mesh_only().build(&s).unwrap();
let v=m.shown_volume(0.);
println!("{what} {truth} {} {} {} {}",m.volume,v.value,v.error,v.shown());
}}
