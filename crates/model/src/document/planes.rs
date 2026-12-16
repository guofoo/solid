//! Construction planes refer to a stable input in the history without owning it.
use super::attachment::{Sources, IDENTITY};
use super::*;
use solid_engine::{
    FaceGrid, OnFace, PickName, Plane, Repeat, RepeatOperation, SketchFrame, SketchPlaneUse,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneFace {
    pub target: ItemId,
    pub grid: FaceGrid,
    pub plane: Plane,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlaneSupport {
    Base(Plane),
    Face(PlaneFace),
    Midway([PlaneFace; 2]),
}

impl PlaneSupport {
    pub fn faces(&self) -> &[PlaneFace] {
        match self {
            Self::Base(_) => &[],
            Self::Face(face) => std::slice::from_ref(face),
            Self::Midway(faces) => faces,
        }
    }

    pub(super) fn faces_mut(&mut self) -> &mut [PlaneFace] {
        match self {
            Self::Base(_) => &mut [],
            Self::Face(face) => std::slice::from_mut(face),
            Self::Midway(faces) => faces,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReferencePlane {
    pub support: PlaneSupport,
    pub offset: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneLink {
    pub plane: ItemId,
    pub separate: bool,
}

impl Item {
    pub fn reference_plane(&self) -> Option<&ReferencePlane> {
        match &self.kind {
            Kind::Plane(plane) => Some(plane),
            _ => None,
        }
    }
}

impl Document {
    fn check_plane_definition(
        &self,
        id: ItemId,
        plane: &ReferencePlane,
        names: &[PickName],
    ) -> Result<(), String> {
        if !plane.offset.is_finite()
            || (matches!(plane.support, PlaneSupport::Midway(_)) && plane.offset != 0.)
        {
            return Err(
                "A plane needs a finite distance. A midway plane has distance zero.".into(),
            );
        }
        if plane.support.faces().len() != names.len() {
            return Err("Pick named flat faces for the plane.".into());
        }
        for (face, name) in plane.support.faces().iter().zip(names) {
            if !face.grid.is_valid()
                || name.faces.len() != 1
                || !self.item(face.target).is_some_and(Item::is_body)
            {
                return Err("Pick a named flat face on a body.".into());
            }
            self.check_reference(
                id,
                face.target,
                "That face depends on this plane. Pick a face below the plane's features.",
            )?;
        }
        if let [a, b] = plane.support.faces() {
            if a.target == b.target && names[0].faces == names[1].faces {
                return Err("Pick two different parallel faces.".into());
            }
        }
        Ok(())
    }

    pub fn add_reference_plane(
        &mut self,
        plane: ReferencePlane,
        names: Vec<PickName>,
    ) -> Result<ItemId, String> {
        if self.remaining_item_ids() == 0 {
            return Err("There are not enough item ids for this edit".into());
        }
        self.check_plane_definition(self.next_id, &plane, &names)?;
        Ok(self.insert(Item {
            id: self.next_id,
            name: format!("Plane {}", self.next_number("Plane")),
            kind: Kind::Plane(plane),
            position: [0.; 3],
            rotation: [0.; 3],
            color: [118, 165, 193],
            density: 1.,
            visible: true,
            suppressed: false,
            pick_names: names.into_iter().map(Some).collect(),
            part_name: None, plane_link: None,
        }))
    }

    pub fn set_reference_plane(
        &mut self,
        id: ItemId,
        plane: ReferencePlane,
        names: Vec<PickName>,
    ) -> Result<(), String> {
        if self.item(id).and_then(Item::reference_plane).is_none() {
            return Err("Select a plane.".into());
        }
        self.check_plane_definition(id, &plane, &names)?;
        self.change(id, |item| {
            item.kind = Kind::Plane(plane);
            item.pick_names = names.into_iter().map(Some).collect();
        });
        Ok(())
    }

    pub fn set_plane_offset(&mut self, id: ItemId, offset: f64) -> bool {
        offset.is_finite()
            && self.change(id, |item| {
                if let Kind::Plane(p) = &mut item.kind {
                    if !matches!(p.support, PlaneSupport::Midway(_)) {
                        p.offset = offset;
                    }
                }
            })
    }

    pub fn add_sketch_on_plane(&mut self, plane: ItemId) -> Option<ItemId> {
        self.item(plane)?.reference_plane()?;
        if self.remaining_item_ids() == 0 {
            return None;
        }
        self.begin_group();
        let id = self.add_sketch(Plane::Xy);
        self.change(id, |item| {
            item.plane_link = Some(PlaneLink {
                plane,
                separate: false,
            })
        });
        self.end_group();
        Some(id)
    }

    pub fn sketch_has_support(&self, id: ItemId) -> bool {
        self.sketch_attachment(id).is_some()
            || self.has_projected_part_references(id)
            || self
                .item(id)
                .is_some_and(|item| item.sketch().is_some() && item.plane_link.is_some())
    }

    pub fn plane_stock(&self, id: ItemId) -> Option<ItemId> {
        self.item(id)?
            .reference_plane()?
            .support
            .faces()
            .first()
            .map(|face| face.target)
    }

    /// The first face supplies the stock, including for a midway plane.
    pub fn sketch_stock(&self, id: ItemId) -> Option<(ItemId, bool)> {
        if let Some(a) = self.sketch_attachment(id) {
            return Some((a.target, a.separate));
        }
        if let Some(stock) = self.item(id)?.sketch()?.fixed_stock { return Some(stock); }
        let link = self.item(id)?.plane_link?;
        Some((self.plane_stock(link.plane)?, link.separate))
    }

    pub fn base_plane_frame(&self, id: ItemId) -> Option<SketchFrame> {
        let plane = self.item(id)?.reference_plane()?;
        let PlaneSupport::Base(base) = plane.support else {
            return None;
        };
        SketchFrame {
            plane: base,
            position: [0.; 3],
            rotation: [0.; 3],
        }
        .reference(plane.offset, None)
        .ok()
    }

    pub fn base_plane_sketch_frame(&self, id: ItemId) -> Option<SketchFrame> {
        let item = self.item(id)?;
        item.sketch()?;
        self.base_plane_frame(item.plane_link?.plane)
    }

    pub fn reference_plane_query(&self, id: ItemId) -> Option<Solid> {
        self.on_reference_plane(id, None, SketchPlaneUse::Draw, &mut Sources::default())
    }

    pub(super) fn on_reference_plane(
        &self,
        id: ItemId,
        owner: Option<ItemId>,
        usage: SketchPlaneUse,
        sources: &mut Sources,
    ) -> Option<Solid> {
        let item = self.item(id)?;
        let plane = item.reference_plane()?;
        let faces = plane.support.faces();
        if faces.is_empty() {
            return self
                .base_plane_frame(id)?
                .place_feature(usage)
                .ok();
        }
        let mut face = |i: usize| {
            let spec = faces[i];
            let mut name = item
                .pick_names
                .get(i)
                .cloned()
                .flatten()
                .ok_or_else(|| format!("{} needs a named face.", item.name))?;
            self.describe_pick(&mut name);
            if !self.item(spec.target).is_some_and(Item::is_body) {
                return Err(format!("{}: {} is gone.", item.name, name.description));
            }
            let source = self
                .attachment_source(spec.target, sources)
                .ok_or_else(|| {
                    format!(
                        "{}: could not build the support of {}.",
                        item.name, name.description
                    )
                })?;
            Ok(OnFace {
                source,
                name,
                grid: spec.grid,
                plane: spec.plane,
                source_placement: self.support_pose(owner, spec.target),
                id,
                sketch: item.name.clone(),
                usage: SketchPlaneUse::Draw,
                references: None,
                outline_bounds: None,
            })
        };
        let mut first = match face(0) {
            Ok(face) => face,
            Err(reason) => return Some(Solid::Invalid(reason)),
        };
        let other = if faces.len() == 2 {
            match face(1) {
                Ok(face) => Some(Box::new(face)),
                Err(reason) => return Some(Solid::Invalid(reason)),
            }
        } else {
            None
        };
        first.usage = SketchPlaneUse::Reference {
            offset: plane.offset,
            other,
            local: IDENTITY,
            usage: Box::new(usage),
        };
        Some(Solid::OnFace(Box::new(first)))
    }

    pub fn mirror_plane_candidate(&self, body: ItemId, plane: ItemId) -> Option<Solid> {
        self.mirror_plane_in_history(body, plane, &HashSet::new())
    }

    pub fn mirror_plane_in_history(&self, body: ItemId, plane: ItemId, omitted: &HashSet<ItemId>) -> Option<Solid> {
        let mut sources = Sources::with_omissions(omitted);
        let mut input = self.item(body)?.clone();
        (input.position, input.rotation) = self.world_pose(body);
        let solid = self.recipe_using(body, true, &mut sources)?;
        let mut tag = self.new_feature_tag("Mirror");
        tag.set_display_up([0.,1.,0.]);
        let whole = self.default_whole_repeat(body);
        // The kind `mirror_on_plane` commits, read through the one maker (N-367).
        tag.repeat = Kind::Mirror { source: body, whole_body: whole, plane: Plane3::Yz, offset: 0., keep: true }.repeat_kind();
        let usage = Self::mirror_plane_use(&input, whole, solid, 0., true, Some(tag.item), self.feature_seed(body), &tag.label);
        Some(self.on_reference_plane(plane, None, usage, &mut sources)?.tagged(tag))
    }

    pub fn check_mirror_plane(&self, body: ItemId, plane: ItemId) -> Result<(), String> {
        let reason = "That plane depends on this mirror. Select a plane defined below the insertion point.";
        self.check_reference(self.parent_of(body).unwrap_or(self.next_id), plane, reason)
    }

    pub fn mirror_on_plane(&mut self, body: ItemId, plane: ItemId) -> Option<ItemId> {
        self.item(plane)?.reference_plane()?;
        self.check_mirror_plane(body, plane).ok()?;
        let whole = self.default_whole_repeat(body);
        self.begin_group();
        let id = self.mirror_with_mode(body, Plane3::Yz, 0., true, whole);
        if let Some(id) = id {
            self.change(id, |item| {
                item.plane_link = Some(PlaneLink {
                    plane,
                    separate: false,
                })
            });
        }
        self.end_group();
        id
    }

    pub(super) fn mirror_plane_use(
        input: &Item,
        whole_body: bool,
        source: Solid,
        offset: f64,
        keep: bool,
        owner: Option<u64>,
        seed: ItemId,
        label: &str,
    ) -> SketchPlaneUse {
        let repeat = Repeat {
            operation: RepeatOperation::Mirror {
                plane: Plane3::Yz,
                offset,
                keep,
            },
            position: input.position,
            rotation: input.rotation,
            whole_body,
            seed: (!whole_body).then_some(seed),
            // The kind `mirror_on_plane` commits, read through the one maker (N-367).
            name: solid_engine::RepeatName { label: label.into(),
                kind: Kind::Mirror { source: seed, whole_body, plane: Plane3::Yz, offset, keep }.repeat_kind() },
        };
        SketchPlaneUse::Mirror {
            source: Box::new(source),
            repeat: Box::new(repeat),
            owner,
            offset,
            keep,
        }
    }

    pub fn plane_dependent(&self, id: ItemId) -> Option<&Item> {
        self.items
            .iter()
            .find(|item| item.plane_link.is_some_and(|link| link.plane == id))
    }
}
