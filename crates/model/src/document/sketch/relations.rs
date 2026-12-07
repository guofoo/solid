use super::*;

impl Sketch {
    /// One relation of every kind a sketch can hold, by the definition of `Constraint`: the
    /// list the tables of what becomes of a relation are generated from (trim2, round four,
    /// ruling 6). The operands are placeholders. A test reads the kinds from the definition
    /// itself and fails while one is missing here.
    pub fn relation_kinds() -> Vec<Constraint> {
        use Constraint::*;
        let spec = solid_engine::RoundDistance {
            from: solid_engine::RoundDistanceFrom::Point(1),
            rim: 1,
            measure: solid_engine::RoundMeasure::Centre,
            inside: false,
        };
        vec![
            Fix(1), Coincident(1, 2), PointOn(1, 1), FilletCorner(1, 1, 2), Horizontal(1), Vertical(1),
            HorizontalPoints(1, 2), VerticalPoints(1, 2), Parallel(1, 2), Perpendicular(1, 2), Tangent(1, 2),
            TangentAt(1, 2, 1), Equal(1, 2), Length(1, 1.), Distance(1, 2, 1.), DistanceToLine(1, 1, 1.),
            DistanceToRound(spec, 1.), DiameterToLine(1, 1, 1.), Radius(1, 1.), Angle(1, 2, 1.), Diameter(1, 1.),
            Midpoint(1, 1), Symmetric(1, 2, 1), TranslationX(1, 2, 1.), TranslationY(1, 2, 1.),
            OffsetRadius(1, 2, 1.), ArcContact(1, 1),
        ]
    }

    pub(super) fn try_relation_sizes(
        &self, added: &[Constraint], first_new: u64, held: &[PointId],
    ) -> Option<(Self, Profile, Vec<PointId>)> {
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
                    return Some((trial, profile, points.to_vec()));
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
