//! N-151: an end of an edge's name that names no face still made is silent, and is excused for a
//! piece only by the name's other end at a face where one of the edge's own faces stops. Review
//! AG's findings F1 (by two routes) and F2, built by the reviewer's steps through the document's
//! commands, each against the hand figures of its report; and the designer's first case on the
//! link, as the rule leaves it (decision N-154: `redraw1` is to win it back).
#[path = "support/temp_place.rs"]
mod temp_place;

use solid_engine::{Curve, MeshEngine, Outline, PickName, Plane};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::collections::HashSet;
use std::f64::consts::PI;

fn root(d: &Document) -> ItemId { d.roots().into_iter().find(|r| r.is_body()).unwrap().id }

/// Each failing row with its words, in tree order, and the part's volume.
fn built(d: &Document) -> (Vec<(String, String)>, f64) {
    let h = d.build_history(root(d), &mut MeshEngine::new(), &|| false).unwrap();
    let failing = d.tree_order().into_iter().filter_map(|id| h.rows.get(&id).and_then(|r| r.reason())
        .map(|why| (d.item(id).unwrap().name.clone(), why.to_owned()))).collect();
    (failing, h.rows[&root(d)].mesh.as_ref().map_or(f64::NAN, |m| m.volume))
}

fn edge_name_at(d: &Document, body: ItemId, p: [f64; 3]) -> PickName {
    let h = d.build_history(root(d), &mut MeshEngine::new(), &|| false).unwrap();
    let m = h.rows[&body].mesh.clone().unwrap();
    let e = m.edge_at(p).unwrap_or_else(|| panic!("no edge at {p:?}"));
    m.edge_name(e as usize).unwrap_or_else(|| panic!("no name at {p:?}"))
}

/// Half of the circular segment of radius `r` cut off at distance `d` from its centre.
fn half_segment(r: f64, d: f64) -> f64 { (r * r * (d / r).acos() - d * (r * r - d * d).sqrt()) / 2. }

/// The block 100 x 40 x 20 (Sketch 1's rectangle, Extrude 1) and a hole r 5 at (0, -20) through
/// its front (Sketch 2's circle, Extrude 2, Cut 1), which splits the top front edge in two.
fn block_with_hole(d: &mut Document) -> (ItemId, ItemId) {
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    d.sketch_add(s2, Outline::Circle { center: [0., -20.], radius: 5. }).unwrap();
    let e2 = d.extrude(s2, 20.).unwrap();
    (s1, d.combine(CombineMode::Cut, &[e1, e2]).unwrap())
}

const REFUSED: &str = "Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.";

/// F1, one edit: a notch at the left front (Sketch 3's rectangle, Cut 3) ends the left piece; a
/// Fillet on that piece; the notch's rectangle deleted and drawn again wider, from x -50 to -2,
/// past the hole's left side. The left piece is gone and the right piece ends at the hole too:
/// the Fillet is refused and nothing is rounded (it used to round the right piece, 74574.112).
#[test]
fn a_notch_redrawn_wider_past_the_hole_refuses_the_fillet_and_rounds_no_other_piece() {
    let mut d = Document::new();
    let (_, cut1) = block_with_hole(&mut d);
    let s3 = d.add_sketch(Plane::Xy);
    d.sketch_add(s3, Outline::Rect { center: [-45., -20.], size: [10., 10.] }).unwrap();
    let e3 = d.extrude(s3, 20.).unwrap();
    let cut3 = d.combine(CombineMode::Cut, &[cut1, e3]).unwrap();
    let at = [-20., -20., 20.];
    let name = edge_name_at(&d, cut3, at);
    let fillet = d.fillet(cut3, 2., vec![at]).unwrap();
    d.set_pick_names(fillet, vec![Some(name)]);
    let (failing, made) = built(&d);
    assert!(failing.is_empty(), "{failing:?}");
    // As made: the notch 10 x 5 inside the block; the fillet of 2 mm takes (4 - pi) mm2 along
    // the left piece, from the notch's wall (x -40) to the hole (about x -5).
    let stock = 80000. - 25. * PI / 2. * 20. - 10. * 5. * 20.;
    assert!((stock - made - 35. * (4. - PI)).abs() < 0.1, "{made}: removed {}", stock - made);
    let g = d.sketch_geometry(s3).unwrap();
    for (c, _) in g.curves.clone() { d.sketch_remove_curve(s3, c).unwrap(); }
    d.sketch_add(s3, Outline::Rect { center: [-26., -20.], size: [48., 10.] }).unwrap();
    let (failing, volume) = built(&d);
    assert_eq!(failing, [("Fillet 1".to_owned(), REFUSED.to_owned())]);
    // By hand: the block, less the half hole, less the notch's 48 x 5 inside the block, plus
    // what the two took twice (the half hole's part left of x = -2), each 20 mm deep.
    let by_hand = 80000. - 25. * PI / 2. * 20. - 48. * 5. * 20. + half_segment(5., 2.) * 20.;
    assert!((volume - by_hand).abs() < 1e-3, "{volume} against {by_hand} (74612.770)");
}

/// F1, two edits: the block's left end line deleted and drawn again in place (the Fillet on the
/// left piece says "has split" then, as before), then the back right box Cut 2 widened over the
/// left piece and the left end. The Fillet is refused, and the right piece is not rounded.
#[test]
fn a_redrawn_end_then_the_left_piece_cut_away_refuses_the_fillet_and_rounds_no_other_piece() {
    let mut d = Document::new();
    let (s1, cut1) = block_with_hole(&mut d);
    let boxc = d.add(ShapeKind::Box);
    d.set_shape(boxc, Shape::Box { width: 10., height: 10., depth: 10. });
    d.set_position(boxc, [40., 15., 20.]);
    let cut2 = d.combine(CombineMode::Cut, &[cut1, boxc]).unwrap();
    let at = [-30., -20., 20.];
    let name = edge_name_at(&d, cut2, at);
    let fillet = d.fillet(cut2, 2., vec![at]).unwrap();
    d.set_pick_names(fillet, vec![Some(name)]);
    assert!(built(&d).0.is_empty());
    let g = d.sketch_geometry(s1).unwrap();
    let pt = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
    let left = g.curves.iter().find(|(_, c)| matches!(c, Curve::Line { a, b } if pt(*a)[0] < -49. && pt(*b)[0] < -49.)).unwrap();
    let Curve::Line { a, b } = left.1 else { unreachable!() };
    d.sketch_remove_curve(s1, left.0).unwrap();
    d.sketch_add_path(s1, pt(a), &[solid_engine::Segment::Line { to: pt(b) }],
        &[solid_model::DrawRelation::Shared(0, a), solid_model::DrawRelation::Shared(1, b)]).unwrap();
    let (failing, _) = built(&d);
    assert_eq!(failing.len(), 1, "{failing:?}");
    assert_eq!(failing[0].0, "Fillet 1");
    d.set_shape(boxc, Shape::Box { width: 57., height: 60., depth: 30. });
    d.set_position(boxc, [-31.5, 0., 15.]);
    let (failing, volume) = built(&d);
    assert_eq!(failing, [("Fillet 1".to_owned(), REFUSED.to_owned())]);
    // By hand: the block right of x = -3 (53 x 40 x 20), less the half hole right of x = -3.
    let by_hand = 53. * 40. * 20. - (25. * PI / 2. - half_segment(5., 3.)) * 20.;
    assert!((volume - by_hand).abs() < 1e-3, "{volume} against {by_hand} (41726.426)");
}

/// F2: two holes split the top front edge in three; a Chamfer of 1 mm on the middle piece; the
/// left hole's Cut deleted. The bar names the Chamfer (the end the left hole made goes, and the
/// other end, the right hole's wall, does not excuse it); with "only" it is refused in the words
/// the rule now gives, and nothing is chamfered.
#[test]
fn the_first_of_two_holes_deleted_names_the_chamfer_on_the_middle_piece() {
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    d.sketch_add(s2, Outline::Circle { center: [-20., -20.], radius: 5. }).unwrap();
    let e2 = d.extrude(s2, 20.).unwrap();
    let cut1 = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    let s3 = d.add_sketch(Plane::Xy);
    d.sketch_add(s3, Outline::Circle { center: [20., -20.], radius: 5. }).unwrap();
    let e3 = d.extrude(s3, 20.).unwrap();
    let cut2 = d.combine(CombineMode::Cut, &[cut1, e3]).unwrap();
    let at = [0., -20., 20.];
    let name = edge_name_at(&d, cut2, at);
    let chamfer = d.chamfer(cut2, 1., vec![at]).unwrap();
    d.set_pick_names(chamfer, vec![Some(name)]);
    let (failing, made) = built(&d);
    assert!(failing.is_empty(), "{failing:?}");
    // As made: two half holes, and the 1 mm chamfer along the 30 mm between them (0.5 x 30).
    let stock = 80000. - 2. * 25. * PI / 2. * 20.;
    assert!((stock - made - 15.).abs() < 0.05, "{made}");
    let plan = d.plan_deletion(&[cut1], &HashSet::new(), false).unwrap();
    assert_eq!(plan.built_on, [chamfer], "{}", plan.question());
    assert!(plan.question().contains("Chamfer 1"), "{}", plan.question());
    let mut only = Document::from_json(&d.to_json()).unwrap();
    only.delete_rows(&[cut1], &HashSet::new()).unwrap();
    let (failing, volume) = built(&only);
    assert_eq!(failing, [("Chamfer 1".to_owned(),
        "Chamfer 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.".to_owned())]);
    let by_hand = 80000. - 25. * PI / 2. * 20.;
    assert!((volume - by_hand).abs() < 1e-3, "{volume} against {by_hand} (79214.602)");
}

/// An L section 60 x 50 (a base 10 thick, an upright 8 thick; Sketch 1's path, Extrude 1, 100
/// long in z) and two gussets 20 x 20 x 6 in its inside corner (boxes, joined), the corner's
/// middle piece between them, from z 36 to 64, rounded 2 mm (N-158, one step to the side).
fn bracket_with_two_gussets(d: &mut Document) -> (ItemId, ItemId, ItemId) {
    let s1 = d.add_sketch(Plane::Xy);
    let path = solid_engine::Outline::Path { start: [0., 0.], segments: [[60., 0.], [60., 10.], [8., 10.], [8., 50.], [0., 50.]]
        .into_iter().map(|to| solid_engine::Segment::Line { to }).collect() };
    d.sketch_add(s1, path).unwrap();
    let e1 = d.extrude(s1, 100.).unwrap();
    let gusset = |d: &mut Document, z: f64| {
        let g = d.add(ShapeKind::Box);
        d.set_shape(g, Shape::Box { width: 20., height: 20., depth: 6. });
        d.set_position(g, [18., 20., z]);
        g
    };
    let (a, b) = (gusset(d, 33.), gusset(d, 67.));
    let u1 = d.combine(CombineMode::Union, &[e1, a]).unwrap();
    let u2 = d.combine(CombineMode::Union, &[u1, b]).unwrap();
    let at = [8., 10., 50.];
    let name = edge_name_at(d, u2, at);
    let fillet = d.fillet(u2, 2., vec![at]).unwrap();
    d.set_pick_names(fillet, vec![Some(name)]);
    (a, b, fillet)
}

fn corner_round(length: f64) -> f64 { 4. * (1. - PI / 4.) * length }

/// N-158 one step to the side (b): one gusset moved off the corner, the other left on it. Two
/// pieces of the corner stand, one each side of the gusset left, and neither ends where the
/// picked piece did at the gusset that moved: the Fillet is refused, "has changed its ends",
/// and nothing is rounded. Both moved off: the corner is one edge from cap to cap, the whole
/// edge of one feature, and the Fillet rounds all 100 mm of it (by hand).
#[test]
fn one_gusset_moved_off_the_corner_refuses_the_fillet_and_both_moved_round_the_whole_corner() {
    let mut d = Document::new();
    let (a, b, _) = bracket_with_two_gussets(&mut d);
    let stock = 920. * 100. + 2. * 20. * 20. * 6.;
    let (failing, made) = built(&d);
    assert!(failing.is_empty(), "{failing:?}");
    assert!((made - (stock + corner_round(28.))).abs() < 1e-3, "{made}");
    d.set_position(a, [22., 20., 33.]);
    let (failing, one) = built(&d);
    eprintln!("one gusset moved off: {failing:?}");
    assert_eq!(failing.len(), 1, "{failing:?}");
    assert_eq!(failing[0].0, "Fillet 1");
    assert!(failing[0].1.ends_with("has changed its ends. The saved pick needs a replacement."), "{failing:?}");
    assert!((one - stock).abs() < 1e-3, "{one}: nothing rounded");
    d.set_position(b, [22., 20., 67.]);
    let (failing, both) = built(&d);
    assert!(failing.is_empty(), "{failing:?}");
    assert!((both - (stock + corner_round(100.))).abs() < 1e-3, "{both}");
}
