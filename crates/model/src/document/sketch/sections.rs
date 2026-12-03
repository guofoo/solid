use super::*;
use solid_engine::{validate_loft_sections, Engine, ProfileSection, SketchFrame, SweepPath};
use std::collections::HashSet;

impl Document {
    /// A missing profile can be a committed sketch between two drawing gestures.
    pub(crate) fn empty_section(&self, kind: &Kind) -> Option<&Item> {
        let ids: &[ItemId] = match kind {
            Kind::Sweep { profile, .. } => std::slice::from_ref(profile),
            Kind::Loft { sections } => sections,
            _ => return None,
        };
        ids.iter().filter_map(|id| self.item(*id)).find(|i| i.sketch().is_some_and(|s| !s.has_closed_profile()))
    }

    fn sketch_frame(&self, id: ItemId) -> Option<SketchFrame> {
        if let Some(frame) = self.base_plane_sketch_frame(id) { return Some(frame); }
        let item = self.item(id)?;
        Some(SketchFrame {
            plane: item.sketch()?.plane,
            position: item.position,
            rotation: item.rotation,
        })
    }
    /// Placed profile used by a feature or its worker preview.
    pub fn section(&self, id: ItemId) -> Option<ProfileSection> {
        Some(ProfileSection {
            frame: self.sketch_frame(id)?,
            profile: self.profile_of(id)?,
        })
    }
    /// Single oriented path used by a sweep or its worker preview.
    pub fn rail(&self, id: ItemId) -> Result<SweepPath, String> {
        let frame = self.sketch_frame(id).ok_or("Choose a path sketch.")?;
        self.sketch(id).unwrap().single_path(&self.item(id).unwrap().name, frame)
    }

    pub fn sweep_candidates(&self, a: ItemId, b: ItemId) -> Result<Vec<(Kind, Solid)>, String> {
        self.check_sketch_inputs(&[a, b])?;
        let candidate = |profile, path| {
            let section = self.section(profile).filter(|s| !s.profile.outlines.is_empty())
                .ok_or("Sweep needs a profile with a closed outline.")?;
            let rail = self.rail(path)?;
            Ok((
                Kind::Sweep { profile, path },
                self.section_candidate(&[profile, path], Solid::Sweep {
                    profile: Box::new(section),
                    path: Box::new(rail),
                }),
            ))
        };
        match (candidate(a, b), candidate(b, a)) {
            (Ok(first), Ok(other)) => Ok(vec![first, other]),
            (Ok(only), _) | (_, Ok(only)) => Ok(vec![only]),
            (Err(first), Err(other)) => {
                if self.sketch(a).unwrap().outlines.is_empty() && !self.sketch(b).unwrap().outlines.is_empty() {
                    Err(other)
                } else {
                    Err(first)
                }
            }
        }
    }

    pub fn loft_candidate(
        &self,
        selected: &[ItemId],
        resolved: impl Fn(ItemId) -> Option<SketchFrame>,
    ) -> Result<(Kind, Solid), String> {
        let &[first, _, ..] = selected else { return Err("Loft needs at least two sections.".into()) };
        self.check_sketch_inputs(selected)?;
        let frame = |id| self.base_plane_sketch_frame(id)
            .or_else(|| resolved(id).filter(|_| self.sketch_has_support(id)));
        let mut sections: Vec<_> = selected.iter().map(|&id| {
            let mut section = self.section(id).expect("checked sketch input");
            if let Some(frame) = frame(id) { section.frame = frame; }
            (id, section)
        }).collect();
        solid_engine::order_loft_sections(&mut sections,
            self.world_matrix_with_sketch_frame(first, frame(first).as_ref()),
            self.sketch(first).expect("checked sketch input").plane);
        let (ids, profiles): (Vec<_>, Vec<_>) = sections.into_iter().unzip();
        let solid = self.section_candidate(&ids, Solid::Loft { sections: profiles });
        Ok((Kind::Loft { sections: ids }, solid))
    }

    /// Validate distinct, unused sketch inputs before a command prepares its geometry.
    pub fn check_sketch_inputs(&self, ids: &[ItemId]) -> Result<(), String> {
        self.check_feature_inputs(ids)?;
        let mut roots: HashSet<_> = self
            .roots()
            .into_iter()
            .filter(|i| i.sketch().is_some())
            .map(|i| i.id)
            .collect();
        if ids.iter().all(|id| roots.remove(id)) {
            Ok(())
        } else {
            Err("Choose different sketches that are not yet used by a feature.".into())
        }
    }
    fn validate_sections(&self, ids: &[ItemId], feature: Solid) -> Result<(), String> {
        match self.section_candidate(ids, feature) {
            Solid::Sweep { profile, path } => solid_engine::validate_sweep(&profile, &path),
            Solid::Loft { sections } => validate_loft_sections(&sections),
            // Face references and projected curves are resolved by the geometry engine.
            // The window already validated this same candidate on its section worker.
            placed => solid_engine::MeshEngine::new().build(&placed).map(|_| ()),
        }.map_err(|error| error.message)
    }

    /// Carry the profile along the single unbranched path of the other sketch.
    pub fn sweep(&mut self, profile: ItemId, path: ItemId) -> Result<ItemId, String> {
        self.check_sketch_inputs(&[profile, path])?;
        self.root_profile(profile)
            .ok_or("Sweep needs a profile with a closed outline.")?;
        self.validate_sections(&[profile, path], Solid::Sweep {
            profile: Box::new(self.section(profile).unwrap()),
            path: Box::new(self.rail(path)?),
        })?;
        Ok(self.insert_feature("Sweep", Kind::Sweep { profile, path }))
    }
    /// Join parallel, separated section sketches in selection order.
    pub fn loft(&mut self, sections: &[ItemId]) -> Result<ItemId, String> {
        self.check_sketch_inputs(sections)?;
        let profiles = sections.iter().map(|&id| self.section(id).unwrap()).collect::<Vec<_>>();
        self.validate_sections(sections, Solid::Loft { sections: profiles })?;
        Ok(self.insert_feature(
            "Loft",
            Kind::Loft {
                sections: sections.to_vec(),
            },
        ))
    }
    /// Insert the exact Sweep or Loft that the worker successfully built at this revision.
    /// The worker checks geometry. Recheck document ownership, capacity and file invariants here.
    pub fn commit_built_section(&mut self, revision: u64, kind: &Kind) -> Result<ItemId, String> {
        if revision != self.revision() {
            return Err("The section sketches changed during the build.".into());
        }
        if let Kind::Rib { source, sketch, thickness, .. } = *kind {
            let (stock, _) = self.rib_inputs(source, sketch, thickness)?;
            let (color,density,visible) = (stock.color,stock.density,stock.visible);
            let id = self.insert_feature("Rib",kind.clone());
            let item = self.items.iter_mut().find(|i| i.id==id).unwrap();
            (item.color,item.density,item.visible)=(color,density,visible);
            return Ok(id);
        }
        let sweep;
        let (name, ids): (_, &[ItemId]) = match kind {
            Kind::Sweep { profile, path } => {
                sweep = [*profile, *path];
                ("Sweep", &sweep)
            }
            Kind::Loft { sections } if sections.len() >= 2 => ("Loft", sections),
            Kind::Loft { .. } => return Err("Loft needs at least two sections.".into()),
            _ => return Err("Expected a Sweep or Loft.".into()),
        };
        self.check_sketch_inputs(ids)?;
        for &id in ids {
            self.sketch(id).unwrap().check_section_input(id, kind)?;
        }
        Ok(self.insert_feature(name, kind.clone()))
    }

    /// Positive degrees narrow the far end. The worker checks wall collapse.
    pub fn set_extrude_draft(&mut self, id: ItemId, degrees: f64) -> Result<(), String> {
        if !matches!(self.item(id).map(|i| &i.kind), Some(Kind::Extrude { .. })) {
            return Err("Select an extrusion to change its draft.".into());
        }
        if degrees != 0. && self.parent_of(id).and_then(|parent| self.extrusion_settings(parent))
            .is_some_and(|s| s.tool == id && s.end != crate::ExtrusionEnd::Blind)
        {
            return Err("This End needs a straight extrusion without draft.".into());
        }
        if !degrees.is_finite() || degrees.abs() >= 80. {
            return Err("The draft angle must be between -80 and 80 degrees, excluding both limits.".into());
        }
        self.change(id, |i| {
            if let Kind::Extrude { draft, .. } = &mut i.kind {
                *draft = degrees;
            }
        });
        Ok(())
    }
}
