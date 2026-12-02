//! A curve belongs to a unique cycle exactly when its biconnected block is a simple cycle.
//! A spur is a bridge. A chord makes its block ambiguous. Two rings at a joint are two blocks.
use super::*;

#[derive(Clone, Copy)]
struct Step {
    curve: CurveId,
    from: PointId,
    to: PointId,
    forward: bool,
}

pub(super) fn rings(sketch: &Sketch, excluded: &BTreeSet<CurveId>) -> Vec<Vec<(CurveId, bool)>> {
    let mut incident: BTreeMap<PointId, Vec<Step>> = BTreeMap::new();
    let mut rings = Vec::new();
    for &(curve, geometry) in &sketch.curves {
        if sketch.is_construction(curve) || excluded.contains(&curve) {
            continue;
        }
        if let Some((a, b)) = geometry.ends() {
            incident.entry(a).or_default().push(Step {
                curve,
                from: a,
                to: b,
                forward: true,
            });
            incident.entry(b).or_default().push(Step {
                curve,
                from: b,
                to: a,
                forward: false,
            });
        } else {
            rings.push(vec![(curve, true)]);
        }
    }

    // Tarjan's edge stack. Iterative DFS also works for long hand-written files.
    let mut seen = BTreeMap::new();
    let mut low = BTreeMap::new();
    let mut edges = Vec::new();
    for &root in incident.keys() {
        if seen.contains_key(&root) {
            continue;
        }
        let number = seen.len();
        seen.insert(root, number);
        low.insert(root, number);
        let mut stack = vec![(root, None::<Step>, 0)];
        while let Some((p, parent, index)) = stack.last_mut() {
            if let Some(&edge) = incident[p].get(*index) {
                *index += 1;
                if parent.is_some_and(|step| step.curve == edge.curve) {
                    continue;
                }
                if let Some(&visit) = seen.get(&edge.to) {
                    if visit < seen[p] {
                        edges.push(edge);
                        *low.get_mut(p).unwrap() = low[p].min(visit);
                    }
                } else {
                    let visit = seen.len();
                    seen.insert(edge.to, visit);
                    low.insert(edge.to, visit);
                    edges.push(edge);
                    stack.push((edge.to, Some(edge), 0));
                }
            } else {
                let (p, parent, _) = stack.pop().unwrap();
                let Some(edge) = parent else { continue };
                let first = low[&p];
                *low.get_mut(&edge.from).unwrap() = low[&edge.from].min(first);
                if first >= seen[&edge.from] {
                    let begin = edges.iter().rposition(|e| e.curve == edge.curve).unwrap();
                    let block = &edges[begin..];
                    if block.len() > 1
                        && block.iter().map(|e| e.from).collect::<BTreeSet<_>>().len()
                            == block.len()
                    {
                        rings.push(block.iter().map(|e| (e.curve, e.forward)).collect());
                    }
                    edges.truncate(begin);
                }
            }
        }
    }
    rings
}
