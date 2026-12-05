//! Rulings 2 and 3 of trim2's fourth round: Trim moves no relation onto a curve it did not cut,
//! and joins nothing it did not cut. A curve goes whole beside a neighbour that is not a piece
//! of it, however the neighbour is tied to it. Each cell asserts that the relation on the curve
//! went with it and is named, that every relation left was there before, that the neighbour is
//! the same curve on the same points, that the receipt names the neighbour where something that
//! went held it, and that the neighbour's far end drags at least as far as before.
use super::*;
use solid_model::DrawRelation;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tie {
    OneEndPointOn,
    SharedEnd,
    /// One end Point on, and Parallel for a line, or about the same centre for a round.
    PointOnAndDirection,
    BothEndsPointOn,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rel {
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Diameter,
    Equal,
    Tangent,
    TangentAt,
}

struct Setup {
    d: Document,
    s: ItemId,
    base: u32,
    neighbour: u32,
    relation: u32,
    near: u32,
    far: u32,
    click: P2,
    target: P2,
}

fn setup(round: bool, tie: Tie, rel: Rel) -> Result<Setup, String> {
    let (mut d, s) = part();
    // A line along x for everything but Vertical, which is the same turned a quarter.
    let turn = rel == Rel::Vertical;
    let r = |p: P2| if turn { [-p[1], p[0]] } else { p };
    let polar = |deg: f64, radius: f64| [radius * deg.to_radians().cos(), radius * deg.to_radians().sin()];
    let base = if round {
        d.sketch_add_path(s, polar(0., 10.), &[Segment::Arc { through: polar(45., 10.), to: polar(90., 10.) }], &[])?[0]
    } else {
        line(&mut d, s, r([0., 0.]), r([10., 0.]))
    };
    let (_, base_end) = ends(&d, s, base);
    let shared: Vec<DrawRelation> = if tie == Tie::SharedEnd { vec![DrawRelation::Shared(0, base_end)] } else { vec![] };
    let neighbour = if round {
        d.sketch_add_path(s, polar(90., 10.), &[Segment::Arc { through: polar(120., 10.), to: polar(150., 10.) }], &shared)?[0]
    } else {
        d.sketch_add_path(s, r([10., 0.]), &[Segment::Line { to: r([17., 0.]) }], &shared)?[0]
    };
    let (near, far) = ends(&d, s, neighbour);
    let mut ties = Vec::new();
    match tie {
        Tie::SharedEnd => {}
        Tie::OneEndPointOn => ties.push(PointOn(near, base)),
        Tie::PointOnAndDirection => {
            ties.push(PointOn(near, base));
            ties.push(if round { Coincident(centre(&d, s, neighbour), centre(&d, s, base)) } else { Parallel(neighbour, base) });
        }
        Tie::BothEndsPointOn => ties.extend([PointOn(near, base), PointOn(far, base)]),
    }
    if !ties.is_empty() {
        d.sketch_constrain_many(s, &ties)?;
    }
    let relation = match rel {
        Rel::Horizontal => d.sketch_constrain(s, Horizontal(base))?,
        Rel::Vertical => d.sketch_constrain(s, Vertical(base))?,
        Rel::Parallel => {
            let m = line(&mut d, s, [0., 20.], [10., 20.]);
            d.sketch_constrain(s, Parallel(base, m))?
        }
        Rel::Perpendicular => {
            let m = line(&mut d, s, [30., 5.], [30., 15.]);
            d.sketch_constrain(s, Perpendicular(base, m))?
        }
        Rel::Diameter => d.sketch_constrain(s, Diameter(base, 20.))?,
        Rel::Equal => {
            let m = if round { circle(&mut d, s, [40., 0.], 10.) } else { line(&mut d, s, [0., 20.], [10., 20.]) };
            d.sketch_constrain(s, Equal(base, m))?
        }
        Rel::Tangent | Rel::TangentAt => {
            // Touching the line or circle the curve lies on, away from both curves.
            let (other, touch) = if round {
                (line(&mut d, s, [-10., -10.], [10., -10.]), [0., -10.])
            } else {
                (circle(&mut d, s, r([25., 5.]), 5.), r([25., 0.]))
            };
            if rel == Rel::Tangent {
                d.sketch_constrain(s, Tangent(base, other))?
            } else {
                let p = d.sketch_add_point(s, touch, &[])?;
                let ids = d.sketch_constrain_many(s, &[PointOn(p, base), PointOn(p, other), TangentAt(base, other, p)])?;
                ids[2]
            }
        }
    };
    let click = if round { polar(45., 10.) } else { r([5., 0.]) };
    let at = xy(&d, s, far);
    let target = [at[0] + if turn { -4. } else { -2. }, at[1] + if turn { 0. } else { 4. }];
    Ok(Setup { d, s, base, neighbour, relation, near, far, click, target })
}

/// A curve's ends, the one that is not `far` first; `far` itself if it is still an end.
fn ends_by(d: &Document, s: ItemId, k: u32, far: u32) -> (u32, u32) {
    let (a, b) = ends(d, s, k);
    if a == far { (b, a) } else { (a, b) }
}

/// Where the neighbour's far end goes when dragged to the target with its near end fixed.
fn drag(d: &Document, s: ItemId, near: u32, far: u32, target: P2) -> P2 {
    let mut d = Document::from_json(&d.to_json()).unwrap();
    d.sketch_constrain(s, Fix(near)).unwrap();
    let _ = d.sketch_move_point(s, far, target);
    xy(&d, s, far)
}

fn cell(round: bool, tie: Tie, rel: Rel) -> Result<(), String> {
    let mut st = setup(round, tie, rel)?;
    let s = st.s;
    let was = geometry(&st.d, s).constraints.iter().find(|r| r.0 == st.relation).unwrap().1;
    let neighbour_before = curve(&st.d, s, st.neighbour);
    let relations_before = geometry(&st.d, s).constraints;
    let before = drag(&st.d, s, st.near, st.far, st.target);
    let receipt = checked_trim(&mut st.d, s, st.base, st.click)?;
    if curve(&st.d, s, st.base).is_some() {
        return Err(format!("the curve did not go whole: {receipt}"));
    }
    // Ruling 3: a curve the trim did not cut is the same curve, on the same points.
    if curve(&st.d, s, st.neighbour) != neighbour_before {
        return Err(format!("the neighbour changed from {neighbour_before:?} to {:?}", curve(&st.d, s, st.neighbour)));
    }
    let after = drag(&st.d, s, st.near, st.far, st.target);
    // Ruling 2: the relation of the curve that went goes with it, and is named.
    if let Some(c) = geometry(&st.d, s).constraints.iter().find(|r| r.0 == st.relation) {
        return Err(format!("{was:?} was handed on as {:?}", c.1));
    }
    if !receipt.contains("went whole") {
        return Err(format!("the receipt does not say why it went: {receipt}"));
    }
    // Every relation left was there before, as it was.
    for r in &geometry(&st.d, s).constraints {
        if !relations_before.contains(r) {
            return Err(format!("{r:?} is new after a trim that cut no curve but the one that went"));
        }
    }
    // Where a relation that went held the neighbour, the receipt says so.
    let held = relations_before.iter().any(|&(k, c)| {
        let (points, curves) = c.operands();
        let named_base = curves.contains(&st.base);
        let on_neighbour = curves.contains(&st.neighbour) || points.iter().any(|&p| p == st.near || p == st.far);
        named_base && on_neighbour && !geometry(&st.d, s).constraints.iter().any(|r| r.0 == k)
    });
    let neighbour_name = if round { "Arc 2" } else { "Line 2" };
    if held != receipt.contains(&format!("{neighbour_name} is no longer held by")) {
        return Err(format!("held by what went: {held}; the receipt: {receipt}"));
    }
    let off = |p: P2| (p[0] - st.target[0]).hypot(p[1] - st.target[1]);
    if off(after) > off(before) + 1e-6 {
        return Err(format!("less free: the far end reached {before:?} before the cut and only {after:?} after"));
    }
    tangents_true(&st.d, s)?;
    let text = st.d.to_json();
    if Document::from_json(&text).unwrap().to_json() != text {
        return Err("reopened differently".into());
    }
    Ok(())
}

#[test]
fn trim_hands_no_relation_to_a_neighbour_and_names_what_no_longer_holds_it() {
    let mut count = 0;
    let mut failed = Vec::new();
    for round in [false, true] {
        let rels: &[Rel] = if round {
            &[Rel::Diameter, Rel::Equal, Rel::Tangent, Rel::TangentAt]
        } else {
            &[Rel::Horizontal, Rel::Vertical, Rel::Parallel, Rel::Perpendicular, Rel::Equal, Rel::Tangent, Rel::TangentAt]
        };
        for tie in [Tie::OneEndPointOn, Tie::SharedEnd, Tie::PointOnAndDirection, Tie::BothEndsPointOn] {
            for &rel in rels {
                count += 1;
                if let Err(why) = cell(round, tie, rel) {
                    failed.push(format!("{} {tie:?} {rel:?}: {why}", if round { "arc" } else { "line" }));
                }
            }
        }
    }
    assert_eq!(count, 44);
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}

/// Finding 4 of the replay, as drawn: two lines drawn one after the other, the first
/// Horizontal, the second's start Point on the first. The first is cut whole; the second
/// keeps turning.
#[test]
fn a_line_merely_lying_along_one_cut_whole_is_not_given_its_horizontal() {
    let (mut d, s) = part();
    let first = line(&mut d, s, [0., 0.], [10., 0.]);
    let second = line(&mut d, s, [10., 0.], [17., 0.]);
    let (start, tip) = ends(&d, s, second);
    d.sketch_constrain_many(s, &[Horizontal(first), PointOn(start, first)]).unwrap();
    let receipt = checked_trim(&mut d, s, first, [5., 0.]).unwrap();
    assert!(!relations(&d, s).contains(&Horizontal(second)), "{receipt}");
    assert!(!receipt.contains("holds what was true of both"), "{receipt}");
    let _ = start;
    let (start, tip) = ends_by(&d, s, second, tip);
    assert_eq!(drag(&d, s, start, tip, [17., 4.]), [17., 4.]);
}

/// Finding 1 of the replay, as drawn: after two cuts the touch at (0, 10) is on the left piece;
/// trimming the right piece away keeps the Tangent, and a drag keeps it tangent.
#[test]
fn a_tangent_whose_contact_survives_on_the_other_piece_survives_the_later_trim() {
    let (mut d, s) = part();
    let round = circle(&mut d, s, [0., 0.], 10.);
    let top = line(&mut d, s, [-11., 10.], [40., 10.]);
    let bottom = line(&mut d, s, [-20., -10.], [20., -10.]);
    d.sketch_constrain_many(s, &[Tangent(top, round), Tangent(bottom, round)]).unwrap();
    checked_trim(&mut d, s, round, [10., 0.]).unwrap();
    line(&mut d, s, [2., 6.], [2., 14.]);
    line(&mut d, s, [8., 6.], [8., 14.]);
    checked_trim(&mut d, s, top, [5., 10.]).unwrap();
    let long = geometry(&d, s)
        .curves
        .iter()
        .find(|(_, c)| matches!(c, Curve::Line { a, b } if xy(&d, s, *a)[0].max(xy(&d, s, *b)[0]) > 30.))
        .unwrap()
        .0;
    let receipt = checked_trim(&mut d, s, long, [20., 10.]).unwrap();
    let left = geometry(&d, s)
        .curves
        .iter()
        .find(|(_, c)| matches!(c, Curve::Line { a, b } if xy(&d, s, *a)[0].min(xy(&d, s, *b)[0]) < -10. && xy(&d, s, *a)[1] > 5.))
        .unwrap()
        .0;
    let arc = geometry(&d, s).curves.iter().find(|(_, c)| matches!(c, Curve::Arc { .. })).unwrap().0;
    let touching = relations(&d, s).iter().any(|c| matches!(*c, Tangent(a, b) | TangentAt(a, b, _) if [a, b].contains(&left) && [a, b].contains(&arc)));
    assert!(touching, "{receipt}\n{:?}", relations(&d, s));
    // With the arc's centre and ends fixed, the left line's far end dragged: still tangent.
    let Curve::Arc { center, start, end, .. } = curve(&d, s, arc).unwrap() else { panic!() };
    d.sketch_constrain_many(s, &[Fix(center), Fix(start), Fix(end)]).unwrap();
    let (a, b) = ends(&d, s, left);
    let far = if xy(&d, s, a)[0] < xy(&d, s, b)[0] { a } else { b };
    let _ = d.sketch_move_point(s, far, [-11., 7.]);
    assert!(holds_table::gap(&d, s, left, arc) < 1e-9);
}

use super::holds_table::tangents_true;

fn review_file(name: &str) -> Document {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/trim-review").join(format!("{name}.solid"));
    Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Finding 2 of the second replay, a cell of ruling 2: a line outside a triangle, carrying a
/// directed 60 degree dimension, is trimmed away whole. The dimension goes with it and is named;
/// the triangle's base, which lay along it drawn the other way, stays 10 mm; the untouched
/// extrusion stays 125 mm3, saved.
#[test]
fn a_dimension_goes_with_the_line_that_goes_and_the_triangle_keeps_its_base() {
    let mut d = review_file("angle-triangle-before");
    let before = d.volume_of(2).unwrap();
    assert!((before - 125.).abs() < 1e-9, "{before}");
    let receipt = checked_trim(&mut d, 1, 1, [5., 0.]).unwrap();
    let g = geometry(&d, 1);
    assert!(!g.constraints.iter().any(|&(k, _)| k == 5), "{receipt}");
    assert!(receipt.contains("(Line 1 went whole: it met nothing between its ends)"), "{receipt}");
    let (a, b) = curve(&d, 1, 2).unwrap().ends().unwrap();
    let (p, q) = (xy(&d, 1, a), xy(&d, 1, b));
    assert!(((p[0] - q[0]).hypot(p[1] - q[1]) - 10.).abs() < 1e-9, "the base is {p:?} to {q:?}: {receipt}");
    let saved = Document::from_json(&d.to_json()).unwrap();
    let after = saved.volume_of(2).unwrap();
    assert!((after - 125.).abs() < 1e-9, "the untouched extrusion is {after} mm3 after the trim");
}

/// Finding 4 of the second replay, a cell of ruling 3: three lines drawn apart that merely start
/// at one place. Trimming one away whole leaves the other two as free as deleting it does, each
/// on its own points.
#[test]
fn three_lines_that_merely_start_at_one_place_stay_free_when_one_is_trimmed() {
    let mut control = review_file("weld-input");
    control.sketch_remove_curve(1, 1).unwrap();
    let mut d = review_file("weld-input");
    let receipt = checked_trim(&mut d, 1, 1, [0., -5.]).unwrap();
    assert_eq!(d.sketch_state(1).unwrap().freedom, control.sketch_state(1).unwrap().freedom, "{receipt}");
    assert_eq!(ends(&d, 1, 2).0, 3);
    assert_eq!(ends(&d, 1, 3).0, 5);
    assert!(receipt.ends_with(" Every relation and dimension stays."), "{receipt}");
    // The horizontal start dragged: the oblique one stays.
    let mut moved = Document::from_json(&d.to_json()).unwrap();
    moved.sketch_move_point(1, 3, [-2., 1.]).unwrap();
    assert_eq!(xy(&moved, 1, 5), [0., 0.]);
}
