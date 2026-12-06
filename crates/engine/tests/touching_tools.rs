//! Outlines of one sketch that touch, used as the tool of a cut or a join: the part built from
//! triangles holds the volume it should. Makepad's mesh boolean took two touching holes as one
//! tool and dropped the plate's top and bottom ("about 8,972 mm3" for 13,457.5).
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

const PLATE: f64 = 60. * 6. * 40.;

fn plate() -> Solid {
    Solid::Box { size: [60., 6., 40.] }
}
fn circle(x: f64, y: f64) -> Outline {
    Outline::Circle { center: [x, y], radius: 5. }
}
fn square(x: f64, y: f64) -> Outline {
    Outline::Rect { center: [x, y], size: [10., 10.] }
}
/// On the plate's middle plane, through it: the sketch's (u, v) is the plate's (x, -z).
fn through(outlines: Vec<Outline>) -> Solid {
    Solid::Extrude { profile: Profile { outlines }, plane: Plane::Xz, height: 10., both: true }
}
fn combine(mode: BoolMode, tool: Solid) -> Solid {
    Solid::Boolean { mode, a: Box::new(plate()), tools: vec![tool] }
}
fn build(solid: &Solid) -> Result<std::sync::Arc<Mesh>, BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(60))
}
/// Right to what 72 facets a turn explain: a round body of them holds 0.13% less than its circles.
fn holds(solid: &Solid, expected: f64) {
    let body = build(solid).unwrap();
    let error = (body.volume - expected).abs() / expected;
    assert!(error < 2e-3, "{} mm3 where it is {expected} (exact: {})", body.volume, body.exact);
    let mesh_only = MeshEngine::mesh_only().build(solid).unwrap();
    assert!((mesh_only.volume - expected).abs() / expected < 2e-3, "the triangles hold {} mm3 where it is {expected}", mesh_only.volume);
}

#[test]
fn two_touching_holes_cut_the_volume_of_two_holes() {
    holds(&combine(BoolMode::Difference, through(vec![circle(-5., 0.), circle(5., 0.)])), PLATE - 2. * PI * 25. * 6.);
}

#[test]
fn three_touching_holes_in_a_row_and_a_row_spaced_at_its_diameter() {
    holds(&combine(BoolMode::Difference, through(vec![circle(-10., 0.), circle(0., 0.), circle(10., 0.)])), PLATE - 3. * PI * 25. * 6.);
    let row = (0..5).map(|i| circle(-20. + 10. * i as f64, 7.)).collect();
    holds(&combine(BoolMode::Difference, through(row)), PLATE - 5. * PI * 25. * 6.);
    // Two rows that touch both ways round.
    let grid = [-5., 5.].into_iter().flat_map(|x| [-5., 5.].map(|y| circle(x, y))).collect();
    holds(&combine(BoolMode::Difference, through(grid)), PLATE - 4. * PI * 25. * 6.);
}

#[test]
fn two_holes_touching_at_the_edge_of_the_plate_each_take_a_half() {
    holds(&combine(BoolMode::Difference, through(vec![circle(30., 5.), circle(30., -5.)])), PLATE - PI * 25. * 6.);
}

#[test]
fn a_hole_touching_a_slot_cuts_both() {
    let slot = Outline::Path {
        start: [-15., -5.],
        segments: vec![
            Segment::Line { to: [-5., -5.] },
            Segment::Arc { through: [0., 0.], to: [-5., 5.] },
            Segment::Line { to: [-15., 5.] },
            Segment::Arc { through: [-20., 0.], to: [-15., -5.] },
        ],
    };
    holds(&combine(BoolMode::Difference, through(vec![slot, circle(5., 0.)])), PLATE - (100. + 2. * PI * 25.) * 6.);
}

#[test]
fn two_squares_that_share_a_corner_cut_both_and_two_that_share_a_side_are_refused() {
    holds(&combine(BoolMode::Difference, through(vec![square(-5., -5.), square(5., 5.)])), PLATE - 200. * 6.);
    let error = build(&combine(BoolMode::Difference, through(vec![square(-5., 0.), square(5., 0.)]))).unwrap_err();
    assert!(error.message.contains("two outlines share a side"), "{error}");
}

#[test]
fn a_boss_of_two_touching_circles_adds_both() {
    // From the middle plane up 10: 7 above the plate's top.
    let boss = Solid::Extrude { profile: Profile { outlines: vec![circle(-5., 0.), circle(5., 0.)] }, plane: Plane::Xz, height: 10., both: false };
    holds(&combine(BoolMode::Union, boss), PLATE + 2. * PI * 25. * 7.);
}

#[test]
fn a_tool_trimmed_to_a_face_still_goes_in_by_pieces() {
    // Up to Face: the tool is trimmed by a slab before it cuts; the slab keeps the plate's upper half.
    let slab = Solid::Placed { solid: Box::new(Solid::Box { size: [100., 3., 100.] }), position: [0., 1.5, 0.], rotation: [0.; 3] };
    let tool = Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(through(vec![circle(-5., 0.), circle(5., 0.)])), tools: vec![slab] };
    holds(&combine(BoolMode::Difference, tool), PLATE - 2. * PI * 25. * 3.);
}

#[test]
fn holes_of_one_feature_spaced_at_their_diameter_take_two_holes() {
    let at = |x: f64| FacePick { point: [x, 3., 0.], normal: [0., 1., 0.] };
    let drilled = Solid::Holes { layout: Default::default(), solid: Box::new(plate()), shape: HoleShape::Straight, diameter: 10., depth: None, seed: Some(at(-5.)), ends: vec![], picks: vec![at(-5.), at(5.)] };
    holds(&drilled, PLATE - 2. * PI * 25. * 6.);
}

#[test]
fn a_pattern_of_touching_cylinders_joins_them() {
    let rod = Solid::Cylinder { radius: 5., top_radius: 5., height: 6. };
    let row = Solid::Pattern { solid: Box::new(rod), step: PatternStep::Linear([10., 0., 0.]), count: 3 };
    holds(&row, 3. * PI * 25. * 6.);
}

/// The loose-piece notice counts a tool split for the mesh boolean as one copy: a boss of two
/// touching circles on the plate is attached, the same boss standing clear of it is loose.
#[test]
fn a_split_boss_is_one_copy_for_the_loose_piece_notice() {
    let boss = || Solid::Extrude { profile: Profile { outlines: vec![circle(-5., 0.), circle(5., 0.)] }, plane: Plane::Xz, height: 10., both: false };
    let clear = Solid::Placed { solid: Box::new(boss()), position: [0., 20., 0.], rotation: [0.; 3] };
    for (tool, loose, volume) in [(boss(), false, PLATE + 2. * PI * 25. * 7.), (clear, true, PLATE + 2. * PI * 25. * 10.)] {
        let solid = combine(BoolMode::Union, tool);
        holds(&solid, volume);
        for body in [build(&solid).unwrap(), MeshEngine::mesh_only().build(&solid).unwrap()] {
            assert_eq!(body.combination.as_ref().unwrap().separate_pieces, loose, "exact={}", body.exact);
        }
    }
}
