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
