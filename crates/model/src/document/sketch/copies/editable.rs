use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchRowDirection {
    X,
    Y,
    Line(CurveId),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchPatternLayout {
    Row {
        direction: SketchRowDirection,
        count: [usize; 2],
        spacing: P2,
    },
    Ring {
        count: usize,
        pivot: PointId,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct SketchPattern {
    pub layout: SketchPatternLayout,
    pub(crate) seeds: PatternEntities,
    // One list of each kind of entity per instance, in seed order.
    pub(crate) copies: Vec<PatternEntities>,
    pub(crate) guides: Vec<CurveId>,
    pub(crate) relations: Vec<ConstraintId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd)]
pub enum SketchPatternMember {
    Curve(CurveId),
    Point(PointId),
}

impl From<CurveId> for SketchPatternMember {
    fn from(curve: CurveId) -> Self { Self::Curve(curve) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PatternEntities {
    pub(crate) curves: Vec<CurveId>,
    pub(crate) points: Vec<PointId>,
}

impl PatternEntities {
    fn members(&self) -> impl Iterator<Item = SketchPatternMember> + '_ {
        self.curves.iter().copied().map(SketchPatternMember::Curve)
            .chain(self.points.iter().copied().map(SketchPatternMember::Point))
    }
}

impl SketchPatternLayout {
    fn dimensions(self) -> [usize; 2] {
        match self {
            Self::Row { count, .. } => count,
            Self::Ring { count, .. } => [count, 1],
        }
    }

    fn instances(self) -> impl Iterator<Item = [usize; 2]> {
        let [columns, rows] = self.dimensions();
        (0..rows)
            .flat_map(move |row| (0..columns).map(move |col| [col, row]))
            .skip(1)
    }

    pub(crate) fn check(self) -> Result<(), String> {
        let [columns, rows] = self.dimensions();
        if !(2..=200).contains(&columns) || rows == 0 || rows > 200 / columns {
            return Err(
                "Enter counts that give between 2 and 200 instances, including the original."
                    .into(),
            );
        }
        if let Self::Row { spacing, .. } = self {
            for (step, count) in spacing.into_iter().zip([columns, rows]) {
                if !step.is_finite() {
                    return Err("Enter a finite spacing for the row.".into());
                }
                if count > 1 && step.abs() < solid_engine::SMALLEST_LENGTH {
                    return Err(format!(
                        "Enter a spacing of at least {:.6} mm for the row: a smaller one puts the copies on the original.",
                        solid_engine::SMALLEST_LENGTH,
                    ));
                }
            }
        }
        Ok(())
    }
}

impl SketchPattern {
    pub fn id(&self) -> SketchPatternMember {
        self.copies[0].members().next().expect("a pattern has at least one seed")
    }

    pub(crate) fn has_points(&self) -> bool { !self.seeds.points.is_empty() }

    pub(in crate::document::sketch) fn hole_points(&self) -> impl Iterator<Item = PointId> + '_ {
        self.seeds.points.iter().chain(self.copies.iter().flat_map(|c| &c.points)).copied()
    }

    fn owns(&self, member: SketchPatternMember) -> bool {
        self.copies.iter().flat_map(PatternEntities::members).any(|copy| copy == member)
    }

    pub(crate) fn check(&self, sketch: &Sketch) -> Result<(), String> {
        self.layout.check()?;
        let mut curves = BTreeSet::new();
        let mut relations = BTreeSet::new();
        let valid = self.seeds.members().next().is_some()
            && self.copies.len() == self.layout.instances().count()
            && self.copies.iter().all(|c| c.curves.len() == self.seeds.curves.len() && c.points.len() == self.seeds.points.len())
            && self
                .seeds.curves
                .iter()
                .chain(self.copies.iter().flat_map(|c| &c.curves))
                .all(|&id| {
                    curves.insert(id) && sketch.curve(id).is_some() && !sketch.is_construction(id)
                })
            && self
                .guides
                .iter()
                .all(|id| curves.insert(*id) && sketch.guides.contains(id))
            && self.relations.iter().all(|&id| {
                relations.insert(id) && sketch.constraints.iter().any(|&(key, _)| key == id)
            });
        if !valid {
            return Err("A sketch pattern has missing or repeated geometry or relations.".into());
        }
        match self.layout {
            SketchPatternLayout::Row {
                direction: SketchRowDirection::Line(line),
                ..
            } => {
                sketch.line_direction(line)?;
            }
            SketchPatternLayout::Ring { pivot, .. } => {
                sketch.point(pivot)?;
            }
            _ => {}
        }
        let pivot = match self.layout {
            SketchPatternLayout::Ring { pivot, .. } => Some(pivot),
            _ => None,
        };
        let mut owned_points: BTreeSet<_> = self
            .seeds.curves
            .iter()
            .flat_map(|&id| loops::curve_points(sketch.curve(id).unwrap()))
            .collect();
        let drawing_points: BTreeSet<_> = sketch.curves.iter().filter(|(id, _)| !sketch.guides.contains(id))
            .flat_map(|(_, curve)| loops::curve_points(*curve)).collect();
        for point in self.hole_points() {
            if Some(point) == pivot || sketch.is_datum_point(point) || sketch.point(point).is_err()
                || drawing_points.contains(&point) || !owned_points.insert(point) {
                return Err("A point pattern must contain distinct free-standing points.".into());
            }
        }
        for instance in &self.copies {
            for (seed, copy) in self.shared_points(sketch, &instance.curves)? {
                if Some(seed) == pivot {
                    if seed != copy {
                        return Err("A sketch ring copy lost its shared centre.".into());
                    }
                } else if !owned_points.insert(copy) {
                    return Err("A sketch pattern reuses a point outside its own instance.".into());
                }
            }
        }
        Ok(())
    }

    fn shared_points(
        &self,
        sketch: &Sketch,
        instance: &[CurveId],
    ) -> Result<BTreeMap<PointId, PointId>, String> {
        let mut points = BTreeMap::new();
        for (&seed, &copy) in self.seeds.curves.iter().zip(instance) {
            let seed = sketch.curve(seed).ok_or("A pattern seed is missing.")?;
            let copy = sketch.curve(copy).ok_or("A pattern copy is missing.")?;
            if std::mem::discriminant(&seed) != std::mem::discriminant(&copy) {
                return Err("A pattern curve changed type.".into());
            }
            for (a, b) in loops::curve_points(seed).zip(loops::curve_points(copy)) {
                if points.insert(a, b).is_some_and(|old| old != b) {
                    return Err("A pattern curve no longer shares its original joints.".into());
                }
            }
        }
        Ok(points)
    }
}

impl Sketch {
    /// Prefer the pattern that made the selected curve over one that uses it as its seed.
    pub fn sketch_pattern(&self, curve: CurveId) -> Option<&SketchPattern> {
        self.pattern_for_member(SketchPatternMember::Curve(curve))
    }

    pub fn pattern_for_member(&self, member: SketchPatternMember) -> Option<&SketchPattern> {
        self.patterns
            .iter()
            .find(|p| p.owns(member))
            .or_else(|| self.patterns.iter().find(|p| p.seeds.members().any(|seed| seed == member)))
    }

    fn sketch_pattern_by_id(&self, id: SketchPatternMember) -> Option<&SketchPattern> {
        self.patterns.iter().find(|p| p.id() == id)
    }

    pub(in crate::document::sketch) fn retain_patterns(&mut self, prior: &Sketch) {
        if self.patterns.is_empty() {
            return;
        }
        let unchanged_curve = |id| match (prior.curve(id), self.curve(id)) {
            (Some(a), Some(b)) => {
                std::mem::discriminant(&a) == std::mem::discriminant(&b)
                    && loops::curve_points(a).eq(loops::curve_points(b))
            }
            _ => false,
        };
        let before: BTreeMap<_, _> = prior.constraints.iter().copied().collect();
        let after: BTreeMap<_, _> = self.constraints.iter().copied().collect();
        let keep: Vec<_> = self
            .patterns
            .iter()
            .map(|p| {
                let Some(old) = prior.sketch_pattern_by_id(p.id()) else {
                    return true;
                };
                old != p
                    || (p
                        .seeds.curves
                        .iter()
                        .chain(p.copies.iter().flat_map(|c| &c.curves))
                        .all(|&c| unchanged_curve(c))
                        && (!p.has_points() || p.check(self).is_ok())
                        && p.guides.iter().all(|&c| unchanged_curve(c))
                        && p.relations
                            .iter()
                            .all(|id| after.contains_key(id) && before.get(id) == after.get(id))
                        && match p.layout {
                            SketchPatternLayout::Row {
                                direction: SketchRowDirection::Line(line),
                                ..
                            } => unchanged_curve(line),
                            SketchPatternLayout::Ring { pivot, .. } => self.point(pivot).is_ok(),
                            _ => true,
                        })
            })
            .collect();
        let mut keep = keep.into_iter();
        self.patterns.retain(|_| keep.next().unwrap());
    }
}

impl Document {
    pub fn sketch_row(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        spacing: f64,
        direction: SketchRowDirection,
    ) -> Result<Vec<CurveId>, String> {
        self.create_sketch_pattern(
            sketch,
            curves,
            SketchPatternLayout::Row {
                direction,
                count: [count, 1],
                spacing: [spacing, 10.],
            },
        )
    }

    pub fn sketch_ring(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        pivot: PointId,
    ) -> Result<Vec<CurveId>, String> {
        self.create_sketch_pattern(sketch, curves, SketchPatternLayout::Ring { count, pivot })
    }

    pub fn create_sketch_pattern(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        layout: SketchPatternLayout,
    ) -> Result<Vec<CurveId>, String> {
        let seeds = curves.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
        self.change_sketch_pattern(sketch, PatternEntities { curves: seeds, points: vec![] }, layout, None)
            .map(|copies| copies.into_iter().flat_map(|c| c.curves).collect())
    }

    pub fn create_sketch_pattern_members(
        &mut self,
        sketch: ItemId,
        members: &[SketchPatternMember],
        layout: SketchPatternLayout,
    ) -> Result<Vec<SketchPatternMember>, String> {
        let mut seeds = PatternEntities::default();
        for member in members.iter().copied().collect::<BTreeSet<_>>() {
            match member {
                SketchPatternMember::Curve(curve) => seeds.curves.push(curve),
                SketchPatternMember::Point(point) => seeds.points.push(point),
            }
        }
        self.change_sketch_pattern(sketch, seeds, layout, None)
            .map(|copies| copies.iter().flat_map(PatternEntities::members).collect())
    }

    pub fn edit_sketch_pattern(
        &mut self,
        sketch: ItemId,
        id: impl Into<SketchPatternMember>,
        layout: SketchPatternLayout,
    ) -> Result<Vec<CurveId>, String> {
        self.update_sketch_pattern(sketch, id.into(), layout)
            .map(|copies| copies.into_iter().flat_map(|c| c.curves).collect())
    }

    pub fn edit_sketch_pattern_members(
        &mut self,
        sketch: ItemId,
        id: SketchPatternMember,
        layout: SketchPatternLayout,
    ) -> Result<Vec<SketchPatternMember>, String> {
        self.update_sketch_pattern(sketch, id, layout)
            .map(|copies| copies.iter().flat_map(PatternEntities::members).collect())
    }

    fn update_sketch_pattern(
        &mut self,
        sketch: ItemId,
        id: SketchPatternMember,
        layout: SketchPatternLayout,
    ) -> Result<Vec<PatternEntities>, String> {
        let pattern = self
            .sketch(sketch)
            .and_then(|s| s.sketch_pattern_by_id(id))
            .ok_or("Select a seed or copy of the sketch pattern to edit.")?;
        match (pattern.layout, layout) {
            (
                SketchPatternLayout::Ring { pivot: a, .. },
                SketchPatternLayout::Ring { pivot: b, .. },
            ) if a == b => {}
            (SketchPatternLayout::Row { .. }, SketchPatternLayout::Row { .. }) => {}
            _ => return Err("Keep the same pattern type and ring centre when editing.".into()),
        }
        if pattern.layout == layout {
            return Ok(pattern.copies.clone());
        }
        self.change_sketch_pattern(sketch, pattern.seeds.clone(), layout, Some(id))
    }

    fn change_sketch_pattern(
        &mut self,
        sketch: ItemId,
        seeds: PatternEntities,
        layout: SketchPatternLayout,
        edit: Option<SketchPatternMember>,
    ) -> Result<Vec<PatternEntities>, String> {
        layout.check()?;
        let (copied, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            if matches!(layout, SketchPatternLayout::Ring { pivot, .. }
                if s.free_points().iter().any(|&(point, _)| point == pivot))
            {
                return Err("A free-standing point is a hole position. Use the sketch origin or a curve point as the ring centre.".into());
            }
            if seeds.members().next().is_none() {
                return Err("Pick drawing curves or free-standing points to copy.".into());
            }
            let free: BTreeSet<_> = s.free_points().into_iter().map(|(id, _)| id).collect();
            if !seeds.points.iter().all(|p| free.contains(p)) {
                return Err("Pick only points that stand on their own, or pick their curves to copy them.".into());
            }
            let originals = if seeds.curves.is_empty() { vec![] } else { s.pattern_originals(&seeds.curves)? };
            let vertices: BTreeSet<_> = originals
                .iter()
                .flat_map(|(_, c)| loops::curve_points(*c))
                .chain(seeds.points.iter().copied())
                .collect();
            let (pattern_index, mut existing) = if let Some(id) = edit {
                let index = s
                    .patterns
                    .iter()
                    .position(|p| p.id() == id)
                    .ok_or("The sketch pattern is missing.")?;
                let old = s.patterns.remove(index);
                (index, s.remove_pattern_copies(&old, layout)?)
            } else {
                (s.patterns.len(), BTreeMap::new())
            };
            let first_guide = ids[1];
            let first_relation = ids[2];
            let mut place = Placement::new(s, layout, ids)?;
            let mut copies = Vec::new();
            for cell in layout.instances() {
                if let Some(kept) = existing.remove(&cell) {
                    let mut points = s.pattern_points(&originals, &kept.curves)?;
                    points.extend(seeds.points.iter().copied().zip(kept.points.iter().copied()));
                    for (p, q) in points {
                        place.vertex(s, p, cell, Some(q), ids)?;
                    }
                    for (&(_, source), &copy) in originals.iter().zip(&kept.curves) {
                        if let (
                            Curve::Circle { radius, .. },
                            Some((_, Curve::Circle { radius: r, .. })),
                        ) = (source, s.curves.iter_mut().find(|(id, _)| *id == copy))
                        {
                            *r = radius;
                        }
                    }
                    for (&(seed, curve), &copy) in originals.iter().zip(&kept.curves) {
                        if matches!(curve, Curve::Circle { .. }) {
                            s.add_constraint(Constraint::Equal(seed, copy), ids)?;
                        }
                    }
                    copies.push(kept);
                } else {
                    let mut points = BTreeMap::new();
                    for &p in &vertices {
                        points.insert(p, place.vertex(s, p, cell, None, ids)?);
                    }
                    copies.push(PatternEntities {
                        curves: s.copy_curves(&originals, &points, false, ids)?,
                        points: seeds.points.iter().map(|p| points[p]).collect(),
                    });
                }
            }
            s.patterns.insert(
                pattern_index,
                SketchPattern {
                    layout,
                    seeds,
                    copies: copies.clone(),
                    guides: s
                        .guides
                        .iter()
                        .copied()
                        .filter(|&id| u64::from(id) >= first_guide)
                        .collect(),
                    relations: s
                        .constraints
                        .iter()
                        .map(|&(id, _)| id)
                        .filter(|&id| u64::from(id) >= first_relation)
                        .collect(),
                },
            );
            s.patterns[pattern_index].check(s)?;
            Ok(copies)
        })?;
        self.name_last_edit(match (edit, layout) {
            (None, SketchPatternLayout::Row { .. }) => "Sketch Row",
            (None, SketchPatternLayout::Ring { .. }) => "Sketch Ring",
            (Some(_), SketchPatternLayout::Row { .. }) => "Edit Sketch Row",
            (Some(_), SketchPatternLayout::Ring { .. }) => "Edit Sketch Ring",
        });
        Ok(copied)
    }
}

impl Sketch {
    fn remove_pattern_copies(
        &mut self,
        old: &SketchPattern,
        layout: SketchPatternLayout,
    ) -> Result<BTreeMap<[usize; 2], PatternEntities>, String> {
        let [columns, rows] = layout.dimensions();
        let mut existing = BTreeMap::new();
        let mut removed = std::collections::HashSet::new();
        let mut removed_points = std::collections::HashSet::new();
        for (cell @ [col, row], ids) in old.layout.instances().zip(&old.copies) {
            if col < columns && row < rows {
                existing.insert(cell, ids.clone());
            } else {
                removed.extend(ids.curves.iter().copied());
                removed_points.extend(ids.points.iter().copied());
            }
        }
        if self.patterns.iter().any(|p| p.seeds.curves.iter().any(|c| removed.contains(c))
            || p.seeds.points.iter().any(|p| removed_points.contains(p))
            || matches!(p.layout, SketchPatternLayout::Row { direction: SketchRowDirection::Line(c), .. } if removed.contains(&c)))
        {
            return Err("A copy to be removed is used by another sketch pattern. Edit that pattern first.".into());
        }
        let mut pivot_points: BTreeSet<_> = self
            .patterns
            .iter()
            .chain(std::iter::once(old))
            .filter_map(|p| match p.layout {
                SketchPatternLayout::Ring { pivot, .. } => Some(pivot),
                _ => None,
            })
            .collect();
        if pivot_points.iter().any(|point| removed_points.contains(point)) {
            return Err("A point to be removed is a sketch ring centre. Edit that ring first.".into());
        }
        if self.curves.iter().any(|(c, curve)| {
            removed.contains(c) && loops::curve_points(*curve).any(|p| pivot_points.contains(&p))
        }) {
            return Err(
                "A copy to be removed carries a sketch ring centre. Edit that ring first.".into(),
            );
        }
        let guides = old.guides.iter().copied().collect();
        let relations: BTreeSet<_> = old.relations.iter().copied().collect();
        if self.constraints.iter().any(|(id, c)| {
            !relations.contains(id) && loops::uses_removed(*c, &Default::default(), &guides)
        }) {
            return Err(
                "Remove the extra relation on a pattern guide before editing this pattern.".into(),
            );
        }
        removed.extend(old.guides.iter().copied());
        // Another curve or relation can use an ordinary point created to anchor
        // a ring's guides to the fixed origin. Keep that anchor when the ring is edited.
        let shared_anchor = self.constraints.iter().find_map(|&(id, constraint)| {
            let Constraint::Coincident(point, datum) = constraint else {
                return None;
            };
            if !relations.contains(&id) || !self.is_datum_point(datum) {
                return None;
            }
            let point_set = [point].into_iter().collect();
            let no_curves = Default::default();
            let used = pivot_points.contains(&point)
                || self.curves.iter().any(|(c, curve)| {
                    !removed.contains(c) && loops::curve_points(*curve).any(|p| p == point)
                })
                || self.constraints.iter().any(|(key, c)| {
                    !relations.contains(key) && loops::uses_removed(*c, &point_set, &no_curves)
                });
            used.then_some((id, point))
        });
        if let Some((_, point)) = shared_anchor {
            pivot_points.insert(point);
        }
        // Removing the old guides must leave every surviving hole position intact.
        pivot_points.extend(old.seeds.points.iter().copied());
        pivot_points.extend(existing.values().flat_map(|copy| copy.points.iter().copied()));
        self.constraints.retain(|(id, _)| {
            !relations.contains(id) || shared_anchor.is_some_and(|(keep, _)| keep == *id)
        });
        self.remove_curves_keep_points(&removed, &pivot_points);
        self.points.retain(|(point, _)| !removed_points.contains(point));
        self.constraints.retain(|(_, c)| !loops::uses_removed(*c, &removed_points, &Default::default()));
        Ok(existing)
    }

    fn pattern_points(
        &self,
        originals: &[(CurveId, Curve)],
        copies: &[CurveId],
    ) -> Result<BTreeMap<PointId, PointId>, String> {
        let mut points = BTreeMap::new();
        for (&(_, seed), &id) in originals.iter().zip(copies) {
            let copy = self.curve(id).ok_or("A pattern copy is missing.")?;
            points.extend(loops::curve_points(seed).zip(loops::curve_points(copy)));
        }
        Ok(points)
    }
}

enum Placement {
    Row {
        line: Option<CurveId>,
        along: P2,
        across: P2,
        spacing: P2,
    },
    Ring {
        count: usize,
        pivot: PointId,
        center: P2,
        pole: PointId,
        bases: BTreeMap<PointId, CurveId>,
    },
}

impl Placement {
    fn new(
        s: &mut Sketch,
        layout: SketchPatternLayout,
        ids: &mut SketchIds,
    ) -> Result<Self, String> {
        Ok(match layout {
            SketchPatternLayout::Row {
                direction, spacing, ..
            } => {
                let (line, along) = match direction {
                    SketchRowDirection::X => (None, [1., 0.]),
                    SketchRowDirection::Y => (None, [0., 1.]),
                    SketchRowDirection::Line(id) => (Some(id), s.line_direction(id)?.1),
                };
                let across = if direction == SketchRowDirection::Y {
                    [1., 0.]
                } else {
                    [-along[1], along[0]]
                };
                Self::Row {
                    line,
                    along,
                    across,
                    spacing,
                }
            }
            SketchPatternLayout::Ring { count, pivot } => {
                let center = s.point(pivot)?;
                let pole = if s.is_datum_point(pivot) && count > 2 {
                    let p = s.copy_point(center, ids)?;
                    s.add_constraint(Constraint::Coincident(p, pivot), ids)?;
                    p
                } else {
                    pivot
                };
                Self::Ring {
                    count,
                    pivot,
                    center,
                    pole,
                    bases: BTreeMap::new(),
                }
            }
        })
    }

    fn vertex(
        &mut self,
        s: &mut Sketch,
        p: PointId,
        [col, row]: [usize; 2],
        existing: Option<PointId>,
        ids: &mut SketchIds,
    ) -> Result<PointId, String> {
        let [x, y] = s.point(p)?;
        match self {
            Self::Row {
                line,
                along,
                across,
                spacing,
            } => {
                let shift: P2 = std::array::from_fn(|i| {
                    along[i] * spacing[0] * col as f64 + across[i] * spacing[1] * row as f64
                });
                let q = Self::position(s, existing, [x + shift[0], y + shift[1]], ids)?;
                if let Some(line) = *line {
                    let guide = s.guide(p, q, ids)?;
                    let angle = s
                        .geometry()
                        .line_angle(line, guide)
                        .map_err(|e| e.message)?;
                    s.add_constraint(Constraint::Angle(line, guide, angle), ids)?;
                    s.add_constraint(Constraint::Length(guide, shift[0].hypot(shift[1])), ids)?;
                } else {
                    s.add_constraint(Constraint::TranslationX(p, q, shift[0]), ids)?;
                    s.add_constraint(Constraint::TranslationY(p, q, shift[1]), ids)?;
                }
                Ok(q)
            }
            Self::Ring {
                count,
                pivot,
                center: [cx, cy],
                pole,
                bases,
            } => {
                if p == *pivot {
                    return Ok(p);
                }
                let (x, y) = (x - *cx, y - *cy);
                if x.hypot(y) <= 1e-9 {
                    return Err(
                        "Choose a ring centre away from any other seed point at the same location."
                            .into(),
                    );
                }
                let turn = std::f64::consts::TAU * col as f64 / *count as f64;
                let (sin, cos) = turn.sin_cos();
                let q = Self::position(
                    s,
                    existing,
                    [*cx + cos * x - sin * y, *cy + sin * x + cos * y],
                    ids,
                )?;
                if col * 2 == *count {
                    let diameter = s.guide(p, q, ids)?;
                    s.add_constraint(Constraint::Midpoint(*pivot, diameter), ids)?;
                } else {
                    let base = match bases.get(&p) {
                        Some(&id) => id,
                        None => {
                            let id = s.guide(*pole, p, ids)?;
                            bases.insert(p, id);
                            id
                        }
                    };
                    let ray = s.guide(*pole, q, ids)?;
                    s.add_constraint(Constraint::Equal(base, ray), ids)?;
                    let degrees = turn.to_degrees();
                    s.add_constraint(
                        Constraint::Angle(base, ray, degrees.min(360. - degrees)),
                        ids,
                    )?;
                }
                Ok(q)
            }
        }
    }

    fn position(
        s: &mut Sketch,
        existing: Option<PointId>,
        at: P2,
        ids: &mut SketchIds,
    ) -> Result<PointId, String> {
        if let Some(id) = existing {
            solid_engine::check_coordinate(at)?;
            if s.point(id)? != at && s.constraints.iter().any(|(_, c)| *c == Constraint::Fix(id)) {
                return Err(
                    "Remove Fix from the pattern copy before changing its placement.".into(),
                );
            }
            s.points
                .iter_mut()
                .find(|(p, _)| *p == id)
                .ok_or("A pattern point is missing.")?
                .1 = at;
            Ok(id)
        } else {
            s.copy_point(at, ids)
        }
    }
}
