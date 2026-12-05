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

const CPU: Duration = Duration::from_secs(300);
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
        (OnSeed, _, _) => vec![its_copy(&lands_on(seed))],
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
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            let words = left.iter().map(|c| c.reason.clone()).collect();
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), words)
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), vec![reason])
        }
    }
}

#[test]
fn every_place_a_repeated_hole_lands_under_every_repeater_and_depth_rule() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for &(place, repeater) in &CASES {
        for depth in DEPTHS {
            count += 1;
            let (got, words) = case(place, repeater, depth);
            let want = expected(place, repeater, depth);
            let said = expected_words(place, repeater, depth);
            let line = format!("{place:?} {repeater:?} {depth:?}: {got:?} (hand {want:?}): {words:?} (said {said:?})");
            println!("{line}");
            // Within 0.001 mm3: the kernel fits the edges where the drills cross the hub
            // (v0.33.14). The words, whole, for every cell.
            let right = words == said && match (&got, &want) {
                (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                _ => false,
            };
            if !right { wrong.push(line); }
        }
    }
    assert_eq!(count, CASES.len() * DEPTHS.len());
    assert!(wrong.is_empty(), "{} of {count} cells:\n{}", wrong.len(), wrong.join("\n"));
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
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            let words = left.iter().map(|c| c.reason.clone()).collect();
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), left.iter().map(|c| c.of).collect(), words)
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), vec![], vec![reason])
        }
    }
}

#[test]
fn every_place_a_repeated_hole_on_a_flat_face_lands_under_every_repeater_and_depth_rule() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for kind in HOLE_TYPES {
        for place in FLAT_PLACES {
            for repeater in FLAT_REPEATERS {
                for depth in DEPTHS {
                    count += 1;
                    let (got, of, words) = flat_case(kind, place, repeater, depth);
                    let (want, row_of) = flat_expected(kind, place, repeater, depth);
                    let said = flat_words(kind, place, repeater, depth);
                    let line = format!("{kind:?} {place:?} {repeater:?} {depth:?}: {got:?} of {of:?} (hand {want:?} of {row_of}): {words:?} (said {said:?})");
                    println!("{line}");
                    let right = words == said && match (&got, &want) {
                        (Want::Built(v, left), Want::Built(hand, hand_left)) =>
                            (v - hand).abs() <= 1e-3 && left == hand_left && of.iter().all(|&n| n == row_of),
                        (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                        _ => false,
                    };
                    if !right { wrong.push(line); }
                }
            }
        }
    }
    assert_eq!(count, HOLE_TYPES.len() * FLAT_PLACES.len() * FLAT_REPEATERS.len() * DEPTHS.len());
    assert!(wrong.is_empty(), "{} of {count} cells:\n{}", wrong.len(), wrong.join("\n"));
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
            let left: Vec<_> = built.left_out.iter().map(|c| c.reason.clone()).collect();
            (if built.exact { Ok(built.volume) } else { Err(format!("not exact: {:?}", built.approximation_reason())) }, hand, left.join("; "))
        }
        Err(e) => (Err(e.message), hand, String::new()),
    }
}

#[test]
fn every_copy_on_its_seeds_face_of_a_plate_turned_by_a_hair_is_drilled_from_that_face() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for kind in HOLE_TYPES {
        for axis in TURN_AXES {
            for degrees in TURNS {
                for repeater in FLAT_REPEATERS {
                    for depth in [Depth::Blind, Depth::ThroughAll] {
                        count += 1;
                        let (got, hand, left) = turned_case(kind, axis, degrees, repeater, depth);
                        let line = format!("{kind:?} turned {degrees} about {axis:?} {repeater:?} {depth:?}: {got:?} (hand {hand}) {left}");
                        println!("{line}");
                        if !(got.as_ref().is_ok_and(|v| (v - hand).abs() <= 1e-3) && left.is_empty()) { wrong.push(line); }
                    }
                }
            }
        }
    }
    assert_eq!(count, HOLE_TYPES.len() * TURN_AXES.len() * TURNS.len() * FLAT_REPEATERS.len() * 2);
    assert!(wrong.is_empty(), "{} of {count} cells:\n{}", wrong.len(), wrong.join("\n"));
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

const MORE: &str = "has already cut, and removes nothing more";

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
    let on = |name: &str| format!("lands where {name} {MORE}");
    match arrangement {
        GridOnFirst => (Want::Built(24000. - 3. * one, vec![LeftOutKind::Coincides; 3]), (3, 6),
            vec![on("Hole 1"), on("Hole copy 2"), on("Hole copy 3")]),
        CopyOnSeed | MirrorOnSeed => (Want::Fails("", 24000. - one), (1, 2),
            vec![format!("makes nothing: its copy, Hole copy 2, {}", on("Hole 1"))]),
        AboutItsAxis => (Want::Fails("", 24000. - one), (1, 4),
            vec![format!("makes nothing: none of its 3 copies cuts: the first, Hole copy 2, {}", on("Hole 1"))]),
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
            let of = coinciding_expected(kind, arrangement, depth).1 .1;
            let counted = (of - left.len() as u32, left.first().map_or(of, |c| c.of));
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), counted, left.iter().map(|c| c.reason.clone()).collect())
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            let of = coinciding_expected(kind, arrangement, depth).1 .1;
            (Want::Fails("", passed), (1, of), vec![reason])
        }
    }
}

#[test]
fn copies_that_land_where_an_earlier_one_has_cut_remove_nothing_more_and_are_not_counted() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for kind in [HoleType::Simple, HoleType::Counterbore] {
        for arrangement in COINCIDING {
            for depth in DEPTHS {
                count += 1;
                let (got, counted, words) = coinciding_case(kind, arrangement, depth);
                let (want, hand_counted, hand_words) = coinciding_expected(kind, arrangement, depth);
                let line = format!("{kind:?} {arrangement:?} {depth:?}: {got:?} {counted:?} {words:?} (hand {want:?} {hand_counted:?} {hand_words:?})");
                println!("{line}");
                let right = words == hand_words && counted == hand_counted && match (&got, &want) {
                    (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                    (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                    _ => false,
                };
                if !right { wrong.push(line); }
            }
        }
    }
    assert_eq!(count, 2 * COINCIDING.len() * DEPTHS.len());
    assert!(wrong.is_empty(), "{} of {count} cells:\n{}", wrong.len(), wrong.join("\n"));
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
        OnSeed => (Want::Fails("", stock - one), (1, 2), vec![its_copy(&lands_on("Hole 1"))]),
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
    let of = inside_expected(place, repeater, depth).1 .1;
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(built) => {
            assert!(built.exact, "{:?}", built.approximation_reason());
            let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
            let counted = (of - left.len() as u32, left.first().map_or(of, |c| c.of));
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), counted, left.iter().map(|c| c.reason.clone()).collect())
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), (1, of), vec![reason])
        }
    }
}

#[test]
fn a_hole_on_an_inside_face_repeated_onto_the_opposite_face_cuts_there() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for &(place, repeater) in &INSIDE {
        for depth in [Depth::Blind, Depth::ThroughAll] {
            count += 1;
            let (got, counted, words) = inside_case(place, repeater, depth);
            let (want, hand_counted, hand_words) = inside_expected(place, repeater, depth);
            let line = format!("{place:?} {repeater:?} {depth:?}: {got:?} {counted:?} {words:?} (hand {want:?} {hand_counted:?} {hand_words:?})");
            println!("{line}");
            let right = words == hand_words && counted == hand_counted && match (&got, &want) {
                (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                (Want::Fails(_, v), Want::Fails(_, hand)) => (v - hand).abs() <= 1e-3,
                _ => false,
            };
            if !right { wrong.push(line); }
        }
    }
    assert_eq!(count, INSIDE.len() * 2);
    assert!(wrong.is_empty(), "{} of {count} cells:\n{}", wrong.len(), wrong.join("\n"));
}
