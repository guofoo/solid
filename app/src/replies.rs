//! What comes back from the modeling workers: built bodies and feature replies.

use super::*;

pub(crate) fn display_worker() -> DisplayWorker { DisplayWorker::new(SignalToUI::set_ui_signal) }

fn build_worker<R: Send + 'static>() -> std::io::Result<TaskWorker<R>> {
    TaskWorker::new(Box::new(MeshEngine::for_command()), Box::new(SignalToUI::set_ui_signal))
}

pub(crate) fn ensure_build_worker<R: Send + 'static>(worker: &mut Option<TaskWorker<R>>) -> Result<(), String> {
    if worker.is_none() || worker.as_ref().and_then(TaskWorker::failure).is_some() {
        *worker = Some(build_worker().map_err(|error| format!("The engine worker could not start: {error}"))?);
    }
    Ok(())
}

#[cfg(test)]
thread_local! { pub(crate) static VIEW_MESH_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

pub(crate) fn view_mesh(mesh: &Mesh) -> MeshData {
    #[cfg(test)]
    VIEW_MESH_BUILDS.with(|n| n.set(n.get() + 1));
    MeshData {
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        indices: mesh.indices.clone(),
        edges: mesh.edges.clone(),
        min: mesh.min,
        max: mesh.max,
        edge_of: mesh.edge_of.clone(),
        face_of: mesh.face_of.clone(),
    }
}

impl App {
    // Commit a dirty field to its rendered owner. Some(false) means the field
    // still holds a draft or an equivalent spelling and must remain visible.
    pub(crate) fn commit_reply_field(&mut self, cx: &mut Cx) -> Option<bool> {
        if self.input_is_held() {
            self.hold_field_exits(cx, None);
            return Some(false);
        }
        let id = self.s.props_item?;
        let revision = self.s.doc.revision();
        for (key, field, ref shown) in self.s.shown_fields.clone() {
            let text = self.ui.text_input(cx, &[key]).text();
            if text == *shown { continue; }
            let exit = FieldExit::Blur(text);
            if self.start_field_edit(cx, key, id, field, shown, &exit) { return Some(false); }
            if let Some(message) = exit.finish_displayed(&mut self.s, id, field, shown) {
                let changed = revision != self.s.doc.revision();
                if changed { self.document_changed(cx); } else { self.field_answer(cx, &message); }
                return Some(changed);
            }
        }
        None
    }

    pub(crate) fn ready_for_reply(&mut self, cx: &mut Cx, command: Command) -> bool {
        // A feature can resume after Return or blur. Its worker's arrival is
        // not itself a request to commit the text currently being entered.
        if self.has_focused_property_draft(cx) {
            self.waiting_for_field = Some((command, self.s.doc.revision(), self.s.inputs().rows().to_vec()));
            return false;
        }
        match self.commit_reply_field(cx) {
            None => true,
            Some(true) => {
                self.execute_command(cx, command);
                false
            }
            Some(false) => {
                if !self.hold_input(deferred_input::After::Execute(command)) {
                    self.waiting_for_field = Some((command, self.s.doc.revision(), self.s.inputs().rows().to_vec()));
                }
                false
            }
        }
    }

    pub(crate) fn apply_feature_reply<R>(
        &mut self,
        cx: &mut Cx,
        reply: R,
        finish: fn(&mut State, R) -> Option<String>,
    ) {
        let revision = self.s.doc.revision();
        let request = self.s.modifier_request;
        let Some(message) = finish(&mut self.s, reply) else {
            // A pattern's source reply starts its second worker stage.
            if self.s.modifier_request == request {
                self.status(cx, "Command result could not be applied to the requested inputs");
            }
            return;
        };
        let created = self.s.properties_row().and_then(|(id, _)| self.s.doc.item(id))
            .filter(|i| message.starts_with("Created ") && revision != self.s.doc.revision() && matches!(i.kind, solid_model::Kind::Hole { .. }));
        if let Some(hole) = created {
            let id = hole.id;
            self.status(cx, &format!("Preparing {} coordinates", hole.name));
            self.hole_creation_notice = Some((id, self.s.doc.revision()));
        } else {
            let message = if self.s.hole_picking() { self.s.feature_pick_message(message) } else { message };
            self.field_answer(cx, &message);
        }
        self.document_changed(cx);
    }

    pub(crate) fn finish_hole_notice(&mut self, cx: &mut Cx) {
        let Some((id, revision)) = self.hole_creation_notice else { return };
        if self.s.props_item != Some(id) || self.s.doc.revision() != revision {
            self.hole_creation_notice = None;
        } else if self.s.shown_hole_face.is_some() {
            self.hole_status_ready(cx, format!("Created {}", self.s.doc.item(id).unwrap().name));
        }
    }

    pub(crate) fn stale_feature_reply(&mut self, cx: &mut Cx) {
        self.status(cx, "Feature cancelled because its document or selection changed");
    }

    /// Takes what the worker has finished.
    pub(crate) fn take_built(&mut self, cx: &mut Cx) {
        if self.input_is_held() { return; }
        // Leave replies in their generation-checked queues until the release actions have run.
        self.builds_waiting_for_release = cx.fingers.any_areas_captured() || !self.s.accepts_commands();
        if self.builds_waiting_for_release { return; }
        let mut failures = self.s.take_command_worker_failures();
        if !failures.is_empty() { self.refresh_selection_panels(cx); }
        failures.extend(self.s.worker.iter().chain(&self.s.nested_worker).filter_map(DisplayWorker::take_failure));
        let edge_worker_stopped = self.take_edge_hole(cx);
        self.take_feature_replies(cx);
        if self.hold_input(deferred_input::After::Replies) { return; }
        let prior_measure = (!matches!(self.s.measurement, measurement::Measurement::Empty)).then(|| self.s.measurement.status());
        let mut build_errors = Vec::new();
        let mut checked = Vec::new();
        let previous_revolve_notices = self.s.doc.revolve_notices().len();
        let (mut scene_changed, mut changed) = self.take_root_display(cx, &mut failures, &mut build_errors, &mut checked);
        let revolve_notices: Vec<_> = self.s.doc.revolve_notices().iter().skip(previous_revolve_notices)
            .filter_map(|&(id, note)| Some(format!("{}: {note}", self.s.doc.item(id)?.name))).collect();
        changed |= !revolve_notices.is_empty();
        let update_history = scene_changed;
        if let Some(built) = self.s.next_failed_preview() {
            if built.revision == self.s.root_builds.revision {
                for (root, result) in built.bodies {
                    if let Ok(mesh) = result { self.s.accept_failed_preview(root, mesh); }
                }
                scene_changed = true;
            }
        }
        let answers = self.s.next_history_answers();
        let mut restored_support = false;
        for answer in answers {
            if answer.revision == self.s.root_builds.revision && answer.document == self.s.doc.revision() {
                restored_support |= !answer.history.omitted.is_empty() && self.s.doc.items().iter()
                    .any(|i| i.reference_plane().is_some() || self.s.doc.sketch_attachment(i.id).is_some_and(|a| answer.history.rows.contains_key(&a.target)));
                self.s.install_history(answer);
                scene_changed = true;
            }
        }
        if let Some(exit) = worker_failures::retire(&mut self.s.failed_worker) {
            if self.s.history.receive.take().is_some() {
                failures.push(format!("The feature history and repair preview {exit}"));
                changed = true;
            }
        }
        if update_history { failures.extend(self.s.request_failed_previews().err()); }
        if scene_changed { self.show_scene(cx); changed = true; }
        while let Some((built, final_answer)) = self.s.next_nested_answer() {
            if built.revision == self.s.nested_builds.revision {
                for (id, result) in built.bodies {
                    if final_answer { self.s.nested_builds.finish(id); }
                    // The part's history came first and is final for this row (refreshflake).
                    if result.is_err() && self.s.history_covers(id) || self.s.history.row(id).is_some() { continue; }
                    let sketch_frame=result.as_ref().is_ok_and(|m|m.sketch_frame.is_some() && (m.sketch_frame.as_ref()!=self.s.sketch_frames.get(&id) || m.exact))
                        || result.is_err() && self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some());
                    checked.push(id);
                    if let Some(message) = self.s.accept_measure(id, result) { build_errors.push((id, message)); }
                    if sketch_frame { self.refresh_sketches(cx); self.refresh_face_placement(cx,id); }
                }
                // Geometry for this recipe can arrive again while a coordinate is being typed.
                if self.s.shown_hole_face.is_none() { self.queue_missing_hole_fields(cx); }
                changed = true;
            }
        }
        self.take_other_cylinder_end(cx);
        self.announce_edge_input(cx);
        self.take_face_sketch(cx);
        self.take_hole_points(cx);
        self.take_plane(cx);
        self.take_sketch_hint(cx);
        if scene_changed { self.queue_missing_hole_fields(cx); }
        let hole_worker_stopped = self.show_hole_fields(cx, &mut failures);
        if let Some(exit) = self.ui.solid_viewport(cx, ids!(viewport)).take_geometry_worker_failure() {
            let reason = format!("The section and geometry {exit}");
            changed |= self.fail_unprepared_replacements(&reason);
            if !hole_worker_stopped && !edge_worker_stopped { failures.push(reason); }
        }
        self.s.record_raw_failures(build_errors);
        let failing = !failures.is_empty() || self.s.sayings.said;
        if changed && (restored_support || self.s.repair_view != self.s.selected_repair() ||
            (failing && self.s.doc.items().len() > combine::EAGER_DEPTH)) {
            self.refresh_document(cx, restored_support || (failing && self.s.doc.items().len() > combine::EAGER_DEPTH));
        }
        if changed {
            if let Some(prior) = prior_measure.filter(|_| scene_changed) {
                self.refresh_measure_overlay(cx);
                if self.ui.label(cx, ids!(status)).text() == prior && !matches!(self.s.measurement, measurement::Measurement::Empty) {
                    self.status(cx, &self.s.measurement.status());
                }
            }
            // A worker can finish while someone is typing. Update only its read-only outputs.
            self.refresh_rebound_selection(cx);
            self.refresh_measure(cx);
            if self.s.editor.is_none() && self.s.props_item.is_some_and(|id| self.s.doc.cylinder_hole(id).is_some()) {
                self.refresh_measure_overlay(cx);
            }
            self.refresh_pick_labels(cx);
            self.refresh_part_ready(cx);
            if self.ui.label(cx, ids!(status)).text() == parts::UPDATING_PICK
                && self.s.inputs().parts().iter().all(|p| self.s.bodies.get(&p.body).is_some_and(|b| b.current)) {
                self.status(cx, &self.s.picked_status());
            }
        }
        self.publish_notices(cx, checked, failures, revolve_notices, false, changed);
        if changed { self.refresh_selected_hole_count(cx); }
    }

    /// Display results change the view's cached meshes, without editing the document.
    /// Keep the displayed generation if a queued part pick still refers to it.
    pub(super) fn take_independent_display(&mut self, cx: &mut Cx) {
        if self.s.file.as_ref().is_some_and(|file| file.operation != FileOperation::Save) || self.s.open_elsewhere.is_some()
            || self.held_part_picks() || cx.fingers.any_areas_captured() || !self.s.accepts_commands()
        {
            return;
        }
        let mut failures = Vec::new();
        let mut errors = Vec::new();
        let mut checked = Vec::new();
        let (scene, changed) = self.take_root_display(cx, &mut failures, &mut errors, &mut checked);
        if scene {
            self.show_scene(cx);
            failures.extend(self.s.request_failed_previews().err());
        }
        if changed {
            #[cfg(test)]
            combine::TREES.with(|n| n.set(n.get() + 1));
            self.ui.object_list(cx, ids!(object_list)).set_rows(cx, self.s.tree_rows());
            // The sketch's readout belongs to its current edit or inspection.
            if self.s.editor.is_none() && self.dimension_edit.is_none() {
                self.refresh_measure(cx);
            }
            self.refresh_part_ready(cx);
        }
        self.s.record_raw_failures(errors);
        self.publish_notices(cx, checked, failures, Vec::new(), true, changed);
        if changed { self.refresh_selected_hole_count(cx); }
    }

    fn take_root_display(&mut self, cx: &mut Cx, failures: &mut Vec<String>,
        build_errors: &mut Vec<(ItemId, String)>, checked: &mut Vec<ItemId>) -> (bool, bool)
    {
        let mut scene_changed = false;
        let mut changed = false;
        while let Some(ready) = self.replacements.as_ref().and_then(|m| m.ready.try_recv().ok()) {
            let id = ready.item_id();
            let showing_pick = self.s.inputs().parts().last().is_some_and(|p| p.body == id)
                && self.ui.label(cx, ids!(status)).text() == self.s.picked_status();
            if self.publish_replacement(cx, ready, failures) {
                scene_changed = true;
                checked.push(id);
                if showing_pick && !self.s.inputs().parts().is_empty() {
                    self.status(cx, &self.s.picked_status());
                }
            }
        }
        for (worker, builds) in [(&self.s.worker, &mut self.s.root_builds),
            (&self.s.nested_worker, &mut self.s.nested_builds)] {
            while let Some((revision, id)) = worker.as_ref().and_then(DisplayWorker::poll_retry) {
                if builds.revision == revision && builds.pending.contains(&id) {
                    builds.retrying.insert(id);
                    changed = true;
                }
            }
        }
        scene_changed |= self.take_display_bodies(cx, failures, build_errors, checked);
        (scene_changed, changed || scene_changed)
    }

    /// The replies of the feature workers: modifiers and patterns, sections, extrusions, revolves.
    fn take_feature_replies(&mut self, cx: &mut Cx) {
        if let Some(reply) = self.s.modifier_worker.as_ref().and_then(TaskWorker::poll) {
            let command = self.s.pending_pattern.as_ref().filter(|p| p.current(&self.s))
                .map(|p| Command::Pattern(p.tool())).or_else(|| self.s.pending_modifier.as_ref()
                    .filter(|p| p.current(&self.s)).map(|p| p.command()));
            if reply.request() != self.s.modifier_request {
                self.status(cx, "Feature result superseded by a newer command");
            } else if let Some(cmd) = command {
                if self.ready_for_reply(cx, cmd) { self.apply_feature_reply(cx, reply, State::modifier_reply); }
            } else { self.stale_feature_reply(cx); }
        }
        if let Some(reply) = self.s.section_worker.as_ref().and_then(TaskWorker::poll) {
            let command = self.s.pending_sections.as_ref().filter(|p| p.current(&self.s)).map(|p| p.command);
            if reply.request != self.s.section_request {
                self.status(cx, "Feature result superseded by a newer command");
            } else if let Some(cmd) = command {
                if self.ready_for_reply(cx, Command::Sketch(SketchCommand::Sections(cmd))) {
                    self.apply_feature_reply(cx, reply, State::finish_section);
                }
            } else { self.stale_feature_reply(cx); }
        }
        if let Some(reply) = self.s.extrusion_worker.as_ref().and_then(TaskWorker::poll) {
            let feature = self.s.pending_extrusion.as_ref()
                .filter(|pending| pending.revision == reply.revision && pending.current(&self.s))
                .map(features::PendingExtrusion::feature);
            if let Some(feature) = feature {
                if self.ready_for_reply(cx, Command::Sketch(SketchCommand::Feature(feature))) {
                    self.apply_feature_reply(cx, reply, State::finish_extrusion);
                }
            } else { self.stale_feature_reply(cx); }
        }
        if let Some(reply) = self.s.revolve_worker.as_ref().and_then(TaskWorker::poll) {
            let apply = self.s.pending_revolve == Some((reply.revision, reply.intent))
                && self.s.doc.revision() == reply.revision && self.s.editor.is_none()
                && self.s.pick_intent == reply.intent;
            if !apply { self.stale_feature_reply(cx); }
            else if self.ready_for_reply(cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve))) {
                self.apply_feature_reply(cx, reply, State::finish_revolve);
            }
        }
    }

    /// The display worker's bodies; whether the scene changed.
    fn take_display_bodies(&mut self, cx: &mut Cx, failures: &mut Vec<String>, build_errors: &mut Vec<(ItemId, String)>,
        checked: &mut Vec<ItemId>) -> bool {
        let mut scene_changed = false;
        while let Some((built, final_answer)) = self.s.next_display_answer() {
            let Some(built) = self.s.current_result(built) else { continue };
            let mut ready = Vec::new();
            self.s.added.retain(|id| {
                if built.bodies.iter().any(|(built_id, _)| built_id == id) || self.s.bodies.get(id).is_some_and(|b| b.current) {
                    ready.push(*id);
                    false
                } else {
                    self.s.doc.item(*id).is_some()
                }
            });
            self.ui.solid_viewport(cx, ids!(viewport)).frame_additions(ready);
            for (id, result) in built.bodies {
                // Validation may already have supplied a current mesh for this recipe.
                if !final_answer && self.s.bodies.get(&id).is_some_and(|b| b.current) { continue; }
                if let Ok(mesh) = &result {
                    if final_answer && !mesh.referenced_revolves().is_empty() {
                        let rolled = self.s.rolled_rows();
                        self.s.doc.observe_referenced_revolves(mesh, &rolled);
                    }
                    let old = self.s.bodies.get(&id);
                    let large = solid_viewport::view::PreparedBody::needs_worker(mesh.indices.len() / 3, mesh.edges.len());
                    let has_pick = self.s.inputs().parts().iter().any(|p| p.body == id)
                        || self.s.measurement.anchors(id).iter().any(Option::is_some);
                    if (large || has_pick || old.is_some_and(|b| b.current))
                        && old.is_none_or(|old| !Arc::ptr_eq(&old.mesh, mesh))
                    {
                        // A newly picked named face can move in the edited recipe. Keep its
                        // picture until the named result can resolve it unambiguously.
                        if !final_answer && old.is_some_and(|b| b.mesh.has_named_topology()) { continue; }
                        self.queue_replacement(cx, id, mesh.clone(), final_answer);
                        continue;
                    }
                }
                if final_answer { self.s.root_builds.finish(id); }
                checked.push(id);
                if result.is_err() {
                    failures.extend(self.s.clear_body_measurement(id));
                    if let Some(message) = self.s.accept_body(id, result) { build_errors.push((id, message)); }
                } else { failures.extend(self.s.accept_body(id, result)); }
                scene_changed = true;
            }
        }
        scene_changed
    }

    /// The answer to a pending sketch hint, shown while its revision is current.
    fn take_sketch_hint(&mut self, cx: &mut Cx) {
        if let Some((revision, answer)) = self.pending_sketch_hint.as_ref().and_then(|(rev, rx)| Some((*rev, rx.try_recv().ok()?))) {
            self.pending_sketch_hint = None;
            if revision == self.s.doc.revision() {
                if let Some(message) = answer { self.write_status(cx, &message); }
            }
        }
    }

    /// A hole's face coordinates, once the worker has them; whether that worker stopped.
    fn show_hole_fields(&mut self, cx: &mut Cx, failures: &mut Vec<String>) -> bool {
        let hole_fields = self.take_hole_fields();
        let hole_worker_stopped = matches!(&hole_fields, Some((_, Err(_))));
        if let Some((id, Ok(Some(face)))) = hole_fields {
            let solid_model::Kind::Hole { at, sketch: None, .. } = self.s.doc.item(id).unwrap().kind else { return hole_worker_stopped };
            let uv = self.s.hole_draft.filter(|(hole,rev,_)| *hole == id && *rev == self.s.doc.revision()).map_or_else(||self.s.doc.hole_edge_distances(id).unwrap_or_else(||face.coordinates(at)), |(_,_,uv)| uv);
            for (i, path) in [ids!(param2), ids!(param3)].into_iter().enumerate() {
                self.ui.widget(cx, path).set_visible(cx, true);
                self.show_field(cx, path, Field::Size(i + 2), show_number(uv[i]));
            }
            self.ui.widget(cx, ids!(centre_hole)).set_visible(cx, self.s.doc.hole_edge_distances(id).is_none());
            self.s.shown_hole_face = Some(face);
            self.finish_hole_notice(cx);
        } else if let Some((id, Ok(None))) = hole_fields {
            if self.hole_creation_notice == Some((id, self.s.doc.revision())) {
                self.hole_status_ready(cx, format!("{} created. Face coordinates unavailable", self.s.doc.item(id).unwrap().name));
            }
        } else if let Some((id, Err(_))) = hole_fields {
            let name = &self.s.doc.item(id).unwrap().name;
            let coordinates = "Face coordinates unavailable: the geometry worker stopped";
            if self.hole_creation_notice == Some((id, self.s.doc.revision())) {
                self.hole_creation_notice = None;
                failures.push(format!("{name} created. {coordinates}"));
            } else {
                failures.push(format!("{name}: {coordinates}"));
            }
        }
        hole_worker_stopped
    }

    // A row can be selected before its geometry worker publishes the count. Only
    // complete that original selection message while it is still on screen.
    fn refresh_selected_hole_count(&mut self, cx: &mut Cx) {
        if self.s.visit.is_some() { return; }
        let Some((id, false)) = self.s.properties_row() else { return };
        let Some(item) = self.s.doc.item(id) else { return };
        let selection = format!("Selected {}", item.name);
        let shown = self.ui.label(cx, ids!(status)).text();
        if self.s.doc.is_hole_repeater(id) && self.edit_status.is_none()
            && (shown == selection || shown.starts_with(&format!("{selection}. ")))
            && self.s.copies_cut(id).is_some() {
            self.show_status(cx, &self.s.gesture_status());
        }
    }

    /// Publish the consequences of this batch together. An independently published
    /// display result can also complete the current edit's receipt.
    ///
    /// The failing parts' sentences are made from the state (`State::part_sentences`), in the
    /// tree's order, and lead the consequence; this batch's other notices follow them. When a
    /// take changes the state and says nothing new, the parts' sentences are made again in
    /// place, while the status still shows them (refreshflake2, S1).
    #[cfg(test)]
    pub(super) fn publish_build_notices(&mut self, cx: &mut Cx, checked: Vec<ItemId>,
        failures: Vec<String>, revolved: Vec<String>, independent: bool) {
        self.publish_notices(cx, checked, failures, revolved, independent, true);
    }

    /// `changed`: this take changed what the window holds.
    fn publish_notices(&mut self, cx: &mut Cx, checked: Vec<ItemId>,
        mut failures: Vec<String>, revolved: Vec<String>, independent: bool, changed: bool) {
        #[cfg(test)]
        let primary = self.edit_status.as_ref().filter(|e| e.revision == self.s.doc.revision() &&
            self.ui.label(cx, ids!(status)).text().starts_with(e.receipt()))
            .map(|e| e.receipt().to_owned());
        #[cfg(test)]
        if changed { combine::TAKES.with(|n| n.set(n.get() + 1)); }
        let said = std::mem::take(&mut self.s.sayings.said);
        let consequence = independent || said || !failures.is_empty();
        self.report_combination_notices(checked, &mut failures);
        let speaks = said || !failures.is_empty() || !revolved.is_empty();
        let stamp = if speaks || changed && !self.s.sayings.shown.is_empty() { Some(self.s.sayings_stamp()) } else { None };
        let parts = match stamp {
            Some(stamp) if speaks || stamp != self.s.sayings.stamp => {
                self.s.sayings.stamp = stamp;
                self.s.part_sentences()
            }
            // Nothing the sentences are made from has moved: they are what the status shows.
            Some(_) => self.s.sayings.shown.split(". ").map(str::to_owned).filter(|_| !self.s.sayings.shown.is_empty()).collect(),
            None => Vec::new(),
        };
        let with_parts = |notices: Vec<String>| parts.iter().cloned().chain(notices).collect::<Vec<_>>();
        let shown = refresh::join_status(&parts);
        // A part's sentence that says nothing now (its rows are being checked) leaves the status.
        if consequence && (said && !parts.is_empty() || !failures.is_empty() || !revolved.is_empty()) {
            failures.extend(revolved);
            self.build_status(cx, refresh::join_status(&with_parts(failures)));
            self.s.sayings.shown = shown;
        } else if !revolved.is_empty() {
            self.build_status(cx, refresh::join_status(&with_parts(revolved)));
            self.s.sayings.shown = shown;
        } else if !failures.is_empty() && self.edit_status.as_ref().is_none_or(|edit| edit.consequence.is_none()) {
            self.build_status(cx, refresh::join_status(&with_parts(failures)));
            self.s.sayings.shown = shown;
        } else if changed && !self.s.sayings.shown.is_empty() && shown != self.s.sayings.shown {
            self.refresh_part_sentences(cx, shown);
        }
        #[cfg(test)]
        if let Some(answer) = primary {
            crate::tests::status::receipt(&answer, &self.ui.label(cx, ids!(status)).text());
        }
    }

    /// A combination's notice for each checked body, once per revision and text.
    fn report_combination_notices(&mut self, checked: Vec<ItemId>, failures: &mut Vec<String>) {
        for id in checked {
            let notice = self.s.change_notice(id);
            if let Some(note) = notice {
                let revision = self.s.doc.revision();
                if self.s.last_combination_notices.get(&id).is_none_or(|(rev,text)| *rev != revision || *text != note)
                    && (self.s.doc.can_undo() || self.s.doc.can_redo()) {
                    let name = &self.s.doc.item(id).unwrap().name;
                    let in_receipt = self.edit_status.as_ref().is_some_and(|edit| edit.revision == revision
                        && edit.answer.starts_with(&format!("{name}: ")) && edit.answer.ends_with(&note));
                    if !in_receipt { failures.push(format!("{name}: {note}")); }
                }
                self.s.last_combination_notices.insert(id, (revision,note));
            } else { self.s.last_combination_notices.remove(&id); }
        }
    }
}

#[cfg(test)]
mod tests;

/// The workers' answers, one place each, so that a test can hold them (`answer_gate`).
impl State {
    fn next_display_answer(&mut self) -> Option<(solid_engine::Built, bool)> {
        #[cfg(test)]
        if self.gate.is_some() { return self.gated_display(); }
        self.worker.as_ref().and_then(DisplayWorker::poll)
    }

    fn next_nested_answer(&mut self) -> Option<(solid_engine::Built, bool)> {
        #[cfg(test)]
        if self.gate.is_some() { return self.gated_nested(); }
        self.nested_worker.as_ref().and_then(DisplayWorker::poll)
    }

    fn next_history_answers(&mut self) -> Vec<history::EvaluatedPart> {
        #[cfg(test)]
        if self.gate.is_some() { return self.gated_history(); }
        self.history.receive.iter().flat_map(|rx| rx.try_iter()).collect()
    }

    fn next_failed_preview(&mut self) -> Option<solid_engine::Built> {
        #[cfg(test)]
        if self.gate.is_some() { return self.gated_preview(); }
        self.failed_worker.as_ref().and_then(Worker::poll)
    }
}

impl App {
    /// The failing parts' sentences made again from the state, in place of what the status
    /// showed of them, while it still shows that: a count of waiting rows is the tree's when
    /// another answer changes it (review I3, finding 11), and a part whose history has answered
    /// says it (refreshflake2, S1).
    fn refresh_part_sentences(&mut self, cx: &mut Cx, now: String) {
        let old = std::mem::replace(&mut self.s.sayings.shown, now.clone());
        let label = self.ui.label(cx, ids!(status)).text();
        if now.is_empty() || !label.contains(&old) { return; }
        if let Some(edit) = self.edit_status.as_mut().filter(|e| e.revision == self.s.doc.revision()) {
            if let Some(consequence) = edit.consequence.as_mut() { *consequence = consequence.replace(&old, &now); }
        }
        self.write_status(cx, &label.replace(&old, &now));
    }
}
