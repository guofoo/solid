//! A body built from triangles is written with "about", to the digits its facets bear out
//! (N-088, review J): the round faces' facets fall short of the surface by an amount the mesh
//! shows (the turn between its corner normals across each facet), and the window writes the
//! volume, area and centre to the bound that leaves. Each case is held to its closed form.
use solid_engine::*;
use std::f64::consts::PI;

fn path(start: [f64; 2], to: &[[f64; 2]]) -> Profile {
    Profile { outlines: vec![Outline::Path { start, segments: to.iter().map(|&to| Segment::Line { to }).collect() }] }
}

fn less(a: Solid, tool: Solid, at: [f64; 3], rotation: [f64; 3]) -> Solid {
    Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(a),
        tools: vec![Solid::Placed { solid: Box::new(tool), position: at, rotation }],
    }
}

fn cylinder(r: f64, h: f64) -> Solid {
    Solid::Cylinder { radius: r, top_radius: r, height: h }
}

/// K(k) and E(k), the complete elliptic integrals of modulus k, by the arithmetic-geometric mean.
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let (mut sum, mut power) = (k * k / 2., 1.);
    for _ in 0..40 {
        let c = (a - b) / 2.;
        (a, b) = ((a + b) / 2., (a * b).sqrt());
        power *= 2.;
        sum += power * c * c / 2.;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

/// The volume of a drill of radius r from the axis plane of a cylinder of radius R out to its
/// wall, square to its axis: half the intersection of two perpendicular cylinders,
/// 4R/3 ((R^2 + r^2) E(r/R) - (R^2 - r^2) K(r/R)).
fn half_steinmetz(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

/// The profile of review J's Revolve: a rectangle 10 x 20 whose upper corner on the axis has
/// moved out to (5, 20), so it touches its axis at (0, 0) only (a hollow cone in a cylinder).
fn cone_hollow() -> Solid {
    Solid::Revolve { profile: path([0., 0.], &[[10., 0.], [10., 20.], [5., 20.]]), plane: Plane::Xy, angle: 360. }
}

#[test]
fn an_approximate_revolve_is_written_to_the_digits_its_facets_bear_out() {
    // Review J: "about 5,752" for pi (2000 - 8000/48) = 5,759.587 (by Pappus, 2 pi 6.1111 x 150).
    let truth = PI * (2000. - 8000. / 48.);
    let mesh = MeshEngine::new().build(&cone_hollow()).unwrap();
    assert!(!mesh.exact, "the review's Revolve builds from triangles");
    let volume = mesh.shown_volume(0.);
    eprintln!("cone hollow: facets {:.3}, shown {:.3} +- {:.3}, truth {truth:.3}", mesh.volume, volume.value, volume.error);
    assert!((mesh.volume - truth).abs() > 5., "the facets alone are seven short");
    assert!((volume.value - truth).abs() <= volume.error, "{volume:?} vs {truth}");
    assert_eq!(rounded_within(volume.value, volume.error), 5760.);
    // The centre on the axis, at the height of the moment: pi (20000 - 2500) / (pi 1833.33).
    let (centre, error) = mesh.shown_centre(0.);
    let height = 17500. / (2000. - 8000. / 48.);
    for (got, want) in centre.iter().zip([0., height, 0.]) {
        assert!((got - want).abs() <= error, "centre {centre:?} +- {error} vs (0, {height}, 0)");
    }
}

#[test]
fn every_round_face_built_from_triangles_is_held_to_its_closed_form() {
    let cone = |r1: f64, r2: f64, h: f64| PI * h / 3. * (r1 * r1 + r1 * r2 + r2 * r2);
    let drill = 2. * half_steinmetz(10., 2.);
    let s = 0.5f64.sqrt();
    // (what, solid, volume, area if known)
    let cases: Vec<(&str, Solid, f64, Option<f64>)> = vec![
        ("the review's Revolve", cone_hollow(), PI * (2000. - 8000. / 48.), None),
        ("a cylinder", cylinder(10., 20.), PI * 2000., Some(2. * PI * 100. + 2. * PI * 200.)),
        ("a cylinder 1 mm across", cylinder(0.5, 3.), PI * 0.75, Some(2. * PI * 0.25 + PI * 3.)),
        ("a cylinder 2 m across", cylinder(1000., 50.), PI * 5e7, Some(2. * PI * 1e6 + 2. * PI * 5e4)),
        ("a sphere", Solid::Sphere { radius: 10. }, 4. / 3. * PI * 1000., Some(4. * PI * 100.)),
        ("a torus", Solid::Torus { radius: 20., tube: 5. }, 2. * PI * PI * 20. * 25., Some(4. * PI * PI * 20. * 5.)),
        ("a pointed cone", Solid::Cylinder { radius: 10., top_radius: 0., height: 20. }, cone(10., 0., 20.), None),
        ("a frustum", Solid::Cylinder { radius: 20., top_radius: 8., height: 30. }, cone(20., 8., 30.), None),
        ("a block with a bore (a hollow round face)", less(Solid::Box { size: [40., 30., 40.] }, cylinder(5., 60.), [0.; 3], [0.; 3]),
            48000. - PI * 25. * 30., Some(2. * (1600. + 2. * 1200.) - 2. * PI * 25. + 2. * PI * 5. * 30.)),
        ("a cylinder with a bore", less(cylinder(20., 30.), cylinder(8., 60.), [0.; 3], [0.; 3]), PI * (400. - 64.) * 30., None),
        ("a cylinder drilled across", less(cylinder(10., 40.), cylinder(2., 40.), [0., -10., 0.], [0., 0., 90.]), PI * 4000. - drill, None),
        ("a cylinder drilled across at 45 degrees", less(cylinder(10., 40.), cylinder(2., 40.), [0., -10., 0.], [90., 45., 0.]), PI * 4000. - drill, None),
        ("a cylinder with a drill 2 deep at (7.07, 7.07)", less(cylinder(10., 40.), cylinder(2., 12.), [10. * s, 5., 10. * s], [90., 45., 0.]),
            PI * 4000. - (half_steinmetz(10., 2.) - PI * 4. * 4.), None),
        ("the review's Revolve", cone_hollow(), PI * (2000. - 8000. / 48.), None),
        ("a Revolve of a quarter turn", Solid::Revolve { profile: path([2., 0.], &[[10., 0.], [10., 20.], [2., 20.]]), plane: Plane::Xy, angle: 90. },
            PI / 4. * (100. - 4.) * 20., None),
    ];
    let mut worst = 0f64;
    for (what, solid, truth, area) in cases {
        let mesh = MeshEngine::mesh_only().build(&solid).unwrap_or_else(|e| panic!("{what}: {}", e.message));
        assert!(!mesh.exact);
        let volume = mesh.shown_volume(0.);
        let shown_area = mesh.shown_area(0.);
        eprintln!(
            "{what}: facets {:.4} off {:.2e}; shown {:.4} off {:.2e} of a bound {:.2e} ({}); area {}",
            mesh.volume, mesh.volume - truth, volume.value, volume.value - truth, volume.error, rounded_within(volume.value, volume.error),
            area.map_or("not known".into(), |a| format!("off {:.2e} of {:.2e}, facets off {:.2e}", shown_area.value - a, shown_area.error, mesh.area - a)),
        );
        assert!((volume.value - truth).abs() <= volume.error, "{what}: {volume:?} vs {truth}");
        // The bound is what the facets bear out, not a guess: about their own shortfall at most
        // (a tenth of it where the estimate agrees with how far they can stand off the surface;
        // elsewhere half the most they can stand off, which on a cone's point or a quarter turn's
        // ends is 1.29 times what they do).
        assert!(volume.error <= 1.5 * (mesh.volume - truth).abs(), "{what}: {volume:?}");
        if let Some(a) = area {
            assert!((shown_area.value - a).abs() <= shown_area.error, "{what}: area {shown_area:?} vs {a}");
        }
        worst = worst.max((volume.value - truth).abs() / volume.error);
    }
    eprintln!("the worst error as a share of its bound: {worst:.2}");
}

#[test]
fn two_balls_built_from_triangles_are_written_to_the_ten_not_the_hundred() {
    // Review K2: a ball mirrored and kept, built from triangles, read "about 8400" where the
    // facets with their shortfall added back hold 8,377.53 for 8 pi 1000 / 3 = 8,377.58.
    let ball = Solid::Placed { solid: Box::new(Solid::Sphere { radius: 10. }), position: [15., 0., 0.], rotation: [0.; 3] };
    let two = Solid::Mirror { solid: Box::new(ball), plane: Plane3::Yz, offset: 0., keep: true };
    let truth = 8. / 3. * PI * 1000.;
    let mesh = MeshEngine::mesh_only().build(&two).unwrap();
    let volume = mesh.shown_volume(0.);
    eprintln!("two balls: {:.3} +- {:.3}, written {}", volume.value, volume.error, volume.shown());
    assert!((volume.value - truth).abs() <= volume.error, "{volume:?} for {truth}");
    assert!(shown_step(volume.error) <= 10., "{volume:?}: written to {}", shown_step(volume.error));
    assert!((volume.shown() - truth).abs() <= 10., "{}", volume.shown());
}
