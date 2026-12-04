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
    /// None of the repeater's copies cuts: it fails with these words, and passes on its seed's
    /// body, of this volume.
    Fails(&'static str, f64),
}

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
        (Solid | LargerHole | Pocket | SmallerHole, Circular4, ThroughAll) => built(4. * w(r) - taken, vec![]),
        (Solid | LargerHole | Pocket | SmallerHole, Mirror, ThroughAll) => built(2. * w(r) - taken, vec![]),
        (LargerHole, Circular4, Blind) => built(3. * one, vec![LeftOutKind::InVoid]),
        (LargerHole, Circular4, Next) => built(3. * one, vec![LeftOutKind::InVoid]),
        (LargerHole, Mirror, _) => Want::Fails("lands in the wall of Hole 1", seed),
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
        // A copy on its seed cuts what its seed cuts, both counted: the part is the seed's.
        (OnSeed, _, _) => built(one, vec![]),
        other => unreachable!("{other:?}"),
    }
}

/// What was built: the row's volume and what it left out, or its failure's words and the
/// volume of the body its history passes on (its seed's).
fn case(place: Place, repeater: Repeater, depth: Depth) -> (Want, String) {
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
            let words = left.iter().map(|c| c.reason.clone()).collect::<Vec<_>>().join("; ");
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), words)
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), reason)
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
            let line = format!("{place:?} {repeater:?} {depth:?}: {got:?} (hand {want:?}): {words}");
            println!("{line}");
            // Within 0.001 mm3: the kernel fits the edges where the drills cross the hub
            // (v0.33.14).
            let right = match (&got, &want) {
                (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                (Want::Fails(_, v), Want::Fails(said, hand)) =>
                    (v - hand).abs() <= 1e-3 && words.contains("makes nothing") && words.contains(said),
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

fn add_box(doc: &mut Document, size: [f64; 3], at: P3) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    doc.set_position(id, at);
    id
}

/// What was built: the row's volume, what it left out and of how many, or its failure's words
/// and the body it passes on.
fn flat_case(kind: HoleType, place: FlatPlace, repeater: FlatRepeater, depth: Depth) -> (Want, Vec<u32>, String) {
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
            let words = left.iter().map(|c| c.reason.clone()).collect::<Vec<_>>().join("; ");
            (Want::Built(built.volume, left.iter().map(|c| c.kind).collect()), left.iter().map(|c| c.of).collect(), words)
        }
        Err(error) => {
            let history = doc.build_history(row, &mut engine, &|| false).unwrap();
            let reason = history.rows[&row].reason().unwrap_or(&error.message).to_owned();
            let passed = history.rows[&seed].mesh.as_ref().filter(|_| history.omitted.contains(&row)).map_or(0., |m| m.volume);
            (Want::Fails("", passed), vec![], reason)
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
                    let line = format!("{kind:?} {place:?} {repeater:?} {depth:?}: {got:?} of {of:?} (hand {want:?} of {row_of}): {words}");
                    println!("{line}");
                    let right = match (&got, &want) {
                        (Want::Built(v, left), Want::Built(hand, hand_left)) =>
                            (v - hand).abs() <= 1e-3 && left == hand_left && of.iter().all(|&n| n == row_of),
                        (Want::Fails(_, v), Want::Fails(said, hand)) =>
                            (v - hand).abs() <= 1e-3 && words.contains("makes nothing") && words.contains(said),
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
