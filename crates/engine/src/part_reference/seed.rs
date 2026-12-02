//! Preserve the starting shape of a connected profile when its locating dimensions
//! translate it. These are initial coordinates only. The ordinary solver and its
//! residual checks still decide whether every relation holds.
use super::PartLine;
use crate::{Constraint, SketchGeometry, P2};
use std::collections::{HashMap, HashSet};

pub(super) fn carry_profiles(
    g: &mut SketchGeometry,
    targets: &HashMap<u32, P2>,
    pinned: &HashMap<u32, P2>,
) {
    if targets.is_empty() {
        return;
    }
    let old: HashMap<_, _> = g.points.iter().copied().collect();
    let held: HashSet<_> = pinned
        .keys()
        .copied()
        .chain(g.constraints.iter().filter_map(|(_, c)| {
            if let Constraint::Fix(p) = c {
                Some(*p)
            } else {
                None
            }
        }))
        .collect();
    let mut neighbours: HashMap<u32, Vec<u32>> = HashMap::new();
    for (_, curve) in &g.curves {
        if let Some((a, b)) = curve.ends() {
            for p in std::iter::once(b).chain(curve.center()) {
                neighbours.entry(a).or_default().push(p);
                neighbours.entry(p).or_default().push(a);
            }
        }
    }
    let mut placed = targets.clone();
    let mut seen = HashSet::new();
    for &(start, _) in &g.points {
        if !targets.contains_key(&start) || !seen.insert(start) {
            continue;
        }
        let mut component = vec![start];
        let mut i = 0;
        while i < component.len() {
            for &next in neighbours.get(&component[i]).into_iter().flatten() {
                if seen.insert(next) {
                    component.push(next);
                }
            }
            i += 1;
        }
        let delta = [
            targets[&start][0] - old[&start][0],
            targets[&start][1] - old[&start][1],
        ];
        if component.iter().any(|p| {
            held.contains(p)
                || targets.get(p).is_some_and(|q| {
                    (q[0] - old[p][0] - delta[0]).hypot(q[1] - old[p][1] - delta[1]) > 1e-7
                })
        }) {
            continue;
        }
        for p in component {
            placed.insert(p, [old[&p][0] + delta[0], old[&p][1] + delta[1]]);
        }
    }
    for &(_, relation) in &g.constraints {
        let Constraint::Symmetric(a, b, axis) = relation else {
            continue;
        };
        let (from, to) = match (placed.contains_key(&a), placed.contains_key(&b)) {
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => continue,
        };
        if held.contains(&to) {
            continue;
        }
        let Some((i, j)) = g
            .curves
            .iter()
            .find(|r| r.0 == axis)
            .and_then(|r| r.1.ends())
        else {
            continue;
        };
        let Some(line) = PartLine::through(old[&i], old[&j]) else {
            continue;
        };
        let at = placed[&from];
        let foot = line.foot(at);
        placed.insert(to, [2. * foot[0] - at[0], 2. * foot[1] - at[1]]);
    }
    for (p, xy) in &mut g.points {
        if let Some(q) = placed.get(p) {
            *xy = *q;
        }
    }
}
