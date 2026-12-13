//! Connectivity of the accepted trial, after the proposed length was removed.
use solid_engine::{Constraint, Curve, CurveId, PointId, SketchGeometry};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Entity {
    Point(PointId),
    Side(CurveId),
}
use Entity::*;

/// A relation connects all its operands except anchors. Keep curves as
/// vertices too: even a circle with its centre fixed can pass on a change
/// of radius. Only explicit holds break a path. A point that merely looks
/// determined at contact can still move when its neighbour turns.
pub(super) fn points(g: &SketchGeometry, chain: &[(CurveId, Curve)]) -> HashSet<PointId> {
    reached(g, chain.iter().map(|&(k, _)| Side(k)))
}

/// The same walk before insertion, seeded by the draft's contacts.
pub(super) fn attached(g: &SketchGeometry, points: impl Iterator<Item = PointId>, curves: impl Iterator<Item = CurveId>) -> usize {
    reached(g, points.map(Point).chain(curves.map(Side))).len()
}

fn reached(g: &SketchGeometry, seeds: impl Iterator<Item = Entity>) -> HashSet<PointId> {
    let mut fixed: HashSet<_> = g.origin.into_iter().map(Point).collect();
    let mut sized = HashSet::new();
    for &(_, c) in &g.constraints {
        match c {
            Constraint::Fix(p) => { fixed.insert(Point(p)); }
            Constraint::Radius(k, _) | Constraint::Diameter(k, _) => { sized.insert(k); }
            _ => {}
        }
    }
    // hold_part has already added Fix and Radius for projected geometry.
    for &(k, curve) in &g.curves {
        let held = |p| fixed.contains(&Point(p));
        let anchored = match curve {
            Curve::Line { a, b } => held(a) && held(b),
            Curve::Arc { center, start, end, .. } => held(center) && held(start) && held(end),
            Curve::Circle { center, .. } => held(center) && sized.contains(&k),
        };
        if anchored { fixed.insert(Side(k)); }
    }

    let mut links = HashMap::<Entity, Vec<Entity>>::new();
    let mut join = |a, b| {
        links.entry(a).or_default().push(b);
        links.entry(b).or_default().push(a);
    };
    for &(k, curve) in &g.curves {
        let ends = curve.ends().into_iter().flat_map(|(a, b)| [a, b]);
        for p in ends.chain(curve.center()) {
            if !fixed.contains(&Point(p)) { join(Side(k), Point(p)); }
        }
    }
    for &(_, relation) in &g.constraints {
        // The engine enumerates every kind, including all three operands
        // of Symmetric, FilletCorner and TangentAt.
        let (points, curves) = Constraint::operands(relation);
        let mut nodes = points.into_iter().map(Point).chain(curves.into_iter().map(Side))
            .filter(|node| !fixed.contains(node));
        if let Some(first) = nodes.next() {
            for other in nodes { join(first, other); }
        }
    }
    let mut pending: Vec<_> = seeds.filter(|node| !fixed.contains(node)).collect();
    let mut seen = HashSet::new();
    while let Some(node) = pending.pop() {
        if seen.insert(node) {
            if let Some(next) = links.get(&node) { pending.extend(next); }
        }
    }
    seen.into_iter().filter_map(|node| match node {
        Point(p) => Some(p),
        Side(_) => None,
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Constraint::*;
    use solid_engine::{RoundDistance, RoundDistanceFrom, RoundMeasure};

    // Six arms. The two arcs share a fixed centre (as OffsetRadius
    // requires). The other points that coincide have distinct identities.
    fn arms() -> SketchGeometry {
        SketchGeometry {
            points: vec![
                (1, [0., 0.]), (2, [2., 0.]), (3, [-1., 0.]), (4, [1., 0.]),
                (5, [0., 0.]), (6, [0., 2.]), (7, [0., 1.]), (8, [-1., 1.]),
                (9, [1., 1.]), (10, [0., -2.]), (11, [2., -2.]),
                (12, [-2., 1.]), (13, [2., 1.]), (20, [9., 9.]),
            ],
            curves: vec![
                (11, Curve::Line { a: 1, b: 2 }), (12, Curve::Line { a: 3, b: 4 }),
                (13, Curve::Line { a: 5, b: 6 }),
                (14, Curve::Arc { center: 7, start: 8, end: 9, clockwise: false }),
                (15, Curve::Line { a: 10, b: 11 }),
                (16, Curve::Arc { center: 7, start: 12, end: 13, clockwise: false }),
            ],
            constraints: vec![(1, Fix(7)), (2, Fix(20))],
            ..Default::default()
        }
    }

    #[test]
    fn each_relation_joins_its_arms_but_their_common_anchor_does_not() {
        let round = |from| DistanceToRound(RoundDistance {
            from, rim: 14, measure: RoundMeasure::Centre, inside: false,
        }, 1.);
        // The relation and the arms it must join, independent of operands().
        let cases: &[(Constraint, &[usize])] = &[
            (Coincident(1, 5), &[0, 2]), (HorizontalPoints(1, 3), &[0, 1]),
            (VerticalPoints(1, 6), &[0, 2]), (Distance(1, 3, 1.), &[0, 1]),
            (TranslationX(1, 4, 1.), &[0, 1]), (TranslationY(1, 6, 2.), &[0, 2]),
            (PointOn(1, 12), &[0, 1]), (Midpoint(1, 12), &[0, 1]),
            (DistanceToLine(6, 11, 2.), &[0, 2]), (DiameterToLine(6, 11, 4.), &[0, 2]),
            (round(RoundDistanceFrom::Point(1)), &[0, 3]),
            (round(RoundDistanceFrom::Line(11)), &[0, 3]),
            (ArcContact(1, 14), &[0, 3]), (FilletCorner(1, 12, 3), &[0, 1]),
            (Symmetric(6, 10, 11), &[0, 2, 4]), (TangentAt(11, 14, 5), &[0, 2, 3]),
            (Parallel(11, 12), &[0, 1]), (Perpendicular(11, 13), &[0, 2]),
            (Angle(11, 13, 90.), &[0, 2]), (Tangent(11, 14), &[0, 3]),
            (Equal(11, 12), &[0, 1]), (OffsetRadius(14, 16, 1.), &[3, 5]),
        ];
        let tips = [2, 4, 6, 9, 11, 13];
        for &(relation, joined) in cases {
            let mut g = arms();
            for (i, b) in tips.into_iter().enumerate() {
                g.curves.push((30 + i as u32, Curve::Line { a: 20, b }));
            }
            for linked in [false, true] {
                if linked { g.constraints.push((3, relation)); }
                assert!(g.inspect(None).unwrap().kept, "{relation:?}");
                for &i in joined {
                    let reached = points(&g, &g.curves[i..=i]);
                    for (j, tip) in tips.iter().enumerate() {
                        assert_eq!(reached.contains(tip), i == j || (linked && joined.contains(&j)),
                            "{relation:?} present={linked} from {i} to {j}");
                    }
                }
            }
        }
    }

    #[test]
    fn an_origin_and_a_held_part_edge_are_anchors() {
        let mut g = arms();
        g.origin = Some(1);
        g.constraints.extend([(3, Fix(1)), (4, Coincident(1, 5))]);
        assert!(!points(&g, &g.curves[..1]).contains(&6));

        let mut g = arms();
        g.constraints.extend([(3, PointOn(1, 12)), (4, PointOn(5, 12))]);
        assert!(points(&g, &g.curves[..1]).contains(&6));
        solid_engine::hold_external(&mut g, &[12]);
        assert!(g.inspect(None).unwrap().kept);
        assert!(!points(&g, &g.curves[..1]).contains(&6));
    }
}
