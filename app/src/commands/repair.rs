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
    /// The repair a row offers (smalls1 item 2, N-166): a new pick, for a failure that may be a
    /// lost reference ([`solid_engine::BuildError::may_be_lost_reference`]: an edge or a face
    /// that is gone, has split or is off its stored point, or a failure whose kind is not known),
    /// while that pick is being made, or on a suppressed finish (replaced in place before it is
    /// switched on). A row that has not failed, or failed of a kind known not to be a lost
    /// reference (its size, a Boolean that leaves nothing, a refusal), is offered none. This
    /// decides the panel's words and a failure's words; the Use Pick button is the command's,
    /// shown where `main` showed it (`repair_button`).
    fn repair_reference(&self, id: ItemId) -> Option<Reference> {
        let picking = self.sketch_pick_target == Some(id) && self.repairing();
        // A suppressed finish keeps the control to replace its pick in place (its own test).
        let suppressed_finish = self.doc.item(id).is_some_and(|i| i.suppressed && matches!(i.kind,
            Kind::Hole { .. } | Kind::Shell { .. } | Kind::Fillet { .. } | Kind::Chamfer { .. }));
        if !picking && !suppressed_finish && !self.lost_reference(id) { return None; }
        self.pick_reference(id)
    }

    /// The row's own failure may be a lost reference that a new pick replaces: one of that kind,
    /// or one whose kind the engine does not know, which keeps what `main` offered (N-166). A
    /// sketch's lost curve is a lost reference too, but it is repaired in the sketch (delete4,
    /// ruling 2).
    pub(crate) fn lost_reference(&self, id: ItemId) -> bool {
        self.build_failure(id).is_some_and(|error| error.may_be_lost_reference() && !error.is_lost_curve())
    }

    /// What a new pick replaces for this row, offered or not: what Use Pick works on once it is
    /// pressed (a circular pattern's axis is chosen so from its field's list).
    fn pick_reference(&self, id: ItemId) -> Option<Reference> {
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

    /// The Use Pick button's words, where the row has a pick that Use Pick replaces, failed or
    /// not: a command, not only a repair (N-166). A sketch on a base plane is moved onto a face
    /// by it (the v0.15 demo), a plane on picked faces is given new faces by it.
    pub(crate) fn repair_button(&self, id: ItemId) -> Option<&'static str> {
        Some(self.pick_reference(id)?.button())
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
        if let Some(plane) = self.doc.item(id).and_then(|i| i.plane_link).and_then(|link| self.doc.item(link.plane))
            .filter(|plane| self.lost_reference(id) || self.lost_reference(plane.id)) {
            if let Some(order) = plane.reference_plane().map(plane_repair_order) {
                return format!("{}. Select {}. {order}", reason.trim_end_matches('.'), plane.name);
            }
        }
        // A sketch whose part edge is gone is repaired in the sketch, by the repairs it offers
        // there (delete4, ruling 2), not by picking a new face for it.
        if features::sketch(&self.doc, id).is_some() && self.build_failure(id).is_some_and(|e| e.is_lost_curve()) {
            return format!("{}. Press Edit Sketch, {}", reason.trim_end_matches('.'), self.doc.lost_curve_order(id));
        }
        match self.repair_instruction(id).or_else(|| self.size_instruction(id).map(str::to_owned)) {
            Some(order) if !reason.trim_end_matches('.').ends_with(&order) => format!("{}. {order}", reason.trim_end_matches('.')),
            _ => reason.to_owned(),
        }
    }

    /// What to type for a failure of size (smalls1 item 2): the kind of the failure is the
    /// engine's value ([`solid_engine::BuildError::is_size`]), the field the row's own. A
    /// recess or a rib names its own figure in its reason and has nothing added.
    pub(crate) fn size_instruction(&self, id: ItemId) -> Option<&'static str> {
        let error = self.build_failure(id).filter(|e| e.is_size())?;
        let width = error.feature_refusal() == Some(solid_engine::FeatureRefusal::FinishWidth);
        match self.doc.item(id)?.kind {
            Kind::Fillet { .. } if width => Some("Type a smaller radius"),
            Kind::Chamfer { .. } if width => Some("Type a smaller size"),
            Kind::Hole { .. } if error.feature_refusal().is_none() => Some("Type a smaller diameter"),
            _ => None,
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
        let Some(reference) = self.s.pick_reference(id) else { self.status(cx, "Select a feature to repair"); return; };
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

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::BuildError;

    /// Real documents whose rows take every pick a repair can replace: a plane midway between faces
    /// (the clamp), sketches on a base plane and on a face, Holes, a Fillet, a Chamfer and a
    /// Shell (the enclosure of review AB), a circular pattern (the knob).
    const DOCUMENTS: [&str; 3] = [
        include_str!("../edge_edit/clamp.solid"),
        include_str!("../../../crates/model/tests/seed_off/review_ab/C-on.solid"),
        include_str!("../../../crates/model/tests/digits/knob.solid"),
    ];

    /// The rows that take a pick a repair can replace, by what the pick is.
    fn row_kind(s: &State, id: ItemId) -> Option<String> {
        let item = s.doc.item(id)?;
        let kind = if let Some(plane) = item.reference_plane() {
            if matches!(plane.support, solid_model::PlaneSupport::Base(_)) { return None; }
            if matches!(plane.support, solid_model::PlaneSupport::Midway(_)) { "plane midway" } else { "plane on a face" }
        } else if features::sketch(&s.doc, id).is_some() {
            if item.is_fixed_face_sketch() { "sketch on a named face" }
            else if s.doc.sketch_attachment(id).is_some() { "sketch on a face" } else { "sketch on a base plane" }
        } else {
            match item.kind {
                Kind::Pattern { pattern: solid_model::PatternKind::Circular { .. } | solid_model::PatternKind::CircularPick { .. }, .. } => "circular pattern",
                Kind::Hole { .. } if s.doc.cylinder_hole(id).is_some() => "hole on a round face",
                Kind::Hole { .. } => "hole",
                Kind::Fillet { .. } => "fillet",
                Kind::Chamfer { .. } => "chamfer",
                Kind::Shell { .. } => "shell",
                _ => return None,
            }
        };
        Some(kind.into())
    }

    /// Every kind of failure the engine names (the list is made from its type) by every row
    /// that takes a pick: the repair "Press Use Pick, then click ..." and the Use Pick button
    /// are offered only for a lost reference (smalls1 item 2), and a row that has not failed
    /// offers neither, nor words in its panel (item 9: every finished sketch read "Press Use
    /// Pick, then click the new flat face").
    #[test]
    fn a_new_pick_is_offered_only_for_a_lost_reference() {
        let mut wrong = Vec::new();
        let (mut cells, mut kinds) = (0, std::collections::BTreeSet::new());
        let failures = BuildError::one_of_each_kind();
        for text in DOCUMENTS {
            let mut s = State::default();
            s.doc = solid_model::Document::from_json(text).unwrap();
            let ids: Vec<_> = s.doc.items().iter().map(|i| i.id).collect();
            for id in ids {
                // A suppressed row is a row that has not failed: it is the healthy cell's.
                if s.doc.item(id).is_some_and(|i| i.suppressed) { continue; }
                let Some(kind) = row_kind(&s, id) else { continue };
                kinds.insert(kind.clone());
                let name = s.doc.item(id).unwrap().name.clone();
                // Not failed: no repair in the panel nor in the words (item 9). The button is a
                // command and stays where `main` shows it (N-166): every sketch and plane keeps
                // Use Pick, by which a sketch on a base plane is moved onto a face (v0.15).
                s.failures.clear();
                s.set_input_rows(vec![id]);
                let command = kind.starts_with("plane") || kind.starts_with("sketch");
                if s.repair_instruction(id).is_some() || command && s.repair_button(id).is_none()
                    || s.operand_panel_note("").contains("Press Use Pick, then") || s.operand_panel_note("").contains("Press Replace Reference, then") {
                    wrong.push(format!("{name} ({kind}), not failed: {:?}, button {:?}", s.operand_panel_note(""), s.repair_button(id)));
                }
                cells += 1;
                for error in &failures {
                    s.failures.clear();
                    s.failures.insert(id, error.clone());
                    // A lost reference, or a failure of a kind not known, is offered a new pick
                    // (N-166); a lost curve is repaired in its sketch (delete4, ruling 2). The
                    // kinds known not to be a lost reference are listed here, by the name each
                    // failure of the list is made with, not read from the function under test.
                    let known_not = ["EmptyResult", "MeshFinish", "InvalidFeature", "Cancelled", "Refused", "LostCurve"];
                    let lost = !known_not.iter().any(|kind| error.message.contains(&format!("kind {kind}")));
                    let words = s.failure_with_repair(id, "The reason.");
                    let picks = words.contains("Press Use Pick, then") || words.contains("Press Replace Reference, then");
                    // A failure of size says what to type, where the row has a size of that kind.
                    let size = match (kind.as_str(), error.feature_refusal()) {
                        ("fillet", Some(solid_engine::FeatureRefusal::FinishWidth)) => Some("The reason. Type a smaller radius"),
                        ("chamfer", Some(solid_engine::FeatureRefusal::FinishWidth)) => Some("The reason. Type a smaller size"),
                        ("hole" | "hole on a round face", None) if error.is_size() => Some("The reason. Type a smaller diameter"),
                        _ => None,
                    };
                    if size.is_some_and(|size| words != size) || size.is_none() && words.contains("Type a smaller") {
                        wrong.push(format!("{name} ({kind}), {:?}: words {words:?}, wanted {size:?}", error.message));
                    }
                    let offered = s.repair_instruction(id).is_some();
                    let button = s.repair_button(id).is_some();
                    // A sketch's lost curve is repaired in the sketch (delete4), not by a new face.
                    if picks != lost || offered != lost || lost && !button || command && !button {
                        wrong.push(format!("{name} ({kind}), {:?}: words {words:?}, offered {offered}, button {button}", error.message));
                    }
                    cells += 1;
                }
            }
        }
        let wanted = ["chamfer", "circular pattern", "fillet", "hole", "plane midway", "shell", "sketch on a base plane", "sketch on a face"];
        assert!(wanted.iter().all(|k| kinds.contains(*k)), "{kinds:?}");
        assert!(wrong.is_empty(), "{} of {cells} cells wrong:\n{}", wrong.len(), wrong.join("\n"));
        println!("{cells} cells, {} kinds of failure, rows of {kinds:?}", failures.len());
    }
}
