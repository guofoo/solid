use super::*;

impl Sketch {
    pub(super) fn try_relation_sizes(
        &self, added: &[Constraint], first_new: u64, held: &[PointId],
    ) -> Option<(Self, Profile)> {
        use Constraint::*;
        if !added.iter().any(|c| matches!(c,
            Coincident(..) | PointOn(..) | Horizontal(_) | Vertical(_) | HorizontalPoints(..) | VerticalPoints(..) | Parallel(..)
            | Perpendicular(..) | Tangent(..) | Equal(..)
        )) {
            return None;
        }

        let mut keep_size = BTreeSet::new();
        let mut may_resize = BTreeSet::new();
        let mut line_points = BTreeSet::new();
        for &c in added {
            match c {
                Equal(first, second) => {
                    keep_size.insert(first);
                    may_resize.insert(second);
                }
                Tangent(a, b) => {
                    let pair = match (self.curve(a), self.curve(b)) {
                        (Some(Curve::Line { a: p, b: q }), Some(Curve::Circle { .. })) => Some(([p, q], b)),
                        (Some(Curve::Circle { .. }), Some(Curve::Line { a: p, b: q })) => Some(([p, q], a)),
                        _ => None,
                    };
                    if let Some((ends, circle)) = pair {
                        line_points.extend(ends);
                        keep_size.insert(circle);
                    }
                }
                Horizontal(id) | Vertical(id) if self.joins_aligned_line(c, id, first_new) => {
                    // Align a joined line with its neighbour by projecting its free end.
                    may_resize.insert(id);
                }
                Length(id, _) | Diameter(id,_) | Radius(id, _) => {
                    may_resize.insert(id);
                }
                _ => {}
            }
        }

        let preferred: Vec<_> = self.curves.iter().map(|&(id, _)| id).filter(|id| !may_resize.contains(id)).collect();
        let unrelated: Vec<_> = preferred.iter().copied().filter(|id| !keep_size.contains(id)).collect();
        let picked_sizes: Vec<_> = keep_size.into_iter().collect();
        let with_line: Vec<_> = held.iter().copied().chain(line_points.iter().copied())
            .collect::<BTreeSet<_>>().into_iter().collect();
        let line: Vec<_> = line_points.into_iter().collect();

        // When other curves must resize, still try the first Equal pick's size or the
        // tangent circle's radius. Permanent constraints can require those to change too.
        let mut tried = Vec::new();
        for sizes in [&preferred[..], &picked_sizes, &unrelated] {
            if sizes.is_empty() {
                continue;
            }
            for points in [&with_line[..], &line, held, &[]] {
                if tried.contains(&(sizes, points)) {
                    continue;
                }
                tried.push((sizes, points));
                let mut trial = self.clone();
                if let Ok(profile) = trial.solve_with(false, |g| g.solve_relation_holding(first_new, points, sizes)) {
                    return Some((trial, profile));
                }
            }
        }
        None
    }

    fn joins_aligned_line(&self, relation: Constraint, line: CurveId, first_new: u64) -> bool {
        let Some((p, q)) = self.curve(line).and_then(Curve::ends) else { return false };
        self.constraints.iter().any(|&(id, c)| {
            if u64::from(id) >= first_new { return false; }
            let other = match (relation, c) {
                (Constraint::Horizontal(_), Constraint::Horizontal(l)) |
                (Constraint::Vertical(_), Constraint::Vertical(l)) if l != line => l,
                _ => return false,
            };
            self.curve(other).and_then(Curve::ends).is_some_and(|(a, b)| [a, b].contains(&p) || [a, b].contains(&q))
        })
    }
}
