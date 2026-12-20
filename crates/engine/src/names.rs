//! Document-owned identities. Labels explain a saved pick but do not participate in matching.
use crate::Solid;

pub(crate) mod frames;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SurfaceName {
    pub item: u64,
    pub role: String,
    pub curve: Option<u32>,
    pub parents: Vec<SurfaceName>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PickName {
    /// Repeats carrying the saved face coordinates, from seed to outer copy.
    /// Empty preserves the original single-frame convention (N-510).
    pub fixed_to: Vec<u64>,
    /// One surface for a face, the two incident surfaces for an edge (in canonical order).
    pub faces: Vec<SurfaceName>,
    pub description: String,
    pub removed_owners: std::collections::BTreeMap<u64, String>,
    /// Extra incident faces at each end of an open chain, used when the face pair repeats.
    pub ends: Vec<Vec<SurfaceName>>,
    /// A shared generator formerly saved by point. Keep that fallback if its trims change.
    pub split_junction: bool,
    /// A descriptive member of a piece's full sorted border. Never used for matching.
    pub piece_beside: Option<usize>,
    pub curve_labels: Vec<Option<String>>,
    // Bitwise storage gives finite millimetre coordinates an exact cache key.
    location: PickLocation,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum PickLocation {
    None,
    Centre,
    Offset([u64; 2]),
    Anchor([u64; 3]),
    EdgeDistance(u64),
    Corner { first: bool },
}

impl SurfaceName {
    /// Roles supported in persisted face lineage, including the auxiliary outline and section IDs.
    pub fn recognizes_role(role: &str) -> bool {
        makepad_csg_graph::edges::Face::from_name(role).is_some()
            || matches!(role, "counterbore wall" | "counterbore floor" | "countersink cone" | "side" | "supported side" | "inner face" | "blend" | "corner" | "section" | "section cap" | "start cap" | "end cap")
            || role.strip_prefix("instance ").is_some_and(|id| id.parse::<u32>().is_ok())
            || role.strip_prefix("imported face ").is_some_and(|id| id.parse::<u32>().is_ok_and(|n|n>0))
            || role.strip_prefix("outline ").is_some_and(|id| id.parse::<u64>().is_ok())
    }

    /// Which instance of which repeat this surface lies in, as (repeat item, slot) the way the
    /// name keeps them: a pattern's copy's slot (`Repeat::slot`), a Mirror's 1, a Hole's point
    /// id. A slot of 0 (a pattern's original) is left out. Nested repeats come innermost first.
    /// Only [`crate::pick_words`] makes words from them (N-367).
    pub fn slots(&self) -> Vec<(u64, u32)> {
        let mut out = Vec::new();
        let mut todo = vec![self];
        while let Some(face) = todo.pop() {
            if let Some(slot) = face.role.strip_prefix("instance ").and_then(|n| n.parse::<u32>().ok()) {
                if slot > 0 && !out.contains(&(face.item, slot)) { out.push((face.item, slot)); }
            }
            todo.extend(face.parents.iter().rev());
        }
        out.sort_by_key(|&(item, _)| item);
        out
    }

    /// Only the instances of this maker carry its coordinates. A drill
    /// point is named by the Hole itself. Slots deeper in the lineage
    /// belong to the faces that generated this one (e.g. a blend).
    /// A deleted repeat still has its slot, even after its row is gone.
    pub(crate) fn placement_slots(&self) -> impl Iterator<Item = (u64, u32)> + '_ {
        self.parents.iter().filter_map(|p| {
            let slot = p.role.strip_prefix("instance ")?.parse().ok()?;
            (slot > 0 && p.item != self.item).then_some((p.item, slot))
        })
    }

    /// `owner` followed by the instances it lies in: "Hole 1, copy 3 of Circular Pattern 1",
    /// "Hole 1 at Point 4, the copy of Mirror 1" (N-367).
    pub fn copy_label(&self, owner: &str, name: impl FnMut(u64) -> Option<crate::pick_words::RepeatName>) -> String {
        crate::pick_words::copy_label(self.item, owner, self.slots(), name)
    }

    /// Which authored cap points along the positive axis of its generating shape.
    pub fn cap_outward_sign(&self) -> Option<f64> {
        match self.role.as_str() {
            "top" => Some(1.),
            "bottom" => Some(-1.),
            _ => None,
        }
    }

    /// Whether this surface is a repeat's explicit original marker (`instance 0`),
    /// which only distinguishes the original from copies while its repeat is present (N-448).
    pub fn is_original_instance(&self) -> bool {
        self.role == "instance 0" && self.curve.is_none() && self.parents.is_empty()
    }

    pub(crate) fn has_original_instance(&self) -> bool {
        self.is_original_instance() || self.parents.iter().any(Self::has_original_instance)
    }

    /// Strip any `instance 0` parent whose repeat is not in `present`, re-sorting
    /// `parents` so canonical order stays intact at every nesting depth (N-448; used by `Solid::has_origin`).
    pub(crate) fn without_absent_originals(&self, present: &dyn Fn(u64) -> bool) -> Self {
        let mut face = self.clone();
        face.parents = self
            .parents
            .iter()
            .filter(|p| !(p.is_original_instance() && !present(p.item)))
            .map(|p| p.without_absent_originals(present))
            .collect();
        face.parents.sort();
        face
    }

    /// Resolve a saved surface against a built body's `Makers` (N-448, N-472 R(b) & R(c)):
    /// strips any `instance 0` parent whose repeat carries no mark on the body (any slot),
    /// OR whose every instance merged into the remaining face (`common_surface` / single-loop `parallel::cut`).
    /// Never strips `instance 1` and up.
    pub(crate) fn resolve_for_makers(&self, makers: &crate::Makers) -> Self {
        let mut face = self.clone();
        face.parents = self
            .parents
            .iter()
            .filter(|p| !(p.is_original_instance() && !makers.marks_repeat(p.item)))
            .map(|p| p.resolve_for_makers(makers))
            .collect();
        face.parents.sort();
        loop {
            let drop_at = face.parents.iter().enumerate().find_map(|(i, p)| {
                if !p.is_original_instance() {
                    return None;
                }
                let mut stripped = face.clone();
                stripped.parents.remove(i);
                makers.is_merged_original(&stripped, p.item).then_some(i)
            });
            let Some(i) = drop_at else { break };
            face.parents.remove(i);
        }
        face
    }

    /// Add `instance 0` of `repeat_id` to every surface node in `self` whose item is in `repeated`
    /// (stopping at that node so an already-built derived face inside the repeat gets the mark at
    /// depth 1, while a derived face built above the repeat recurses into its parents; N-472 R(a)).
    pub(crate) fn qualify_for_inserted_repeat(
        &mut self,
        repeat_id: u64,
        repeated: &std::collections::HashSet<u64>,
    ) -> bool {
        if self.role.starts_with("instance ")
            || self.role.starts_with("outline ")
            || self.role == "section"
        {
            return false;
        }
        if repeated.contains(&self.item) {
            let already = self
                .parents
                .iter()
                .any(|p| p.item == repeat_id && p.role.starts_with("instance "));
            if already {
                return false;
            }
            self.add_instance(repeat_id, 0);
            return true;
        }
        let mut changed = false;
        for parent in &mut self.parents {
            changed |= parent.qualify_for_inserted_repeat(repeat_id, repeated);
        }
        if changed {
            self.parents.sort();
        }
        changed
    }

    /// The one rule for comparing a body's canonical face list (`body`) against a saved list
    /// (`saved`): resolves `saved` against `makers` (N-448, N-472 R(b) & R(c)).
    /// Asymmetric by design: an unqualified saved pick never binds to an `instance 0` face
    /// while its repeat marks the body (`copy_names.rs`). Without `makers`, equality is literal.
    pub(crate) fn same_saved_faces(
        body: &[Self],
        saved: &[Self],
        makers: Option<&crate::Makers>,
    ) -> bool {
        if body == saved {
            return true;
        }
        let Some(makers) = makers else {
            return false;
        };
        if body.len() != saved.len() || !saved.iter().any(Self::has_original_instance) {
            return false;
        }
        let mut stripped: Vec<Self> = saved
            .iter()
            .map(|f| f.resolve_for_makers(makers))
            .collect();
        stripped.sort();
        body == stripped.as_slice()
    }

    pub(crate) fn has_instance(&self) -> bool {
        self.role.starts_with("instance ") || self.parents.iter().any(Self::has_instance)
    }

    pub(crate) fn without_instances(&self) -> Self {
        let mut face = self.clone();
        face.parents = self.parents.iter().filter(|p| !p.role.starts_with("instance "))
            .map(Self::without_instances).collect();
        face
    }

    pub(crate) fn add_instance(&mut self, item: u64, slot: u32) {
        self.parents.push(Self { item,role:format!("instance {slot}"),curve:None,parents:vec![] });
        self.parents.sort();
    }

    pub fn set_cap_outline(&mut self, outline: u64) {
        self.parents.push(Self { item: self.item, role: format!("outline {outline}"), curve: None, parents: vec![] });
    }
}

impl PickName {
    /// A present mark must cover the entire path, in any order (N-542).
    /// Absence is the earlier coordinate convention, handled separately.
    pub fn has_complete_copy_mark(&self) -> bool {
        let [face] = self.faces.as_slice() else { return false };
        let mut expected: std::collections::HashSet<_> =
            face.placement_slots().map(|(item, _)| item).collect();
        !expected.is_empty() && self.fixed_to.len() == expected.len()
            && self.fixed_to.iter().all(|id| expected.remove(id))
    }

    /// An older file may already have ends on an edge. Only the exact input
    /// distinguishes a split shared generator from an ordinary end-qualified edge.
    pub fn may_need_split_marker(&self) -> bool {
        !self.split_junction && self.faces.len() == 2 && self.ends.len() == 2
            && self.ends.iter().any(|end| !end.is_empty())
    }

    pub fn new(faces: Vec<SurfaceName>, description: String) -> Self {
        Self {
            faces,
            description,
            removed_owners: Default::default(),
            ends: vec![],
            split_junction: false,
            piece_beside: None,
            curve_labels: vec![],
            location: PickLocation::None,
            fixed_to: vec![],
        }
    }
    /// Which authored endpoint carries a corner relation. Its other incident surfaces are in ends[0].
    pub fn corner_first(&self) -> Option<bool> {
        match self.location {
            PickLocation::Corner { first } => Some(first),
            _ => None,
        }
    }
    pub fn set_corner(&mut self, first: bool, surfaces: Vec<SurfaceName>) {
        self.split_junction = false;
        self.location = PickLocation::Corner { first };
        self.ends = vec![surfaces];
    }
    pub fn is_centred(&self) -> bool { self.location == PickLocation::Centre }
    pub fn set_centred(&mut self) { self.location = PickLocation::Centre; }
    pub fn anchor(&self) -> Option<crate::P3> {
        match self.location {
            PickLocation::Anchor(a) => Some(a.map(f64::from_bits)),
            _ => None,
        }
    }
    pub fn set_anchor(&mut self, point: crate::P3) {
        self.location = PickLocation::Anchor(point.map(f64::to_bits));
    }
    pub fn offset(&self) -> Option<[f64; 2]> {
        match self.location {
            PickLocation::Offset(p) => Some(p.map(f64::from_bits)),
            _ => None,
        }
    }
    pub fn set_offset(&mut self, p: [f64; 2]) {
        self.location = PickLocation::Offset(p.map(f64::to_bits));
    }
    pub fn edge_distance(&self) -> Option<f64> {
        match self.location {
            PickLocation::EdgeDistance(d) => Some(f64::from_bits(d)),
            _ => None,
        }
    }
    pub fn set_edge_distance(&mut self, d: f64) {
        self.location = PickLocation::EdgeDistance(d.to_bits());
    }

    /// Resolve this saved pick against a body's `Makers` (N-448, N-472 R(b) & R(c)):
    /// strips any `instance 0` of a repeat absent from the body's marks or fully merged into
    /// its face via `common_surface` / single-loop `parallel::cut`.
    /// Borrows without allocating whenever no surface changes.
    pub(crate) fn for_makers<'a>(&'a self, makers: Option<&crate::Makers>) -> std::borrow::Cow<'a, Self> {
        let Some(makers) = makers else {
            return std::borrow::Cow::Borrowed(self);
        };
        if !self
            .faces
            .iter()
            .chain(self.ends.iter().flatten())
            .any(SurfaceName::has_original_instance)
        {
            return std::borrow::Cow::Borrowed(self);
        }
        let mut out = self.clone();
        let mut changed = false;
        for face in &mut out.faces {
            let next = face.resolve_for_makers(makers);
            if next != *face {
                *face = next;
                changed = true;
            }
        }
        if out.faces.len() == 2 && out.faces[0] > out.faces[1] {
            out.faces.swap(0, 1);
            if out.curve_labels.len() == 2 {
                out.curve_labels.swap(0, 1);
            }
            if let PickLocation::Corner { first } = &mut out.location {
                *first = !*first;
            }
            changed = true;
        }
        for (slot, end) in out.ends.iter_mut().enumerate() {
            let beside = (slot == 0 && out.faces.len() == 1)
                .then(|| out.piece_beside.and_then(|i| end.get(i)).map(|f| f.resolve_for_makers(makers)))
                .flatten();
            for face in end.iter_mut() {
                let next = face.resolve_for_makers(makers);
                if next != *face {
                    *face = next;
                    changed = true;
                }
            }
            end.sort();
            if let Some(target) = beside {
                out.piece_beside = end.iter().position(|f| f == &target);
            }
        }
        if out.faces.len() == 2 && out.corner_first().is_none() {
            out.ends.sort();
        }
        if changed {
            std::borrow::Cow::Owned(out)
        } else {
            std::borrow::Cow::Borrowed(self)
        }
    }

    /// Qualify this saved pick with `instance 0` of a newly inserted repeat (`repeat_id`)
    /// wrapping `repeated` items, preserving canonical ordering (N-472 R(a)).
    /// Returns `true` if any surface or order changed.
    pub fn qualify_for_inserted_repeat(
        &mut self,
        repeat_id: u64,
        repeated: &std::collections::HashSet<u64>,
    ) -> bool {
        let mut changed = false;
        for face in &mut self.faces {
            changed |= face.qualify_for_inserted_repeat(repeat_id, repeated);
        }
        let mut ends_changed = false;
        for (slot, end) in self.ends.iter_mut().enumerate() {
            let beside = (slot == 0 && self.faces.len() == 1)
                .then(|| {
                    self.piece_beside.and_then(|i| end.get(i)).map(|f| {
                        let mut c = f.clone();
                        c.qualify_for_inserted_repeat(repeat_id, repeated);
                        c
                    })
                })
                .flatten();
            let mut this_end = false;
            for face in end.iter_mut() {
                this_end |= face.qualify_for_inserted_repeat(repeat_id, repeated);
            }
            if this_end {
                end.sort();
                end.dedup();
                if let Some(target) = beside {
                    self.piece_beside = end.iter().position(|f| f == &target);
                }
                ends_changed = true;
            }
        }
        changed |= ends_changed;
        if !changed {
            return false;
        }
        if self.faces.len() == 2 && self.faces[0] > self.faces[1] {
            self.faces.swap(0, 1);
            if self.curve_labels.len() == 2 {
                self.curve_labels.swap(0, 1);
            }
            if let PickLocation::Corner { first } = &mut self.location {
                *first = !*first;
            }
        }
        if self.faces.len() == 2 && self.corner_first().is_none() {
            self.ends.sort();
        }
        true
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeTag {
    pub item: u64,
    pub label: String,
    // World up expressed in the root mesh frame, for face descriptions.
    pub(crate) display_up: Option<[i32;3]>,
    /// Ordered source curves of a single sketch loop, with their document labels.
    pub curves: Vec<(u32, String)>,
    pub loops: Vec<Vec<(u32, String)>>,
    pub outline_ids: Vec<u64>,
    pub loft_sections: Vec<u64>,
    pub picks: Vec<Option<PickName>>,
    /// Only an explicit finishing command asks its worker to capture new names.
    pub capture: bool,
    pub legacy: Option<crate::LegacyPicks>,
    // Command hits before hole-grid rounding or tangent-chain selection.
    hits: Option<std::sync::Arc<[[u64; 3]]>>,
    // An explicit Hole repair tries its previous position on the chosen piece.
    prior_hole: Option<std::sync::Arc<([u64; 3], Option<PickName>)>>,
    // Linear parts of the rigid transforms that made a hole pattern's entries.
    copy_axes: Vec<[[u64; 3]; 3]>,
    pub(crate) drill_steps: Vec<frames::DrillStep>,
    pub(crate) hole_instances: Vec<Vec<(u64,u32)>>,
    /// The name and kind of each row an entry of `hole_instances` lies in (the Hole's own, for
    /// its sketch's points, and each repeat's), by which its notices name it (copysay1).
    pub(crate) instance_kinds: Vec<(u64, crate::RepeatName)>,
    pub(crate) repeat_tool: bool,
    /// What kind of repeat the row is (N-367), from the document's one maker
    /// (`solid_model::Kind::repeat_kind`); a tag the document did not make is
    /// [`RepeatKind::Uncounted`](crate::RepeatKind::Uncounted), said without a number.
    pub repeat: crate::RepeatKind,
}

impl NodeTag {
    pub fn set_display_up(&mut self, up: crate::P3) {
        // Keep equivalent rigid placements identical despite Euler round trips.
        let direction = up.map(|v| (v*1e9).round() as i32);
        self.display_up = Some(direction);
    }

    pub fn prefer_hole_entry(&mut self, point: crate::P3, name: Option<PickName>) {
        self.prior_hole = Some(std::sync::Arc::new((point.map(f64::to_bits), name)));
    }

    pub(crate) fn prior_hole(&self) -> Option<(crate::P3, Option<&PickName>)> {
        self.prior_hole.as_deref().map(|(p,n)| (p.map(f64::from_bits),n.as_ref()))
    }

    /// Raw edge clicks identify the member of a tangent chain selected on the preview.
    pub fn set_edge_hits(&mut self, points: impl Iterator<Item = crate::P3>) {
        let hits: Vec<_> = points.map(|p| p.map(f64::to_bits)).collect();
        self.hits = (!hits.is_empty()).then(|| hits.into());
    }

    pub(crate) fn edge_hit(&self, index: usize, fallback: crate::P3) -> crate::P3 {
        self.hits.as_deref().and_then(|hits| hits.get(index)).map(|p| p.map(f64::from_bits)).unwrap_or(fallback)
    }

    pub fn set_face_hit(&mut self, point: Option<crate::P3>) {
        self.hits = point.map(|p| std::sync::Arc::from([p.map(f64::to_bits)]));
    }

    pub(crate) fn hit_point(&self, fallback: crate::P3) -> crate::P3 {
        self.edge_hit(0, fallback)
    }

    /// Each new copy contains every previous entry, in the placed input's frame.
    pub fn repeat_copy_axes(
        &mut self,
        input_rotation: crate::P3,
        copies: impl IntoIterator<Item = Axes>,
    ) {
        let placed = rotated(IDENTITY, input_rotation);
        let inverse = std::array::from_fn(|i| std::array::from_fn(|j| placed[j][i]));
        let mut prior = std::mem::take(&mut self.copy_axes);
        if prior.is_empty() {
            prior.push(IDENTITY.map(|row| row.map(f64::to_bits)));
        }
        for copy in copies {
            for old in &prior {
                let old = old.map(|row| row.map(f64::from_bits));
                // The resolved seed vector already includes the input rotation.
                let axes = product(product(copy, placed), product(old, inverse));
                self.copy_axes.push(axes.map(|row| row.map(f64::to_bits)));
            }
        }
    }

    pub(crate) fn copy_vector(&self, i: usize, v: crate::P3) -> crate::P3 {
        self.copy_axes.get(i).map_or(v, |m| {
            m.map(|r| crate::display::dot(r.map(f64::from_bits), v))
        })
    }

    pub fn new(item: u64, label: impl Into<String>) -> Self {
        Self {
            item,
            label: label.into(),
            display_up: None,
            curves: vec![],
            loops: vec![],
            outline_ids: vec![],
            loft_sections: vec![],
            picks: vec![],
            capture: false,
            legacy: None,
            hits: None,
            prior_hole: None,
            copy_axes: vec![],
            drill_steps: vec![],
            hole_instances: vec![],
            instance_kinds: vec![],
            repeat_tool: false,
            repeat: crate::RepeatKind::Uncounted,
        }
    }
}

impl Solid {
    pub fn tagged(self, tag: NodeTag) -> Self {
        Self::Tagged {
            tag: Box::new(tag),
            solid: Box::new(self),
        }
    }

    pub(crate) fn needs_pick_resolution(&self) -> bool {
        // A Hole row of several entries lands each on its stock (`hole_copies`).
        self.any_node(|s| matches!(s, Self::OnPlane(_) | Self::OnFace(_) | Self::SketchHoles(_) | Self::RadialHole(_) | Self::HoleToNext(_) | Self::DeferredRepeat { .. } | Self::ExtrudeUntil { .. })
            || matches!(s, Self::Holes { picks, seed, layout, .. } if layout.needs_placement(*seed,picks)) || matches!(s, Self::Tagged { tag, .. } if tag.legacy.is_some() || tag.capture || tag.picks.iter().any(Option::is_some)))
    }

    /// Sub-builds used by commands can have rigid placement outside the document
    /// tag. Express world up in the frame in which that sub-build returns faces.
    pub(crate) fn display_up(&self) -> crate::P3 {
        let mut solid = self;
        let mut axes = IDENTITY;
        while let Self::Placed { solid: child, rotation, .. } = solid {
            axes = rotated(axes,*rotation);
            solid = child;
        }
        if let Self::Tagged {tag,..} = solid {
            if let Some(up) = tag.display_up {
                let up = up.map(|n|f64::from(n)/1e9);
                return axes.map(|row|crate::display::dot(row,up));
            }
        }
        [0.,1.,0.]
    }

    pub(crate) fn has_origin_item(&self, item: u64) -> bool {
        self.any_tag(|tag| {
            tag.item == item
                || tag
                    .hole_instances
                    .iter()
                    .flatten()
                    .any(|&(repeat, _)| repeat == item)
        })
    }

    pub(crate) fn has_origin(&self, face: &SurfaceName) -> bool {
        let face = face.without_absent_originals(&|id| self.has_origin_item(id));
        self.has_origin_exact(&face)
    }

    fn has_origin_exact(&self, face: &SurfaceName) -> bool {
        self.any_tag(|tag| {
            (tag.item == face.item || (face.role == "section" && tag.loft_sections.contains(&face.item)))
                && face.curve.is_none_or(|id| {
                    tag.curves
                        .iter()
                        .chain(tag.loops.iter().flatten())
                        .any(|(c, _)| *c == id)
                })
        }) && face.parents.iter().all(|p| self.has_origin_exact(p))
    }

    fn any_tag(&self, test: impl Fn(&NodeTag) -> bool) -> bool {
        self.any_node(|s| matches!(s, Self::Tagged {tag,..} if test(tag)))
    }

    pub(crate) fn any_node(&self, test: impl Fn(&Solid) -> bool) -> bool {
        let mut todo = vec![self];
        while let Some(s) = todo.pop() {
            if test(s) { return true; }
            match s {
                Self::Tagged { solid, .. } => {
                    todo.push(solid);
                }
                Self::DeferredRepeat { solid, .. } => {
                    todo.push(solid);
                }
                Self::Placed { solid, .. }
                | Self::Rib { solid, .. }
                | Self::Fillet { solid, .. }
                | Self::Chamfer { solid, .. }
                | Self::Shell { solid, .. }
                | Self::Hole { solid, .. }
                | Self::Holes { solid, .. }
                | Self::Mirror { solid, .. }
                | Self::Pattern { solid, .. } => todo.push(solid),
                Self::SketchHoles(holes) => todo.push(&holes.stock),
                Self::RadialHole(hole) => todo.push(&hole.stock),
                Self::HoleToNext(hole) => todo.push(hole),
                Self::ExtrudeUntil { stock, tool, .. } => {
                    todo.push(stock);
                    todo.push(tool);
                }
                Self::Boolean { a, tools, .. } => {
                    todo.push(a);
                    todo.extend(tools);
                }
                _ => {}
            }
        }
        false
    }
}

// Carry the axes of the generating item through rigid input placements. A blind
// hole with an offset from its face centre turns with an in-plane rotation too.
pub(crate) type Axes = [crate::P3; 3];
pub(crate) const IDENTITY: Axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];

fn product(a: Axes, b: Axes) -> Axes {
    a.map(|row| std::array::from_fn(|j| (0..3).map(|k| row[k] * b[k][j]).sum()))
}

fn rotated(parent: Axes, rotation: crate::P3) -> Axes {
    let m = crate::placement_matrix([0.; 3], rotation);
    parent.map(|row| std::array::from_fn(|j| (0..3).map(|k| row[k] * m[k][j]).sum()))
}

fn translated(axes: Axes, origin: crate::P3, p: crate::P3) -> crate::P3 {
    std::array::from_fn(|i| origin[i] + crate::display::dot(axes[i],p))
}

impl Solid {
    fn legacy_frames(&self) -> std::collections::HashMap<u64, (Axes, crate::P3)> {
        let mut frames = std::collections::HashMap::new();
        let mut todo = vec![(self, IDENTITY, [0.;3], None)];
        while let Some((solid, axes, origin, item)) = todo.pop() {
            match solid {
                Self::Placed {
                    solid, rotation, position
                } => todo.push((solid, rotated(axes, *rotation), translated(axes,origin,*position), item)),
                Self::Tagged { solid, tag } => todo.push((solid, axes, origin, Some(tag.item))),
                _ => {
                    if let Some(id) = item {
                        let frame = match solid {
                            Self::Loft { sections } => sections.first().map_or(axes, |s| rotated(axes,s.frame.rotation)),
                            _ => axes,
                        };
                        let origin = match solid {
                            Self::Loft { sections } => sections.first().map_or(origin, |s| translated(axes,origin,s.frame.position)),
                            _ => origin,
                        };
                        frames.insert(id, (frame,origin));
                    }
                    match solid {
                        Self::Mirror {
                            solid,
                            plane,
                            keep: false, offset,
                        } => {
                            let i = match plane {
                                crate::Plane3::Xy => 2,
                                crate::Plane3::Yz => 0,
                                crate::Plane3::Xz => 1,
                            };
                            let reflected = axes.map(|mut row| {
                                row[i] = -row[i];
                                row
                            });
                            let mut shift = [0.;3];
                            shift[i] = 2. * offset;
                            todo.push((solid, reflected, translated(axes,origin,shift), None));
                        }
                        Self::Mirror { solid, .. }
                        | Self::Pattern { solid, .. }
                        | Self::Rib { solid, .. }
                        | Self::Fillet { solid, .. }
                        | Self::Chamfer { solid, .. }
                        | Self::Shell { solid, .. }
                        | Self::Holes { solid, .. }
                        | Self::Hole { solid, .. } => todo.push((solid, axes, origin, None)),
                        Self::Boolean { a, tools, .. } => {
                            todo.push((a, axes, origin, None));
                            todo.extend(tools.iter().map(|tool| (tool, axes, origin, None)));
                        }
                        _ => {}
                    }
                }
            }
        }
        frames
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linear_repeat_preserves_the_rotation_of_each_entry_in_the_original_row() {
        let mut owner = NodeTag::new(1, "Hole 1");
        let turned = rotated(IDENTITY, [0., 180., 0.]);
        owner.repeat_copy_axes([0.; 3], [IDENTITY, turned]);
        owner.repeat_copy_axes([0.; 3], [IDENTITY, IDENTITY]);
        for i in 0..4 {
            let delta = owner.copy_vector(i, [3., 0., 0.]);
            let x = if i % 2 == 0 { 3. } else { -3. };
            assert!((delta[0] - x).abs() < 1e-8, "entry {i}: {delta:?}");
        }
    }
}
