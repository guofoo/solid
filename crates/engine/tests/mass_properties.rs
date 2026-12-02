use solid_engine::*;
use std::{f64::consts::PI, sync::Arc};

fn build(solid: Solid) -> Arc<Mesh> {
    MeshEngine::new().build(&solid).unwrap()
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} expected {expected} within {tolerance}");
}

fn centre_is(mesh: &Mesh, expected: P3, tolerance: f64) {
    for (actual, expected) in mesh.centre.into_iter().zip(expected) {
        near(actual, expected, tolerance);
    }
}

#[test]
fn a_box_far_from_the_origin_has_its_exact_area_and_centre() {
    let [a, b, c] = [40., 20., 30.];
    let middle = [1_000_000.03125, 2_000_000.0625, -3_000_000.125];
    let mesh = build(Solid::Placed {
        solid: Box::new(Solid::Box { size: [a, b, c] }),
        position: middle,
        rotation: [10., 20., 30.],
    });
    near(mesh.area, 2. * (a * b + b * c + c * a), 1e-6);
    centre_is(&mesh, middle, 1e-8);
}

#[test]
fn a_cylinder_has_the_area_of_its_facets_and_its_centre_at_half_height() {
    let (radius, height) = (15., 40.);
    let mesh = MeshEngine::mesh_only().build(&Solid::Placed {
        solid: Box::new(Solid::Cylinder { radius, top_radius: radius, height }),
        position: [2., height / 2., -4.],
        rotation: [0.; 3],
    }).unwrap();
    let smooth_area = 2. * PI * radius * (radius + height);
    // The 72 inscribed facets shorten the circumference by 0.032% and reduce each cap by 0.127%.
    near(mesh.area, smooth_area, 0.0013 * smooth_area);
    let half_angle = PI / 72.;
    let faceted_area = 72. * (2. * radius * half_angle.sin() * height + radius * radius * (2. * half_angle).sin());
    near(mesh.area, faceted_area, 1e-8);
    centre_is(&mesh, [2., height / 2., -4.], 1e-8);
}

#[test]
fn an_l_shaped_extrusion_has_the_weighted_centre_of_its_two_rectangles() {
    let mesh = build(Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: [[80., 0.], [80., 20.], [20., 20.], [20., 40.], [0., 40.]]
                    .map(|to| Segment::Line { to })
                    .to_vec(),
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    });
    let (base, leg) = (80. * 20., 20. * 20.);
    centre_is(&mesh, [(base * 40. + leg * 10.) / (base + leg), (base * 10. + leg * 30.) / (base + leg), 5.], 1e-8);
}

#[test]
fn a_blind_hole_moves_the_centre_away_by_the_removed_volumes_moment() {
    let depth = 8.;
    let mesh = build(Solid::Hole {
        shape: Default::default(),
        solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
        diameter: 6.,
        depth: Some(depth),
        at: FacePick { point: [10., 10., 4.], normal: [0., 1., 0.] },
    });
    let removed = PI * 3. * 3. * depth;
    let fraction = removed / (40. * 20. * 30. - removed);
    // The actual hole is faceted, so its removed moment is slightly smaller than the circular one.
    centre_is(&mesh, [10., 10. - depth / 2., 4.].map(|c| -c * fraction), 0.001);
}

#[test]
fn a_box_shelled_open_at_the_top_has_its_centre_below_the_middle() {
    let mesh = build(Solid::Shell {
        solid: Box::new(Solid::Box { size: [60., 40., 20.] }),
        thickness: 2.,
        open: vec![FacePick { point: [0., 20., 0.], normal: [0., 1., 0.] }],
    });
    // The cavity runs from y = -18 to y = 20, so its centre is 1 mm above the original centre.
    let cavity = 56. * 38. * 16.;
    centre_is(&mesh, [0., -cavity / (60. * 40. * 20. - cavity), 0.], 1e-8);
}

#[test]
fn a_mirrored_pair_has_its_centre_on_the_offset_mirror_plane() {
    let mesh = build(Solid::Mirror {
        solid: Box::new(Solid::Placed {
            solid: Box::new(Solid::Box { size: [4., 6., 8.] }),
            position: [12., 15., 18.],
            rotation: [0.; 3],
        }),
        plane: Plane3::Yz,
        offset: 3.,
        keep: true,
    });
    centre_is(&mesh, [3., 15., 18.], 1e-8);
}
