//! Review L, digits4: Right-plane solids built on main and on the branch, digested for a diff.
use solid_engine::*;
use std::time::Duration;

fn r(x: f64) -> String { format!("{:.6}", (x * 1e6).round() / 1e6 + 0.) }
fn p(v: [f64; 3]) -> String { format!("({},{},{})", r(v[0]), r(v[1]), r(v[2])) }
fn digest(m: &Mesh) -> Vec<String> {
    let mut out = vec![format!("exact={} volume={} area={} bounds={:?}", m.exact, r(m.volume), r(m.area), m.exact_bounds.map(|b| [p(b[0]), p(b[1])]))];
    let mut f: Vec<String> = m.face_info.iter().map(|f| format!("F {} {} n={}", r(f.area), p(f.middle), f.normal.map_or("-".into(), p))).collect();
    f.sort();
    let mut e: Vec<String> = m.edge_info.iter().map(|e| format!("E {} {}", r(e.length), p(e.middle))).collect();
    e.sort();
    out.extend(f); out.extend(e); out
}
/// An L that no turn or flip maps onto itself: 30 along u, 10 high; 6 wide upright to 25 at u from 0 to 6, a notch.
fn l() -> Profile {
    Profile { outlines: vec![Outline::Path { start: [0., 0.], segments: vec![
        Segment::Line { to: [30., 0.] }, Segment::Line { to: [30., 4.] }, Segment::Line { to: [6., 4.] },
        Segment::Line { to: [6., 25.] }, Segment::Line { to: [3., 27.] }, Segment::Line { to: [0., 25.] }] }] }
}
fn slot() -> Profile {
    Profile { outlines: vec![Outline::Path { start: [10., 1.], segments: vec![Segment::Line { to: [20., 1.] }, Segment::Arc { through: [21.5, 2.5], to: [20., 4.] }, Segment::Line { to: [10., 4.] }, Segment::Arc { through: [8.5, 2.5], to: [10., 1.] }] }] }
}
fn cells() -> Vec<(&'static str, Solid)> {
    let pl = Plane::Yz;
    let ex = |h: f64, both: bool| Solid::Extrude { profile: l(), plane: pl, height: h, both };
    let up = ex(17., false);
    vec![
        ("L up", up.clone()),
        ("L down", ex(-17., false)),
        ("L both", ex(17., true)),
        ("L drafted", Solid::DraftedExtrude { profile: l(), plane: pl, height: 17., both: false, draft: 3. }),
        ("L placed and turned", Solid::Placed { solid: Box::new(up.clone()), position: [5., -7., 11.], rotation: [10., 25., -40.] }),
        ("L mirrored kept", Solid::Mirror { solid: Box::new(up.clone()), plane: Plane3::Yz, offset: 30., keep: true }),
        ("L mirrored not kept", Solid::Mirror { solid: Box::new(up.clone()), plane: Plane3::Xy, offset: -5., keep: false }),
        ("L pattern", Solid::Pattern { solid: Box::new(up.clone()), step: PatternStep::Linear([40., 0., 0.]), count: 3 }),
        ("L revolve", Solid::Revolve { profile: Profile { outlines: vec![Outline::Path { start: [2., 0.], segments: vec![Segment::Line { to: [10., 0.] }, Segment::Line { to: [10., 5.] }, Segment::Line { to: [4., 12.] }] }] }, plane: pl, angle: 270. }),
        ("L loft", Solid::Loft { sections: vec![
            ProfileSection { frame: SketchFrame { plane: pl, position: [0.; 3], rotation: [0.; 3] }, profile: l() },
            ProfileSection { frame: SketchFrame { plane: pl, position: [-20., 0., 0.], rotation: [0.; 3] }, profile: l() }] }),
        ("L with slot cut", Solid::Boolean { mode: BoolMode::Difference, a: Box::new(up.clone()), tools: vec![Solid::Extrude { profile: slot(), plane: pl, height: 40., both: true }] }),
        ("L hole", Solid::Hole { solid: Box::new(up.clone()), shape: HoleShape::Straight, diameter: 3., depth: Some(5.), at: FacePick { point: [-8.5, 15., 4.], normal: [0., 0., 1.] } }),
        ("L fillet", Solid::Fillet { solid: Box::new(up.clone()), radius: 1., edges: vec![] }),
        ("L chamfer some", Solid::Chamfer { solid: Box::new(up.clone()), size: 0.5, edges: vec![[0., 0., 15.]] }),
    ]
}
#[test]
fn l_right_cells() {
    for (what, solid) in cells() {
        match MeshEngine::new().build_within(&solid, Duration::from_secs(300)) {
            Ok(m) => { println!("CELL {what}"); for x in digest(&m) { println!("  {x}"); } }
            Err(e) => println!("CELL {what}: error {}", e.message),
        }
    }
}
