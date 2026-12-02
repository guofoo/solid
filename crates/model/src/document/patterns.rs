use super::{transform_bounds, valid_angle, CombineMode, Document, Item, ItemId, Kind};
use solid_engine::{placement_matrix, FacePick, PatternStep, Plane3, Solid, P3};

/// A positive axis in the feature's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// The instances to union with the source body, in the feature's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternKind {
    /// `count` bodies in all, including the source. Negative spacing reverses the direction.
    Linear {
        axis: Axis,
        spacing: f64,
        count: u32,
    },
    /// `count` bodies in all, starting with the source and rotating by `angle` degrees about
    /// the line through `center` along `axis`. A partial sweep includes both ends.
    /// A full circle omits the duplicate at 360°.
    Circular {
        axis: Axis,
        center: P3,
        angle: f64,
        count: u32,
    },
}

impl PatternKind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Linear { .. } => "Linear Pattern",
            Self::Circular { .. } => "Circular Pattern",
        }
    }

    pub fn count(self) -> u32 {
        match self {
            Self::Linear { count, .. } | Self::Circular { count, .. } => count,
        }
    }

    pub(crate) fn invalid_property(self) -> Option<&'static str> {
        if !(2..=200).contains(&self.count()) {
            return Some("count (must be from 2 to 200)");
        }
        match self {
            Self::Linear { spacing, .. } if !spacing.is_finite() || spacing == 0. => {
                Some("spacing (must be finite and nonzero)")
            }
            Self::Circular { angle, .. } if !valid_angle(angle) => {
                Some("angle (must be greater than 0 and at most 360 degrees)")
            }
            Self::Circular { center, .. } if !center.iter().all(|v| v.is_finite()) => {
                Some("center (must have three finite coordinates)")
            }
            _ => None,
        }
    }

    fn step(self) -> PatternStep {
        match self {
            Self::Linear { axis, spacing, .. } => {
                let mut delta = [0.; 3];
                delta[axis.index()] = spacing;
                PatternStep::Linear(delta)
            }
            Self::Circular { axis, center, angle, count } => {
                let mut degrees = [0.; 3];
                degrees[axis.index()] = angle / f64::from(if angle == 360. { count } else { count - 1 });
                PatternStep::Circular { degrees, center }
            }
        }
    }

    pub fn solid(self, source: Box<Solid>) -> Solid {
        Solid::Pattern { solid: source, step: self.step(), count: self.count() }
    }

    pub(super) fn bounds(self, source: [P3; 2]) -> [P3; 2] {
        let step = self.step();
        let last = self.count() - 1;
        let mut bounds = source;
        let mut include = |i| {
            let (position, rotation) = step.placement(i);
            bounds = union_bounds(bounds, transform_bounds(position, rotation, source));
        };
        include(last);
        if let Self::Circular { axis, center, angle, count } = self {
            // Each corner's projected extrema are the discrete copies nearest
            // the four quadrant crossings, plus the two ends of a partial turn.
            let u = (axis.index() + 1) % 3;
            let v = (u + 1) % 3;
            let spacing = angle / f64::from(if angle == 360. { count } else { last });
            for x in source.map(|p| p[u] - center[u]) {
                for y in source.map(|p| p[v] - center[v]) {
                    let start = y.atan2(x).to_degrees();
                    for quadrant in [0., 90., 180., 270.] {
                        let i = (quadrant - start).rem_euclid(360.) / spacing;
                        include((i.floor() as u32).min(last));
                        include((i.ceil() as u32).min(last));
                    }
                }
            }
        }
        bounds
    }
}

pub(super) fn union_bounds(a: [P3; 2], b: [P3; 2]) -> [P3; 2] {
    [
        std::array::from_fn(|i| a[0][i].min(b[0][i])),
        std::array::from_fn(|i| a[1][i].max(b[1][i])),
    ]
}

pub(super) fn mirror_bounds(source: [P3; 2], plane: Plane3, offset: f64, keep: bool) -> [P3; 2] {
    let axis = match plane {
        Plane3::Yz => 0,
        Plane3::Xz => 1,
        Plane3::Xy => 2,
    };
    let mut reflected = source;
    reflected[0][axis] = 2. * offset - source[1][axis];
    reflected[1][axis] = 2. * offset - source[0][axis];
    if keep {
        union_bounds(source, reflected)
    } else {
        reflected
    }
}

impl Kind {
    pub fn repeatable(&self) -> bool {
        self.whole_body() == Some(false) || matches!(self, Self::Hole { .. } | Self::Combine { mode: CombineMode::Union | CombineMode::Cut, .. })
    }

    pub fn default_whole_pattern(&self) -> bool {
        self.whole_body() != Some(false) && !matches!(self, Self::Hole { .. } | Self::Combine { mode: CombineMode::Cut, .. })
    }

    pub fn whole_body(&self) -> Option<bool> {
        match self {
            Self::Pattern { whole_body, .. } | Self::Mirror { whole_body, .. } => Some(*whole_body),
            _ => None,
        }
    }

    /// Evaluate a pattern or mirror in its own frame, including its input placement.
    pub fn repeated_solid(&self, input: &Item, source: Solid) -> Option<Solid> {
        if self.whole_body()? {
            self.modified_solid(Box::new(input.place(source)))
        } else {
            let repeated = input.kind.repeatable().then(|| self.repeat_feature(input, source)).flatten();
            Some(repeated.unwrap_or_else(|| Solid::Invalid(format!(
                "{} cannot be repeated as a feature. Select a Hole, Cut or Union.", input.name
            ))))
        }
    }

    fn repeat_feature(&self, input: &Item, source: Solid) -> Option<Solid> {
        if input.suppressed { return Some(input.place(source)); }
        match source {
            Solid::Tagged { solid, mut tag } => {
                let repeated=self.repeat_feature(input,*solid)?;
                if !tag.picks.is_empty() && matches!(repeated,Solid::Holes{..}) {
                    let rotation=|r| placement_matrix([0.;3],r).map(|[x,y,z,_]|[x,y,z]);
                    match *self {
                        Self::Pattern {pattern,..} => tag.repeat_copy_axes(input.rotation, (0..pattern.count()).map(|i| rotation(pattern.step().placement(i).1))),
                        Self::Mirror {plane,keep,..} => {
                            let axis=match plane { Plane3::Yz=>0,Plane3::Xz=>1,Plane3::Xy=>2 };
                            let same=rotation([0.;3]);
                            let mut image=same;
                            image[axis][axis]= -1.;
                            tag.repeat_copy_axes(input.rotation, keep.then_some(same).into_iter().chain([image]));
                        }
                        _ => return None,
                    }
                }
                Some(repeated.tagged(*tag))
            }
            Solid::Boolean { mode, a, tools } => Some(Solid::Boolean {
                mode, a: Box::new(input.place(*a)),
                tools: tools.into_iter().map(|tool| self.modified_solid(Box::new(input.place(tool))))
                    .collect::<Option<_>>()?,
            }),
            Solid::Hole { solid, diameter, depth, at } => self.repeat_holes(input, *solid, diameter, depth, at, &[at]),
            Solid::Holes { solid, diameter, depth, seed, picks } =>
                self.repeat_holes(input, *solid, diameter, depth, seed, &picks),
            // A suppressed seed or intermediate row passes the placed input through.
            passthrough @ Solid::Placed { .. } if input.kind.whole_body() == Some(false) => Some(input.place(passthrough)),
            error @ Solid::Invalid(_) => Some(error),
            _ => None,
        }
    }
    fn repeat_holes(&self, input: &Item, body: Solid, diameter: f64, depth: Option<f64>, seed: FacePick, entries: &[FacePick]) -> Option<Solid> {
        let place = |p| placed_pick(p, input.position, input.rotation);
        let mut picks = Vec::new();
        match *self {
            Self::Pattern { pattern, .. } => {
                for i in 0..pattern.count() {
                    let (p, r) = pattern.step().placement(i);
                    picks.extend(entries.iter().map(|&at| placed_pick(place(at), p, r)));
                }
            }
            Self::Mirror { plane, offset, keep, .. } => {
                let axis = match plane { Plane3::Yz => 0, Plane3::Xz => 1, Plane3::Xy => 2 };
                if keep { picks.extend(entries.iter().copied().map(place)); }
                picks.extend(entries.iter().map(|&at| {
                    let mut at = place(at);
                    at.point[axis] = 2. * offset - at.point[axis];
                    at.normal[axis] *= -1.;
                    at
                }));
            }
            _ => return None,
        }
        Some(Solid::Holes { solid: Box::new(input.place(body)), diameter, depth, seed: place(seed), picks })
    }

}

fn placed_pick(at: FacePick, position: P3, rotation: P3) -> FacePick {
    let matrix = placement_matrix(position, rotation);
    let turn = |v: P3| matrix.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
    let point = turn(at.point);
    FacePick { point: std::array::from_fn(|i| point[i] + position[i]), normal: turn(at.normal) }
}

impl Document {
    // Bounds are in the outer row's local frame. Only a Union's tools can extend its base.
    pub(super) fn feature_repeat_bounds(&self, outer: &Item) -> [P3; 2] {
        let mut stages = Vec::new();
        let mut seed = outer;
        while seed.kind.whole_body() == Some(false) {
            stages.push(seed);
            seed = self.inputs_of(seed.id)[0];
        }
        let mut tools = Vec::new();
        let mut body = if let Kind::Combine { mode: CombineMode::Union, inputs } = &seed.kind {
            let bounds = |id| transform_bounds(seed.position, seed.rotation, self.placed_bounds(self.item(id).unwrap()));
            if !seed.suppressed { tools.extend(inputs[1..].iter().map(|&id| bounds(id))); }
            bounds(inputs[0])
        } else { self.placed_bounds(seed) };
        let mut repeat = true;
        for stage in stages.into_iter().rev() {
            repeat &= !stage.suppressed;
            if repeat {
                for tool in &mut tools {
                    *tool = match stage.kind {
                        Kind::Pattern { pattern, .. } => pattern.bounds(*tool),
                        Kind::Mirror { plane, offset, keep, .. } => mirror_bounds(*tool, plane, offset, keep),
                        _ => unreachable!(),
                    };
                }
            }
            if stage.id != outer.id {
                for bounds in std::iter::once(&mut body).chain(&mut tools) {
                    *bounds = transform_bounds(stage.position, stage.rotation, *bounds);
                }
            }
        }
        tools.into_iter().fold(body, union_bounds)
    }

    /// Pattern or mirror that owns this item as its feature seed.
    pub fn repeated_by(&self, id: ItemId) -> Option<&Item> {
        self.item(self.parent_of(id)?).filter(|p| p.kind.whole_body() == Some(false))
    }

    /// Remember the input tree of a successful build without editing the document.
    /// History shares these immutable recipes. They never participate in solid_of or export.
    pub fn remember_pattern_build(&mut self, id: ItemId) {
        let Some(root) = self.item(id).filter(|i| i.kind.whole_body().is_some()) else { return };
        if !self.inputs_of(id)[0].kind.repeatable() { return; }
        if self.pattern_previews.contains_key(&id) && self.changed_pattern_preview(id).is_none() { return; }
        let by_id: std::collections::HashMap<_, _> = self.items.iter().map(|i| (i.id, i)).collect();
        let mut items = Vec::new();
        let mut pending = vec![root];
        while let Some(i) = pending.pop() {
            items.push(i.clone());
            pending.extend(i.input_ids().map(|input| by_id[input]));
        }
        self.pattern_previews.insert(id, std::sync::Arc::new(Document::with_items(items, 1)));
    }

    pub(crate) fn changed_pattern_preview(&self, id: ItemId) -> Option<&Document> {
        let previous = self.pattern_previews.get(&id)?;
        let by_id: std::collections::HashMap<_, _> = self.items.iter().map(|i| (i.id, i)).collect();
        previous.items.iter().any(|old| !by_id.get(&old.id).is_some_and(|i|
            old.kind == i.kind && old.pick_names == i.pick_names && old.suppressed == i.suppressed &&
            (i.id == id || (old.position == i.position && old.rotation == i.rotation))
        )).then_some(previous)
    }

    /// A prior successful row in the current root's local frame, for a failed display only.
    pub fn previous_pattern_solid(&self, id: ItemId) -> Option<Solid> {
        self.changed_pattern_preview(id)?.solid_of(id)
    }

    // Count every leaf instance in repeated subtrees (including originals).
    // Suppression passes the source through once. Enabling rechecks its factor.
    fn copy_budget(&self, change: Option<(ItemId, u32, bool)>, duplicate: &[ItemId]) -> Result<(), String> {
        const LIMIT: u32 = 4096;
        let by_id: std::collections::HashMap<_, _> = self.items.iter().map(|i| (i.id, i)).collect();
        let mut pending = Vec::new();
        for root in self.roots() {
            pending.push((root, 1u32));
            for _ in duplicate.iter().filter(|&&id| id == root.id) { pending.push((root, 1)); }
        }
        let mut total = 0u32;
        while let Some((item, multiplier)) = pending.pop() {
            let mut factor = match item.kind {
                Kind::Pattern { pattern, .. } => pattern.count(),
                Kind::Mirror { keep: true, .. } => 2,
                _ => 1,
            };
            if item.suppressed { factor = 1; }
            if let Some((_, count, wrapping)) = change.filter(|(id, _, _)| *id == item.id) {
                factor = if wrapping { factor.saturating_mul(count) } else { count };
            }
            let copies = multiplier.saturating_mul(factor);
            if item.input_ids().next().is_none() && copies > 1 { total = total.saturating_add(copies); }
            if copies > LIMIT || total > LIMIT {
                return Err(format!("A document can contain at most {LIMIT} patterned or mirrored body instances."));
            }
            pending.extend(item.input_ids().map(|id| (by_id[id], copies)));
        }
        Ok(())
    }

    pub fn check_copy_count(&self, body: ItemId, count: u32, wrapping: bool) -> Result<(), String> {
        if !wrapping && self.item(body).is_some_and(|i| i.suppressed) { return Ok(()); }
        self.copy_budget(Some((body, count, wrapping)), &[])
    }

    pub fn check_enable_copies(&self, id: ItemId) -> Result<(), String> {
        let count = match self.item(id).map(|i| &i.kind) {
            Some(Kind::Pattern { pattern, .. }) => pattern.count(),
            Some(Kind::Mirror { keep: true, .. }) => 2,
            _ => return Ok(()),
        };
        self.copy_budget(Some((id, count, false)), &[])
    }

    pub fn check_duplicate_copies(&self, roots: &[ItemId]) -> Result<(), String> {
        self.copy_budget(None, roots)
    }

    /// Patterns a root body along an axis in the document frame. One undo step.
    pub fn pattern(&mut self, body: ItemId, pattern: PatternKind) -> Option<ItemId> {
        self.check_copy_count(body, pattern.count(), true).ok()?;
        self.modify(
            body,
            pattern.name(),
            Kind::Pattern {
                source: body,
                whole_body: self.item(body)?.kind.default_whole_pattern(),
                pattern,
            },
        )
    }

    pub fn set_whole_body(&mut self, id: ItemId, value: bool) -> bool {
        if !self.inputs_of(id).first().is_some_and(|i| i.kind.repeatable()) { return false; }
        self.change(id, |item| match &mut item.kind {
            Kind::Pattern { whole_body, .. } | Kind::Mirror { whole_body, .. } => *whole_body = value,
            _ => (),
        })
    }

    /// Edits the pattern parameters, preserving the source. One undo step.
    pub fn set_pattern(&mut self, id: ItemId, pattern: PatternKind) -> bool {
        pattern.invalid_property().is_none() && self.check_copy_count(id, pattern.count(), false).is_ok()
            && self.change(id, |item| {
                if let Kind::Pattern { pattern: old, .. } = &mut item.kind {
                    *old = pattern;
                }
            })
    }

    /// Reflects a root body in the document frame, optionally keeping the original. One undo step.
    pub fn mirror(
        &mut self,
        body: ItemId,
        plane: Plane3,
        offset: f64,
        keep: bool,
    ) -> Option<ItemId> {
        self.mirror_with_mode(body, plane, offset, keep, true)
    }

    pub fn mirror_with_mode(&mut self, body: ItemId, plane: Plane3, offset: f64, keep: bool, whole_body: bool) -> Option<ItemId> {
        if !whole_body && !self.item(body)?.kind.repeatable() { return None; }
        self.check_copy_count(body, if keep { 2 } else { 1 }, true).ok()?;
        self.modify(
            body,
            "Mirror",
            Kind::Mirror {
                source: body,
                whole_body,
                plane,
                offset,
                keep,
            },
        )
    }

    /// Edits the mirror plane, offset and keep flag, preserving the source. One undo step.
    pub fn set_mirror(&mut self, id: ItemId, plane: Plane3, offset: f64, keep: bool) -> bool {
        offset.is_finite() && self.check_copy_count(id, if keep { 2 } else { 1 }, false).is_ok()
            && self.change(id, |item| {
                if let Kind::Mirror { source, whole_body, .. } = item.kind {
                    item.kind = Kind::Mirror {
                        source, whole_body,
                        plane,
                        offset,
                        keep,
                    };
                }
            })
    }
}
