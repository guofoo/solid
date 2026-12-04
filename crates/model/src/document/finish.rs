//! Single-body features share suppression and release.
use super::{Document, Item, ItemId, Kind};
use solid_engine::{compose_placements, FacePick, Solid, P3};

fn positive(n: f64) -> bool {
    n.is_finite() && n > 0.
}

pub enum FinishPick {
    Edges(Vec<P3>),
    Face(FacePick),
    Faces(Vec<FacePick>),
}

impl Kind {
    fn repicked(&self, pick: &FinishPick) -> Option<Self> {
        let mut kind = self.clone();
        match (&mut kind, pick) {
            (Self::Fillet { edges, .. } | Self::Chamfer { edges, .. }, FinishPick::Edges(new)) if !new.is_empty() => edges.clone_from(new),
            (Self::Shell { open, .. }, FinishPick::Face(face)) => *open = vec![*face],
            (Self::Shell { open, .. }, FinishPick::Faces(faces)) if !faces.is_empty() => open.clone_from(faces),
            (Self::Hole { at, sketch: None, radial: None, .. }, FinishPick::Face(face)) => *at = *face,
            _ => return None,
        }
        kind.valid_modifier().then_some(kind)
    }

    /// Whether this feature supports suppression and release of its source.
    pub fn is_modifier(&self) -> bool {
        matches!(self, Self::Fillet { .. } | Self::Chamfer { .. } | Self::Shell { .. }
            | Self::Hole { .. } | Self::Rib { .. } | Self::Pattern { .. } | Self::Mirror { .. })
    }

    pub(crate) fn valid_modifier(&self) -> bool {
        match self {
            Self::Fillet { radius: size, edges, .. } | Self::Chamfer { size, edges, .. } => {
                positive(*size) && edges.iter().flatten().all(|x| x.is_finite())
            }
            Self::Shell { thickness, open, .. } => positive(*thickness) && open.iter().all(|p| p.is_valid()),
            Self::Hole { spec, diameter, depth, at, .. } => {
                positive(*diameter) && depth.is_none_or(positive) && at.is_valid() && spec.shape.validate(*diameter, *depth).is_ok()
            }
            Self::Pattern { pattern, .. } => pattern.invalid_property().is_none(),
            Self::Mirror { offset, .. } => offset.is_finite(),
            _ => false,
        }
    }

    pub(super) fn modified_solid(&self, solid: Box<Solid>) -> Option<Solid> {
        Some(match self {
            Self::Fillet { radius, edges, .. } => Solid::Fillet { solid, radius: *radius, edges: edges.clone() },
            Self::Chamfer { size, edges, .. } => Solid::Chamfer { solid, size: *size, edges: edges.clone() },
            Self::Shell { thickness, open, .. } => Solid::Shell { solid, thickness: *thickness, open: open.clone() },
            Self::Hole { spec, diameter, depth, at, .. } => {
                Solid::Hole { solid, shape: spec.shape, diameter: *diameter, depth: *depth, at: *at }
            }
            Self::Pattern { pattern, .. } => pattern.solid(solid),
            Self::Mirror { plane, offset, keep, .. } => {
                Solid::Mirror { solid, plane: *plane, offset: *offset, keep: *keep }
            }
            _ => return None,
        })
    }
}

impl Document {
    pub(super) fn modify(&mut self, body: ItemId, label: &str, kind: Kind) -> Option<ItemId> {
        let idx = self.items.iter().position(|i| i.id == body && i.is_body())?;
        self.check_feature_inputs(&[body]).ok()?;
        if !kind.valid_modifier() || (self.insertion_body != Some(body) && self.parent_of(body).is_some()) {
            return None;
        }
        let input = &self.items[idx];
        let take_placement = !matches!(kind, Kind::Pattern { .. } | Kind::Mirror { .. });
        let modifier = Item {
            id: self.next_id,
            name: format!("{label} {}", self.next_number(label)),
            kind,
            position: if take_placement { input.position } else { [0.; 3] },
            rotation: if take_placement { input.rotation } else { [0.; 3] },
            color: input.color,
            density: input.density,
            visible: input.visible,
            part_name: None, plane_link: None,
            pick_names: vec![], suppressed: false,
        };
        let id = self.insert(modifier);
        if take_placement {
            self.items[idx].position = [0.; 3];
            self.items[idx].rotation = [0.; 3];
        }
        Some(id)
    }

    pub fn fillet(&mut self, body: ItemId, radius: f64, edges: Vec<P3>) -> Option<ItemId> {
        self.modify(body, "Fillet", Kind::Fillet { source: body, radius, edges })
    }
    pub fn chamfer(&mut self, body: ItemId, size: f64, edges: Vec<P3>) -> Option<ItemId> {
        self.modify(body, "Chamfer", Kind::Chamfer { source: body, size, edges })
    }
    pub fn shell(&mut self, body: ItemId, thickness: f64, open: Option<FacePick>) -> Option<ItemId> {
        self.shell_faces(body, thickness, open.into_iter().collect())
    }

    pub fn shell_faces(&mut self, body: ItemId, thickness: f64, open: Vec<FacePick>) -> Option<ItemId> {
        self.modify(body, "Shell", Kind::Shell { source: body, thickness, open })
    }
    pub fn hole(&mut self, body: ItemId, diameter: f64, depth: Option<f64>, at: FacePick) -> Option<ItemId> {
        self.modify(body, "Hole", Kind::Hole { source: body, spec: Default::default(), diameter, depth, at, sketch: None, reversed: false, to_next: false, side: Default::default(), radial: None })
    }
    pub fn set_fillet(&mut self, id: ItemId, radius: f64) -> bool {
        positive(radius)
            && self.change(id, |i| {
                if let Kind::Fillet { radius: r, .. } = &mut i.kind {
                    *r = radius;
                }
            })
    }
    pub fn set_chamfer(&mut self, id: ItemId, size: f64) -> bool {
        positive(size)
            && self.change(id, |i| {
                if let Kind::Chamfer { size: s, .. } = &mut i.kind {
                    *s = size;
                }
            })
    }
    pub fn set_shell(&mut self, id: ItemId, thickness: f64) -> bool {
        positive(thickness)
            && self.change(id, |i| {
                if let Kind::Shell { thickness: t, .. } = &mut i.kind {
                    *t = thickness;
                }
            })
    }
    pub fn set_hole_pick(&mut self, id: ItemId, pick: FacePick) -> bool {
        pick.is_valid() && self.change(id, |item| {
            if let Kind::Hole { at, sketch: None, radial: None, .. } = &mut item.kind { *at = pick; }
        })
    }

    /// Whether the Hole goes Up to Next.
    pub fn hole_to_next(&self, id: ItemId) -> Option<bool> {
        match self.item(id)?.kind {
            Kind::Hole { to_next, .. } => Some(to_next),
            _ => None,
        }
    }

    /// Up to Next (N-082, N-083), or back to the Hole's Blind depth or Through All. One undo
    /// step; false when nothing changes.
    pub fn set_hole_to_next(&mut self, id: ItemId, value: bool) -> bool {
        self.hole_to_next(id).is_some_and(|v| v != value)
            && self.change(id, |item| if let Kind::Hole { to_next, .. } = &mut item.kind { *to_next = value; })
    }

    pub fn set_hole(&mut self, id: ItemId, diameter: f64, depth: Option<f64>) -> bool {
        self.set_hole_on_face(id, diameter, depth, None)
    }

    pub fn set_hole_on_face(&mut self, id: ItemId, diameter: f64, depth: Option<f64>,
        face: Option<&solid_engine::HolePlacement>) -> bool {
        let Some(Kind::Hole { spec, .. }) = self.item(id).map(|i| &i.kind) else { return false };
        self.set_hole_spec_on_face(id, *spec, diameter, depth, face)
    }

    pub fn set_hole_spec(&mut self, id: ItemId, spec: crate::HoleSpec, diameter: f64, depth: Option<f64>) -> bool {
        self.set_hole_spec_on_face(id, spec, diameter, depth, None)
    }

    pub fn set_hole_spec_on_face(&mut self, id: ItemId, spec: crate::HoleSpec, diameter: f64, depth: Option<f64>,
        face: Option<&solid_engine::HolePlacement>) -> bool {
        if !positive(diameter) || !depth.is_none_or(positive) || spec.shape.validate(diameter, depth).is_err()
            || spec.tapped && (spec.size.is_none() || spec.shape != crate::HoleShape::Straight) {
            return false;
        }
        if self.cylinder_hole(id).is_some() && spec.shape != crate::HoleShape::Straight { return false; }
        self.change(id, |item| {
            let Kind::Hole { spec: old_spec, diameter: old, depth: old_depth, at, .. } = &mut item.kind else { return };
            if (*old_spec, *old, *old_depth) == (spec, diameter, depth) { return; }
            if let Some((entry, anchor)) = item.pick_names.first().and_then(Option::as_ref)
                .and_then(|saved| face?.anchored_offset(saved)) {
                *at = entry;
                item.pick_names[0] = Some(anchor);
            }
            *old_spec = spec;
            *old = diameter;
            *old_depth = depth;
        })
    }
    /// Validate the replacement on precisely the input exposed by suppression.
    pub fn repick_recipe(&self, id: ItemId, pick: &FinishPick) -> Option<Solid> {
        let source = self.inputs_of(id).into_iter().next()?;
        self.repick_on(id, pick, self.tagged_solid_of(source.id)?)
    }

    /// Validate a replacement against the evaluated stock, including any earlier omissions.
    pub fn repick_on(&self, id: ItemId, pick: &FinishPick, stock: Solid) -> Option<Solid> {
        let source = self.inputs_of(id).into_iter().next()?;
        self.item(id)?.kind.repicked(pick)?.modified_solid(Box::new(source.place(stock)))
    }

    /// Describe the explicit choice against the feature before applying its replacement.
    pub fn repick_notice(&self, id: ItemId, pick: &FinishPick, names: &[Option<solid_engine::PickName>]) -> Option<String> {
        let item = self.item(id)?;
        let mut message = format!("Updated {}", item.name);
        let previous = item.pick_names.first().and_then(Option::as_ref);
        let next = names.first().and_then(Option::as_ref);
        let words = |name: &solid_engine::PickName| {
            let mut current = name.clone();
            self.describe_pick(&mut current);
            current.description
        };
        match (previous, next) {
            (Some(old), Some(new)) if item.pick_names.len() == 1 && names.len() == 1 => {
                if old.faces != new.faces {
                    let from = words(old);
                    let to = words(new);
                    if from == to {
                        message.push_str(&format!(". It now uses the selected piece of {to}."));
                    } else {
                        message.push_str(&format!(". It moved from {from} to {to}."));
                    }
                } else if !old.ends.is_empty() && !new.ends.is_empty() && old.ends != new.ends {
                    // A changed boundary can also mean the old piece was trimmed again.
                    let mut whole = new.clone();
                    whole.ends.clear();
                    message.push_str(&format!(". It now uses the selected piece of {}.", words(&whole)));
                }
            }
            _ if previous.is_none() || next.is_none() => {
                let old = match item.kind {
                    Kind::Hole { at, .. } => Some(at),
                    Kind::Shell { ref open, .. } => open.first().copied(),
                    _ => None,
                };
                if let (Some(old), FinishPick::Face(new)) = (old, pick) {
                    if old.normal.iter().zip(new.normal).map(|(a,b)| a*b).sum::<f64>() < 0.99999 {
                        let target = next.map(words).unwrap_or_else(|| "a different face".into());
                        message.push_str(&format!(". It is now on {target}."));
                    }
                }
            }
            _ => {}
        }
        Some(message)
    }

    pub fn apply_repick(&mut self, id: ItemId, pick: &FinishPick, names: Vec<Option<solid_engine::PickName>>) -> bool {
        if self.check_enable_copies(id).is_err() { return false; }
        let Some(kind) = self.item(id).and_then(|i| i.kind.repicked(pick)) else { return false };
        self.change(id, |item| {
            item.kind = kind;
            item.suppressed = false;
            item.pick_names = if names.iter().any(Option::is_some) { names } else { vec![] };
        })
    }

    pub fn set_suppressed(&mut self, id: ItemId, suppressed: bool) -> bool {
        if !suppressed && self.check_enable_copies(id).is_err() { return false; }
        self.change(id, |i| {
            if i.kind.is_modifier() || i.kind.repeatable() {
                i.suppressed = suppressed;
            }
        })
    }

    /// Splice a modifier out of its parent (or the roots), retaining the placed source.
    pub fn release(&mut self, id: ItemId) -> bool {
        if self.repeated_by(id).is_some() { return false; }
        if !self.item(id).is_some_and(|i| i.kind.is_modifier()) { return false; }
        self.splice_source(id)
    }

    pub(super) fn splice_source(&mut self, id: ItemId) -> bool {
        let Some(m) = self.item(id) else { return false };
        let released_sketch = if let Kind::Rib { sketch, .. } | Kind::Hole { sketch: Some(sketch), .. } = m.kind {
            Some((sketch, self.world_pose(sketch)))
        } else { None };
        let source = *m.input_ids().next().expect("a modifier has a source");
        let Some(mut child) = self.item(source).cloned() else { return false };
        let (p, r) = compose_placements((m.position, m.rotation), (child.position, child.rotation));
        if !p.iter().chain(&r).all(|x| x.is_finite()) {
            return false;
        }
        child.position = p;
        child.rotation = r;
        child.visible = m.visible;
        child.color = m.color;
        // Delete exposes every Intersect input as a body. A plane on a tool's
        // face needs that tool, including when a nested feature generated the face.
        let mut released_tools = std::collections::HashMap::new();
        if let Kind::Combine { mode: super::CombineMode::Intersect, inputs, .. } = &m.kind {
            for &tool in &inputs[1..] {
                let mut pending = vec![tool];
                while let Some(child) = pending.pop() {
                    released_tools.insert(child, tool);
                    pending.extend(self.inputs_of(child).into_iter().map(|item| item.id));
                }
            }
        }
        let shown = self.shown_names();
        self.record();
        self.remember_removed_names(&[id].into_iter().collect());
        self.items.retain(|item| item.id != source);
        if let Some((id, pose)) = released_sketch {
            let sketch = self.items.iter_mut().find(|i| i.id == id).expect("a rib or a sketch hole owns its sketch");
            (sketch.position, sketch.rotation) = pose;
            sketch.visible = true;
        }
        for item in &mut self.items {
            // One choice of survivor for everything re-pointed (v0.34.1, N-097): the released
            // operand of an Intersect that makes the named face, else the body passed on.
            let names = item.pick_names.clone();
            let survivor = |slot: usize| names.get(slot).and_then(Option::as_ref)
                .and_then(|name| name.faces.first())
                .and_then(|face| released_tools.get(&face.item)).copied().unwrap_or(source);
            match &mut item.kind {
                Kind::Sketch(sk) => {
                    if let Some((stock, _)) = &mut sk.fixed_stock {
                        if *stock == id { *stock = survivor(0); }
                    }
                    // A projected edge's name is in the slot after the face's, in the order of
                    // the part curves.
                    let slots: Vec<_> = sk.part_curves.iter().map(|r| r.0).collect();
                    for (curve, target) in sk.projected_sources.iter_mut() {
                        let slot = slots.iter().position(|c| c == curve).map_or(usize::MAX, |i| i + 1);
                        if *target == Some(id) { *target = Some(survivor(slot)); }
                    }
                    if let Some(a) = sk.attachment.as_mut().filter(|a| a.target == id) {
                        a.target = survivor(0);
                    }
                }
                Kind::Plane(plane) => {
                    for (slot, face) in plane.support.faces_mut().iter_mut().enumerate() {
                        if face.target == id { face.target = survivor(slot); }
                    }
                }
                _ => (),
            }
            for input in item.input_ids_mut() {
                if *input == id {
                    *input = source;
                }
            }
        }
        *self.items.iter_mut().find(|i| i.id == id).expect("the modifier remains in its original slot") = child;
        self.structure_changed();
        self.rename_returned_rows(&shown);
        true
    }
}

impl Document {
    pub fn hole_edge_distances(&self,id:ItemId)->Option<[f64;2]>{
        let hole=self.item(id)?;
        if !matches!(hole.kind,Kind::Hole{..}) {return None}
        let [_,Some(a),Some(b)]=hole.pick_names.as_slice() else{return None};
        Some([a.edge_distance()?.abs(),b.edge_distance()?.abs()])
    }
}
