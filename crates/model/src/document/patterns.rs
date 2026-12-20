use super::{transform_bounds, valid_angle, CombineMode, Document, Item, ItemId, Kind};
use solid_engine::{PatternStep, PickName, Plane3, Repeat, RepeatOperation, Solid, P3};

/// A positive axis in the feature's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn delta(self, spacing: f64) -> P3 {
        let mut delta = [0.; 3];
        delta[self.index()] = spacing;
        delta
    }

    fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// The independently editable second direction of a linear pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatternDirection {
    pub axis: Axis,
    pub spacing: f64,
    pub count: u32,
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
    /// The direction comes from the edge name on the item.
    LinearEdge { spacing: f64, count: u32 },
    LinearCylinder { spacing: f64, count: u32 },
    /// A missing first axis uses the edge name on the item.
    LinearGrid { axis: Option<Axis>, spacing: f64, count: u32, second: PatternDirection },
    CircularPick { angle: f64, count: u32 },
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
            Self::Linear { .. } | Self::LinearEdge { .. } | Self::LinearCylinder { .. } | Self::LinearGrid { .. } => "Linear Pattern",
            Self::Circular { .. } | Self::CircularPick { .. } => "Circular Pattern",
        }
    }

    pub fn count(self) -> u32 {
        match self {
            Self::Linear { count, .. } | Self::LinearEdge { count, .. } | Self::LinearCylinder { count, .. } | Self::Circular { count, .. } | Self::CircularPick { count, .. } => count,
            Self::LinearGrid { count, second, .. } => count.saturating_mul(second.count),
        }
    }

    pub(crate) fn invalid_property(self) -> Option<&'static str> {
        if let Self::LinearGrid { axis, spacing, count, second } = self {
            if !(2..=200).contains(&count) || !(2..=200).contains(&second.count) {
                return Some("count (each direction must be from 2 to 200)");
            }
            if [spacing, second.spacing].iter().any(|s| !s.is_finite() || *s == 0.) {
                return Some("spacing (each direction must be finite and nonzero)");
            }
            if axis == Some(second.axis) {
                return Some("directions (choose a different Axis 2)");
            }
        } else if !(2..=200).contains(&self.count()) {
            return Some("count (must be from 2 to 200)");
        }
        match self {
            Self::Linear { spacing, .. } | Self::LinearEdge { spacing, .. } | Self::LinearCylinder { spacing, .. } if !spacing.is_finite() || spacing == 0. => {
                Some("spacing (must be finite and nonzero)")
            }
            Self::Circular { angle, .. } | Self::CircularPick { angle, .. } if !valid_angle(angle) => {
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
            Self::Linear { axis, spacing, .. } => PatternStep::Linear(axis.delta(spacing)),
            Self::LinearGrid { axis: Some(axis), spacing, count, second } => PatternStep::Grid {
                first: axis.delta(spacing), second: second.axis.delta(second.spacing), columns: count,
            },
            // Analytic bounds cannot query a named edge. `bounds` handles this case separately.
            Self::LinearEdge { .. } | Self::LinearCylinder { .. } | Self::LinearGrid { axis: None, .. } | Self::CircularPick { .. } => unreachable!("resolve the picked direction before making copies"),
            Self::Circular { axis, center, angle, count } => {
                let mut degrees = [0.; 3];
                degrees[axis.index()] = angle / f64::from(if angle == 360. { count } else { count - 1 });
                PatternStep::Circular { degrees, center }
            }
        }
    }

    /// Why the copies could not be told apart: a spacing, or a turn between copies, below
    /// the modelling tolerance. Checked when a pattern is made or edited; a file that has one
    /// still opens.
    pub fn too_close(self) -> Option<String> {
        if let Self::LinearGrid { axis, spacing, second, .. } = self {
            if axis == Some(second.axis) {
                return Some("Choose an Axis 2 different from the first axis.".into());
            }
            if second.spacing.abs() < solid_engine::SMALLEST_LENGTH {
                return Some(format!("Second Spacing must be at least {:.6} mm so the copies do not lie on one another", solid_engine::SMALLEST_LENGTH));
            }
            return (spacing.abs() < solid_engine::SMALLEST_LENGTH).then(|| {
                format!("Spacing must be at least {:.6} mm so the copies do not lie on one another", solid_engine::SMALLEST_LENGTH)
            });
        }
        match self {
            Self::Linear { spacing, .. } | Self::LinearEdge { spacing, .. } | Self::LinearCylinder { spacing, .. } if spacing.abs() < solid_engine::SMALLEST_LENGTH =>
                Some(format!("Spacing must be at least {:.6} mm so the copies do not lie on one another", solid_engine::SMALLEST_LENGTH)),
            Self::Circular { angle, count, .. } | Self::CircularPick { angle, count }
                if angle / f64::from(if angle == 360. { count } else { count.max(2) - 1 }) < solid_engine::SMALLEST_ANGLE =>
                Some(format!("The angle between copies must be at least {:.6} degrees so they do not lie on one another", solid_engine::SMALLEST_ANGLE)),
            _ => None,
        }
    }

    pub(crate) fn uses_pick(self) -> bool {
        self.uses_edge() || matches!(self, Self::CircularPick { .. } | Self::LinearCylinder { .. })
    }

    pub(crate) fn uses_edge(self) -> bool {
        matches!(self, Self::LinearEdge { .. } | Self::LinearGrid { axis: None, .. })
    }

    pub fn solid(self, source: Box<Solid>) -> Solid {
        if self.uses_pick() {
            return Solid::Invalid("This pattern requires its named input edge.".into());
        }
        Solid::Pattern { solid: source, step: self.step(), count: self.count() }
    }

    pub(super) fn bounds(self, source: [P3; 2]) -> [P3; 2] {
        let last = self.count() - 1;
        if self.uses_edge() || matches!(self, Self::LinearCylinder { .. }) {
            let (pad, second) = match self {
                Self::LinearEdge { spacing, count } | Self::LinearCylinder { spacing, count } => (spacing.abs() * f64::from(count - 1), [0.; 3]),
                Self::LinearGrid { spacing, count, second, .. } =>
                    (spacing.abs() * f64::from(count - 1), second.axis.delta(second.spacing * f64::from(second.count - 1))),
                _ => unreachable!(),
            };
            return [std::array::from_fn(|i| source[0][i] - pad + second[i].min(0.)),
                std::array::from_fn(|i| source[1][i] + pad + second[i].max(0.))];
        }
        if matches!(self, Self::CircularPick { .. }) {
            let span: f64 = (0..3).map(|i| (source[1][i] - source[0][i]).powi(2)).sum();
            let pad = span.sqrt();
            return [source[0].map(|x| x - pad), source[1].map(|x| x + pad)];
        }
        let step = self.step();
        let mut bounds = source;
        let mut include = |i| {
            let (position, rotation) = step.placement(i);
            bounds = union_bounds(bounds, transform_bounds(position, rotation, source));
        };
        include(last);
        if let Self::LinearGrid { count, .. } = self {
            include(count - 1);
            include(last + 1 - count);
        }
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
    /// What kind of repeat this feature is, for the words of an instance in a name (N-367): the
    /// one place the closed list is made, by a match with no default arm, so that a new kind of
    /// feature does not compile until it says what it is. The committed recipe's tag
    /// (`Document::recipe_of`), a preview's tag (the window's pattern commands, a Mirror on a
    /// plane) and the words (`Document::repeat_name`) all read it.
    pub fn repeat_kind(&self) -> solid_engine::RepeatKind {
        use solid_engine::RepeatKind;
        match self {
            Self::Imported(_) | Self::Shape(_) | Self::Sketch(_) | Self::Plane(_) | Self::Extrude { .. } | Self::Rib { .. }
            | Self::Sweep { .. } | Self::Loft { .. } | Self::Revolve { .. } | Self::Fillet { .. } | Self::Chamfer { .. }
            | Self::Shell { .. } | Self::Combine { .. } => RepeatKind::Uncounted,
            // One hole, at its face pick: no instances.
            Self::Hole { sketch: None, .. } => RepeatKind::Uncounted,
            // One hole at every free-standing point of the sketch, each named by its point.
            Self::Hole { sketch: Some(_), .. } => RepeatKind::SketchPoints,
            Self::Mirror { .. } => RepeatKind::Mirror,
            Self::Pattern { pattern, .. } => match pattern {
                PatternKind::Linear { .. } | PatternKind::LinearEdge { .. } | PatternKind::LinearCylinder { .. } => RepeatKind::LinearRow,
                PatternKind::LinearGrid { .. } => RepeatKind::LinearGrid,
                PatternKind::Circular { .. } | PatternKind::CircularPick { .. } => RepeatKind::Circular,
            },
        }
    }

    pub fn repeatable(&self) -> bool {
        self.whole_body() == Some(false) || matches!(self, Self::Hole { .. } | Self::Rib { .. } | Self::Combine { mode: CombineMode::Union | CombineMode::Cut, .. })
    }

    pub fn default_whole_pattern(&self) -> bool {
        self.whole_body() != Some(false) && !matches!(self, Self::Hole { .. } | Self::Rib { .. } | Self::Combine { mode: CombineMode::Cut, .. })
    }

    pub fn whole_body(&self) -> Option<bool> {
        match self {
            Self::Pattern { whole_body, .. } | Self::Mirror { whole_body, .. } => Some(*whole_body),
            _ => None,
        }
    }

    /// Evaluate a pattern or mirror in its own frame, including its input placement. `seed` is
    /// the chain's seed below `input` (`Document::feature_seed`); a feature repeat names it to
    /// the engine, which repeats that row's feature or nothing (seedoff).
    /// `label` is the repeat's own name, by which a Hole's notices name a copy (copysay1).
    pub fn repeated_by(&self, input: &Item, source: Solid, name: Option<PickName>, owner: Option<u64>, seed: ItemId, label: &str) -> Option<Solid> {
        let whole_body = self.whole_body()?;
        if !whole_body && input.suppressed { return Some(input.place(source)); }
        let operation = match *self {
            Self::Pattern { pattern: PatternKind::LinearEdge { spacing, count }, .. } => {
                let Some(name) = name else { return Some(Solid::Invalid("This pattern is missing its picked edge.".into())); };
                RepeatOperation::AlongEdge { name: Box::new(name), spacing, count }
            }
            Self::Pattern { pattern: PatternKind::LinearCylinder { spacing, count }, .. } => {
                let Some(name) = name else { return Some(Solid::Invalid("This pattern is missing its picked cylinder.".into())); };
                RepeatOperation::AlongCylinder { name: Box::new(name), spacing, count }
            }
            Self::Pattern { pattern: PatternKind::LinearGrid { axis: None, spacing, count, second }, .. } => {
                let Some(name) = name else { return Some(Solid::Invalid("This pattern is missing its picked edge.".into())); };
                RepeatOperation::GridAlongEdge { name: Box::new(name), spacing, columns: count,
                    second: second.axis.delta(second.spacing), rows: second.count }
            }
            Self::Pattern { pattern: PatternKind::CircularPick { angle, count }, .. } => {
                let Some(name) = name else { return Some(Solid::Invalid("This pattern is missing its picked axis.".into())); };
                RepeatOperation::AboutPick { name: Box::new(name), angle, count }
            }
            Self::Mirror { offset, keep, .. } if name.is_some() =>
                RepeatOperation::OnFace { name: Box::new(name.unwrap()), offset, keep },
            Self::Pattern { pattern, .. } => RepeatOperation::Pattern { step: pattern.step(), count: pattern.count() },
            Self::Mirror { plane, offset, keep, .. } => RepeatOperation::Mirror { plane, offset, keep },
            _ => return None,
        };
        let repeat = Repeat { operation, position: input.position, rotation: input.rotation, whole_body, seed: (!whole_body).then_some(seed),
            name: solid_engine::RepeatName { label: label.into(), kind: self.repeat_kind() } };
        let repeated = (whole_body || input.kind.repeatable()).then(|| repeat.solid_for(source, owner)).flatten();
        Some(repeated.unwrap_or_else(|| Solid::Invalid(format!(
            "{} cannot be repeated as a feature. Select a Hole, Cut or Union.", input.name
        ))))
    }
}

impl Document {
    /// The body operation that owns an Extrude made from a sketch attached to its stock.
    pub fn attached_extrusion_result(&self, tool: ItemId) -> Option<ItemId> {
        let Kind::Extrude { sketch, .. } = self.item(tool)?.kind else { return None };
        let result = self.parent_of(tool)?;
        let settings = self.extrusion_settings(result)?;
        if settings.tool != tool { return None; }
        let (mut owner, _) = self.sketch_stock(sketch)?;
        while owner != settings.stock { owner = self.parent_of(owner)?; }
        Some(result)
    }

    /// Resolve the row or surface owner of a sketch feature to its operation on stock.
    pub fn sketch_feature_result(&self, item: ItemId) -> Option<ItemId> {
        if matches!(self.item(item)?.kind, Kind::Rib { .. }) { Some(item) }
        else { self.attached_extrusion_result(item) }
    }

    /// A feature repeater whose original seed supplies drills.
    pub fn is_hole_repeater(&self, body: ItemId) -> bool {
        let Some(mut item) = self.item(body) else { return false };
        while !item.suppressed && item.kind.whole_body() == Some(false) {
            let Some(seed) = item.stock_input().and_then(|id| self.item(id)) else { return false };
            if matches!(seed.kind, Kind::Hole { .. }) { return !seed.suppressed; }
            item = seed;
        }
        false
    }

    /// The seed of a chain of feature repeats that stands on `input`: the first row from `input`
    /// down that is not a feature repeat (`input` itself when it is not one).
    pub fn feature_seed(&self, mut input: ItemId) -> ItemId {
        while let Some(item) = self.item(input).filter(|item| item.kind.whole_body() == Some(false)) {
            let Some(next) = item.stock_input() else { break };
            input = next;
        }
        input
    }

    /// A feature repeat with nothing to repeat: a row of its chain, from its input down to its
    /// seed, is switched off. It makes nothing and hands its stock on unchanged, so it has no
    /// count and no notice of its own (seedoff, rulings 1 and 2).
    pub fn repeats_nothing(&self, id: ItemId) -> bool {
        self.repeats_nothing_for(id).is_some()
    }

    /// Why a feature repeat repeats nothing ([`Document::repeats_nothing`]): the nearest row of
    /// its chain, from its input down to its seed, that is itself switched off (seed1, N-203: the
    /// row's mark names it). The row's own switch is not asked.
    pub fn repeats_nothing_for(&self, id: ItemId) -> Option<ItemId> {
        let mut item = self.item(id)?;
        while item.kind.whole_body() == Some(false) {
            let input = item.stock_input().and_then(|id| self.item(id))?;
            if input.suppressed { return Some(input.id); }
            item = input;
        }
        None
    }

    pub fn is_attached_repeat(&self, body: ItemId) -> bool {
        self.sketch_feature_result(body) == Some(body)
            || self.extrusion_settings(body).is_some_and(|s| self.attached_extrusion_result(s.tool) == Some(body))
    }

    /// A feature that a pattern or mirror can repeat where it stands in its part's history,
    /// with later features kept after the repeat: an extrusion or rib from a sketch on the part,
    /// a Hole of any kind (on a face, at a sketch's points, from a plane), or a repeat of these.
    pub fn repeats_in_place(&self, body: ItemId) -> bool {
        let Some(item) = self.item(body) else { return false };
        self.is_attached_repeat(body)
            || matches!(item.kind, Kind::Hole { .. })
            || item.kind.whole_body() == Some(false)
                && self.inputs_of(body).first().is_some_and(|seed| self.repeats_in_place(seed.id))
    }

    pub fn default_whole_repeat(&self, body: ItemId) -> bool {
        !self.is_attached_repeat(body) && self.item(body).is_none_or(|item| item.kind.default_whole_pattern())
    }

    // Bounds are in the outer row's local frame. Only a Union's tools can extend its base.
    pub(super) fn feature_repeat_bounds(&self, outer: &Item) -> [P3; 2] {
        let mut stages = Vec::new();
        let mut seed = outer;
        while seed.kind.whole_body() == Some(false) {
            stages.push(seed);
            seed = self.inputs_of(seed.id)[0];
        }
        let mut tools = Vec::new();
        let mut body = if let Kind::Combine { mode: CombineMode::Union, inputs, .. } = &seed.kind {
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

    /// Why Delete (`removing` false) or Remove Feature (true) leaves a repeated seed: what
    /// was not done first, then why, then what to do (N-088).
    pub fn repeated_feature_refusal(&self, id: ItemId, removing: bool) -> Option<String> {
        let owner = &self.repeated_by(id)?.name;
        let (done, verb) = if removing { ("removed", "Remove") } else { ("deleted", "Delete") };
        Some(format!("{} was not {done}: {owner} repeats it. {verb} {owner} first", self.item(id)?.name))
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
        if pattern.uses_pick() { return None; }
        self.insert_pattern(body, pattern)
    }

    fn insert_pattern(&mut self, body: ItemId, pattern: PatternKind) -> Option<ItemId> {
        if pattern.invalid_property().is_some() || pattern.too_close().is_some() { return None; }
        self.check_copy_count(body, pattern.count(), true).ok()?;
        self.modify(
            body,
            pattern.name(),
            Kind::Pattern {
                source: body,
                whole_body: self.default_whole_repeat(body),
                pattern,
            },
        )
    }

    /// Add the edge-directed pattern and its topology name in one undo step. The direction is
    /// an edge the engine found straight: a round edge cannot be given (review H, finding 5).
    pub fn pattern_on_edge(&mut self, body: ItemId, spacing: f64, count: u32, edge: solid_engine::StraightEdge) -> Option<ItemId> {
        let name = edge.into_name();
        if name.faces.len() != 2 { return None; }
        self.begin_group();
        let id = self.insert_pattern(body, PatternKind::LinearEdge { spacing, count });
        if let Some(id) = id { self.set_pick_names(id, vec![Some(name)]); }
        self.end_group();
        id
    }

    pub fn pattern_along_cylinder(&mut self, body: ItemId, spacing: f64, count: u32, name: PickName) -> Option<ItemId> {
        if name.faces.len() != 1 { return None; }
        self.begin_group();
        let id = self.insert_pattern(body, PatternKind::LinearCylinder { spacing, count });
        if let Some(id) = id { self.set_pick_names(id, vec![Some(name)]); }
        self.end_group();
        id
    }

    pub fn pattern_about_pick(&mut self, body: ItemId, angle: f64, count: u32, name: PickName) -> Option<ItemId> {
        if !(1..=2).contains(&name.faces.len()) { return None; }
        self.begin_group();
        let id = self.insert_pattern(body, PatternKind::CircularPick { angle, count });
        if let Some(id) = id { self.set_pick_names(id, vec![Some(name)]); }
        self.end_group();
        id
    }

    pub fn mirror_on_face(&mut self, body: ItemId, name: PickName) -> Option<ItemId> {
        if name.faces.len() != 1 { return None; }
        let whole = self.default_whole_repeat(body);
        self.begin_group();
        let id = self.mirror_with_mode(body, Plane3::Yz, 0., true, whole);
        if let Some(id) = id { self.set_pick_names(id, vec![Some(name)]); }
        self.end_group();
        id
    }

    pub fn set_whole_body(&mut self, id: ItemId, value: bool) -> bool {
        let Some(body) = self.inputs_of(id).first().filter(|i| i.kind.repeatable()).map(|i| i.id) else {
            return false;
        };
        let Some(old_whole) = self.item(id).and_then(|i| i.kind.whole_body()) else {
            return false;
        };
        self.begin_group();
        let changed = self.change(id, |item| match &mut item.kind {
            Kind::Pattern { whole_body, .. } | Kind::Mirror { whole_body, .. } => *whole_body = value,
            _ => (),
        });
        if changed {
            self.rewrite_picks_for_whole_body_toggle(id, body, old_whole, value);
        }
        self.end_group();
        changed
    }

    /// Replace a circular pattern's direction and its lasting reference in one undo step.
    pub fn set_pattern_axis_pick(&mut self, id: ItemId, name: PickName) -> bool {
        let Some(Item { kind: Kind::Pattern { pattern: PatternKind::Circular { angle, count, .. }
            | PatternKind::CircularPick { angle, count }, .. }, .. }) = self.item(id) else { return false };
        if !(1..=2).contains(&name.faces.len()) { return false; }
        let picked = PatternKind::CircularPick { angle: *angle, count: *count };
        self.change(id, |item| {
            if let Kind::Pattern { pattern, .. } = &mut item.kind {
                *pattern = picked;
                item.pick_names = vec![Some(name)];
            }
        })
    }

    /// Edits the pattern parameters, preserving the source. One undo step.
    pub fn set_pattern(&mut self, id: ItemId, pattern: PatternKind) -> bool {
        if pattern.uses_pick() && !self.item(id).is_some_and(|item|
            matches!(item.kind, Kind::Pattern { pattern: old, .. } if old.uses_pick() && old.uses_edge() == pattern.uses_edge())
                && item.pick_names.first().and_then(Option::as_ref).is_some()
        ) {
            return false;
        }
        pattern.invalid_property().is_none() && pattern.too_close().is_none()
            && self.check_copy_count(id, pattern.count(), false).is_ok()
            && self.change(id, |item| {
                if let Kind::Pattern { pattern: old, .. } = &mut item.kind {
                    *old = pattern;
                    if !pattern.uses_pick() { item.pick_names.clear(); }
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

    pub fn set_mirror_plane(&mut self, id: ItemId, plane: Plane3, offset: f64, keep: bool) -> bool {
        self.edit_mirror(id, plane, offset, keep, true)
    }

    /// Edits the mirror plane, offset and keep flag, preserving the source. One undo step.
    pub fn set_mirror(&mut self, id: ItemId, plane: Plane3, offset: f64, keep: bool) -> bool {
        self.edit_mirror(id, plane, offset, keep, false)
    }

    fn edit_mirror(&mut self, id: ItemId, plane: Plane3, offset: f64, keep: bool, base_plane: bool) -> bool {
        offset.is_finite() && self.check_copy_count(id, if keep { 2 } else { 1 }, false).is_ok()
            && self.change(id, |item| {
                if let Kind::Mirror { source, whole_body, .. } = item.kind {
                    item.kind = Kind::Mirror {
                        source, whole_body,
                        plane,
                        offset,
                        keep,
                    };
                    if base_plane { item.pick_names.clear(); item.plane_link = None; }
                }
            })
    }
}

#[cfg(test)]
mod attached_tests;
