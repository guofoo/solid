//! A whole-loop hold may solve for a copy, never for the construction
//! that locates it. Classify the movement on the final, settled pose.
use super::*;
use solid_engine::SMALLEST_LENGTH as TOLERANCE;

fn linked<T: Ord + Copy>(mut members: BTreeSet<T>, pairs: impl IntoIterator<Item = (T, T)>) -> BTreeSet<T> {
    let mut links = BTreeMap::<T, Vec<T>>::new();
    for (a, b) in pairs {
        links.entry(a).or_default().push(b);
        links.entry(b).or_default().push(a);
    }
    let mut pending: Vec<_> = members.iter().copied().collect();
    while let Some(a) = pending.pop() {
        for &b in links.get(&a).into_iter().flatten() {
            if members.insert(b) {
                pending.push(b);
            }
        }
    }
    members
}

impl Pose<'_> {
    fn displacements(&self, next: &Pose<'_>) -> Option<BTreeMap<PointId, P2>> {
        // Replacement of edges belongs to the ordinary transaction. The
        // fallback needs the same IDs to account for each displacement.
        if self.sketch.outlines != next.sketch.outlines
            || self.points.len() != next.points.len()
            || self.curves.len() != next.curves.len()
        {
            return None;
        }
        let mut motion = BTreeMap::new();
        for &(p, at) in &self.sketch.points {
            let &to = next.points.get(&p)?;
            motion.insert(p, delta(to, at));
        }
        // Unlike arcs, a circle has a degree of freedom not in the point list.
        // Neither Corners nor the rectangle fallback types a circle radius.
        for &(l, c) in &self.sketch.curves {
            let &after = next.curves.get(&l)?;
            let same = match c {
                Curve::Line { .. } | Curve::Arc { .. } => c == after,
                Curve::Circle { center, radius } => matches!(after,
                    Curve::Circle { center: p, radius: r } if p == center && (r - radius).abs() <= TOLERANCE),
            };
            if !same {
                return None;
            }
        }
        Some(motion)
    }

    // A fixed-size follower can travel straight across with a line, without
    // sliding along it. The two ends of the line may also spread apart.
    fn normal_shift(&self, motion: &BTreeMap<PointId, P2>, line: CurveId) -> Option<P2> {
        let Curve::Line { a, b } = self.curves[&line] else { return None };
        let [x, y] = self.direction(line);
        let length = x.hypot(y);
        let n = [-y / length, x / length];
        let shift = dot(motion[&a], n);
        (shift.abs() > TOLERANCE && (shift - dot(motion[&b], n)).abs() <= TOLERANCE).then(|| n.map(|v| v * shift))
    }
}

impl Sketch {
    pub(in crate::document::sketch::fields) fn keeps_construction(&self, next: &Sketch, id: OutlineId) -> bool {
        use Constraint::*;
        let old = Pose::new(self);
        let Some(motion) = old.displacements(&Pose::new(next)) else { return false };
        let moved = |p| norm(motion[&p]) > TOLERANCE;
        let stationary = |l| !loops::curve_points(old.curves[&l]).any(moved);
        // The internal guide segments of a pattern join the actual copied
        // points. Its direction line and pivot are separate, stationary inputs.
        if !self.construction.difference(&self.guides).copied().all(stationary) {
            return false;
        }
        let Some((_, typed)) = self.outlines.iter().find(|r| r.0 == id) else { return false };
        let mut partners: Vec<_> = self.straight_offsets().map(|(_, a, b)| (a, b)).collect();
        for pattern in &self.patterns {
            let fixed = match pattern.layout {
                SketchPatternLayout::Ring { pivot, .. } => !moved(pivot),
                SketchPatternLayout::Row { direction, .. } => match direction {
                    SketchRowDirection::X | SketchRowDirection::Y => true,
                    SketchRowDirection::Line(l) => stationary(l),
                },
            };
            if !fixed {
                return false;
            }
            for copy in &pattern.copies {
                partners.extend(pattern.seeds.curves.iter().copied().zip(copy.curves.iter().copied()));
            }
        }
        let mut pairs = Vec::new();
        let mut fillets = BTreeMap::<PointId, Vec<CurveId>>::new();
        let mut tangencies = Vec::new();
        let mut contacts = Vec::new();
        for &(_, relation) in &self.constraints {
            match relation {
                OffsetRadius(a, b, _) => partners.push((a, b)),
                Symmetric(p, q, axis) => {
                    if !stationary(axis) {
                        return false;
                    }
                    pairs.push((p, q));
                }
                Coincident(p, q) => pairs.push((p, q)),
                FilletCorner(p, l, _) => fillets.entry(p).or_default().push(l),
                Tangent(a, b) => tangencies.push((a, b, None)),
                TangentAt(a, b, p) => tangencies.push((a, b, Some(p))),
                PointOn(p, l) => contacts.push((p, l)),
                // A single length, alignment, angle, etc. gives no licence
                // to move its other operand. Use the actual copy recipe above.
                Fix(_) | ArcContact(..) | Horizontal(_) | Vertical(_) | HorizontalPoints(..) | VerticalPoints(..)
                | Parallel(..) | Perpendicular(..) | Equal(..) | Length(..) | Distance(..) | DistanceToLine(..)
                | DiameterToLine(..) | DistanceToRound(..) | Radius(..) | Diameter(..) | Angle(..) | Midpoint(..)
                | TranslationX(..) | TranslationY(..) => (),
            }
        }
        // A link permits only the corresponding side. Other curves picked
        // in the same pattern are independent of this tuple.
        let perimeter: BTreeSet<_> = self.outlines.iter().flat_map(|(_, edges)| edges.iter().copied()).collect();
        let edges = linked(
            typed.iter().copied().collect(),
            partners.into_iter().filter(|(a, b)| perimeter.contains(a) && perimeter.contains(b)),
        );
        let points_of = |l: &CurveId| loops::curve_points(old.curves[l]);
        let mut allowed = linked(edges.iter().flat_map(points_of).collect(), pairs);
        // The old sharp corner of a fillet is carried by both trimmed sides.
        for (&p, lines) in &fillets {
            if lines.len() == 2 && lines.iter().all(|l| edges.contains(l)) {
                allowed.insert(p);
            }
        }
        let follows = |p, shift| norm(delta(motion[&p], shift)) <= TOLERANCE;
        for (a, b, contact) in tangencies {
            for (line, round) in [(a, b), (b, a)] {
                if !edges.contains(&line) {
                    continue;
                }
                let Curve::Circle { center, .. } = old.curves[&round] else { continue };
                let Some(shift) = old.normal_shift(&motion, line) else { continue };
                if follows(center, shift) && contact.is_none_or(|p| follows(p, shift)) {
                    allowed.insert(center);
                    allowed.extend(contact);
                }
            }
        }
        // A corner of a filleted outline can ride on a typed side. Accept
        // only the same translation of every point, including the hidden joint.
        for (p, line) in contacts {
            if !edges.contains(&line) || !moved(p) {
                continue;
            }
            let Some(shift) = old.normal_shift(&motion, line) else { continue };
            for (_, outline) in &self.outlines {
                if !outline.iter().flat_map(points_of).any(|q| q == p) {
                    continue;
                }
                let joints: Vec<_> = fillets
                    .iter()
                    .filter_map(|(&q, lines)| {
                        (lines.len() == 2 && lines.iter().all(|l| outline.contains(l))).then_some(q)
                    })
                    .collect();
                if joints.is_empty() {
                    continue;
                }
                let points: Vec<_> = outline.iter().flat_map(points_of).chain(joints).collect();
                if points.iter().all(|&q| follows(q, shift)) {
                    allowed.extend(points);
                }
            }
        }
        motion.keys().all(|&p| !moved(p) || allowed.contains(&p))
    }
}
