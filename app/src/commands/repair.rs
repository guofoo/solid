use super::*;
use solid_model::Kind;
use solid_viewport::Part;

enum Reference { CircularAxis, Face, NamedFace, Cylinder, Edges, Openings, PlaneFaces }

impl Reference {
    fn plane(plane: &solid_model::ReferencePlane) -> Self {
        if matches!(plane.support, solid_model::PlaneSupport::Midway(_)) { Self::PlaneFaces } else { Self::Face }
    }

    fn multiple(&self) -> bool { matches!(self, Self::Edges | Self::Openings | Self::PlaneFaces) }

    fn button(&self) -> &'static str {
        if matches!(self, Self::NamedFace | Self::Cylinder) { "Replace Reference" } else { "Use Pick" }
    }

    fn target(&self) -> &'static str {
        match self {
            Self::CircularAxis => "a round face, a round edge or a straight edge for the pattern axis",
            Self::Face => "the new flat face", Self::NamedFace => "the new named flat face",
            Self::Cylinder => "the new cylindrical face", Self::Edges => "the new edges",
            Self::Openings => "the new opening faces", Self::PlaneFaces => "the replacement parallel faces",
        }
    }

    fn instruction(&self, before: bool) -> String {
        let click = if before { format!("Press {}, then click", self.button()) } else { "Click".into() };
        let mut words = format!("{click} {}", self.target());
        if self.multiple() { words.push_str(". Shift-click to add a reference, then press Return or Use Pick"); }
        words
    }
}

pub(crate) fn plane_repair_order(plane: &solid_model::ReferencePlane) -> String {
    Reference::plane(plane).instruction(true)
}

impl State {
    fn repair_reference(&self, id: ItemId) -> Option<Reference> {
        let item = self.doc.item(id)?;
        if let Some(plane) = item.reference_plane() {
            return Some(Reference::plane(plane));
        }
        if features::sketch(&self.doc, id).is_some() {
            return Some(if item.is_fixed_face_sketch() { Reference::NamedFace } else { Reference::Face });
        }
        if (self.rollback.is_none() || self.rollback_body() == Some(id)) && matches!(item.kind, Kind::Pattern {
            pattern: solid_model::PatternKind::Circular { .. } | solid_model::PatternKind::CircularPick { .. }, .. }) {
            return Some(Reference::CircularAxis);
        }
        self.repairable(id)?;
        Some(match item.kind {
            Kind::Hole { .. } if self.doc.cylinder_hole(id).is_some() => Reference::Cylinder,
            Kind::Hole { .. } => Reference::Face,
            Kind::Shell { .. } => Reference::Openings,
            Kind::Fillet { .. } | Kind::Chamfer { .. } => Reference::Edges,
            _ => return None,
        })
    }

    pub(crate) fn operand_panel_note(&self, note: &str) -> String {
        if self.visit.is_some() || self.editor.is_some() { return note.to_owned(); }
        // A row whose edge ends elsewhere (N-162) has nothing to repair: no Use Pick for it.
        let row = self.properties_row().filter(|row| !row.1).map(|row| row.0);
        if row.and_then(|id| self.unheld_end_words(id)).is_some_and(|words| note.ends_with(&words)) { return note.to_owned(); }
        let order = self.properties_row().filter(|row| !row.1).and_then(|(id, _)| self.repair_instruction(id));
        match order {
            Some(order) if note.is_empty() => order,
            Some(order) => format!("{note}. {order}"),
            None => note.to_owned(),
        }
    }

    pub(crate) fn repair_button(&self, id: ItemId) -> Option<&'static str> {
        Some(self.repair_reference(id)?.button())
    }

    pub(crate) fn failure_text(&self, id: ItemId) -> Option<String> {
        let error = self.build_failure(id)?;
        let detail = error.hole_failure.as_ref().filter(|r| r.0.owner == id)
            .and_then(|_| self.copies_cut(id));
        let reason = match detail {
            Some((_, words)) => format!("{} failed. {words}", self.doc.item(id)?.name),
            None => error.message,
        };
        Some(self.failure_with_repair(id, &reason))
    }

    pub(crate) fn failure_with_repair(&self, id: ItemId, reason: &str) -> String {
        if let Some(plane) = self.doc.item(id).and_then(|i| i.plane_link).and_then(|link| self.doc.item(link.plane)) {
            if let Some(order) = plane.reference_plane().map(plane_repair_order) {
                return format!("{}. Select {}. {order}", reason.trim_end_matches('.'), plane.name);
            }
        }
        // A sketch whose part edge is gone is repaired in the sketch, by the repairs it offers
        // there (delete4, ruling 2), not by picking a new face for it.
        if features::sketch(&self.doc, id).is_some() && self.build_failure(id).is_some_and(|e| e.is_lost_curve()) {
            return format!("{}. Press Edit Sketch, {}", reason.trim_end_matches('.'), self.doc.lost_curve_order(id));
        }
        match self.repair_instruction(id) {
            Some(order) if !reason.trim_end_matches('.').ends_with(&order) => format!("{}. {order}", reason.trim_end_matches('.')),
            _ => reason.to_owned(),
        }
    }

    pub(crate) fn repair_instruction(&self, id: ItemId) -> Option<String> {
        Some(self.repair_reference(id)?.instruction(true))
    }
}

impl App {
    pub(super) fn use_pick(&mut self, cx: &mut Cx) {
        if let Some(id) = self.s.sketch_pick_target {
            if let Some(reference) = self.s.repair_reference(id) {
                if reference.multiple() { self.finish_repair(cx, id); }
                else { self.status(cx, &reference.instruction(false)); }
            }
            return;
        }
        let Some((id, false)) = self.s.properties_row() else { self.status(cx, "Select a feature to repair"); return; };
        let Some(reference) = self.s.repair_reference(id) else { self.status(cx, "Select a feature to repair"); return; };
        self.s.visit_for_row(id, true);
        self.s.sketch_pick_target = Some(id);
        let plane = self.s.doc.item(id).is_some_and(|item| item.reference_plane().is_some());
        if self.s.repairs_on_stock(id) || !self.s.nested_plane_supports(id).is_empty()
            || !plane && features::sketch(&self.s.doc, id).is_none() { self.s.repair_view = Some(id); }
        self.s.choose_tool(Tool::Select);
        self.document_changed(cx);
        self.status(cx, &reference.instruction(false));
    }

    pub(crate) fn repair_return(&mut self, cx: &mut Cx) -> bool {
        let Some(id) = self.s.sketch_pick_target.filter(|&id| self.s.repairing() && self.s.repair_reference(id).is_some_and(|r| r.multiple()))
            else { return false };
        self.finish_repair(cx, id);
        true
    }

    pub(super) fn repair_click(&mut self, cx: &mut Cx, id: ItemId, hit: PickedPart, additive: bool) {
        let Some(reference) = self.s.repair_reference(id) else { return };
        if matches!(reference, Reference::CircularAxis) {
            let result = self.s.bodies.get(&hit.body).filter(|b| b.current && self.s.repair_input() == Some(hit.body))
                .ok_or_else(|| reference.instruction(false)).and_then(|b| {
                    let seed = self.s.doc.item(hit.body).ok_or("The seed is gone")?;
                    let whole = self.s.doc.item(id).and_then(|i| i.kind.whole_body()).unwrap_or(true);
                    b.mesh.check_seed_axis(&seed.name, patterns::circular_seed_faces(seed, whole), hit.mesh_hit().part)?;
                    b.mesh.pattern_axis_name(hit.mesh_hit())
                });
            match result {
                Ok(name) => {
                    let straight = matches!(hit.part, Part::Edge(i) if self.s.bodies[&hit.body].mesh.straight_edge(i as usize).is_some());
                    let words = format!("{} {}", if straight { "About" } else { "Axis of" }, self.s.doc.pick_description(&name));
                    self.s.doc.set_pattern_axis_pick(id, name);
                    self.complete_visit(cx);
                    self.status(cx, &words);
                }
                Err(reason) => self.status(cx, &reason),
            }
            return;
        }
        let right_kind = matches!((&reference, hit.part), (Reference::Edges, Part::Edge(_))) ||
            !matches!(reference, Reference::Edges) && matches!(hit.part, Part::Face(_));
        if !right_kind || self.s.repair_view.is_some() && self.s.repair_input().is_some() && !self.s.repair_inputs().contains(&hit.body) {
            self.status(cx, &reference.instruction(false));
            return;
        }
        let picked = self.s.take_tool_part(Some(hit), additive && reference.multiple());
        self.document_changed(cx);
        if !reference.multiple() && self.s.inputs().parts() == [hit] { self.finish_repair(cx, id); }
        else {
            self.status(cx, &format!("{picked}. {}", reference.instruction(false)));
        }
    }

    fn finish_repair(&mut self, cx: &mut Cx, id: ItemId) {
        if self.s.inputs().parts().is_empty() {
            if let Some(reference) = self.s.repair_reference(id) { self.status(cx, &reference.instruction(false)); }
        } else if self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some()) {
            self.start_plane(cx, Some(id));
        } else if features::sketch(&self.s.doc,id).is_some() {
            self.start_face_sketch(cx, Some(id));
        } else if self.s.doc.cylinder_hole(id).is_some() {
            let answer = self.s.replace_cylinder_hole(id);
            if answer.is_ok() { self.complete_visit(cx); }
            self.status(cx, &answer.unwrap_or_else(|reason| reason));
            self.document_changed(cx);
        } else {
            self.s.pending_pattern = None;
            let result = self.s.repick_job().and_then(|job| {
                ensure_build_worker(&mut self.s.modifier_worker)?;
                finish::submit_finish(self.s.modifier_worker.as_ref().unwrap(), job);
                self.s.sketch_pick_target = None;
                Ok("Checking replacement pick".to_owned())
            }).unwrap_or_else(|reason| { self.s.pending_modifier = None; reason });
            self.status(cx, &result);
            self.document_changed(cx);
        }
    }
}
