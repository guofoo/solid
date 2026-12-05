//! Ruling H of trim2's third round: Trim never makes a curve that survives less free than it
//! was. A curve goes whole beside a neighbour that is not a piece of it; a relation moves to
//! the neighbour only when the sketch's relations already held the neighbour on its line or
//! circle. Cells: how the neighbour is tied by the relation on the curve that goes. Each
//! asserts what moved, and that the neighbour's far end drags where it did (or nearer the
//! pointer, where relations went with the curve), never less far.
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
    let before = drag(&st.d, s, st.near, st.far, st.target);
    let receipt = checked_trim(&mut st.d, s, st.base, st.click)?;
    if curve(&st.d, s, st.base).is_some() {
        return Err(format!("the curve did not go whole: {receipt}"));
    }
    // A point standing where another was may have taken its place: the ends by where they are.
    let (near, far) = ends_by(&st.d, s, st.neighbour, st.far);
    let _ = st.near;
    let after = drag(&st.d, s, near, far, st.target);
    let now = geometry(&st.d, s).constraints.iter().find(|r| r.0 == st.relation).map(|r| r.1);
    // Already held on the line or circle by the sketch's relations.
    let heir = match tie {
        Tie::PointOnAndDirection => true,
        Tie::BothEndsPointOn => !round,
        Tie::OneEndPointOn | Tie::SharedEnd => false,
    };
    // A line's Equal is of its length, which goes with it.
    let moves = heir && !(rel == Rel::Equal && !round);
    match now {
        Some(c) if moves => {
            if !c.operands().1.contains(&st.neighbour) {
                return Err(format!("{was:?} became {c:?}, not on the neighbour"));
            }
        }
        Some(c) => return Err(format!("{was:?} was handed on as {c:?} to a curve not held on its line or circle")),
        None if moves => return Err(format!("{was:?} went, though the neighbour was held on its line or circle")),
        None => {
            if !receipt.contains("went whole") {
                return Err(format!("the receipt does not say why it went: {receipt}"));
            }
        }
    }
    let off = |p: P2| (p[0] - st.target[0]).hypot(p[1] - st.target[1]);
    let same = (before[0] - after[0]).hypot(before[1] - after[1]) < 1e-6;
    if moves && !same {
        return Err(format!("the far end dragged to {before:?} before the cut and to {after:?} after"));
    }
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
fn trim_hands_a_relation_only_to_a_neighbour_its_relations_already_hold_on_the_line_or_circle() {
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
