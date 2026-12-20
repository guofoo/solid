// Temporary probe (loftmatch1 round 4, item 3): a 1 mm Shell, top open, of the 40 x 20 to 20 x 20
// Loft with its top turned by a small angle, on the triangle route and the final route.
use solid_engine::{Engine, FacePick, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, P2};
use std::time::Duration;

fn at(z: f64, pts: &[P2]) -> ProfileSection {
    let outline = Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() };
    ProfileSection { frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] }, profile: Profile { outlines: vec![outline] } }
}

#[test]
fn zz_shell() {
    let limit = 15000. - 18. * 24. * (29.6 - 2. * 1.16f64.sqrt());
    for deg in [0., 1e-5, -1e-5, 1e-4, -1e-4, 1e-3, 1e-2, 0.1] {
        let (s, c) = (deg as f64).to_radians().sin_cos();
        let top: Vec<P2> = [[-10., -10.], [10., -10.], [10., 10.], [-10., 10.]].iter().map(|p: &P2| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]).collect();
        let bottom: Vec<P2> = vec![[-20., -10.], [20., -10.], [20., 10.], [-20., 10.]];
        let loft = Solid::Loft { sections: vec![at(0., &bottom), at(25., &top)] };
        let shell = Solid::Shell { solid: Box::new(loft.clone()), thickness: 1., open: vec![FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] }] };
        let lm = MeshEngine::mesh_only().build(&loft).unwrap();
        let sm = MeshEngine::mesh_only().build(&shell);
        let fin = MeshEngine::new().build_within(&shell, Duration::from_secs(600));
        let tri = match &sm { Ok(m) => { let v = m.shown_volume(0.); format!("tri_loft={:.9}\ttri_shell={:.9}\ttri_cavity={:.9}\tshown={:.9}\tdoubt={:.9}\twritten={}\tstep={}", lm.volume, m.volume, lm.volume - m.volume, v.value, v.error, solid_engine::rounded_within(v.value, v.error), solid_engine::shown_step(v.error)) } Err(e) => format!("tri ERROR {}", e.message) };
        let f = match &fin { Ok(m) => { let v = m.shown_volume(0.); format!("final_route={}\tfinal={:.9}\tfinal_doubt={:.9}", if m.exact { "exact" } else { "triangles" }, v.value, v.error) } Err(e) => format!("final ERROR {}", e.message) };
        println!("SHELL\tdeg={deg}\tlimit={limit:.9}\t{tri}\t{f}");
    }
}
