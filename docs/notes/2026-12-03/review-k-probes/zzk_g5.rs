//! Review K, digits4: bodies not in the table; the table's truths by the exact kernel.
use solid_engine::*;
use std::f64::consts::PI;
#[path = "common/facet_cases.rs"]
mod facet_cases;

fn cyl(r: f64, h: f64) -> Solid { Solid::Cylinder { radius: r, top_radius: r, height: h } }
fn at(s: Solid, p: [f64; 3], r: [f64; 3]) -> Solid { Solid::Placed { solid: Box::new(s), position: p, rotation: r } }
fn b(mode: BoolMode, a: Solid, t: Vec<Solid>) -> Solid { Solid::Boolean { mode, a: Box::new(a), tools: t } }
fn cell(what: &str, solid: &Solid, truth: f64) {
    let truth = if truth.is_nan() { match MeshEngine::new().build_within(solid, std::time::Duration::from_secs(120)) { Ok(m) if m.exact => m.volume, _ => { println!("G5 {what}: no exact truth"); return } } } else { truth };
    let mesh = match MeshEngine::mesh_only().build(solid) { Ok(m) => m, Err(e) => { println!("G5 {what}: refused {}", e.message); return } };
    let v = mesh.shown_volume(0.);
    let written = v.shown();
    let step = shown_step(v.error);
    let off = (v.value - truth).abs();
    let bears = off.min((mesh.volume - truth).abs()).max(1e-9);
    let coarser = (step / shown_step(bears)).log10().round();
    let a = mesh.shown_area(0.);
    let verdict = if off > v.error { "OUTSIDE BOUND" } else if (written - truth).abs() > step { "UNTRUE DIGIT" } else if coarser > 2. { "TOO COARSE" } else { "ok" };
    println!("G5 {what}: truth {truth:.4}; triangles {:.4}; value {:.4} +- {:.4}; written about {written} (step {step}); margin {:.3}; {coarser} places coarser; area {:.3} +- {:.3} -> {}; {verdict}",
        mesh.volume, v.value, v.error, 1. - off / v.error, a.value, a.error, a.shown());
}
fn rounded(x: f64, y: f64, z: f64, r: f64) -> f64 { facet_cases::rounded(x, y, z, r) }
fn edge(r: f64, l: f64) -> f64 { facet_cases::edge(r, l) }


fn exact_of(solid: &Solid) -> Option<f64> { MeshEngine::new().build_within(solid, std::time::Duration::from_secs(120)).ok().filter(|m| m.exact).map(|m| m.volume) }
fn shell(s: Solid, t: f64, open: Vec<FacePick>) -> Solid { Solid::Shell { solid: Box::new(s), thickness: t, open } }
fn ball(r: f64) -> Solid { Solid::Sphere { radius: r } }
#[test]
fn zzk_g5_shells() {
    let hollow = |t: f64| 4. / 3. * PI * (1000. - (10f64 - t).powi(3));
    cell("a ball r10 shelled 0.3", &shell(ball(10.), 0.3, vec![]), hollow(0.3));
    cell("a ball r10 shelled 1", &shell(ball(10.), 1., vec![]), hollow(1.));
    cell("a cylinder r10 h20 shelled 2", &shell(cyl(10., 20.), 2., vec![]), PI * (100. * 20. - 64. * 16.));
    cell("a ball r10 less a ball r9.7", &b(BoolMode::Difference, ball(10.), vec![ball(9.7)]), hollow(0.3));
    let rb = |x: f64, y: f64, z: f64, r: f64| Solid::Fillet { solid: Box::new(Solid::Box { size: [x, y, z] }), radius: r, edges: vec![] };
    cell("a box 40x20x30 less a rounded box 38x18x28 r3", &b(BoolMode::Difference, Solid::Box { size: [40., 20., 30.] }, vec![rb(38., 18., 28., 3.)]), 24000. - rounded(38., 18., 28., 3.));
    cell("a box 40x20x30 less a rounded box 39.4x19.4x29.4 r4.7", &b(BoolMode::Difference, Solid::Box { size: [40., 20., 30.] }, vec![rb(39.4, 19.4, 29.4, 4.7)]), 24000. - rounded(39.4, 19.4, 29.4, 4.7));
    let ss = shell(shell(ball(10.), 3., vec![]), 1., vec![]);
    println!("G5 shell of a shelled ball: exact kernel {:?}", exact_of(&ss));
    cell("a ball r10 shelled 3, then shelled 1", &ss, f64::NAN);
    let cup = shell(cyl(10., 20.), 1., vec![FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }]);
    let drilled = b(BoolMode::Difference, cup.clone(), vec![at(cyl(2., 40.), [0., 0., 0.], [90., 0., 0.])]);
    println!("G5 open cup: exact {:?}; drilled: exact {:?}", exact_of(&cup), exact_of(&drilled));
    cell("a cylinder r10 h20 shelled 1, top open", &cup, PI * (100. * 20. - 81. * 19.));
    cell("the same, a hole r2 drilled through the wall both sides", &drilled, f64::NAN);
    cell("a rounded box r2 shelled 3 (inner corners sharp)", &shell(rb(40., 20., 30., 2.), 3., vec![]), rounded(40., 20., 30., 2.) - 34. * 14. * 24.);
    cell("a rounded box r5 shelled 1", &shell(rb(40., 20., 30., 5.), 1., vec![]), rounded(40., 20., 30., 5.) - rounded(38., 18., 28., 4.));
    let placed_shell = at(shell(ball(10.), 1., vec![]), [15., 0., 0.], [0.; 3]);
    cell("a ball shelled 1, mirrored (two)", &Solid::Mirror { solid: Box::new(placed_shell.clone()), plane: Plane3::Yz, offset: 0., keep: true }, 2. * hollow(1.));
    cell("a ball shelled 1, patterned 3 at 25", &Solid::Pattern { solid: Box::new(placed_shell), step: PatternStep::Linear([25., 0., 0.]), count: 3 }, 3. * hollow(1.));
    cell("a torus 20/5 shelled 1", &shell(Solid::Torus { radius: 20., tube: 5. }, 1., vec![]), 2. * PI * PI * 20. * (25. - 16.));
    cell("a cone r10 h20 shelled 1", &shell(Solid::Cylinder { radius: 10., top_radius: 0., height: 20. }, 1., vec![]), f64::NAN);
}
