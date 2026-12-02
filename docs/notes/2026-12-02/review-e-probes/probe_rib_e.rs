// Review E, second pass: one step to the side of a_gusset_fills_only_the_air_above_the_inside_fillet.
use solid_engine::*;
use std::f64::consts::PI;

fn path(corners: &[P2]) -> Solid {
    Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path { start: [0., 0.], segments: corners.iter().map(|&to| Segment::Line { to }).collect() }] },
        plane: Plane::Xy, height: 80., both: true,
    }
}
fn l_bracket() -> Solid { path(&[[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.]]) }
// Area 684 mm2, z from -40 to 40.
fn fillet(s: Solid, r: f64, at: P3) -> Solid { Solid::Fillet { solid: Box::new(s), radius: r, edges: vec![at] } }
fn rib_at(stock: Solid, points: &[P2], thickness: f64, z: f64) -> Solid {
    Solid::Rib {
        solid: Box::new(stock),
        path: Box::new(SweepPath {
            frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
            start: points[0], segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(), closed: false,
        }),
        thickness, flipped: false, include_stock: true,
    }
}
fn filled(r: f64) -> f64 { r * r * (1. - PI / 4.) }

fn report(name: &str, recipe: &Solid, expected: &[f64]) -> Option<(bool, f64)> {
    match MeshEngine::new().build(recipe) {
        Ok(m) => {
            let near = expected.iter().map(|e| (m.volume - e).abs()).fold(f64::INFINITY, f64::min);
            eprintln!("PROBE {name}: exact={} volume={:.6} expected={expected:?} off={near:.6} reason={:?}", m.exact, m.volume, m.approximation_reason());
            if m.exact { assert!(near < 0.0005, "{name}: EXACT BUT WRONG {} vs {expected:?}", m.volume); }
            Some((m.exact, m.volume))
        }
        Err(e) => { eprintln!("PROBE {name}: refused: {}", e.message); None }
    }
}

#[test]
fn probe_rib_line_not_at_45_degrees() {
    for r in [0., 5.] {
        let stock = if r > 0. { fillet(l_bracket(), r, [6., 6., 0.]) } else { l_bracket() };
        // (6,46)-(26,6): legs 40 and 20, triangle 400.
        let e = 80. * (684. + filled(r)) + 6. * (400. - filled(r));
        report(&format!("steep r={r}"), &rib_at(stock, &[[6., 46.], [26., 6.]], 6., 30.), &[e]);
    }
}

#[test]
fn probe_rib_thicker_than_the_fillet_is_wide() {
    for (t, z) in [(12., 30.), (20., 0.), (40., 0.)] {
        let r = 5.;
        let e = 80. * (684. + filled(r)) + t * (450. - filled(r));
        report(&format!("thick t={t}"), &rib_at(fillet(l_bracket(), r, [6., 6., 0.]), &[[6., 36.], [36., 6.]], t, z), &[e]);
    }
}

#[test]
fn probe_rib_plane_cuts_the_end_face() {
    let r = 5.;
    // z 35..41: the part ends at 40. Either the full slab, or the slab clipped to 5 mm.
    let full = 80. * (684. + filled(r)) + 6. * (450. - filled(r));
    let clipped = 80. * (684. + filled(r)) + 5. * (450. - filled(r));
    report("end face filleted", &rib_at(fillet(l_bracket(), r, [6., 6., 0.]), &[[6., 36.], [36., 6.]], 6., 38.), &[full, clipped]);
    let full0 = 80. * 684. + 6. * 450.;
    let clipped0 = 80. * 684. + 5. * 450.;
    report("end face sharp", &rib_at(l_bracket(), &[[6., 36.], [36., 6.]], 6., 38.), &[full0, clipped0]);
}

#[test]
fn probe_rib_on_a_channel_with_two_fillets_of_different_radii() {
    // U channel: base 100 x 6, walls 6 thick and 60 high at both ends. Area 600 + 2*324 = 1248.
    let u = path(&[[100., 0.], [100., 60.], [94., 60.], [94., 6.], [6., 6.], [6., 60.], [0., 60.]]);
    let both = fillet(fillet(u, 5., [6., 6., 0.]), 10., [94., 6., 0.]);
    let base = 80. * (1248. + filled(5.) + filled(10.));
    report("channel left R5", &rib_at(both.clone(), &[[6., 36.], [36., 6.]], 6., 30.), &[base + 6. * (450. - filled(5.))]);
    report("channel right R10", &rib_at(both.clone(), &[[64., 6.], [94., 36.]], 6., 30.), &[base + 6. * (450. - filled(10.))]);
    // A rib right across the channel from wall to wall at height 20: the pocket below it.
    // Region between y=6 and y=20, x from 6 to 94, minus both fillet areas.
    report("channel across", &rib_at(both, &[[6., 20.], [94., 20.]], 6., 30.), &[base + 6. * (88. * 14. - filled(5.) - filled(10.))]);
}

#[test]
fn probe_feature_on_the_rib_over_a_fillet() {
    let r = 5.;
    let ribbed = rib_at(fillet(l_bracket(), r, [6., 6., 0.]), &[[6., 36.], [36., 6.]], 6., 30.);
    let before = 80. * (684. + filled(r)) + 6. * (450. - filled(r));
    let placed = Solid::Placed { solid: Box::new(ribbed.clone()), position: [0.; 3], rotation: [0.; 3] };
    let hole = Solid::Hole { solid: Box::new(placed), shape: HoleShape::Straight, diameter: 4., depth: None,
        at: FacePick { point: [14., 14., 33.], normal: [0., 0., 1.] } };
    report("hole through rib", &hole, &[before - 4. * PI * 6.]);
    // A 1 mm fillet on the long top edge of the rib (hypotenuse x side face z=33).
    let rounded = Solid::Fillet { solid: Box::new(ribbed), radius: 1., edges: vec![[21., 21., 33.]] };
    match MeshEngine::new().build(&rounded) {
        Ok(m) => eprintln!("PROBE fillet on rib: exact={} volume={:.6} approx-expected~{:.3} reason={:?}", m.exact, m.volume, before - filled(1.) * 30. * 2f64.sqrt(), m.approximation_reason()),
        Err(e) => eprintln!("PROBE fillet on rib: refused: {}", e.message),
    }
}

#[test]
fn probe_rib_line_overshoots_the_walls() {
    for r in [0., 5.] {
        let stock = |r: f64| if r > 0. { fillet(l_bracket(), r, [6., 6., 0.]) } else { l_bracket() };
        let e = 80. * (684. + filled(r)) + 6. * (450. - filled(r));
        report(&format!("overshoot into walls r={r}"), &rib_at(stock(r), &[[3., 39.], [39., 3.]], 6., 30.), &[e]);
        report(&format!("overshoot past both r={r}"), &rib_at(stock(r), &[[-2., 44.], [44., -2.]], 6., 30.), &[e]);
    }
}
