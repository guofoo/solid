//! A Hole row's copies, and whether each has something to remove (by-hand 8, finding 6; the
//! rulings after review L). The table is the product of the lists below: the place a copy
//! lands, by the repeaters that can put it there, by the three depth rules. Each cell is built
//! exact; it asserts the built volume against a hand figure and how many copies the row says
//! cut (the kinds of those left out), or, where none of the repeater's copies cuts, that the row
//! fails in its words and passes on its seed's body, of a hand-figure volume.
//!
//! The hub: a cylinder of radius R = 22.5 and height 40 with a bore of radius b = 10 (through,
//! or 20 long for the case with no gap). The seed: a radial Hole of diameter 4.2 (r = 2.1) at
//! angle 0, 5 mm below the middle. What is at 180 degrees, where the Mirror's and the pattern's
//! second copy land, is a radial Hole there beforehand: a larger hole (diameter 6 through the
//! wall), a shallow pocket (diameter 6, 2 deep) or a smaller hole (diameter 2 through the wall).
//! Hand figures, with S(R, r) the integral of sqrt(R^2 - x^2) over a disc of radius r (closed
//! form by complete elliptic integrals); a drill's floor is flat, across its axis:
//! - a wall from the outside into the bore: W(r) = S(R, r) - S(b, r);
//! - Blind 8 from the outside (floor at 14.5): B(r) = S(R, r) - 14.5 pi r^2;
//! - the pocket: P = S(R, 3) - 20.5 pi 9; under its floor, the copy's Blind 8 removes
//!   6 pi r^2, its Up to Next 20.5 pi r^2 - S(b, r);
//! - across the solid core: C = 2 S(R, r).
//! The volumes agree within 0.001 mm3, the bound of a hub drilled across (v0.33.14).
use solid_engine::{CylinderHolePick, LeftOutKind, Mesh, MeshEngine, MeshHit, MeshPart, Plane3, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

#[path = "hole_copies/review_r.rs"]
mod review_r;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const R: f64 = 22.5;
const BORE: f64 = 10.;
const D: f64 = 4.2;
const BLIND: f64 = 8.;

fn build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

fn cylinder(doc: &mut Document, radius: f64, height: f64) -> ItemId {
    let id = doc.add(ShapeKind::Cylinder);
    doc.set_shape(id, Shape::Cylinder { radius, height });
    doc.set_position(id, [0.; 3]);
    id
}

#[track_caller]
fn pick(mesh: &Mesh, point: P3, outward: P3) -> CylinderHolePick {
    let face = mesh.face_at(point, outward).expect("the displayed cylinder at the drill");
    mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal: outward }).unwrap().unwrap()
}

fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut c = k;
    let mut sum = c * c / 2.;
    let mut power = 1.;
    for _ in 0..40 {
        let next = ((a + b) / 2., (a * b).sqrt());
        c = (a - b) / 2.;
        power *= 2.;
        sum += power * c * c / 2.;
        (a, b) = next;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

fn s(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

fn wall(r: f64) -> f64 { s(R, r) - s(BORE, r) }
fn blind(r: f64) -> f64 { s(R, r) - (R - BLIND) * PI * r * r }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Depth { Blind, ThroughAll, Next }
const DEPTHS: [Depth; 3] = [Depth::Blind, Depth::ThroughAll, Depth::Next];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Repeater { Circular4, Mirror, MirrorOnSeed, AlongAxis(f64, u32) }

/// Where a copy lands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place { Solid, LargerHole, Pocket, SmallerHole, OffPart, NoGap, OnSeed }

/// The class: each place under each repeater that can put a copy there, with all of the
/// repeater's copies missing (the Mirror's one copy, the pattern of 2), some (the pattern of 4
/// or of 3) or none. A pattern along the axis goes towards +y from the seed at y = -5.
const CASES: [(Place, Repeater); 13] = [
    (Place::Solid, Repeater::Circular4),
    (Place::Solid, Repeater::Mirror),
    (Place::Solid, Repeater::AlongAxis(10., 2)),
    (Place::LargerHole, Repeater::Circular4),
    (Place::LargerHole, Repeater::Mirror),
    (Place::Pocket, Repeater::Circular4),
    (Place::Pocket, Repeater::Mirror),
    (Place::SmallerHole, Repeater::Circular4),
    (Place::SmallerHole, Repeater::Mirror),
    (Place::OffPart, Repeater::AlongAxis(30., 2)),
    (Place::OffPart, Repeater::AlongAxis(15., 3)),
    (Place::NoGap, Repeater::AlongAxis(20., 2)),
    (Place::OnSeed, Repeater::MirrorOnSeed),
];

/// The radial Hole at 180 degrees before the seed: (diameter, Blind depth).
fn existing(place: Place) -> Option<(f64, f64)> {
    match place { Place::LargerHole => Some((6., 15.)), Place::Pocket => Some((6., 2.)), Place::SmallerHole => Some((2., 15.)), _ => None }
}

#[derive(Debug, PartialEq)]
enum Want {
    /// The row's volume and the kinds of the copies it left out (the rest cut).
    Built(f64, Vec<LeftOutKind>),
    /// None of the repeater's copies cuts: it fails, and passes on its seed's body, of this
    /// volume. Its words are asserted beside it, whole.
    Fails(&'static str, f64),
}

/// The words of each entry left out, in order, as the panel follows "The copy ... " with them
/// (or the failure's words, whole): the sentence for each kind of place a copy can land.
const NOTHING: &str = " (under 0.0005 mm3, measured with the drill that cuts)";
const OFF: &str = "lands off the part and removes nothing: check the pattern's spacing, count or plane";
fn its_copy(words: &str) -> String { format!("makes nothing: its copy, Hole copy 2, {words}") }
fn lands_on(name: &str) -> String { format!("lands where {name} has already cut, and removes nothing more") }

fn expected(place: Place, repeater: Repeater, depth: Depth) -> Want {
    use {Depth::*, Place::*, Repeater::*};
    let r = D / 2.;
    let w = |r: f64| s(R, r) - s(BORE, r);
    let one = match depth { Blind => blind(r), ThroughAll => 2. * w(r), Next => w(r) };
    let stock = PI * R * R * 40. - PI * BORE * BORE * if place == NoGap { 20. } else { 40. };
    let pocket_part = s(R, r) - 20.5 * PI * r * r;
    // What is at 180 removed, and how much of the copy's own wall there it already took.
    let (before, taken) = match place {
        LargerHole => (w(3.), w(r)),
        Pocket => (s(R, 3.) - 20.5 * PI * 9., pocket_part),
        SmallerHole => (w(1.), w(1.)),
        _ => (0., 0.),
    };
    // The copy at 180, against what is there: what it removes by each depth rule.
    let at_180 = match (place, depth) {
        (LargerHole, Blind) => 0.,
        (Pocket, Blind) => 6. * PI * r * r,
        (Pocket, Next) => 20.5 * PI * r * r - s(BORE, r),
        (SmallerHole, Blind) => blind(r) - (s(R, 1.) - 14.5 * PI),
        (SmallerHole, Next) => w(r) - w(1.),
        _ => one,
    };
    let seed = stock - before - one;
    let built = |removed: f64, left: Vec<LeftOutKind>| Want::Built(stock - before - removed, left);
    match (place, repeater, depth) {
        // Through All: the seed's line goes through both walls, the copy at 180 lies on it.
        // Through All: the seed's line goes through both walls, the copy at 180 lies on it and
        // drills it again, as the copy at 270 drills the line of the copy at 90: two of four
        // cut, and a Mirror's one copy makes nothing (review K of hole3, finding 2).
        (Solid | LargerHole | Pocket | SmallerHole, Circular4, ThroughAll) => built(4. * w(r) - taken, vec![LeftOutKind::Coincides; 2]),
        // (The seed's body: its line through the hole at 180 takes what that hole took.)
        (Solid | LargerHole | Pocket | SmallerHole, Mirror, ThroughAll) => Want::Fails("lands where", seed + taken),
        (LargerHole, Circular4, Blind) => built(3. * one, vec![LeftOutKind::InVoid]),
        (LargerHole, Circular4, Next) => built(3. * one, vec![LeftOutKind::InVoid]),
        (LargerHole, Mirror, _) => Want::Fails("lands in Hole 1", seed),
        // Up to Next over a smaller hole: the drill's profile meets the bore again before it
        // clears the wall, so where it stops cannot be told; left out and said (a known limit).
        (SmallerHole, Circular4, Next) => built(3. * one, vec![LeftOutKind::PartlyInVoid]),
        (SmallerHole, Mirror, Next) => Want::Fails("would cut, but is left out", seed),
        (Solid | Pocket | SmallerHole, Circular4, _) => built(3. * one + at_180, vec![]),
        (Solid | Pocket | SmallerHole, Mirror, _) => built(one + at_180, vec![]),
        (Solid, AlongAxis(..), _) => built(2. * one, vec![]),
        (OffPart, AlongAxis(_, 2), _) => Want::Fails("lands off the part", seed),
        (OffPart, AlongAxis(_, 3), _) => built(2. * one, vec![LeftOutKind::OffPart]),
        (NoGap, _, Blind) => built(2. * one, vec![]),
        (NoGap, _, ThroughAll) => built(one + 2. * s(R, r), vec![]),
        (NoGap, _, Next) => Want::Fails("finds no void to stop in", seed),
        // A copy on its seed drills the seed's hole again: it removes nothing more, and the
        // Mirror has made nothing (review K of hole3, finding 2).
        (OnSeed, _, _) => Want::Fails("lands where", seed),
        other => unreachable!("{other:?}"),
    }
}

/// The words for each cell of the hub's table (the seed is Hole 1, or Hole 2 after the hole
/// that was there first).
fn expected_words(place: Place, repeater: Repeater, depth: Depth) -> Vec<String> {
    use {Depth::*, Place::*, Repeater::*};
    let seed = if existing(place).is_some() { "Hole 2" } else { "Hole 1" };
    let in_hole_1 = format!("lands in Hole 1, an opening already there, and removes nothing{NOTHING}");
    let unresolved = "would cut, but is left out: Up to Next meets the curved face (the wall of Cylinder 2) again before the whole profile clears the curved face (the wall of Cylinder 1). Choose Blind or Up to Face";
    match (place, repeater, depth) {
        // Through All: the copy at 180 drills the seed's line again, and the one at 270 the
        // line of the copy at 90.
        // Drilled the other way along the same line, so measured (not the same cut).
        (Solid | LargerHole | Pocket | SmallerHole, Circular4, ThroughAll) =>
            vec![format!("{}{NOTHING}", lands_on(seed)), format!("{}{NOTHING}", lands_on("Hole copy 2"))],
        (Solid | LargerHole | Pocket | SmallerHole, Mirror, ThroughAll) => vec![its_copy(&format!("{}{NOTHING}", lands_on(seed)))],
        // The designer's case (by-hand 8, finding 6): Hole 1's twin is in Hole 1.
        (LargerHole, Circular4, Blind | Next) => vec![in_hole_1],
        (LargerHole, Mirror, _) => vec![its_copy(&in_hole_1)],
        (SmallerHole, Circular4, Next) => vec![unresolved.into()],
        (SmallerHole, Mirror, Next) => vec![its_copy(unresolved)],
        (OffPart, AlongAxis(_, 2), _) => vec![its_copy(OFF)],
        (OffPart, AlongAxis(_, 3), _) => vec![OFF.into()],
        (NoGap, _, Next) => vec![its_copy("drills into material and finds no void to stop in: Up to Next would go through the part")],
        (OnSeed, _, _) => vec![its_copy(&format!("lands where {seed} has already cut, and can remove less than 0.0005 mm3, by the bound on its cutter"))],
        _ => vec![],
    }
}

/// What was built: the row's volume and what it left out, or its failure's words and the
/// volume of the body its history passes on (its seed's).
fn case(place: Place, repeater: Repeater, depth: Depth) -> (Want, Vec<String>) {
    let mut doc = Document::new();
    let outside = cylinder(&mut doc, R, 40.);
    let bore = cylinder(&mut doc, BORE, if place == Place::NoGap { 20. } else { 120. });
    let hub = doc.combine(CombineMode::Cut, &[outside, bore]).unwrap();
    let mut engine = MeshEngine::new();
    let mut stock = hub;
    if let Some((d, deep)) = existing(place) {
        let mesh = build(&mut engine, &doc, stock);
        stock = doc.hole_on_cylinder(stock, pick(&mesh, [-R, -5., 0.], [-1., 0., 0.]), d).unwrap();
        assert!(doc.set_hole(stock, d, Some(deep)));
    }
    let mesh = build(&mut engine, &doc, stock);
    let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
    let axis = clicked.face.clone();
    let seed = doc.hole_on_cylinder(stock, clicked, D).unwrap();
    match depth {
        Depth::Blind => assert!(doc.set_hole(seed, D, Some(BLIND))),
        Depth::ThroughAll => {}
        Depth::Next => assert!(doc.set_hole_to_next(seed, true)),
    }
    let row = match repeater {
        Repeater::Circular4 => doc.pattern_about_pick(seed, 360., 4, axis),
        Repeater::Mirror => doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false),
        Repeater::MirrorOnSeed => doc.mirror_with_mode(seed, Plane3::Xy, 0., true, false),
        Repeater::AlongAxis(spacing, count) => doc.pattern_along_cylinder(seed, spacing, count, axis),
    }.unwrap();
    let total = match repeater {
        Repeater::Circular4 => 4, Repeater::AlongAxis(_, count) => count, _ => 2,
    };
    let wanted = match expected(place, repeater, depth) {
        Want::Built(_, left) => total - left.len() as u32, Want::Fails(..) => 1,
    };
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            assert_eq!(count(&built, row), (wanted, total), "{place:?} {repeater:?} {depth:?}");
            let words = left.iter().map(|c| c.reason.clone()).collect();
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), words)
        }
        Err(error) => {
            let report = error.hole_failure.as_ref().expect("failed radial row has a hole count").0;
            assert_eq!((report.cut, report.of), (wanted, total), "{place:?} {repeater:?} {depth:?}");
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), vec![reason])
        }
    }
}

fn every_place_a_repeated_hole_lands_under_every_repeater_and_depth_rule(table: &mut Table) {
    for &(place, repeater) in &CASES {
        for depth in DEPTHS {
            table.cell(format!("{place:?} {repeater:?} {depth:?}"), || {
                let (got, words) = case(place, repeater, depth);
                let want = expected(place, repeater, depth);
                let said = expected_words(place, repeater, depth);
                let line = format!(
                    "{place:?} {repeater:?} {depth:?}: {got:?} (hand {want:?}): {words:?} (said {said:?})"
                );

                // Within 0.001 mm3: the kernel fits the edges where the drills cross the hub
                // (v0.33.14). The words, whole, for every cell.
                let right = words == said
                    && match (&got, &want) {
                        (Want::Built(v, left), Want::Built(hand, hand_left)) => {
                            (v - hand).abs() <= 1e-3 && left == hand_left
                        }
                        (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                        _ => false,
                    };
                assert!(right, "{line}");
            });
        }
    }
}

/// The designer's case, through a rebuild: when the existing hole moves away, the copy that
/// landed in it cuts again; when it comes back, the copy is left out again.
#[test]
fn a_copy_left_out_cuts_again_when_the_part_changes_under_it() {
    let mut doc = Document::new();
    let outside = cylinder(&mut doc, R, 40.);
    let bore = cylinder(&mut doc, BORE, 120.);
    let hub = doc.combine(CombineMode::Cut, &[outside, bore]).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = build(&mut engine, &doc, hub);
    let first = doc.hole_on_cylinder(hub, pick(&mesh, [-R, -5., 0.], [-1., 0., 0.]), D).unwrap();
    assert!(doc.set_hole_to_next(first, true));
    let mesh = build(&mut engine, &doc, first);
    let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
    let axis = clicked.face.clone();
    let seed = doc.hole_on_cylinder(first, clicked, D).unwrap();
    assert!(doc.set_hole_to_next(seed, true));
    let row = doc.pattern_about_pick(seed, 360., 4, axis).unwrap();
    let stock = PI * (R * R - BORE * BORE) * 40.;
    let w = wall(D / 2.);
    let built = build(&mut engine, &doc, row);
    assert!((built.volume - (stock - 4. * w)).abs() < 1e-3, "{}", built.volume);
    assert_eq!(built.left_out.iter().filter(|c| c.owner == row).count(), 1);
    let mut at = doc.cylinder_hole(first).unwrap();
    at.angle += 45.;
    doc.set_cylinder_hole(first, at);
    let built = build(&mut engine, &doc, row);
    assert!((built.volume - (stock - 5. * w)).abs() < 1e-3, "{}", built.volume);
    assert!(built.left_out.is_empty(), "{:?}", built.left_out);
    at.angle -= 45.;
    doc.set_cylinder_hole(first, at);
    let built = build(&mut engine, &doc, row);
    assert!((built.volume - (stock - 4. * w)).abs() < 1e-3, "{}", built.volume);
    assert_eq!(built.left_out.iter().filter(|c| c.owner == row).count(), 1);
}

// An ordinary Hole on a flat face, under every repeater (the review of hole3's third round).
//
// The plate: x -30..30, y -11..5, z -15..15, with a tunnel along x (y -7..-3, z -10..10), so
// that Up to Next has a void to stop in: a top wall 8 thick and a bottom wall 4 thick; 24 000
// mm3. The seed is on the top face (y = 5) at x = -20; the copy that lands at the place
// tried is at x = 20 (a Linear Pattern of 3 at 20, whose second copy at x = 0 is on the face; a
// Circular Pattern of 2 about the Y axis; a Mirror about the Right plane; the three points of a
// sketch on the top face). What is at the place, made before the Hole:
// - Lower1, Lower4: a step 1 or 4 mm lower (x 10..30), removing 600 or 2400;
// - Higher: a step 2 mm higher (x 10..30, y 3..7, added), adding 1200;
// - Pocket: a pocket 10 x 10, 2 deep, removing 200;
// - LargerHole, SmallerHole: a hole of radius 3 or 1 through the plate, removing pi r^2 12;
// - HalfOverEdge: the plate's end cut at x = 19 (the copy's centre 1 mm off the plate),
//   removing 11 x 16 x 30 - 11 x 4 x 20 = 4400;
// - OffPart: the plate's end cut at x = 10, removing 20 x 16 x 30 - 20 x 4 x 20 = 8000.
// The ruling: a copy begins where its seed begins (y = 5), moved; from there it travels
// through air if air is there; a Blind depth is measured from that beginning; Up to Next stops
// at the first void after it has entered material; Through All goes through. So a straight
// drill of disc area a removes a * L, L the material on its axis from y = 5:
//   Blind 6 / Through All / Up to Next: on the face 6 / 12 / 8; over Lower1 5 / 11 / 7;
//   over Lower4 2 / 8 / 4; over the pocket 4 / 10 / 6.
// Over the smaller hole a = pi (r^2 - 1); half over the edge a is the circle's segment past a
// chord 1 from its centre, r^2 acos(1/r) - sqrt(r^2 - 1). A copy that begins inside material
// (Higher) is left out; a counterbore whose copy is not on a face has no whole seat and is
// left out; a copy that removes nothing is left out. The points of a sketch are entries of
// their own (N-083): one over the higher step is drilled from its top (y = 7: 6 / 14 / 10),
// and Up to Next for one whose axis meets no face is left out (a known limit).
// The volumes agree within 0.001 mm3.

#[derive(Clone, Copy, Debug, PartialEq)]
enum HoleType { Simple, Counterbore, Tapped }
const HOLE_TYPES: [HoleType; 3] = [HoleType::Simple, HoleType::Counterbore, HoleType::Tapped];

#[derive(Clone, Copy, Debug, PartialEq)]
enum FlatPlace { Face, Lower1, Lower4, Higher, Pocket, LargerHole, SmallerHole, HalfOverEdge, OffPart }
const FLAT_PLACES: [FlatPlace; 9] = [FlatPlace::Face, FlatPlace::Lower1, FlatPlace::Lower4, FlatPlace::Higher, FlatPlace::Pocket,
    FlatPlace::LargerHole, FlatPlace::SmallerHole, FlatPlace::HalfOverEdge, FlatPlace::OffPart];

#[derive(Clone, Copy, Debug, PartialEq)]
enum FlatRepeater { Linear3, Circular2, Mirror, SketchPoints }
const FLAT_REPEATERS: [FlatRepeater; 4] = [FlatRepeater::Linear3, FlatRepeater::Circular2, FlatRepeater::Mirror, FlatRepeater::SketchPoints];

/// The spec, the drill's diameter and the counterbore's (radius, depth), from the M4 and M5
/// presets: a simple Hole of 4, an M4 counterbore (4.5, seat 8 x 4.4), an M5 tapped (4.2).
fn hole_type(kind: HoleType) -> (solid_model::HoleSpec, f64, Option<(f64, f64)>) {
    use solid_model::{HoleKind, HoleSpec, Metric};
    match kind {
        HoleType::Simple => (HoleSpec::default(), 4., None),
        HoleType::Counterbore => {
            let (spec, d) = HoleSpec::preset(HoleKind::Counterbore, Metric::named("M4").unwrap());
            assert_eq!((d, spec.shape), (4.5, solid_engine::HoleShape::Counterbore { diameter: 8., depth: 4.4 }));
            (spec, d, Some((4., 4.4)))
        }
        HoleType::Tapped => {
            let (spec, d) = HoleSpec::preset(HoleKind::Tapped, Metric::named("M5").unwrap());
            assert_eq!(d, 4.2);
            (spec, d, None)
        }
    }
}

/// The material on a straight drill's axis from y = 5 at the place, by the depth rule.
fn flat_length(place: FlatPlace, depth: Depth) -> f64 {
    use {Depth::*, FlatPlace::*};
    match (place, depth) {
        (Lower1, Blind) => 5., (Lower1, ThroughAll) => 11., (Lower1, Next) => 7.,
        (Lower4, Blind) => 2., (Lower4, ThroughAll) => 8., (Lower4, Next) => 4.,
        (Pocket, Blind) => 4., (Pocket, ThroughAll) => 10., (Pocket, Next) => 6.,
        (_, Blind) => 6., (_, ThroughAll) => 12., (_, Next) => 8.,
    }
}

fn flat_expected(kind: HoleType, place: FlatPlace, repeater: FlatRepeater, depth: Depth) -> (Want, u32) {
    use FlatPlace::*;
    use LeftOutKind::{InMaterial, InVoid, NoSeat, PartlyInVoid};
    let (_, d, seat) = hole_type(kind);
    let r = d / 2.;
    let disc = PI * r * r;
    let seat_volume = seat.map_or(0., |(big, deep)| PI * (big * big - r * r) * deep);
    let on_face = disc * flat_length(Face, depth) + seat_volume;
    let stock = 24000. - match place {
        Face => 0., Lower1 => 600., Lower4 => 2400., Higher => -1200., Pocket => 200.,
        LargerHole => PI * 9. * 12., SmallerHole => PI * 12., HalfOverEdge => 4400., OffPart => 8000.,
    };
    let sketch = repeater == FlatRepeater::SketchPoints;
    let segment = r * r * (1. / r).acos() - (r * r - 1.).sqrt();
    // A point of a sketch over a lower face or the pocket is drilled from that face (N-083):
    // Blind 6 from y = 4, 1 or 3 is 6, 4 (to the tunnel) or 6 deep, and its seat of 4.4 is
    // all in material but from y = 1 (4).
    let from_its_face = |place: FlatPlace| {
        let blind = if place == Lower4 { 4. } else { 6. };
        let length = if depth == Depth::Blind { blind } else { flat_length(place, depth) };
        disc * length + seat.map_or(0., |(big, deep)| PI * (big * big - r * r) * if place == Lower4 { 4. } else { deep })
    };
    // What the entry at the place does.
    let at_place: Result<f64, LeftOutKind> = match place {
        Face => Ok(on_face),
        OffPart => Err(LeftOutKind::OffPart),
        // A point of a sketch is drilled from the top of the step over it (N-083).
        Higher if sketch => Ok(disc * match depth { Depth::Blind => 6., Depth::ThroughAll => 14., Depth::Next => 10. } + seat_volume),
        Higher => Err(InMaterial),
        Lower1 | Lower4 | Pocket if sketch => Ok(from_its_face(place)),
        _ if seat.is_some() => Err(NoSeat),
        LargerHole => Err(InVoid),
        SmallerHole | HalfOverEdge if sketch && depth == Depth::Next => Err(PartlyInVoid),
        SmallerHole => Ok(PI * (r * r - 1.) * flat_length(place, depth)),
        HalfOverEdge => Ok(segment * flat_length(place, depth)),
        Lower1 | Lower4 | Pocket => Ok(disc * flat_length(place, depth)),
    };
    let (on_faces, of) = match repeater { FlatRepeater::Linear3 | FlatRepeater::SketchPoints => (2., 3), _ => (1., 2) };
    let want = match at_place {
        Ok(cut) => Want::Built(stock - on_faces * on_face - cut, vec![]),
        // The Circular Pattern's and the Mirror's only copy: the repeater makes nothing.
        Err(why) if of == 2 => Want::Fails(match why {
            LeftOutKind::OffPart => "lands off the part", InMaterial => "begins inside the part", NoSeat => "no face at the seed's level",
            InVoid => "lands in", _ => "would cut",
        }, stock - on_face),
        Err(why) => Want::Built(stock - on_faces * on_face, vec![why]),
    };
    (want, of)
}

/// The words for each cell of the plate's table: the entry at the place, if it is left out, in
/// the words for what is there (and, when it is the repeater's only copy, the failure's).
fn flat_words(kind: HoleType, place: FlatPlace, repeater: FlatRepeater, depth: Depth) -> Vec<String> {
    use FlatPlace::*;
    let sketch = repeater == FlatRepeater::SketchPoints;
    let seated = kind == HoleType::Counterbore;
    let words: Option<String> = match place {
        Face => None,
        OffPart if sketch => Some("lands off the part and removes nothing: move the sketch point onto the part".into()),
        OffPart => Some(OFF.into()),
        Higher if sketch => None,
        Higher => Some("begins inside the part, under the top of Box 3 along its axis, where a drill cannot begin: it is left out".into()),
        Lower1 | Lower4 | Pocket if sketch => None,
        // A counterbore's seat, measured across its ring at the seed's level.
        Lower1 | Lower4 | Pocket if seated => Some("is over a lower face or an opening, with no face at the seed's level for its counterbore or countersink to seat on: it is left out".into()),
        LargerHole | HalfOverEdge if seated => Some("would have a seat that is not whole: part of its counterbore or countersink is on the face at the seed's level and part is over an opening, a lower face or past the part's edge: it is left out".into()),
        SmallerHole if seated => Some("has its whole seat on the face at the seed's level, but its axis is over an opening, where a counterbore or countersink is not drilled: it is left out (a known limit)".into()),
        LargerHole => Some(format!("lands in Cylinder 1, an opening already there, and removes nothing{NOTHING}")),
        SmallerHole | HalfOverEdge if sketch && depth == Depth::Next => Some("would cut, but is left out: its axis meets no face of the part (it is over a hole narrower than the drill or over an edge), so Up to Next has no wall to start from. Choose Blind or Through All".into()),
        _ => None,
    };
    let only = matches!(repeater, FlatRepeater::Circular2 | FlatRepeater::Mirror);
    words.map(|w| if only { its_copy(&w) } else { w }).into_iter().collect()
}

fn add_box(doc: &mut Document, size: [f64; 3], at: P3) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    doc.set_position(id, at);
    id
}

/// What was built: the row's volume, what it left out and of how many, or its failure's words
/// and the body it passes on.
fn flat_case(kind: HoleType, place: FlatPlace, repeater: FlatRepeater, depth: Depth) -> (Want, Vec<u32>, Vec<String>) {
    use FlatPlace::*;
    let mut doc = Document::new();
    let plate = add_box(&mut doc, [60., 16., 30.], [0., -3., 0.]);
    let tunnel = add_box(&mut doc, [80., 4., 20.], [0., -5., 0.]);
    let mut stock = doc.combine(CombineMode::Cut, &[plate, tunnel]).unwrap();
    let (mode, tool) = match place {
        Face => (None, None),
        Lower1 => (Some(CombineMode::Cut), Some(add_box(&mut doc, [20., 2., 40.], [20., 5., 0.]))),
        Lower4 => (Some(CombineMode::Cut), Some(add_box(&mut doc, [20., 8., 40.], [20., 5., 0.]))),
        Higher => (Some(CombineMode::Union), Some(add_box(&mut doc, [20., 4., 30.], [20., 5., 0.]))),
        Pocket => (Some(CombineMode::Cut), Some(add_box(&mut doc, [10., 4., 10.], [20., 5., 0.]))),
        LargerHole | SmallerHole => {
            let id = doc.add(ShapeKind::Cylinder);
            doc.set_shape(id, Shape::Cylinder { radius: if place == LargerHole { 3. } else { 1. }, height: 40. });
            doc.set_position(id, [20., -3., 0.]);
            (Some(CombineMode::Cut), Some(id))
        }
        HalfOverEdge => (Some(CombineMode::Cut), Some(add_box(&mut doc, [42., 40., 40.], [40., 0., 0.]))),
        OffPart => (Some(CombineMode::Cut), Some(add_box(&mut doc, [60., 40., 40.], [40., 0., 0.]))),
    };
    if let (Some(mode), Some(tool)) = (mode, tool) { stock = doc.combine(mode, &[stock, tool]).unwrap(); }
    let (spec, d, _) = hole_type(kind);
    let mut engine = MeshEngine::new();
    let up = [0., 1., 0.];
    let (seed, row) = if repeater == FlatRepeater::SketchPoints {
        let mesh = build(&mut engine, &doc, stock);
        let face = mesh.face_at([-20., 5., 0.], up).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        for x in [-20., 0., 20.] { doc.sketch_add_point(sketch, [x, 0.], &[]).unwrap(); }
        let hole = doc.hole_at_sketch_points(stock, sketch, spec, d, match depth { Depth::Blind => Some(6.), _ => None }).unwrap();
        (hole, hole)
    } else {
        let hole = doc.hole(stock, d, Some(6.), solid_engine::FacePick { point: [-20., 5., 0.], normal: up }).unwrap();
        // False when nothing changes (a simple Hole Blind 6 is made so).
        doc.set_hole_spec(hole, spec, d, match depth { Depth::Blind => Some(6.), _ => None });
        let row = match repeater {
            FlatRepeater::Linear3 => doc.pattern(hole, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }),
            FlatRepeater::Circular2 => doc.pattern(hole, solid_model::PatternKind::Circular { axis: solid_model::Axis::Y, center: [0.; 3], angle: 360., count: 2 }),
            FlatRepeater::Mirror => doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false),
            FlatRepeater::SketchPoints => unreachable!(),
        }.unwrap();
        (hole, row)
    };
    if depth == Depth::Next { assert!(doc.set_hole_to_next(seed, true)); }
    let (expected, total) = flat_expected(kind, place, repeater, depth);
    let wanted = match expected { Want::Built(_, left) => total - left.len() as u32, Want::Fails(..) => 1 };
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            assert_eq!(count(&built, row), (wanted, total), "{kind:?} {place:?} {repeater:?} {depth:?}");
            let words = left.iter().map(|c| c.reason.clone()).collect();
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), left.iter().map(|c| c.of).collect(), words)
        }
        Err(error) => {
            let report = error.hole_failure.as_ref().expect("failed plate row has a hole count").0;
            assert_eq!((report.cut, report.of), (wanted, total), "{kind:?} {place:?} {repeater:?} {depth:?}");
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), vec![], vec![reason])
        }
    }
}

fn every_place_a_repeated_hole_on_a_flat_face_lands_under_every_repeater_and_depth_rule(table: &mut Table) {
    for kind in HOLE_TYPES {
        for place in FLAT_PLACES {
            for repeater in FLAT_REPEATERS {
                for depth in DEPTHS {
                    table.cell(format!("{kind:?} {place:?} {repeater:?} {depth:?}"), || {
                        let (got, of, words) = flat_case(kind, place, repeater, depth);
                        let (want, row_of) = flat_expected(kind, place, repeater, depth);
                        let said = flat_words(kind, place, repeater, depth);
                        let line = format!("{kind:?} {place:?} {repeater:?} {depth:?}: {got:?} of {of:?} (hand {want:?} of {row_of}): {words:?} (said {said:?})");

                        let right = words == said && match (&got, &want) {
                            (Want::Built(v, left), Want::Built(hand, hand_left)) =>
                                (v - hand).abs() <= 1e-3 && left == hand_left && of.iter().all(|&n| n == row_of),
                            (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                            _ => false,
                        };
                        assert!(right, "{line}");
                    });
                }
            }
        }
    }
}

/// A repeated Extrude Cut and Revolve Cut: the copies that change the part are counted (the
/// row's "(N of M cut)"), against the volume by hand. The seed is one of the M.
#[test]
fn a_repeated_extrude_cut_and_revolve_cut_count_the_copies_that_cut() {
    use solid_engine::{Outline, Plane};
    use solid_model::{Axis, PatternKind, RevolveAxis};
    let mut engine = MeshEngine::new();
    let mut wrong = Vec::new();
    // An Extrude Cut: a box 6 x 6 through a plate 60 x 10 x 30 (x -30..30) at x = -20; each
    // copy whole on the plate removes 360, one at x = 30 half of it (180), one past x = 33
    // nothing.
    let mut doc = Document::new();
    let plate = add_box(&mut doc, [60., 10., 30.], [0.; 3]);
    let cutter = add_box(&mut doc, [6., 20., 6.], [-20., 0., 0.]);
    let cut = doc.combine(CombineMode::Cut, &[plate, cutter]).unwrap();
    for (spacing, count, hand, counted) in [(25., 4, 18000. - 2. * 360. - 180., (3, 4)), (50., 3, 18000. - 360. - 180., (2, 3)), (10., 3, 18000. - 3. * 360., (3, 3))] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let row = d.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing, count }).unwrap();
        let built = build(&mut engine, &d, row);
        let got = (built.volume, built.combination.as_ref().and_then(|c| c.copies_cut));
        println!("Extrude Cut {spacing} x {count}: {got:?} (hand {hand}, {counted:?})");
        if (got.0 - hand).abs() > 1e-3 || got.1 != Some(counted) { wrong.push(format!("Extrude Cut {spacing} x {count}: {got:?}")); }
    }
    // A Revolve Cut: a groove 1.5 wide and 1 deep at x = 0 on a shaft of radius 10 from x = -50
    // to 55; one groove removes pi (10^2 - 9^2) 1.5, and a copy past the shaft's end nothing.
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Rect { center: [2.5, 5.], size: [105., 10.] }).unwrap();
    doc.revolve_on(sketch, RevolveAxis::Horizontal, 360.).unwrap();
    let groove = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(groove, Outline::Rect { center: [0., 9.5], size: [1.5, 1.] }).unwrap();
    let draft = doc.draft_automatic_cut(groove, None).unwrap().with_turn(RevolveAxis::Horizontal, 360.).unwrap();
    let edit = draft.build(&mut engine, &|| false).map_err(|e| e.message).unwrap();
    let (cut, _) = doc.commit_extrusion(edit).unwrap();
    let one = PI * (100. - 81.) * 1.5;
    let shaft = PI * 100. * 105.;
    for (spacing, count, grooves, counted) in [(40., 3, 2., (2, 3)), (60., 2, 1., (1, 2)), (30., 4, 2., (2, 4)), (20., 3, 3., (3, 3))] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let row = d.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing, count }).unwrap();
        let built = build(&mut engine, &d, row);
        let got = (built.volume, built.combination.as_ref().and_then(|c| c.copies_cut));
        let hand = shaft - grooves * one;
        println!("Revolve Cut {spacing} x {count}: {got:?} (hand {hand}, {counted:?})");
        if (got.0 - hand).abs() > 1e-3 || got.1 != Some(counted) { wrong.push(format!("Revolve Cut {spacing} x {count}: {got:?}")); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The drill that measures is the drill that cuts (review L of hole3, second round): a copy
/// over a hole 0.0001 mm narrower than itself removes the sliver, pi (2^2 - 1.99995^2) 6, about
/// 0.0038 mm3, and is built; over a hole as wide as itself it removes nothing and is left out,
/// with the tolerance in its words.
#[test]
fn a_copy_over_a_hole_a_hair_narrower_cuts_the_sliver() {
    for (existing, hand_left) in [(1.99995, vec![]), (2., vec![LeftOutKind::InVoid])] {
        let mut doc = Document::new();
        let plate = add_box(&mut doc, [60., 16., 30.], [0., -3., 0.]);
        let tunnel = add_box(&mut doc, [80., 4., 20.], [0., -5., 0.]);
        let stock = doc.combine(CombineMode::Cut, &[plate, tunnel]).unwrap();
        let bore = doc.add(ShapeKind::Cylinder);
        doc.set_shape(bore, Shape::Cylinder { radius: existing, height: 40. });
        doc.set_position(bore, [20., -3., 0.]);
        let stock = doc.combine(CombineMode::Cut, &[stock, bore]).unwrap();
        let hole = doc.hole(stock, 4., Some(6.), solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        let row = doc.pattern(hole, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap();
        let built = build(&mut MeshEngine::new(), &doc, row);
        let sliver = PI * (4. - existing * existing) * 6.;
        let hand = 24000. - PI * existing * existing * 12. - 2. * PI * 4. * 6. - sliver;
        let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
        println!("existing radius {existing}: {} (hand {hand}, the sliver {sliver}); {:?}", built.volume, left);
        assert!((built.volume - hand).abs() < 2e-4, "existing radius {existing}: {} against {hand}", built.volume);
        assert_eq!(left.iter().map(|c| c.kind).collect::<Vec<_>>(), hand_left);
        assert!(left.iter().all(|c| c.reason.contains("removes nothing (under 0.0005 mm3, measured with the drill that cuts)")), "{left:?}");
    }
}

// A Hole on the top face of a plate turned by a hair (review L of hole3, third round): every
// copy lies a little under or over its seed's face, and is on that face. The plate: 60 x 10 x
// 30 (18 000 mm3) turned about X, Y or Z by 1e-5, 1e-3, 0.01 or 1 degree, its top face at y =
// 5 in its own frame. The Hole is put as the reviewer put it: at the turned plate's point over
// x = -20 and with its turned normal, both read in the plate's frame, so that its axis leans by
// the turn against the face and the face is found a little away along it; the copies at x = 0
// and 20 (Linear Pattern of 3 along X) or at x = 20 (Circular Pattern of 2 about Y, Mirror
// about the Right plane) then lie a little under or over the face, by up to 40 sin(turn). The
// points of a sketch on the face are the control: on it, square to it. Each entry begins where
// its axis meets the top face and is drilled along its own axis, at an angle t to the face's
// normal (cos t = the y of its axis). A drill of disc a from a point of a plane removes a L to
// a floor square to its axis at L (the wedges above and below the plane cancel), and a h / cos t
// through a slab h thick; a counterbore's seat adds pi (8^2/4 - r^2) 4.4 the same way. So each
// entry removes a 6 (Blind 6) or a 10 / cos t (Through All), plus the seat.

#[derive(Clone, Copy, Debug, PartialEq)]
enum TurnAxis { X, Y, Z }
const TURN_AXES: [TurnAxis; 3] = [TurnAxis::X, TurnAxis::Y, TurnAxis::Z];
const TURNS: [f64; 4] = [1e-5, 1e-3, 0.01, 1.];

fn turned(axis: TurnAxis, degrees: f64) -> P3 {
    match axis { TurnAxis::X => [degrees, 0., 0.], TurnAxis::Y => [0., degrees, 0.], TurnAxis::Z => [0., 0., degrees] }
}

fn apply(m: &[[f64; 4]; 3], p: P3, w: f64) -> P3 {
    std::array::from_fn(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3] * w)
}

/// The built volume (or the failure's words) and the hand figure.
fn turned_case(kind: HoleType, axis: TurnAxis, degrees: f64, repeater: FlatRepeater, depth: Depth) -> (Result<f64, String>, f64, String) {
    let mut doc = Document::new();
    let rotation = turned(axis, degrees);
    let plate = add_box(&mut doc, [60., 10., 30.], [0.; 3]);
    doc.set_rotation(plate, rotation);
    let m = solid_engine::placement_matrix([0.; 3], rotation);
    let up = apply(&m, [0., 1., 0.], 0.);
    let (spec, d, seat) = hole_type(kind);
    let blind = match depth { Depth::Blind => Some(6.), _ => None };
    let mut engine = MeshEngine::new();
    let row = if repeater == FlatRepeater::SketchPoints {
        let mesh = build(&mut engine, &doc, plate);
        let face = mesh.face_at([-20., 5., 0.], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        for x in [-20., 0., 20.] { doc.sketch_add_point(sketch, [x, 0.], &[]).unwrap(); }
        doc.hole_at_sketch_points(plate, sketch, spec, d, blind).unwrap()
    } else {
        let hole = doc.hole(plate, d, Some(6.), solid_engine::FacePick { point: apply(&m, [-20., 5., 0.], 1.), normal: up }).unwrap();
        doc.set_hole_spec(hole, spec, d, blind);
        match repeater {
            FlatRepeater::Linear3 => doc.pattern(hole, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }),
            FlatRepeater::Circular2 => doc.pattern(hole, solid_model::PatternKind::Circular { axis: solid_model::Axis::Y, center: [0.; 3], angle: 360., count: 2 }),
            FlatRepeater::Mirror => doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false),
            FlatRepeater::SketchPoints => unreachable!(),
        }.unwrap()
    };
    // Each entry's axis against the face's normal, in the world: the face's normal is the
    // turned up; the seed's axis is its normal read in the plate's frame and turned with the
    // plate, so turned twice; a Linear Pattern keeps it, the Circular Pattern turns it 180
    // about Y, the Mirror flips its x. A point of a sketch is square to the face.
    let dot3 = |a: P3, b: P3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let seed_axis = apply(&m, up, 0.);
    let copy_axis = match repeater {
        FlatRepeater::Circular2 => [-seed_axis[0], seed_axis[1], -seed_axis[2]],
        FlatRepeater::Mirror => [-seed_axis[0], seed_axis[1], seed_axis[2]],
        _ => seed_axis,
    };
    let (cos_seed, cos_copy) = if repeater == FlatRepeater::SketchPoints { (1., 1.) } else { (dot3(seed_axis, up), dot3(copy_axis, up)) };
    let r = d / 2.;
    let seat_volume = seat.map_or(0., |(big, deep)| PI * (big * big - r * r) * deep);
    let one = |cos: f64| PI * r * r * if depth == Depth::Blind { 6. } else { 10. / cos } + seat_volume;
    let hand = 18000. - one(cos_seed) - one(cos_copy) * match repeater { FlatRepeater::Linear3 | FlatRepeater::SketchPoints => 2., _ => 1. };
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            let total = match repeater { FlatRepeater::Linear3 | FlatRepeater::SketchPoints => 3, _ => 2 };
            assert_eq!(count(&built, row), (total, total), "{repeater:?} turned {degrees}");
            let left: Vec<_> = built.left_out.iter().map(|c| c.reason.clone()).collect();
            (if built.exact { Ok(built.volume) } else { Err(format!("not exact: {:?}", built.approximation_reason())) }, hand, left.join("; "))
        }
        Err(e) => (Err(e.message), hand, String::new()),
    }
}

fn every_copy_on_its_seeds_face_of_a_plate_turned_by_a_hair_is_drilled_from_that_face(table: &mut Table) {
    for kind in HOLE_TYPES {
        for axis in TURN_AXES {
            for degrees in TURNS {
                for repeater in FLAT_REPEATERS {
                    for depth in [Depth::Blind, Depth::ThroughAll] {
                        table.cell(format!("{kind:?} {axis:?} {degrees:?} {repeater:?} {depth:?}"), || {
                            let (got, hand, left) = turned_case(kind, axis, degrees, repeater, depth);
                            let line = format!("{kind:?} turned {degrees} about {axis:?} {repeater:?} {depth:?}: {got:?} (hand {hand}) {left}");

                            assert!(got.as_ref().is_ok_and(|v| (v - hand).abs() <= 1e-3) && left.is_empty(), "{line}");
                        });
                    }
                }
            }
        }
    }
}

// Copies that land on each other (review K of hole3, finding 2, and the ruling on it): a copy
// whose cut lies where the seed or an earlier copy of the same row has already cut removes
// nothing more, and is not counted as cut; the copies are taken in their own order, so it is
// the later one that is left out. Partly overlapping copies both cut and are both counted.
// The count is the one the rows already use: the seed is one of the row's entries ("3 of 6
// cut" for a grid of 3 by 2 whose second row lands on its first).
//
// The plate is the one above (24 000 mm3, a tunnel under the top wall, so that Up to Next
// stops at y = -3). The seed is at x = -20 on the top face, or at x = 0 for the Circular
// Pattern about the Y axis through it. Each arrangement is a list entry:
// - GridOnFirst: a Linear Pattern of 3 along X at 20 by 2 along Y at 12: the second row is
//   over the first, on the seed's face, and drills the first row's holes again;
// - CopyOnSeed: a Linear Pattern of 2 along Y at 12: its one copy drills the seed's hole;
// - AboutItsAxis: a Circular Pattern of 4 about the seed's own axis: every copy is the seed;
// - MirrorOnSeed: a Mirror about the Front plane, through the seed's axis;
// - Overlapping: a Linear Pattern of 2 along X at 3: the two holes intersect, and both cut;
// - SketchTwice: a Hole at the points of a sketch with two points at one place, which the
//   sketch takes as one point (review F, finding 5), so the Hole has one entry.
// A copy that drills the seed's hole removes nothing, so a repeater none of whose own copies
// cuts makes nothing, says so and passes its seed's body on. The volumes by hand: each hole
// removes a L + seat (a = pi r^2, L = 6, 12 or 8 by the depth rule, the seat pi (4^2 - r^2)
// 4.4); two that overlap remove twice that less their lens, the lens of two circles of radius
// rho at 3 apart being 2 rho^2 acos(3 / 2 rho) - 1.5 sqrt(4 rho^2 - 9), over the shaft's
// length below the seat and over the seat's depth.

#[derive(Clone, Copy, Debug, PartialEq)]
enum Coinciding { GridOnFirst, CopyOnSeed, AboutItsAxis, MirrorOnSeed, Overlapping, SketchTwice }
const COINCIDING: [Coinciding; 6] = [Coinciding::GridOnFirst, Coinciding::CopyOnSeed, Coinciding::AboutItsAxis,
    Coinciding::MirrorOnSeed, Coinciding::Overlapping, Coinciding::SketchTwice];

const CONTAINED: &str = "has already cut, and its drill fits entirely within that cut";

/// The row's volume by hand, how many of how many entries it counts as cut, and the words
/// of each entry it leaves out (or, when the repeater makes nothing, its failure's words and
/// the seed's body's volume).
fn coinciding_expected(kind: HoleType, arrangement: Coinciding, depth: Depth) -> (Want, (u32, u32), Vec<String>) {
    use Coinciding::*;
    let (_, d, seat) = hole_type(kind);
    let r = d / 2.;
    let length = flat_length(FlatPlace::Face, depth);
    let seat_depth = seat.map_or(0., |(_, deep)| deep);
    let one = PI * r * r * length + seat.map_or(0., |(big, deep)| PI * (big * big - r * r) * deep);
    let lens = |rho: f64| 2. * rho * rho * (1.5 / rho).acos() - 1.5 * (4. * rho * rho - 9.).sqrt();
    let overlap = lens(r) * (length - seat_depth) + seat.map_or(0., |(big, deep)| lens(big) * deep);
    let on = |name: &str| format!("lands where {name} {CONTAINED}");
    match arrangement {
        GridOnFirst => (Want::Built(24000. - 3. * one, vec![LeftOutKind::Coincides; 3]), (3, 6),
            vec![on("Hole 1"), on("Hole copy 2"), on("Hole copy 3")]),
        CopyOnSeed | MirrorOnSeed => (Want::Fails("", 24000. - one), (1, 2),
            vec![format!("makes nothing: its copy, Hole copy 2, {}", on("Hole 1"))]),
        AboutItsAxis => (Want::Fails("", 24000. - one), (1, 4),
            vec![format!("makes nothing: none of the 3 holes at its new positions cuts: the first, Hole copy 2, {}", on("Hole 1"))]),
        Overlapping => (Want::Built(24000. - 2. * one + overlap, vec![]), (2, 2), vec![]),
        // Two points at one place are one point of the sketch (review F, finding 5): one entry,
        // one hole, and nothing to count.
        SketchTwice => (Want::Built(24000. - one, vec![]), (1, 1), vec![]),
    }
}

fn coinciding_case(kind: HoleType, arrangement: Coinciding, depth: Depth) -> (Want, (u32, u32), Vec<String>) {
    use solid_model::{Axis, PatternDirection, PatternKind};
    let mut doc = Document::new();
    let plate = add_box(&mut doc, [60., 16., 30.], [0., -3., 0.]);
    let tunnel = add_box(&mut doc, [80., 4., 20.], [0., -5., 0.]);
    let stock = doc.combine(CombineMode::Cut, &[plate, tunnel]).unwrap();
    let (spec, d, _) = hole_type(kind);
    let blind = match depth { Depth::Blind => Some(6.), _ => None };
    let mut engine = MeshEngine::new();
    let (seed, row) = if arrangement == Coinciding::SketchTwice {
        let mesh = build(&mut engine, &doc, stock);
        let face = mesh.face_at([-20., 5., 0.], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        for _ in 0..2 { doc.sketch_add_point(sketch, [-20., 0.], &[]).unwrap(); }
        let hole = doc.hole_at_sketch_points(stock, sketch, spec, d, blind).unwrap();
        (hole, hole)
    } else {
        let x = if arrangement == Coinciding::AboutItsAxis { 0. } else { -20. };
        let hole = doc.hole(stock, d, Some(6.), solid_engine::FacePick { point: [x, 5., 0.], normal: [0., 1., 0.] }).unwrap();
        doc.set_hole_spec(hole, spec, d, blind);
        let row = match arrangement {
            Coinciding::GridOnFirst => doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 20., count: 3,
                second: PatternDirection { axis: Axis::Y, spacing: 12., count: 2 } }),
            Coinciding::CopyOnSeed => doc.pattern(hole, PatternKind::Linear { axis: Axis::Y, spacing: 12., count: 2 }),
            Coinciding::AboutItsAxis => doc.pattern(hole, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 4 }),
            Coinciding::MirrorOnSeed => doc.mirror_with_mode(hole, Plane3::Xy, 0., true, false),
            Coinciding::Overlapping => doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 3., count: 2 }),
            Coinciding::SketchTwice => unreachable!(),
        }.unwrap();
        (hole, row)
    };
    if depth == Depth::Next { assert!(doc.set_hole_to_next(seed, true)); }
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            let counted = count(&built,row);
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), counted, left.iter().map(|c| c.reason.clone()).collect())
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            let report = error.hole_failure.as_ref().unwrap().0;
            (Want::Fails("", passed), (report.cut,report.of), vec![reason])
        }
    }
}

fn copies_that_land_where_an_earlier_one_has_cut_remove_nothing_more_and_are_not_counted(table: &mut Table) {
    for kind in [HoleType::Simple, HoleType::Counterbore] {
        for arrangement in COINCIDING {
            for depth in DEPTHS {
                table.cell(format!("{kind:?} {arrangement:?} {depth:?}"), || {
                    let (got, counted, words) = coinciding_case(kind, arrangement, depth);
                    let (want, hand_counted, hand_words) = coinciding_expected(kind, arrangement, depth);
                    let line = format!("{kind:?} {arrangement:?} {depth:?}: {got:?} {counted:?} {words:?} (hand {want:?} {hand_counted:?} {hand_words:?})");

                    let right = words == hand_words && counted == hand_counted && match (&got, &want) {
                        (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                        (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                        _ => false,
                    };
                    assert!(right, "{line}");
                });
            }
        }
    }
}

/// The case as review K built it: a plate 100 x 10 x 60, a Hole of 4 Through All, a Linear
/// Pattern of 3 along X at 14 by 2 along Y at 12: three bores (59 623.009 mm3), "3 of 6 cut",
/// and each copy of the second row named as landing on the one under it.
#[test]
fn a_grid_whose_second_direction_lands_on_its_first_counts_three_of_six() {
    use solid_model::{Axis, PatternDirection, PatternKind};
    let mut doc = Document::new();
    let plate = add_box(&mut doc, [100., 10., 60.], [0.; 3]);
    let hole = doc.hole(plate, 4., None, solid_engine::FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    let row = doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 14., count: 3,
        second: PatternDirection { axis: Axis::Y, spacing: 12., count: 2 } }).unwrap();
    let built = build(&mut MeshEngine::new(), &doc, row);
    assert!((built.volume - (60000. - 3. * PI * 4. * 10.)).abs() < 1e-3, "{}", built.volume);
    assert!((built.volume - 59623.009).abs() < 5e-4, "{}", built.volume);
    let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
    assert_eq!(left.iter().map(|c| (c.slot, c.of, c.kind, c.lands_on)).collect::<Vec<_>>(),
        [200, 201, 202].iter().zip([0, 1, 2]).map(|(&slot, on)| (slot, 6, LeftOutKind::Coincides, Some((row, on)))).collect::<Vec<_>>());
}

/// A counterbore patterned across a slot (review K of hole3): the copy's axis is over the
/// slot, half of its seat over the face at the seed's level and half over the slot, so its
/// seat would not be whole, and it is left out in those words. The plate above with a slot 6
/// wide and 4 deep across it at x = 20 (720 mm3); the M4 counterbore (4.5, seat 8 x 4.4) at x
/// = -20, a Linear Pattern of 3 along X at 20: the two on the face cut, the one over the slot is
/// left out.
#[test]
fn a_counterbore_across_a_slot_is_left_out_because_its_seat_would_not_be_whole() {
    use solid_model::{Axis, PatternKind};
    for depth in DEPTHS {
        let mut doc = Document::new();
        let plate = add_box(&mut doc, [60., 16., 30.], [0., -3., 0.]);
        let tunnel = add_box(&mut doc, [80., 4., 20.], [0., -5., 0.]);
        let stock = doc.combine(CombineMode::Cut, &[plate, tunnel]).unwrap();
        let slot = add_box(&mut doc, [6., 8., 40.], [20., 5., 0.]);
        let stock = doc.combine(CombineMode::Cut, &[stock, slot]).unwrap();
        let (spec, d, seat) = hole_type(HoleType::Counterbore);
        let hole = doc.hole(stock, d, Some(6.), solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        doc.set_hole_spec(hole, spec, d, match depth { Depth::Blind => Some(6.), _ => None });
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if depth == Depth::Next { assert!(doc.set_hole_to_next(hole, true)); }
        let built = build(&mut MeshEngine::new(), &doc, row);
        let r = d / 2.;
        let (big, deep) = seat.unwrap();
        let one = PI * r * r * flat_length(FlatPlace::Face, depth) + PI * (big * big - r * r) * deep;
        let hand = 24000. - 720. - 2. * one;
        let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).map(|c| (c.slot, c.of, c.kind, c.reason.as_str())).collect();
        println!("{depth:?}: {} (hand {hand}) {left:?}", built.volume);
        assert!((built.volume - hand).abs() < 1e-3, "{depth:?}: {} against {hand}", built.volume);
        assert_eq!(left, [(2, 3, LeftOutKind::NoSeat, "would have a seat that is not whole: part of its counterbore or countersink is on the face at the seed's level and part is over an opening, a lower face or past the part's edge: it is left out")], "{depth:?}");
    }
}

// A Hole on a face inside the part (review M of hole3, N1): the floor or the ceiling of a
// channel, the wall of a pocket; each face faces out into the opening, and
// back along a drill's axis from it is the opening and then material. Each seed under each
// repeater that puts its copy on the opposite inside face, on the same face, in the opening's
// air, or on the seed; Blind 3 and Through All. Whether a copy has something to remove is
// decided by the cut it would make, taken after the cuts before it.
//
// The channel: a plate 100 x 10 x 60 (y -5..5) with a channel through it along X (y -1..1,
// z -10..10): 56 000 mm3. A Hole of 4 on the floor (0, -1, 0) facing up, or on the ceiling
// (0, 1, 0) facing down: Blind 3 removes 12 pi, Through All 16 pi (4 to the plate's face).
// For the copies in the channel's air the Hole is of 1.5, so that a copy across the channel
// (2 high) is in air: Blind 3 removes nothing there, Through All the 20 beyond the channel's
// side.
// The pocket: the plate with a pocket 20 x 6 x 20 from its top (x -10..10, y -1..5): 57 600.
// A Hole of 4 on its wall x = -10 at (-10, 2, 0) facing +x: Blind 3 removes 12 pi, Through
// All 40 pi 4 = 160 pi.
// A bore's wall is not among them: a Hole on a cylinder starts on its outside, and one on a
// bore's inside is refused ("To drill from the inside of a bore, make a plane in the bore and
// use Extrude Cut").

#[derive(Clone, Copy, Debug, PartialEq)]
enum Inside { ChannelFloor, ChannelCeiling, PocketWall }

#[derive(Clone, Copy, Debug, PartialEq)]
enum InsideRepeater {
    /// A Mirror across the plane between the seed's face and the opposite one.
    MirrorAcross,
    /// A Circular Pattern of 2 about the axis between them: the copy on the opposite face.
    TurnedAcross,
    /// A Linear Pattern (or a pattern along the bore) that keeps the copy on the seed's face.
    SameFace,
    /// The copy on the seed's own axis, drilling the seed's hole again.
    OnSeed,
    /// A Circular Pattern of 4 about the channel's length: two copies in the channel's air,
    /// one on the ceiling.
    InTheAir,
}

const INSIDE: [(Inside, InsideRepeater); 13] = {
    use {Inside::*, InsideRepeater::*};
    [(ChannelFloor, MirrorAcross), (ChannelFloor, TurnedAcross), (ChannelFloor, SameFace), (ChannelFloor, OnSeed), (ChannelFloor, InTheAir),
     (ChannelCeiling, MirrorAcross), (ChannelCeiling, TurnedAcross), (ChannelCeiling, SameFace), (ChannelCeiling, OnSeed),
     (PocketWall, MirrorAcross), (PocketWall, TurnedAcross), (PocketWall, SameFace), (PocketWall, OnSeed)]
};

/// The volume by hand, the count, and each left-out entry's words (or the failure's).
fn inside_expected(place: Inside, repeater: InsideRepeater, depth: Depth) -> (Want, (u32, u32), Vec<String>) {
    use InsideRepeater::*;
    let r = if repeater == InTheAir { 0.75 } else { 2. };
    let (stock, one) = match (place, depth) {
        (Inside::ChannelFloor | Inside::ChannelCeiling, Depth::Blind) => (56000., PI * r * r * 3.),
        (Inside::ChannelFloor | Inside::ChannelCeiling, _) => (56000., PI * r * r * 4.),
        (Inside::PocketWall, Depth::Blind) => (57600., PI * r * r * 3.),
        (Inside::PocketWall, _) => (57600., PI * r * r * 40.),
    };
    match repeater {
        MirrorAcross | TurnedAcross | SameFace => (Want::Built(stock - 2. * one, vec![]), (2, 2), vec![]),
        OnSeed => (Want::Fails("", stock - one), (1, 2), vec![its_copy(&format!("lands where Hole 1 {CONTAINED}"))]),
        // The copies at 90 and 270 begin in the channel's air at z = 1 and -1, facing its sides
        // 9 away: a Blind 3 drill there removes nothing; Through All reaches the side and goes on
        // to the plate's face at 30: 20 of material. The copy at 180 is on the ceiling.
        InTheAir => match depth {
            Depth::Blind => (Want::Built(stock - 2. * one, vec![LeftOutKind::InVoid; 2]), (2, 4),
                vec![format!("lands in the opening bounded by the top of Box 2 and removes nothing{NOTHING}"),
                     format!("lands in the opening bounded by the bottom of Box 2 and removes nothing{NOTHING}")]),
            _ => (Want::Built(stock - 2. * one - 2. * PI * r * r * 20., vec![]), (4, 4), vec![]),
        },
    }
}

fn inside_case(place: Inside, repeater: InsideRepeater, depth: Depth) -> (Want, (u32, u32), Vec<String>) {
    use solid_model::{Axis, PatternKind};
    use InsideRepeater::*;
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let blind = match depth { Depth::Blind => Some(3.), _ => None };
    let (seed, row) = {
        let plate = add_box(&mut doc, [100., 10., 60.], [0.; 3]);
        let (cavity, at, normal) = match place {
            Inside::ChannelFloor => (add_box(&mut doc, [120., 2., 20.], [0.; 3]), [0., -1., 0.], [0., 1., 0.]),
            Inside::ChannelCeiling => (add_box(&mut doc, [120., 2., 20.], [0.; 3]), [0., 1., 0.], [0., -1., 0.]),
            _ => (add_box(&mut doc, [20., 8., 20.], [0., 3., 0.]), [-10., 2., 0.], [1., 0., 0.]),
        };
        let stock = doc.combine(CombineMode::Cut, &[plate, cavity]).unwrap();
        let d = if repeater == InTheAir { 1.5 } else { 4. };
        let seed = doc.hole(stock, d, Some(3.), solid_engine::FacePick { point: at, normal }).unwrap();
        doc.set_hole(seed, d, blind);
        let pocket = place == Inside::PocketWall;
        let row = match repeater {
            MirrorAcross => doc.mirror_with_mode(seed, if pocket { Plane3::Yz } else { Plane3::Xz }, 0., true, false),
            TurnedAcross => doc.pattern(seed, PatternKind::Circular { axis: if pocket { Axis::Y } else { Axis::Z }, center: [0.; 3], angle: 360., count: 2 }),
            SameFace => doc.pattern(seed, if pocket { PatternKind::Linear { axis: Axis::Z, spacing: 6., count: 2 } } else { PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 } }),
            OnSeed => doc.pattern(seed, PatternKind::Linear { axis: if pocket { Axis::X } else { Axis::Y }, spacing: if place == Inside::ChannelCeiling { -2. } else { 2. }, count: 2 }),
            InTheAir => doc.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 4 }),
        }.unwrap();
        (seed, row)
    };
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            let counted = count(&built,row);
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), counted, left.iter().map(|c| c.reason.clone()).collect())
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            { let report = error.hole_failure.as_ref().unwrap().0; (Want::Fails("", passed), (report.cut,report.of), vec![reason]) }
        }
    }
}

fn a_hole_on_an_inside_face_repeated_onto_the_opposite_face_cuts_there(table: &mut Table) {
    for &(place, repeater) in &INSIDE {
        for depth in [Depth::Blind, Depth::ThroughAll] {
            table.cell(format!("{place:?} {repeater:?} {depth:?}"), || {
                let (got, counted, words) = inside_case(place, repeater, depth);
                let (want, hand_counted, hand_words) = inside_expected(place, repeater, depth);
                let line = format!("{place:?} {repeater:?} {depth:?}: {got:?} {counted:?} {words:?} (hand {want:?} {hand_counted:?} {hand_words:?})");

                let right = words == hand_words && counted == hand_counted && match (&got, &want) {
                    (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                    (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                    _ => false,
                };
                assert!(right, "{line}");
            });
        }
    }
}

const REVIEW: &str = "../../../docs/notes/2026-12-04/review-n-work/";

fn reviewed(name: &str) -> Document {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(REVIEW).join(name);
    Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn linear(spacing: f64, count: u32) -> solid_model::PatternKind {
    solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing, count }
}

fn result(engine: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    engine.build_within(&d.tagged_solid_of(id).unwrap(), CPU).map_err(|e| e.message)
}

fn count(mesh: &Mesh, id: ItemId) -> (u32, u32) {
    let c = mesh.hole_counts.iter().find(|c| c.owner == id).expect("row's evaluated hole count");
    (c.cut, c.of)
}

#[test]
fn n6_moves_the_pocket_floor_drill_under_all_three_repeaters() {
    use solid_model::{Axis, PatternKind};
    for op in 0..3 {
        let mut d = reviewed("terrace-command-seed.solid");
        let seed = d.roots().last().unwrap().id;
        let row = match op {
            0 => d.pattern(seed, linear(20., 2)),
            1 => d.mirror_with_mode(seed, Plane3::Yz, 0., true, false),
            _ => d.pattern(seed, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 2 }),
        }
        .unwrap();
        let mut engine = MeshEngine::new();
        let history = d.build_history(row, &mut engine, &|| false).unwrap();
        let built = &history.rows[&row];
        let error = built.failure.as_ref().expect("copy inside higher stock");
        assert!(error.message.contains("begins inside"), "{}", error.message);
        let (report, _) = error.hole_failure.as_deref().unwrap();
        assert_eq!((report.cut, report.of), (1, 2));
        let v = built.mesh.as_ref().unwrap().volume;
        assert!((v - (48000. - 128. - 24. * PI)).abs() < 0.001, "{v}");
    }
}

#[test]
fn n2_checks_the_whole_counterbore_even_when_the_axis_is_on_stock() {
    let d = reviewed("seat-command.solid");
    let m = result(&mut MeshEngine::new(), &d, 3).unwrap();
    assert!((m.volume - (18000. - 2. * PI * (2.25 * 6. + (16. - 2.25) * 2.))).abs() < 0.001, "{}", m.volume);
    assert_eq!(count(&m, 3), (2, 3));
    assert!(m.left_out[0].reason.contains("seat that is not whole"));
}

#[test]
fn n9_lateral_translation_keeps_the_raised_pad_whole() {
    for x in [201000., 1000000.] {
        for height in [0.0002, 0.002] {
            translated_station(x, height);
        }
    }
}

fn translated_station(x: f64, height: f64) {
    let mut d = reviewed("placed-step-0-0.0002.solid");
    d.set_position(1, [x, 10., 0.]);
    d.set_shape(
        2,
        Shape::Box {
            width: 8.,
            height,
            depth: 8.,
        },
    );
    d.set_position(2, [x + 10., 20. + height / 2., -6.]);
    d.set_hole_pick(
        4,
        solid_engine::FacePick {
            point: [x - 10., 20., -6.],
            normal: [0., 1., 0.],
        },
    );
    let mut engine = MeshEngine::new();
    let history = d.build_history(5, &mut engine, &|| false).unwrap();
    let built = &history.rows[&5];
    let why = built.failure.as_ref().expect("second drill should be left out");
    assert!(
        why.message.contains("begins inside"),
        "x={x} step={height}: {why}"
    );
    let (report, _) = why.hole_failure.as_deref().unwrap();
    assert_eq!((report.cut, report.of), (1, 2));
    let mesh = built.mesh.as_ref().expect("the seed body is retained");
    let hand = 48000. + 64. * height - 24. * PI;
    println!(
        "N9 x={x} height={height}: built {} vs {hand}; {}",
        mesh.volume, why.message
    );
    let triangulation_loss = 24. * (PI - 36. * (PI / 36.).sin());
    assert!(
        (mesh.volume - hand).abs() <= triangulation_loss + 0.001,
        "{} vs {hand}",
        mesh.volume
    );
    let axis = [x + 10., 20. + height, -6.];
    assert!(mesh
        .hole_entry(solid_engine::FacePick {
            point: axis,
            normal: [0., 1., 0.]
        })
        .is_some_and(|(_, f)| (f.point[1] - axis[1]).abs() < 1e-7));
}

fn assert_step_volume(doc: &Document, root: ItemId, hand: f64, tolerance: f64) {
    let mut step = solid_engine::StepFile::default();
    step.add("drilled plate", &doc.tagged_solid_of(root).unwrap(), [0.; 3], [0.; 3]).unwrap();
    let text = String::from_utf8(step.finish().unwrap()).unwrap();
    let read = solid_engine::import_step(&text).unwrap();
    assert!(read.omitted.is_empty(), "{:?}", read.omitted);
    let [(_, body)] = read.bodies.as_slice() else { panic!("STEP should contain one solid") };
    assert!((body.volume() - hand).abs() < tolerance, "STEP {} vs {hand}", body.volume());
}

#[test]
fn n3_long_near_coincident_drills_cut_a_measurable_crescent() {
    for (r, h) in [(50., 1000.), (5., 200.)] {
        for spacing in [0.00001, 0.0000011, 0.000001, 0.0003] {
            let mut d = Document::new();
            let stock = add_box(&mut d, [6. * r, h, 6. * r], [0.; 3]);
            let seed = d
                .hole(
                    stock,
                    2. * r,
                    None,
                    solid_engine::FacePick {
                        point: [0., h / 2., 0.],
                        normal: [0., 1., 0.],
                    },
                )
                .unwrap();
            let row = d.pattern(seed, linear(spacing, 2)).unwrap();
            let mesh = result(&mut MeshEngine::new(), &d, row).unwrap();
            let extra = h
                * (2. * r * r * (spacing / (2. * r)).asin()
                    + spacing * (r * r - spacing * spacing / 4.).sqrt());
            assert!(extra > 0.0005);
            let close = spacing < 0.00015;
            assert_eq!(count(&mesh, row), (if close { 1 } else { 2 }, 2));
            if close {
                assert_eq!(mesh.left_out[0].reason, format!("is {spacing:.9} mm from copy 1, closer than two bores can be told apart: it is left out"));
            } else {
                assert!(mesh.left_out.is_empty());
            }
            // A correct count requires both drill axes on the actual B-rep.
            let axes: Vec<_> = (0..mesh.face_info.len())
                .filter_map(|face| mesh.round_face(face))
                .filter(|wall| (wall.diameter - 2. * r).abs() < 1e-9)
                .map(|wall| wall.center[0])
                .collect();
            for x in [0., spacing].into_iter().take(if close { 1 } else { 2 }) {
                assert!(
                    axes.iter().any(|a| (a - x).abs() < spacing / 10.),
                    "{r} x={x}: {axes:?}"
                );
            }
            let hand = 36. * r * r * h - PI * r * r * h - if close { 0. } else { extra };
            println!(
                "r={r} h={h} spacing={spacing}: removed {extra}, built {}, hand {hand}",
                mesh.volume
            );
            assert!((mesh.volume - hand).abs() < 0.0005);
            assert_step_volume(&d, row, hand, 0.0005);
        }
    }
}

#[test]
fn three_overlapping_drills_retain_the_volumes_of_their_exposed_arcs() {
    use solid_model::{Axis, PatternKind};
    for spacing in [0.000001_f64, 0.0000011, 0.00001, 2.] {
        for circular in [false, true] {
            let (r, h) = (50_f64, 1000.);
            let mut doc = Document::new();
            let plate = add_box(&mut doc, [300., h, 300.], [0.; 3]);
            let orbit = spacing / 3_f64.sqrt();
            let at = solid_engine::FacePick { point: [orbit, h / 2., 0.], normal: [0., 1., 0.] };
            let hole = doc.hole(plate, 2. * r, None, at).unwrap();
            let pattern = if circular {
                PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 3 }
            } else {
                linear(spacing, 3)
            };
            let row = doc.pattern(hole, pattern).unwrap();
            let m = result(&mut MeshEngine::new(), &doc, row).unwrap();
            let close=spacing < 0.00015;
            assert_eq!(count(&m, row), (if close {1} else {3}, 3), "circular={circular}, spacing={spacing}");
            let rise = ((r - spacing / 2.) * (r + spacing / 2.)).sqrt();
            let area = if close {PI*r*r} else if circular {
                // Equilateral triangle of the three outer crossings plus its circular segments.
                let circumradius = rise + orbit / 2.;
                let angle = 5. * PI / 3. - 2. * (spacing / (2. * r)).acos();
                3. * 3_f64.sqrt() * circumradius.powi(2) / 4. + 1.5 * r * r * (angle - angle.sin())
            } else {
                PI * r * r + 2. * (2. * r * r * (spacing / (2. * r)).asin() + spacing * rise)
            };
            let hand = 90000. * h - h * area;
            assert!(
                (m.volume - hand).abs() < 0.001,
                "circular={circular} spacing={spacing}: {} vs {hand}",
                m.volume
            );
            let point = [-150., 0., 0.];
            let side = m.face_at(point, [-1., 0., 0.]).unwrap() as usize;
            assert_eq!(m.face_name(side).expect("retained stock face").faces[0].item, plate);
            assert_step_volume(&doc, row, hand, 0.001);
        }
    }
}

#[test]
fn the_volume_bound_and_measure_include_the_counterbore_and_the_conical_seat() {
    let mut table = Table::default();
    close_seat_volumes(&mut table);
    table.finish(9);
}

fn close_seat_volumes(table: &mut Table) {
    for seat in [Seat::Simple, Seat::Counterbore, Seat::Countersink] {
        for spacing in [0.000001, 0.0001, 0.0003] {
            table.cell(format!("seat volume {seat:?} {spacing}"), || {
                let mut d = Document::new();
                let stock = add_box(&mut d, [80., 12., 40.], [0.; 3]);
                let mut e = MeshEngine::new();
                let seed = station_seed(&mut d, &mut e, stock, Seed::Legacy, &[0.], seat, Depth::Blind);
                let pattern = d.pattern(seed, linear(spacing, 2)).unwrap();
                let history = d.build_history(pattern, &mut e, &|| false).unwrap();
                let row = &history.rows[&pattern];
                if spacing < 0.00015 {
                    let mesh = row.mesh.as_ref().unwrap();
                    let hand = 38400. - (5. * PI * 2.25 + seat.extra());
                    assert!((mesh.volume - hand).abs() < 0.0005, "{} vs {hand}", mesh.volume);
                    let count = mesh.hole_counts.iter().find(|c| c.owner == pattern).unwrap();
                    let left = &mesh.left_out;
                    assert_eq!((count.cut, count.of), (1, 2));
                    assert!(left[0].reason.contains("closer than two bores can be told apart"));
                    assert!(!left[0].reason.contains("removes nothing more"));
                } else {
                    assert!(row.failure.is_none(), "{seat:?}: {:?}", row.reason());
                    let m = row.mesh.as_ref().unwrap();
                    assert_eq!(count(m, pattern), (2, 2));
                    // The first-order swept strip is the integral of the diameter
                    // through the shaft and its seat. The omitted cubic term is
                    // below 1e-11 mm³ at the largest separation in this test.
                    let per_mm = match seat {
                        Seat::Counterbore => 2. * 8. + 3. * 3.,
                        Seat::Countersink => 2.5 * 5.5 + 2.5 * 3.,
                        _ => 5. * 3.,
                    };
                    let hand = 38400. - (5. * PI * 2.25 + seat.extra()) - spacing * per_mm;
                    eprintln!(
                        "seat {seat:?} {spacing}: {:?} {} vs {hand}",
                        m.approximation_reason(),
                        m.volume
                    );
                    assert!((m.volume - hand).abs() < 0.0005);
                }
            });
        }
    }
}

#[test]
fn overlapping_large_seats_retain_their_own_exposed_material() {
    use solid_engine::{FacePick, HoleShape};
    for shape in [
        HoleShape::Counterbore { diameter: 200., depth: 300. },
        HoleShape::Countersink { diameter: 200., angle: 90. },
    ] {
        for spacing in [0.000001, 0.00001, 0.0001, 0.001, 0.1, 2.] {
            let mut doc = Document::new();
            let stock = add_box(&mut doc, [400., 1000., 400.], [0.; 3]);
            let seed =
                doc.hole(stock, 100., None, FacePick { point: [0., 500., 0.], normal: [0., 1., 0.] }).unwrap();
            doc.set_hole_spec(seed, solid_model::HoleSpec { shape, tapped: false, size: None }, 100., None);
            let row = doc.pattern(seed, linear(spacing, 2)).unwrap();
            let m = result(&mut MeshEngine::new(), &doc, row).unwrap();
            let head = match shape {
                HoleShape::Counterbore { .. } => 300. * PI * (10000. - 2500.),
                _ => 50. * PI * ((10000. + 5000. + 2500.) / 3. - 2500.),
            };
            // Exact swept area of each disk at separation d. Integrate through
            // the frustum with Simpson's rule; curvature is smooth over this interval.
            let crescent = |r: f64| {
                2. * r * r * (spacing / (2. * r)).asin() + spacing * (r * r - spacing * spacing / 4.).sqrt()
            };
            let extra = match shape {
                HoleShape::Counterbore { .. } => 700. * crescent(50.) + 300. * crescent(100.),
                _ => {
                    950. * crescent(50.)
                        + (0..=100)
                            .map(|i| {
                                (if i == 0 || i == 100 {
                                    1.
                                } else if i % 2 == 0 {
                                    2.
                                } else {
                                    4.
                                }) * crescent(50. + 0.5 * f64::from(i))
                            })
                            .sum::<f64>()
                            / 6.
                }
            };
            let hand = 160000000. - 2500000. * PI - head - if spacing < 0.00015 {0.} else {extra};
            println!("{shape:?}, spacing {spacing}: {} against {hand} {:?}", m.volume, m.approximation_reason());
            assert_eq!(count(&m, row), (if spacing < 0.00015 {1} else {2}, 2));
            let shown = m.shown_volume(0.);
            println!("display volume {} error {} shown {}", shown.value, shown.error, shown.shown());
            assert_step_volume(&doc, row, hand, 0.0005);
        }
    }
}

#[test]
fn n1_counts_every_point_of_every_position_including_the_seed() {
    for (spacing, n, cut, missing) in
        [(14., 3, 5, vec![(2, 2)]), (14., 4, 5, vec![(2, 2), (3, 1), (3, 2)]), (20., 3, 4, vec![(2, 1), (2, 2)])]
    {
        let mut d = reviewed("multi-ui.solid");
        d.set_pattern(4, linear(spacing, n));
        let mesh = result(&mut MeshEngine::new(), &d, 4).unwrap();
        assert_eq!(count(&mesh, 4), (cut, 2 * n));
        assert_eq!(mesh.left_out.iter().map(|c| (c.slot, c.point.unwrap())).collect::<Vec<_>>(), missing);
        assert!((mesh.volume - (24000. - f64::from(cut) * 80. * PI)).abs() < 0.001);
    }
}

#[test]
fn n4_legacy_hole_row_and_fillet_agree() {
    let d = reviewed("nested-0-1.solid");
    let mut e = MeshEngine::new();
    let m = result(&mut e, &d, 3).unwrap();
    assert_eq!(count(&m, 3), (3, 4));
    assert!((m.volume - 22303.540).abs() < 0.001);
    let m = result(&mut e, &d, 4).unwrap();
    assert!((m.volume - 22277.788).abs() < 0.001);
}

#[test]
fn a_repeater_retries_every_nominal_drill_including_a_missed_seed_station() {
    for seed in [Seed::Pick, Seed::OnePoint, Seed::TwoPoints, Seed::Legacy] {
        let mut d = Document::new();
        let stock = add_box(&mut d, [40., 12., 40.], [0.; 3]);
        let zs: &[f64] = if seed == Seed::TwoPoints { &[-8., 8.] } else { &[0.] };
        let mut e = MeshEngine::new();
        let hole = station_seed(&mut d, &mut e, stock, seed, zs, Seat::Simple, Depth::Blind);
        // The omitted fourth axis at 23 mirrors to -17.
        let inner = d.pattern(hole, linear(13., 4)).unwrap();
        let outer = d.mirror_with_mode(inner, Plane3::Yz, 3., true, false).unwrap();
        let mesh = result(&mut e, &d, outer).unwrap();
        // x = -16,-3,10,23 -> 22,9,-4,-17. The first mirrored copy is also
        // off the part. All three accepted pairs overlap by one millimetre.
        let k = zs.len() as u32;
        assert_eq!(count(&mesh, outer), (6 * k, 8 * k), "{seed:?}");
        let r = 1.5_f64;
        let crescent = 2. * r * r * (0.5 / r).asin() + (r * r - 0.25).sqrt();
        let hand = 19200. - f64::from(k) * 15. * (PI * r * r + crescent);
        assert!((mesh.volume - hand).abs() < 0.001, "{seed:?}: {} vs {hand}", mesh.volume);
        assert_eq!(mesh.left_out.iter().filter(|c| c.owner == outer).count(), 2 * zs.len());
    }
}

#[test]
fn an_omitted_row_still_supplies_its_nominal_drills_to_a_later_repeater() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = add_box(&mut doc, [40., 12., 40.], [0.; 3]);
    let seed = station_seed(&mut doc, &mut engine, stock, Seed::Legacy, &[0.], Seat::Simple, Depth::Blind);
    // The inner row's x=24 misses. Its mirror at -18 cuts. The mirror of the seed (-16) misses at 22.
    let inner = doc.pattern(seed, linear(40., 2)).unwrap();
    let outer = doc.mirror_with_mode(inner, Plane3::Yz, 3., true, false).unwrap();
    let r = 1.5_f64;
    let extra_area = 2. * r * r * (1. / r).asin() + 2. * (r * r - 1.).sqrt();
    let expected = 19200. - 5. * (PI * r * r + extra_area);
    let mesh = result(&mut engine, &doc, outer).unwrap();
    assert_eq!(count(&mesh, outer), (2, 4));
    assert!((mesh.volume - expected).abs() < 0.001);
    let fillet = doc.fillet(outer, 1., vec![[20., 6., 0.]]).unwrap();
    let history = doc.build_history(fillet, &mut engine, &|| false).unwrap();
    assert_eq!(history.rows[&inner].failure.as_ref().unwrap().hole_failure.as_ref().unwrap().0.cut, 1);
    for (id, volume) in [(outer, expected), (fillet, expected - 40. * (1. - PI / 4.))] {
        let row = &history.rows[&id];
        assert!(row.failure.is_none(), "{id}: {:?}", row.reason());
        let body = row.mesh.as_ref().unwrap();
        assert_eq!(count(body, outer), (2, 4));
        assert!((body.volume - volume).abs() < 0.001, "{id}: {} versus {volume}", body.volume);
    }
}

#[test]
fn designers_sheave_repeats_three_of_four_to_the_first_void() {
    let d = Document::from_json(include_str!(
        "../../../docs/notes/2026-12-03/review-l-probes/win/sheave-pattern.solid"
    ))
    .unwrap();
    let id = d.roots().last().unwrap().id;
    let m = result(&mut MeshEngine::new(), &d, id).unwrap();
    assert_eq!(count(&m, id), (3, 4));
    assert!((m.volume - 53772.33).abs() < 0.005, "{}", m.volume);
}

#[test]
fn n2_a_partial_seat_preserves_the_other_bores_and_sinks_at_the_first_void() {
    for slot in [false, true] {
        for seat in [Seat::Counterbore, Seat::Countersink] {
            let mut d = Document::new();
            let plate = add_box(&mut d, [60., 12., 40.], [0.; 3]);
            let tunnel = add_box(&mut d, [68., 2., 20.], [0., -1., 0.]);
            let mut stock = d.combine(CombineMode::Cut, &[plate, tunnel]).unwrap();
            if slot {
                let cut = add_box(&mut d, [2., 4., 40.], [28., 6., 0.]);
                stock = d.combine(CombineMode::Cut, &[stock, cut]).unwrap();
            }
            let hole = d
                .hole(stock, 3., None, solid_engine::FacePick { point: [0., 6., 0.], normal: [0., 1., 0.] })
                .unwrap();
            d.set_hole_spec(hole, seat.spec(), 3., None);
            d.set_hole_to_next(hole, true);
            let row = d.pattern(hole, linear(if slot { 12.5 } else { 14. }, 3)).unwrap();
            let m = result(&mut MeshEngine::new(), &d, row).unwrap();
            let hand = 26400. - if slot { 160. } else { 0. } - 2. * (6. * 2.25 * PI + seat.extra());
            assert_eq!(count(&m, row), (2, 3));
            assert!(m.left_out[0].reason.contains("seat that is not whole"));
            assert!((m.volume - hand).abs() < 0.001, "{seat:?} slot={slot}: {} vs {hand}", m.volume);
        }
    }
}

// All coordinates below are in the unplaced stock. A transverse tunnel supplies a
// real first void. The left top edge is outside every drill and is always 40 mm long.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seed {
    Pick,
    OnePoint,
    TwoPoints,
    Legacy,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Station {
    Face,
    Lower,
    Higher,
    Pocket,
    Edge,
    Slot,
    LargerBore,
    SmallerBore,
    Outside,
    Seed,
}
use solid_model::HoleKind as Seat;

const SEEDS: [Seed; 4] = [Seed::Pick, Seed::OnePoint, Seed::TwoPoints, Seed::Legacy];
const STATIONS: [Station; 10] = [
    Station::Face,
    Station::Lower,
    Station::Higher,
    Station::Pocket,
    Station::Edge,
    Station::Slot,
    Station::LargerBore,
    Station::SmallerBore,
    Station::Outside,
    Station::Seed,
];

trait TestSeat {
    fn spec(self) -> solid_model::HoleSpec;
    fn extra(self) -> f64;
}

impl TestSeat for Seat {
    fn spec(self) -> solid_model::HoleSpec {
        use solid_engine::HoleShape::*;
        solid_model::HoleSpec {
            size: (self == Seat::Tapped).then(|| solid_model::Metric::named("M3.5").unwrap()),
            tapped: self == Seat::Tapped,
            shape: match self {
                Seat::Simple | Seat::Tapped => Straight,
                Seat::Counterbore => Counterbore { diameter: 8., depth: 2. },
                Seat::Countersink => Countersink { diameter: 8., angle: 90. },
            },
        }
    }
    fn extra(self) -> f64 {
        match self {
            Self::Counterbore => PI * (16. - 2.25) * 2.,
            Self::Countersink => PI * 2.5 * ((16. + 6. + 2.25) / 3. - 2.25),
            _ => 0.,
        }
    }
}

fn station_stock(d: &mut Document, station: Station, zs: &[f64]) -> (ItemId, f64) {
    use Station::*;
    let plate = add_box(d, [80., 12., 40.], [0.; 3]);
    let tunnel = add_box(d, [84., 2., 32.], [0., -1., 0.]);
    let mut stock = d.combine(CombineMode::Cut, &[plate, tunnel]).unwrap();
    let mut volume = 80. * (40. * 12. - 32. * 2.);
    let mut block = |size, at, mode, change| {
        let tool = add_box(d, size, at);
        stock = d.combine(mode, &[stock, tool]).unwrap();
        volume += change;
    };
    match station {
        Face | Seed => (),
        Lower => block([16., 4., 42.], [16., 6., 0.], CombineMode::Cut, -16. * 2. * 40.),
        Higher => block([16., 4., 40.], [16., 6., 0.], CombineMode::Union, 16. * 2. * 40.),
        Pocket => block([16., 6., 32.], [16., 6., 0.], CombineMode::Cut, -16. * 3. * 32.),
        Edge => block([24., 20., 42.], [30., 0., 0.], CombineMode::Cut, -22. * (12. * 40. - 2. * 32.)),
        Slot => block([2., 4., 42.], [19., 6., 0.], CombineMode::Cut, -2. * 2. * 40.),
        Outside => block([44., 20., 42.], [30., 0., 0.], CombineMode::Cut, -32. * (12. * 40. - 2. * 32.)),
        LargerBore | SmallerBore => {
            let r = if station == LargerBore { 6. } else { 0.75 };
            for &z in zs {
                let tool = cylinder(d, r, 20.);
                d.set_position(tool, [16., 0., z]);
                stock = d.combine(CombineMode::Cut, &[stock, tool]).unwrap();
                volume -= PI * r * r * 10.;
            }
        }
    }
    (stock, volume)
}

fn station_seed(
    d: &mut Document,
    e: &mut MeshEngine,
    stock: ItemId,
    seed: Seed,
    zs: &[f64],
    seat: Seat,
    depth: Depth,
) -> ItemId {
    let blind = (depth == Depth::Blind).then_some(5.);
    let face = solid_engine::FacePick { point: [-16., 6., zs[0]], normal: [0., 1., 0.] };
    let hole = match seed {
        Seed::OnePoint | Seed::TwoPoints => {
            let sketch = d.add_sketch_placed(solid_engine::Plane::Xz, [0., 6., 0.], [0.; 3]).unwrap();
            for &z in zs {
                d.sketch_add_point(sketch, [-16., -z], &[]).unwrap();
            }
            d.hole_at_sketch_points(stock, sketch, seat.spec(), 3., blind).unwrap()
        }
        Seed::Pick | Seed::Legacy => {
            let hole = d.hole(stock, 3., blind, face).unwrap();
            d.set_hole_spec(hole, seat.spec(), 3., blind);
            if seed == Seed::Pick {
                let mesh = build(e, d, stock);
                let index = mesh.face_at(face.point, face.normal).unwrap() as usize;
                let mut name = mesh.face_name(index).unwrap().clone();
                name.set_anchor(face.point);
                d.set_pick_names(hole, vec![Some(name)]);
            }
            hole
        }
    };
    if depth == Depth::Next {
        assert!(d.set_hole_to_next(hole, true));
    }
    hole
}

fn station_cut(s: Station, seat: Seat, depth: Depth) -> Option<f64> {
    use Station::*;
    let full = match depth {
        Depth::Blind => 5.,
        Depth::ThroughAll => 10.,
        Depth::Next => 6.,
    };
    let lower = match s {
        Lower => 2.,
        Pocket => 3.,
        _ => 0.,
    };
    if matches!(s, Higher | Outside | LargerBore | Seed)
        || seat.extra() > 0. && matches!(s, Lower | Pocket | Edge | Slot | SmallerBore)
    {
        return None;
    }
    let area = PI * (2.25 - if s == SmallerBore { 0.75 * 0.75 } else { 0. });
    Some(area * (full - lower) + seat.extra())
}

fn station_case(
    e: &mut MeshEngine,
    seed: Seed,
    seat: Seat,
    depth: Depth,
    station: Station,
    repeat: FlatRepeater,
    fillet: bool,
) -> Result<(), String> {
    use solid_model::{Axis, PatternKind};
    let mut d = Document::new();
    let zs: &[f64] = if seed == Seed::TwoPoints { &[-8., 8.] } else { &[0.] };
    let (stock, v) = station_stock(&mut d, station, zs);
    let hole = station_seed(&mut d, e, stock, seed, zs, seat, depth);
    let on_seed = station == Station::Seed;
    let row = match repeat {
        FlatRepeater::Linear3 => d.pattern(
            hole,
            if on_seed { PatternKind::Linear { axis: Axis::Y, spacing: 1., count: 2 } } else { linear(32., 2) },
        ),
        FlatRepeater::Circular2 => d.pattern(
            hole,
            PatternKind::Circular {
                axis: Axis::Y,
                center: [if on_seed { -16. } else { 0. }, 0., 0.],
                angle: 360.,
                count: 2,
            },
        ),
        FlatRepeater::Mirror => d.mirror_with_mode(hole, Plane3::Yz, if on_seed { -16. } else { 0. }, true, false),
        FlatRepeater::SketchPoints => unreachable!("a point of the original Hole is a seed"),
    }
    .unwrap();
    let n = zs.len() as u32;
    let extra = station_cut(station, seat, depth);
    let wanted = n + if extra.is_some() { n } else { 0 };
    let volume = v - f64::from(n) * (station_cut(Station::Face, seat, depth).unwrap() + extra.unwrap_or_default());
    {
        let root = if fillet { d.fillet(row, 1., vec![[-40., 6., 0.]]).unwrap() } else { row };
        let recipe = d.tagged_solid_of(root).unwrap();
        let (body, report) = match e.build_within(&recipe, CPU) {
            Ok(m) => {
                let report = m.hole_counts.iter().find(|r| r.owner == row).copied().ok_or("missing row count")?;
                (m, report)
            }
            Err(err) => {
                let history = d.build_history(root, e, &|| false).ok_or("no history")?;
                let failure =
                    history.rows[&row].failure.as_ref().ok_or_else(|| format!("unexpected failure: {err}"))?;
                let (report, _) = failure.hole_failure.as_deref().ok_or_else(|| failure.message.clone())?;
                if history.omitted.contains(&root) && root != row {
                    return Err(format!("fillet failed: {:?}", history.rows[&root].reason()));
                }
                (history.rows[&root].mesh.clone().ok_or("no surviving part")?, *report)
            }
        };
        let hand = volume - if fillet { 40. * (1. - PI / 4.) } else { 0. };
        if !body.exact || (body.volume - hand).abs() > 0.001 || (report.cut, report.of) != (wanted, 2 * n) {
            return Err(format!(
                "fillet={fillet}: built {} vs {hand}, {report:?} vs {wanted}/{}, {:?}",
                body.volume,
                2 * n,
                body.approximation_reason()
            ));
        }
    }
    Ok(())
}

/// The collinear overlap and tangency cases from review N. A midpoint splits two
/// equal circles into the portions closest to each centre. Integrate their chords
/// between those midpoints, clipped to the plate, independently of the engine.
fn overlapping_rows_and_tangencies(table: &mut Table) {
    let mut cells = Vec::new();
    for count in [3, 5, 8] {
        for spacing in [0.25, 1., 4.25, 7.8, 10.5, 13.99, 14., 14.01, 18.25, 23.5] {
            cells.push((7., spacing, count, -24., 7.));
        }
    }
    for spacing in [0.009, 0.09, 0.9, 3.9, 8.49, 8.5, 8.51, 10.] {
        for start in [4., 28.] {
            cells.push((4.25, spacing, 4, start, 20.));
        }
    }
    for &(radius, spacing, count, start, depth) in &cells {
        table.cell(
            format!("overlap r={radius} spacing={spacing} n={count} at={start}"),
            || {
                let sector = |x: f64| {
                    x * (radius * radius - x * x).max(0.).sqrt() + radius * radius * (x / radius).asin()
                };
                let area = |n: u32| {
                    (0..n)
                        .map(|i| {
                            let x = start + f64::from(i) * spacing;
                            let low = (-40. - x)
                                .max(-radius)
                                .max(if i == 0 { -radius } else { -spacing / 2. });
                            let high =
                                (40. - x)
                                    .min(radius)
                                    .min(if i + 1 == n { radius } else { spacing / 2. });
                            if high > low {
                                sector(high) - sector(low)
                            } else {
                                0.
                            }
                        })
                        .sum::<f64>()
                };
                let holes = (1..=count)
                    .filter(|&n| depth * (area(n) - area(n - 1)) >= 0.0005)
                    .count() as u32;
                let hand = 64000. - depth * area(count);
                let mut d = Document::new();
                let stock = add_box(&mut d, [80., 20., 40.], [0.; 3]);
                let seed = d
                    .hole(
                        stock,
                        2. * radius,
                        Some(depth),
                        solid_engine::FacePick {
                            point: [start, 10., 0.],
                            normal: [0., 1., 0.],
                        },
                    )
                    .unwrap();
                let row = d.pattern(seed, linear(spacing, count)).unwrap();
                let history = d.build_history(row, &mut MeshEngine::new(), &|| false).unwrap();
                let built = &history.rows[&row];
                let mesh = built.mesh.as_ref().unwrap();
                let measured = mesh.shown_volume(0.);
                let report = built
                    .failure
                    .as_ref()
                    .and_then(|e| e.hole_failure.as_deref())
                    .map(|(c, _)| *c)
                    .or_else(|| mesh.hole_counts.iter().find(|c| c.owner == row).copied())
                    .unwrap();
                assert_eq!(
                    (report.cut, report.of),
                    (holes, count),
                    "radius {radius}, spacing {spacing}, start {start}, depth {depth}"
                );
                assert!(
                    (measured.value - hand).abs() <= measured.error.max(0.001),
                    "radius {radius}, spacing {spacing}, count {count}, start {start}: {:?} vs {hand}",
                    measured
                );
            },
        );
    }
}

#[derive(Default)]
struct Table {
    cells: usize,
    wrong: Vec<String>,
}

impl Table {
    fn cell(&mut self, name: String, check: impl FnOnce()) {
        self.cells += 1;
        if let Err(err) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(check)) {
            let reason = err
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| err.downcast_ref::<&str>().copied())
                .unwrap_or("cell panicked");
            self.wrong.push(format!("{name}: {reason}"));
        }
    }

    fn product(&mut self, name: &str, expected: usize, generate: fn(&mut Table)) {
        let start = self.cells;
        generate(self);
        let actual = self.cells - start;
        if actual != expected {
            self.wrong.push(format!("{name}: generated {actual} of {expected} cells"));
        }
    }

    fn finish(mut self, expected: usize) {
        if self.cells != expected {
            self.wrong.push(format!("whole table: generated {} of {expected} cells", self.cells));
        }
        println!("{} repeated Hole cells", self.cells);
        assert!(
            self.wrong.is_empty(),
            "{} of {} cells failed:\n{}",
            self.wrong.len(),
            self.cells,
            self.wrong.join("\n")
        );
    }
}

#[test]
fn repeated_drill_table() {
    let mut table = Table::default();
    overlapping_rows_and_tangencies(&mut table);
    table.product("round stock", CASES.len() * DEPTHS.len(),
        every_place_a_repeated_hole_lands_under_every_repeater_and_depth_rule);
    table.product("flat stock", HOLE_TYPES.len() * FLAT_PLACES.len() * FLAT_REPEATERS.len() * DEPTHS.len(),
        every_place_a_repeated_hole_on_a_flat_face_lands_under_every_repeater_and_depth_rule);
    table.product("turned plate", HOLE_TYPES.len() * TURN_AXES.len() * TURNS.len() * FLAT_REPEATERS.len() * 2,
        every_copy_on_its_seeds_face_of_a_plate_turned_by_a_hair_is_drilled_from_that_face);
    table.product("coincident drills", 2 * COINCIDING.len() * DEPTHS.len(),
        copies_that_land_where_an_earlier_one_has_cut_remove_nothing_more_and_are_not_counted);
    table.product("inside faces", INSIDE.len() * 2,
        a_hole_on_an_inside_face_repeated_onto_the_opposite_face_cuts_there);
    for station in STATIONS {
        for depth in DEPTHS {
            for seat in Seat::ALL {
                for seed in SEEDS {
                    let mut e = MeshEngine::new();
                    for repeat in FLAT_REPEATERS
                        .into_iter()
                        .filter(|r| *r != FlatRepeater::SketchPoints)
                    {
                        for fillet in [false, true] {
                            table.cell(
                                format!("{seed:?} {seat:?} {depth:?} {repeat:?} {station:?} fillet={fillet}"),
                                || {
                                    station_case(&mut e, seed, seat, depth, station, repeat, fillet).unwrap();
                                },
                            );
                        }
                    }
                }
            }
        }
    }
    for x in [201000., 1000000.] {
        for height in [0.0002, 0.002] {
            table.cell(format!("translated higher station x={x}, step={height}"), || {
                translated_station(x, height)
            });
        }
    }
    table.cell("legacy row inspected inside Fillet".into(), || {
        let d = reviewed("nested-0-1.solid");
        let nested = d.nested_body_recipe(3, &Default::default()).unwrap();
        let m = MeshEngine::new().build_within(&nested, CPU).unwrap();
        assert_eq!(count(&m, 3), (3, 4));
        assert!((m.volume - 22303.540).abs() < 0.001);
    });
    review_r::missed_sketch_point_in_a_pattern(&mut table);
    review_r::round_seats(&mut table);
    review_r::close_bores(&mut table);
    close_seat_volumes(&mut table);
    table.finish(3738);
}
