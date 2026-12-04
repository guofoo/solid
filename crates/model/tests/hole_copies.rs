//! A Hole row's entry that has nothing to cut (by-hand 8, finding 6): every landing of a
//! repeated Hole on a hub, under every repeater, for every depth rule. The table is the product
//! of the lists below; each case is built exact and its volume is checked against a hand figure,
//! and the entries left out are read from what was built.
//!
//! The hub: a cylinder of radius R = 22.5 and height 40 with a bore of radius 10 (through, or
//! 20 long for the case with no gap). The seed: a radial Hole of diameter 4.2 (r = 2.1) at
//! angle 0, 5 mm below the middle. Hand figures, with S(R, r) the integral of sqrt(R^2 - x^2)
//! over a disc of radius r (closed form by complete elliptic integrals):
//! - a wall from the outside into the bore: W = S(22.5, r) - S(10, r);
//! - Blind 8 from the outside (its floor at 14.5, outside the bore): B = S(22.5, r) - 14.5 pi r^2;
//! - across the solid core: C = 2 S(22.5, r).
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
enum Repeater { Circular4, Mirror, AlongAxis(f64, u32) }

/// Where the copy lands, and on what: (a) wholly in an existing hole, (b) partly in one, (c) off
/// the part, (d) where Up to Next has no gap, (e) on the part as its seed does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Landing { InHole, PartlyInHole, OffPart, NoGap, Cuts }

/// The class: each landing under each repeater that can make it, with all of the repeater's
/// copies missing (the Mirror's one copy, the pattern of 2), some (the pattern of 4 or of 3),
/// or none. The seed is at y = -5; a pattern along the axis goes towards +y.
const CASES: [(Landing, Repeater); 9] = [
    (Landing::InHole, Repeater::Circular4),
    (Landing::InHole, Repeater::Mirror),
    (Landing::PartlyInHole, Repeater::Circular4),
    (Landing::OffPart, Repeater::AlongAxis(30., 2)),
    (Landing::OffPart, Repeater::AlongAxis(15., 3)),
    (Landing::NoGap, Repeater::AlongAxis(20., 2)),
    (Landing::Cuts, Repeater::Circular4),
    (Landing::Cuts, Repeater::Mirror),
    (Landing::Cuts, Repeater::AlongAxis(10., 2)),
];

/// The existing hole the copy lands in: at angle 180, Blind 15 (through the wall into the bore).
fn existing(landing: Landing) -> Option<f64> {
    match landing { Landing::InHole => Some(D), Landing::PartlyInHole => Some(2.), _ => None }
}

#[derive(Debug, PartialEq)]
enum Want {
    /// The row's volume and the kinds of the entries it left out.
    Built(f64, Vec<LeftOutKind>),
    /// None of the repeater's copies cuts: it fails with these words, and passes on its seed's
    /// body, of this volume.
    Fails(&'static str, f64),
}

/// The volume each depth rule removes, by hand, and what is left out.
fn expected(landing: Landing, repeater: Repeater, depth: Depth) -> Want {
    let r = D / 2.;
    let one = match depth { Depth::Blind => blind(r), Depth::ThroughAll => 2. * wall(r), Depth::Next => wall(r) };
    let short_bore = landing == Landing::NoGap;
    let stock = PI * R * R * 40. - PI * BORE * BORE * if short_bore { 20. } else { 40. };
    let hole = existing(landing).map_or(0., |d| wall(d / 2.));
    let seed = stock - hole - one;
    use {Depth::*, Landing::*, Repeater::*};
    let (removed, left) = match (landing, repeater, depth) {
        // Through All through the hub: two opposite drills are one line, which goes through
        // both walls and through the existing hole's: nothing is left out.
        (InHole | PartlyInHole | Cuts, Circular4, ThroughAll) => (4. * wall(r) - hole, vec![]),
        (InHole | Cuts, Mirror, ThroughAll) => (2. * wall(r) - hole, vec![]),
        (InHole, Circular4, _) => (3. * one, vec![LeftOutKind::InVoid]),
        (InHole, Mirror, _) => return Want::Fails("lands in the wall of Hole 1 and removes nothing", seed),
        (PartlyInHole, Circular4, _) => (3. * one, vec![LeftOutKind::PartlyInVoid]),
        (OffPart, AlongAxis(_, 2), _) => return Want::Fails("lands off the part", seed),
        (OffPart, AlongAxis(_, 3), _) => (2. * one, vec![LeftOutKind::OffPart]),
        (NoGap, _, Blind) => (2. * one, vec![]),
        (NoGap, _, ThroughAll) => (one + 2. * s(R, r), vec![]),
        (NoGap, _, Next) => return Want::Fails("finds no void to stop in", seed),
        (Cuts, Circular4, _) => (4. * one, vec![]),
        (Cuts, Mirror, _) => (2. * one, vec![]),
        (Cuts, AlongAxis(..), _) => (2. * one, vec![]),
        other => unreachable!("{other:?}"),
    };
    Want::Built(stock - hole - removed, left)
}

/// What was built: the row's volume and what it left out, or its failure's words and the
/// volume of the body its history passes on (its seed's).
fn case(landing: Landing, repeater: Repeater, depth: Depth) -> (Want, String) {
    let mut doc = Document::new();
    let outside = cylinder(&mut doc, R, 40.);
    let bore = cylinder(&mut doc, BORE, if landing == Landing::NoGap { 20. } else { 120. });
    let hub = doc.combine(CombineMode::Cut, &[outside, bore]).unwrap();
    let mut engine = MeshEngine::new();
    let mut stock = hub;
    if let Some(d) = existing(landing) {
        let mesh = build(&mut engine, &doc, stock);
        stock = doc.hole_on_cylinder(stock, pick(&mesh, [-R, -5., 0.], [-1., 0., 0.]), d).unwrap();
        assert!(doc.set_hole(stock, d, Some(15.)));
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
            assert!(history.omitted.contains(&row), "{error}");
            let reason = history.rows[&row].reason().unwrap_or_default().to_owned();
            let passed = history.rows[&seed].mesh.as_ref().map_or(0., |m| m.volume);
            (Want::Fails("", passed), reason)
        }
    }
}

#[test]
fn every_landing_of_a_repeated_hole_under_every_repeater_and_depth_rule() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for &(landing, repeater) in &CASES {
        for depth in DEPTHS {
            count += 1;
            let (got, words) = case(landing, repeater, depth);
            let want = expected(landing, repeater, depth);
            let line = format!("{landing:?} {repeater:?} {depth:?}: {got:?} (hand {want:?}): {words}");
            println!("{line}");
            // Within 0.001 mm3: the kernel fits the edges where the drills cross the hub
            // (v0.33.14); the largest difference seen is 0.000585, on four Blind drills.
            let right = match (&got, &want) {
                (Want::Built(v, left), Want::Built(hand, hand_left)) => (v - hand).abs() <= 1e-3 && left == hand_left,
                (Want::Fails(_, v), Want::Fails(said, hand)) =>
                    (v - hand).abs() <= 1e-3 && words.contains("makes nothing") && words.contains(said),
                _ => false,
            };
            if !right { wrong.push(line); }
            if landing == Landing::InHole && !words.is_empty() { assert!(words.contains("Hole 1"), "{words}"); }
            if landing == Landing::OffPart { assert!(words.contains("off the part"), "{words}"); }
        }
    }
    assert_eq!(count, CASES.len() * DEPTHS.len());
    assert!(wrong.is_empty(), "{} of {count} cases:\n{}", wrong.len(), wrong.join("\n"));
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
