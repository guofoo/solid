
/// Law (8) alone: six free cylinders 1e-8 apart, a later Cut by a circle
/// of 5.2 under the picked one only (its prism does not hold the seed's
/// box, so it cannot hold an end for a crossing copy). Apart in the
/// outlines' plane, no copy crosses and the side's lower end is the
/// Cut's: from_end 3 above z = 2. An allowance that grew with the
/// sweep's height (1.1e-8 here) made the copies cross and refused it.
#[test]
fn cylinders_a_hundred_millionth_apart_keep_a_radial_hole_above_a_later_cut() {
    let gap = 1e-8;
    let mut d = Document::new();
    let s = circle_sketch(&mut d, [10. + gap, 0.]);
    let seed = d.extrude(s, 10.).unwrap();
    let body = repeat(&mut d, seed, circular(6, 360.), false);
    let cs = d.add_sketch_placed(Plane::Xy, [10. + gap, 0., -1.], [0.; 3]).unwrap();
    d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5.2 }).unwrap();
    let cut = d.extrude_on_body(CombineMode::Cut, body, cs, 3.).unwrap().0;
    let hole = radial(&mut d, cut, [10. + gap, 0.], 6., 3.);
    super::extents::check(&mut d, cut, hole, RADIAL, [10. + gap + OUT, 0., 5.]);
}
