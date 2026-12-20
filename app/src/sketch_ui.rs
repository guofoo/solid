//! The window adapter for the sketch tools. A pointer move remeshes only the rubber band.
use super::*;
pub(crate) mod picking;
use crate::panel_text::{Answer, SIZE_FIELD as SIZE};
use features::{sketch, sketch_plane};
use solid_engine::{Outline, Profile};
use solid_viewport::{math::M34, SceneSketch, SketchLook};

/// The first character that opens Size while the pointer stays over the drawing.
pub(super) fn starts_line_size(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | '(')
}

/// How a person keeps a point placed on a curve free of it (N-093).
const ON_CURVE_KEY: &str = "; hold Alt to place it free";
/// Where a typed size sets aside what a click would have tied the point to (N-148).
const TYPED_SIZE_USED: &str = "The typed size is used; empty the Size field to";

pub(super) fn scene_sketch(id: ItemId, plane: Plane, matrix: M34, profile: &Profile, look: SketchLook) -> Option<SceneSketch> {
    #[cfg(test)]
    sketch_presentation::DRAW_OUTLINES.set(sketch_presentation::DRAW_OUTLINES.get() + profile.outlines.len());
    let mesh = solid_engine::sketch_mesh(profile, plane).ok()?;
    Some(SceneSketch {
        id,
        matrix,
        look,
        points: Arc::default(),
        lines: Arc::new(mesh.lines),
        fill_positions: Arc::new(mesh.fill_positions),
        fill_indices: Arc::new(mesh.fill_indices),
    })
}

pub(super) fn loose_geometry(id: ItemId, sk: &solid_model::Sketch, matrix: M34, geometry: impl FnOnce() -> solid_engine::SketchGeometry) -> Vec<SceneSketch> {
    let outlined: std::collections::HashSet<_> = sk.outlines.iter().flat_map(|(_, ring)| ring).copied().collect();
    let mut loose = sk.curves.iter().filter(|(id, _)| !outlined.contains(id)).peekable();
    let (ends, branches) = sk.outline_marks();
    let free = sk.free_points();
    if loose.peek().is_none() && branches.is_empty() && free.is_empty() { return Vec::new(); }
    let g = geometry();
    let (u, v, _) = solid_engine::plane_axes(sk.plane);
    let vertex = |p: solid_engine::P2| std::array::from_fn(|i| (p[0] * u[i] + p[1] * v[i]) as f32);
    let mut lines = [Vec::new(), Vec::new()];
    for &(curve, _) in loose {
        if sk.datum_axis(curve).is_some() { continue; }
        if let Ok(edges) = g.curve_segments(curve) {
            lines[usize::from(sk.is_construction(curve))].extend(edges.into_iter().map(|edge| edge.map(vertex)));
        }
    }
    let mut pieces = Vec::new();
    for (edges, look) in lines.into_iter().zip([SketchLook::Idle, SketchLook::Construction]) {
        if !edges.is_empty() {
            pieces.push(SceneSketch { id, matrix, look, lines: Arc::new(edges), points: Arc::default(),
                fill_positions: Arc::default(), fill_indices: Arc::default() });
        }
    }
    // Free-standing points are hole positions: shown as dots where the sketch is shown.
    let free: Vec<_> = free.iter().map(|(id, _)| *id).collect();
    for (ids, look) in [(ends, SketchLook::OpenEnd), (branches, SketchLook::Junction), (free, SketchLook::Idle)] {
        if !ids.is_empty() {
            let points = ids.iter().filter_map(|&p| dimensions::lookup(&g.points, p).map(vertex)).collect();
            pieces.push(SceneSketch { id, matrix, look, lines: Arc::default(), points: Arc::new(points),
                fill_positions: Arc::default(), fill_indices: Arc::default() });
        }
    }
    pieces
}

impl App {
    /// The caption stays "Size" and keeps its room whatever the tool (N-370): what the field
    /// takes is said in its hint, which costs no width.
    fn sync_size_hint(&mut self, cx: &mut Cx) {
        let Some(e) = &self.s.editor else { return };
        let fillet = e.pick_session.as_ref().is_some_and(|s| s.command() == picking::PickCommand::Fillet);
        let input = self.ui.text_input(cx, ids!(sketch_size));
        let hint = if fillet { "radius: 3" }
            else if e.drawing.takes_line_size() { "20 or 20 45deg" }
            else if e.drawing.tool == SketchTool::Circle { "diameter: 12.5" }
            else { "40 20 or 12.5" };
        if input.empty_text() != hint { input.set_empty_text(cx, hint.into()); }
    }

    /// The sketch bar's button that takes `tool`: a match with no default arm, so that a tool
    /// added to `SketchTool` has a button before it compiles.
    pub(crate) fn sketch_tool_button(tool: SketchTool) -> &'static [LiveId] {
        match tool {
            SketchTool::Line => ids!(sketch_line),
            SketchTool::Rectangle => ids!(sketch_rectangle),
            SketchTool::Circle => ids!(sketch_circle),
            SketchTool::Centreline => ids!(sketch_centreline),
            SketchTool::Slot => ids!(sketch_slot),
            SketchTool::Path => ids!(sketch_path),
            SketchTool::Pick => ids!(sketch_pick),
            SketchTool::Trim => ids!(sketch_trim),
            SketchTool::CentreRectangle => ids!(sketch_centre_rect),
            SketchTool::Point => ids!(sketch_point),
            SketchTool::Dimension => ids!(sketch_dimension),
        }
    }

    pub(super) fn sync_sketch_tools(&mut self, cx: &mut Cx) {
        self.sync_pattern_fields(cx);
        self.sync_size_hint(cx);
        let Some(e) = &self.s.editor else { self.sync_pick_command(cx); return; };
        let arc = e.drawing.arc_armed();
        for tool in SketchTool::ALL {
            self.ui.button(cx, Self::sketch_tool_button(tool)).set_open_with(cx, !arc && e.drawing.tool == tool, Animate::No);
        }
        self.ui.button(cx, ids!(sketch_arc)).set_open_with(cx, arc, Animate::No);
        self.sync_pick_command(cx);
    }

    pub(super) fn refresh_constraint_rows(&self, cx: &mut Cx, rows: &[(u32, String)]) {
        let container = self.ui.view(cx, ids!(constraint_rows));
        container.set_visible(cx, !rows.is_empty());
        let Some(mut view) = container.borrow_mut() else { return };
        let mut old: std::collections::HashMap<_, _> = view.children.drain(..).collect();
        for (k, text) in rows {
            let id = LiveId(u64::from(*k));
            let row = old.remove(&id).unwrap_or_else(|| {
                cx.with_vm(|vm| WidgetRef::script_from_value(vm, self.constraint_row.as_object().into()))
            });
            row.set_text(cx, text);
            view.children.push((id, row));
        }
        cx.widget_tree_mark_dirty(view.widget_uid());
    }
    pub(super) fn pick_label(&mut self, cx: &mut Cx, id: u64, additive: bool, plane_hit: Option<([f64; 2], f64)>) {
        // N-348: a label picked while a command gathers picks is that command's input.
        if self.refuse_view_input(cx, edit_gate::Input::Pick) { return; }
        if self.hold_input(deferred_input::After::Label(id, additive, plane_hit)) { return; }
        if self.pick_driving_dimension(cx, id) { return; }
        let Ok(k) = u32::try_from(id) else { return };
        let message = match self.s.pick_sketch_label(k, plane_hit, additive) {
            Ok(message) => message,
            Err(_) if self.replaying_drawing() => return,
            Err(reason) => { self.status(cx, reason); return; }
        };
        let e = self.s.editor.as_mut().unwrap();
        if e.drawing.tool != SketchTool::Pick {
            self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
            e.drawing.choose(SketchTool::Pick);
        }
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, &message);
        self.document_changed(cx);
    }
    fn queue_sketch_hint(&mut self, cx: &Cx, summary: &str) {
        let Some(query) = self.s.sketch_face_query.take() else { return };
        if !summary.ends_with(features::BODY_HINT) { return; }
        let message = summary.to_owned();
        let (send, ready) = std::sync::mpsc::channel();
        self.pending_sketch_hint = Some((self.s.doc.revision(), ready));
        self.ui.solid_viewport(cx, ids!(viewport)).prepare_replacement(move || {
            if send.send(query.on_face().then_some(message)).is_ok() { SignalToUI::set_ui_signal(); }
        });
    }

    pub(super) fn sketch_status(&mut self, cx: &mut Cx, message: &str, finished: Option<ItemId>) {
        self.status(cx, message);
        if let Some(id) = finished { self.finish_answer(cx, id, message); }
    }

    pub(super) fn finish_answer(&mut self, cx: &mut Cx, id: ItemId, summary: &str) {
        self.queue_sketch_hint(cx, summary);
        if let Some(s) = self.s.doc.sketch_state(id) {
            let state = dimensions::state_note(&self.s.doc, id);
            let can_extrude = self.s.doc.profile_of(id).is_some_and(|p| !p.outlines.is_empty() && p.overlap_reason().is_none());
            let note = if s.freedom > 0 && can_extrude {
                format!("An under-constrained sketch can still be extruded. {state}")
            } else {
                state
            };
            self.sketch_readout = Some((self.s.doc.revision(), id, note));
            self.status_fitted = None;
            self.ui.widget(cx, ids!(hint)).set_visible(cx, false);
            // Hiding the hint changes the fit key. Fit the readout
            // before the first draw, while the bar already has a width.
            self.refit_bar(cx);
        }
    }
    pub(super) fn sketch_command(&mut self, cx: &mut Cx, command: SketchCommand) {
        if let Some(answer) = self.sketch_command_result(cx, command) {
            self.answer_fields(cx, SIZE, answer);
        }
    }

    /// None means the command did not own Size (including a handoff to
    /// the dimension ask). Opening a size command can itself be the exit:
    /// the selection was insufficient and the command is asking for more.
    fn sketch_command_result(&mut self, cx: &mut Cx, command: SketchCommand) -> Option<Answer> {
        let uses_size = matches!(command, SketchCommand::Fillet | SketchCommand::Copy(_));
        if self.begin_sketch_picks(cx, command) {
            return (uses_size && self.s.editor.as_ref().is_some_and(|e| e.gathering_picks()))
                .then_some(Answer::Refused);
        }
        let ends_chain = match command {
            SketchCommand::Finish => true,
            SketchCommand::Sections(sections::Sections::Sweep | sections::Sections::Rib) =>
                self.s.editor.as_ref().is_some_and(|e| self.s.doc.parent_of(e.id).is_none()),
            _ => false,
        };
        if ends_chain && self.defer_chain(cx, move |app, cx| app.sketch_command(cx, command)) { return None; }
        let finishing = self
            .s
            .editor
            .as_ref()
            .filter(|_| matches!(command, SketchCommand::Finish))
            .map(|e| e.id);
        let revision = self.s.doc.revision();
        if let SketchCommand::Sections(tool) = command {
            if self.ask_for_section_sketches(cx, tool) { return None; }
        }
        if !matches!(command, SketchCommand::Part(part_sketch::Action::Replace)) {
            if let Some(editor) = &mut self.s.editor { editor.choosing_reference = false; }
        }
        let pending_copy = self.s.editor.as_mut().and_then(|e| e.pending_copy.take());
        if matches!(command, SketchCommand::Constrain(dimensions::Command::Dimension))
            && self.s.editor.as_ref().is_some_and(|e| e.picked.is_empty() && e.source_picks.is_empty()) {
            self.sketch_command(cx, SketchCommand::Tool(SketchTool::Dimension));
            return None;
        }
        let message = match command {
            SketchCommand::New(plane) => self.s.new_sketch(plane),
            SketchCommand::Constrain(cmd) => self.s.constrain_picked(cmd),
            SketchCommand::Part(action) => self.s.part_command(action),
            SketchCommand::Edit => { self.request_editor(cx, SketchTool::Pick); return None; }
            SketchCommand::Finish => self.s.finish_sketch(),
            SketchCommand::Copy(tool) => self.open_sketch_copy(cx, tool, pending_copy),
            SketchCommand::ApplyPattern(tool) => self.apply_pattern_fields(cx, tool, pending_copy == Some(tool)),
            SketchCommand::Fillet => self.s.sketch_fillet(&self.ui.text_input(cx, ids!(sketch_size)).text()),
            SketchCommand::Arc => {
                let Some(e) = &mut self.s.editor else { return None };
                if !e.drawing.arc_armed() {
                    self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
                }
                e.picked.clear();
                let Some(sk) = sketch(&self.s.doc, e.id) else { return None };
                e.drawing.arc_in_sketch(sk);
                e.drawing.status()
            }
            SketchCommand::Tool(tool) => {
                let Some(e) = &mut self.s.editor else { return None };
                let tool = if tool == SketchTool::Trim && e.drawing.tool == tool { SketchTool::Pick } else { tool };
                if e.drawing.tool != tool || e.drawing.arc_armed() {
                    self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
                }
                e.source_picks.clear();
                e.choosing_reference = false;
                e.drawing.choose(tool);
                // Q takes Pick. An open ask's label is already its pick.
                if tool != SketchTool::Pick || self.ask.is_none() { e.picked.clear(); }
                e.drawing.status()
            }
            SketchCommand::Sections(command) => self.s.start_sections(command),
            SketchCommand::Feature(feature) => self.s.make_feature(feature),
        };
        if matches!(command, SketchCommand::Constrain(_) | SketchCommand::Fillet | SketchCommand::Copy(_) | SketchCommand::ApplyPattern(_)) && self.s.doc.revision() == revision {
            if matches!(command, SketchCommand::Fillet | SketchCommand::Copy(_) | SketchCommand::ApplyPattern(_)) {
                self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
                self.refresh_sketches(cx);
                self.sync_sketch_tools(cx);
            }
            self.status(cx, &message);
            return uses_size.then_some(Answer::Refused);
        }
        let receipt = self.click_receipt(dimensions::ask::Click::Button);
        // Picking first places a dimension without changing tools. Its ask
        // owns the standing Size text. A reference leaves it untouched.
        let placing = matches!(command, SketchCommand::Constrain(dimensions::Command::Dimension));
        if !placing {
            self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
            if let Some(e) = &mut self.s.editor { e.drawing.set_field(""); }
        }
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.sketch_status(cx, &message, finishing);
        self.document_changed(cx);
        if placing { self.open_ask(cx, receipt); }
        (!placing).then_some(Answer::Took)
    }

    pub(super) fn refresh_edited_sketch(&mut self, cx: &mut Cx) {
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        if let Some(id) = self.s.editor.as_ref().map(|e|e.id) {
            let world=self.s.sketch_matrix(id);
            let prepared = self.prepared_dimension_display.take().filter(|d| d.id == id);
            let inputs = prepared.is_none().then(|| {
                let geometry = self.s.display_geometry(id).unwrap();
                let share_fill = self.s.editor.as_ref().unwrap().drag.is_none() && !solid_engine::sketch_trace::reference();
                let committed = share_fill.then(|| self.s.display_profile(id)).flatten();
                (geometry, committed)
            });
            let e=self.s.editor.as_mut().unwrap();
            let revision = self.s.doc.revision();
            let sk = sketch(&self.s.doc, e.id).unwrap();
            let (display, readout) = if let Some(prepared) = prepared {
                e.angle_corners = Some((revision, prepared.corners));
                self.sketch_fill = prepared.fill;
                (prepared.display, prepared.readout)
            } else {
                let (geometry, committed) = inputs.unwrap();
                if e.angle_corners.as_ref().is_none_or(|(old, _)| *old != revision) {
                    e.angle_corners = Some((revision, geometry.angle_guide_reversals()));
                }
                let corners = &e.angle_corners.as_ref().unwrap().1;
                let fill = (!solid_engine::sketch_trace::reference()).then_some(&mut self.sketch_fill);
                let draw = |g, solved, profile| dimensions::display::compose_with_corners(e.id, sk, g, solved, &e.picked, world, self.s.show_marks, corners, profile, fill);
                let display = match &e.drag {
                    Some(dimensions::Drag::Point(d)) => draw(&d.preview, &d.solved, None),
                    _ => draw(&geometry, self.s.doc.sketch_state(e.id).unwrap(), committed.as_ref()),
                };
                let readout = committed.map(|profile| combine::sketch_area_note(&profile, display.area));
                (display, readout)
            };
            if let Some(text) = readout {
                self.s.sketch_readout.replace(Some((revision, e.id, text)));
            }
            self.committed_sketches.retain(|piece| piece.id != e.id);
            self.committed_sketches.extend(display.pieces);
            if !e.source_picks.is_empty(){
                let (u,v,_)=solid_engine::plane_axes(sk.plane);
                let vertex=|p:solid_engine::P2| std::array::from_fn(|i|(p[0]*u[i]+p[1]*v[i]) as f32);
                let lines=e.source_picks.iter().flat_map(|e|e.trace.windows(2).map(|w|[vertex(w[0]),vertex(w[1])])).collect();
                self.committed_sketches.push(SceneSketch{id:e.id,matrix:world,look:SketchLook::Preview,lines:Arc::new(lines),
                    points:Default::default(),fill_indices:Default::default(),fill_positions:Default::default()});
            }
            let mut labels = display.labels;
            self.s.mask_unchecked_labels(id, &mut labels);
            viewport.set_sketch_labels(cx, labels, display.relation_rows);
        } else {
            self.sketch_fill = Default::default();
            self.refresh_measure_overlay(cx);
            return;
        }
        self.show_preview(cx);
    }
    pub(super) fn refresh_sketches(&mut self, cx: &mut Cx) {
        let s = &self.s;
        let presentation = &mut self.sketch_presentation;
        presentation.retain(&s.doc);
        let mut pieces = Vec::new();
        for item in s
            .doc
            .sketches()
            .filter(|item| !s.editor.as_ref().is_some_and(|e| e.id == item.id))
        {
            let Some(look) = s.sketch_look(item.id) else { continue };
            let sketch = sketch(&s.doc, item.id).unwrap();
            let matrix = s.sketch_matrix(item.id);
            if sketch_presentation::large(sketch) {
                pieces.extend(presentation.idle(s, item.id, sketch, matrix));
            } else if let Some(profile) = s.display_profile(item.id) {
                pieces.extend(scene_sketch(item.id, sketch.plane, matrix, &profile, look));
                pieces.extend(loose_geometry(item.id, sketch, matrix, || s.display_geometry(item.id).unwrap()));
            }
        }
        self.committed_sketches = pieces;
        self.refresh_edited_sketch(cx);
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let frame = self.s.editor.as_ref().and_then(|e| {
            Some((e.id, sketch_plane(
                self.s.sketch_matrix(e.id),
                sketch(&self.s.doc, e.id)?.plane,
            )))
        });
        if frame != self.sketch_frame {
            if let Some((id, plane)) = frame {
                if self.sketch_frame.is_some_and(|(old, _)| old == id) {
                    viewport.update_sketch_plane(cx, plane);
                } else {
                    viewport.enter_sketch(cx, plane);
                }
            } else {
                viewport.leave_sketch(cx)
            }
            self.sketch_frame = frame;
        }
        let picking = self.s.editor.as_ref().is_some_and(|e| e.drawing.tool == SketchTool::Pick);
        let dimension = self.s.editor.as_ref().is_some_and(|e| e.drawing.tool == SketchTool::Dimension);
        let gathering = self.s.editor.as_ref().is_some_and(|e| e.gathering_picks());
        viewport.set_free_placement(cx, self.s.editor.is_some());
        viewport.set_label_picking((picking || dimension) && !gathering || self.inspector.is_some());
        viewport.set_projected_sketch_picking(dimension || gathering && picking);
        viewport.set_point_dragging(cx, picking && !gathering);
        self.update_snap_points(cx);
    }
    fn show_preview(&self, cx: &mut Cx) {
        let mut sketches = self.committed_sketches.clone();
        if let Some(e) = &self.s.editor {
            if let Some(sk) = sketch(&self.s.doc, e.id).filter(|_| e.drawing.in_progress()) {
                sketches.extend(scene_sketch(
                    e.id,
                    sk.plane,
                    self.s.sketch_matrix(e.id),
                    &e.drawing.preview(),
                    SketchLook::Preview,
                ));
            }
            if let Some((on, sk)) = self.next_point_on().zip(sketch(&self.s.doc, e.id)) {
                sketches.extend(self.lit_curves(e.id, sk, on));
            }
        }
        self.ui.solid_viewport(cx, ids!(viewport)).set_sketches(cx, sketches);
    }
    /// The curves a point would be tied to, drawn as picked: a sketch axis across the sketch.
    fn lit_curves(&self, id: ItemId, sk: &solid_model::Sketch, on: &sketch_tools::on_curve::OnCurve) -> Option<SceneSketch> {
        use sketch_tools::on_curve::Tie;
        let g = self.s.display_geometry(id)?;
        let (u, v, _) = solid_engine::plane_axes(sk.plane);
        let vertex = |p: solid_engine::P2| std::array::from_fn(|i| (p[0] * u[i] + p[1] * v[i]) as f32);
        let span = g.points.iter().flat_map(|(_, p)| p.map(f64::abs)).fold(on.at[0].abs().max(on.at[1].abs()) + 10., f64::max) * 1.1;
        let mut lines = Vec::new();
        for &tie in &on.ties {
            match tie {
                Tie::Curve(curve) => lines.extend(g.curve_segments(curve).ok()?.into_iter().map(|edge| edge.map(vertex))),
                Tie::Axis(axis) => lines.extend(axis.line().map(|line| line.map(|p| vertex(p.map(|x| x * span))))),
                // An edge of the part: its projected line, as the part snap draws it.
                Tie::Edge(i, solid_model::EdgeAnchor::Curve) => {
                    if let Some(support) = self.s.part_sketches.get(&id) {
                        let (index, _) = support.part_edges();
                        if let Some(edge) = index.get(i).and_then(|&k| support.edges.get(k)) {
                            lines.extend(edge.trace.windows(2).map(|w| [vertex(w[0]), vertex(w[1])]));
                        }
                    }
                }
                // A point, the origin, an end of an edge: the place itself is lit below.
                Tie::Point(_) | Tie::Origin | Tie::Edge(..) => {}
            }
        }
        // The place the point will be saved at, lit as the status names it.
        Some(SceneSketch { id, matrix: self.s.sketch_matrix(id), look: SketchLook::Preview, lines: Arc::new(lines),
            points: Arc::new(vec![vertex(on.at)]), fill_positions: Arc::default(), fill_indices: Arc::default() })
    }
    pub(super) fn update_snap_points(&self, cx: &mut Cx) {
        if let Some(points) = self.view_snap_points() {
            self.ui.solid_viewport(cx, ids!(viewport)).set_snap_points(cx, points);
        }
    }
    /// The points the view snaps the pointer to, and lights its cross on: none where the size
    /// typed puts the next point, tied to nothing, and the pointer only shows a direction (N-147).
    pub(super) fn view_snap_points(&self) -> Option<Vec<solid_engine::P2>> {
        let e = self.s.editor.as_ref()?;
        if e.drawing.field_makes_next() { return Some(Vec::new()); }
        self.blank_snap_points()
    }
    /// The points the view snaps a click to when the field is blank (N-150): the list it is
    /// given then, and the one the cue asks it with for what such a click would land on.
    pub(super) fn blank_snap_points(&self) -> Option<Vec<solid_engine::P2>> {
        let e = self.s.editor.as_ref()?;
        let mut points=e.snap_points(&self.s.doc);
        if e.drag.is_none() {
            if let Some(pose)=self.s.display_pose(e.id) {
                let sk = sketch(&self.s.doc, e.id).unwrap();
                for (v, (_, p)) in points.iter_mut().zip(pose.points.iter().filter(|(id, _)| !sk.is_datum_point(*id))) {
                    *v = *p;
                }
            }
        }
        if let Some(s)=self.s.part_sketches.get(&e.id) {
            for p in s.edges.iter().filter_map(|e|e.curve).flat_map(|c|c.ends().into_iter().flatten().chain(c.center())) {
                if !points.contains(&p) {points.push(p);}
            }
        }
        Some(points)
    }
    pub(super) fn hover_sketch(&mut self, cx: &mut Cx, point: solid_engine::P2, view: Option<usize>) {
        let Some(e) = self.s.editor.as_mut().filter(|e| e.drawing.in_progress()) else {
            return;
        };
        e.drawing.hover(point);
        self.drawing_cue(cx, view);
    }
    /// Alt went down or up: a typed segment's cue follows it at once, as Return with Alt then
    /// makes it (N-144).
    pub(super) fn sketch_alt(&mut self, cx: &mut Cx, down: bool) {
        let Some(e) = self.s.editor.as_mut().filter(|e| e.drawing.in_progress()) else { return };
        e.drawing.set_free(down);
        self.show_drawing_cue(cx);
    }
    /// The status and the preview of the gesture in progress: the segment the next act makes,
    /// said and drawn (N-140, N-144, N-147): with a size in the field that act is its Return or
    /// a click, and the view's point snaps are left out; otherwise a click.
    pub(super) fn show_drawing_cue(&mut self, cx: &mut Cx) {
        self.drawing_cue(cx, None);
    }

    fn drawing_cue(&mut self, cx: &mut Cx, view: Option<usize>) {
        let held = self.input_is_held();
        let field = self.ui.text_input(cx, ids!(sketch_size)).text();
        let Some(e) = self.s.editor.as_mut().filter(|e| e.drawing.in_progress()) else {
            return;
        };
        let snapped = !e.drawing.field_makes_next();
        e.drawing.set_field(&field);
        if snapped == e.drawing.field_makes_next() { self.update_snap_points(cx); }
        self.place_the_cue(cx);
        let e = self.s.editor.as_ref().unwrap();
        let status = e.drawing.status();
        let status = self.on_curve_status(status);
        if !held { self.cue_status(cx, status, view); }
        self.show_preview(cx);
    }
    /// What the pointer is near and what a click there would land on, worked out anew for the
    /// cue (N-149, rule 3; N-150): whether it has left the last click's reach, where a click with
    /// the field blank puts its point and what it ties it to. The view answers by its own snap
    /// rule, asked with the points it is given when the field is blank; where it has no pointer
    /// (no window), its last report stands in.
    pub(super) fn place_the_cue(&mut self, cx: &mut Cx) {
        let Some(e) = self.s.editor.as_mut().filter(|e| e.drawing.in_progress()) else { return };
        e.drawing.blank_held = false;
        e.drawing.blank_decided = false;
        e.drawing.blank_joins = false;
        let e = &*e;
        let view = self.ui.solid_viewport(cx, ids!(viewport));
        let reported = e.reported;
        // Rule 1: the pointer leaves the last click's reach where the view no longer snaps it
        // there; without a view, where its report is no longer that place.
        if let Some(last) = e.drawing.near_last_click() {
            let near = match view.sketch_pointer_hit(&[last], false) {
                Some((_, snap, _)) => snap == solid_viewport::Snap::Point(0),
                None => reported.is_none_or(|(_, point, _, _)| point == last),
            };
            if !near { self.s.editor.as_mut().unwrap().drawing.left_last_click(); }
        }
        let alt = self.s.editor.as_ref().unwrap().drawing.pointer_free();
        let points = self.blank_snap_points().unwrap_or_default();
        let hit = match view.sketch_pointer_hit(&points, alt) {
            Some((point, snap, reach)) => Some((view.unsnapped_sketch_pointer().unwrap_or(point), point, snap, reach)),
            // No window: the report, and Alt as the keys last said (the view places free then).
            None => reported.map(|(raw, point, snap, reach)| if alt { (raw, raw, solid_viewport::Snap::Free, reach) } else { (raw, point, snap, reach) }),
        };
        let Some((raw, point, snap, reach)) = hit else { return };
        let (at, on, held) = self.land_click(raw, point, reach, snap);
        let e = self.s.editor.as_mut().unwrap();
        // With the field blank the pointer is where that click lands; a typed size keeps the
        // pointer the view reported, which shows only a direction. Where that report is the Line's
        // last corner itself (within its 8 pixels, the view snaps to it), the pointer's own place
        // shows the direction (N-157, ruling 5), once it is 2 of those pixels away: nearer, the
        // pointer still rests where it clicked, and the rounding of that click is no direction.
        if !e.drawing.field_makes_next() && e.drawing.next_click_places_point() { e.drawing.hover(at); }
        else if e.drawing.tool == SketchTool::Line && e.drawing.field_makes_next() && e.drawing.last_corner() == e.drawing.pointer()
            && e.drawing.last_corner().is_some_and(|c| (raw[0] - c[0]).hypot(raw[1] - c[1]) > reach / 4.) {
            e.drawing.hover(raw);
        }
        e.drawing.set_blank_at(Some(at));
        // The click takes this answer as it is (N-160): where, on what, squared or not.
        e.drawing.blank_on = on.clone();
        e.drawing.blank_decided = true;
        e.drawing.blank_held = held;
        // Something point-like where the last corner lies: a click there joins them (ruling 4).
        e.drawing.blank_joins = !e.drawing.pointer_free() && snap != solid_viewport::Snap::Free && on.as_ref().is_some_and(|on| joinable(on) && e.drawing.click_joins(on.at));
        e.on_curve = on.filter(|_| !e.drawing.cue_refuses());
        self.s.prepare_typed_join(None, alt);
    }

    /// Where a click with the field blank lands, what it is tied to there, and whether it is
    /// held off the two degrees' square: the one answer the cue says and draws and the click
    /// stores (N-160). `raw` is the pointer's own place, `point` the view's snap of it.
    ///
    /// - On nothing, the click is squared within two degrees of an axis through the last corner.
    /// - On something point-like (a point of the sketch, the origin, an end or the centre of the
    ///   part's edge), it lands there and is not squared.
    /// - On something long (an axis, a curve of the sketch, the part's edge), where the square
    ///   place lies on it too, both; otherwise the nearer to the pointer's own place answers:
    ///   the squared line (squared, tied to nothing) or the thing (on it, not squared).
    pub(super) fn land_click(&self, raw: solid_engine::P2, point: solid_engine::P2, reach: f64, snap: solid_viewport::Snap) -> (solid_engine::P2, Option<sketch_tools::on_curve::OnCurve>, bool) {
        let Some(e) = self.s.editor.as_ref() else { return (point, None, false) };
        let d = &e.drawing;
        // A corner of the chain is not in the document yet: a click there is the drawing's, save
        // on something point-like where the last corner lies, which the click joins (ruling 4).
        // The view may have snapped to the corner itself, the nearer of the two by rounding: the
        // document is asked for what lies there as on the grid.
        if d.is_corner(point) {
            let last = d.last_corner() == Some(point);
            let on = self.s.on_curve_at(raw, point, reach, solid_viewport::Snap::Grid)
                .filter(|on| last && joinable(on) && d.click_joins(on.at));
            return (on.as_ref().map_or(point, |on| on.at), on, false);
        }
        let on = self.s.on_curve_at(raw, point, reach, snap);
        // Where the two degrees put the click (the place itself where they do not).
        let free = snap == solid_viewport::Snap::Free || d.pointer_free();
        let squared = d.squared_click(point, free);
        let Some(on) = on else { return (squared, None, false) };
        // No square to weigh: the thing's place, as every tool but the Line's and the Path's
        // straight stage takes it (Alt held, the view finds nothing under the pointer).
        if !d.squares_clicks() { return (on.at, Some(on), false); }
        if point_like(&on) { return (on.at, Some(on), true); }
        // Does the square place lie on the thing too (the thing's own place among them)? Asked
        // of the document at that place.
        let there = self.s.on_curve_at(squared, squared, 1e-6, solid_viewport::Snap::Grid)
            .filter(|t| near(t.at, squared) && on.ties.iter().all(|tie| t.ties.contains(tie)));
        if let Some(there) = there { return (squared, Some(there), false); }
        // The nearer to the pointer's own place: the squared line through the last corner, or
        // the thing (N-160, 2). Not squared, there is no line to be nearer to.
        let to_square = match d.last_corner() {
            Some(from) if squared[1] == from[1] => (raw[1] - from[1]).abs(),
            Some(from) if squared[0] == from[0] => (raw[0] - from[0]).abs(),
            _ => f64::INFINITY,
        };
        let to_thing = (raw[0] - on.at[0]).hypot(raw[1] - on.at[1]);
        if to_square <= to_thing { (squared, None, false) } else { (on.at, Some(on), true) }
    }
    /// What the next act ties its point to, said by the status's tail and lit as the marker:
    /// the target at the computed end for a typed Line, otherwise the pointer’s target.
    pub(super) fn next_point_on(&self) -> Option<&sketch_tools::on_curve::OnCurve> {
        let e = self.s.editor.as_ref()?;
        if e.drawing.field_makes_next() { return e.drawing.join_target(); }
        e.on_curve.as_ref()
    }
    /// The tool's words, with the curve the next point will be tied to and the key that
    /// places it free (N-093). A typed size never ties to the pointer (N-147).
    pub(super) fn on_curve_status(&self, status: String) -> String {
        let Some(e) = &self.s.editor else { return status };
        if e.on_curve.is_some() && e.drawing.refuses_arc_end() { return status; }
        // A click on a point where the last corner lies puts the corner on it and ends the line.
        if let (true, Some(on)) = (e.drawing.blank_joins && e.drawing.in_progress() && !e.drawing.field_makes_next(), e.on_curve.as_ref()) {
            let words = sketch_tools::on_curve::words(&self.s.doc, e.id, on);
            let n = e.drawing.corner_count();
            return format!("{n} {}. A click here puts the last corner {words}, and ends the line", if n == 1 { "corner" } else { "corners" });
        }
        // Where a click with the field blank makes nothing, neither form of the tail is said
        // (N-149, rule 2): `place_the_cue` ties nothing there, and the close and the typed
        // start are not offered (`blank_click_closes`, `typed_passes_the_start`).
        // A point of the sketch joined by a Line's click ends the line (N-149, rule 3).
        let ends = e.drawing.tool == SketchTool::Line && e.drawing.in_progress() && !e.drawing.tangent_armed();
        let joins = |on: &sketch_tools::on_curve::OnCurve| ends && on.point().is_some();
        // With a size typed the end goes where the size puts it: where a click with the field
        // empty would have tied the point, or closed the chain, say that (N-148, D2).
        if e.drawing.typed_next_makes() {
            let status = status.trim_end_matches('.');
            if let Some(on) = e.drawing.join_target() {
                let words = sketch_tools::on_curve::words(&self.s.doc, e.id, on);
                let end = if joins(on) { " and ends the line" } else { "" };
                let target = words.strip_prefix("on ").unwrap_or(&words);
                if e.drawing.join_needs_worker() {
                    return format!("{status}. Will try to join {target}");
                }
                return format!("{status}. The typed end joins {target}{end}");
            }
            if e.drawing.typed_passes_the_start() {
                return format!("{status}. {TYPED_SIZE_USED} close the outline on its first corner");
            }
            if e.drawing.typed_closes() {
                return format!("{status}. The typed size closes the outline on its first corner");
            }
            if let Some(on) = e.on_curve.as_ref() {
                let words = sketch_tools::on_curve::words(&self.s.doc, e.id, on);
                let end = if joins(on) { ", and end the line" } else { "" };
                return format!("{status}. {TYPED_SIZE_USED} place the point {words}{end}");
            }
            return status.to_owned();
        }
        if e.drawing.in_progress() && e.drawing.blank_click_closes() {
            // Where the close moves the last corner to square the closing side (N-157, 1b), in
            // every tool that closes a chain on its first corner (N-169, 2). A move that reads
            // as nothing is made and not said (N-170).
            let moved = match (e.drawing.shown_next(), e.drawing.last_corner()) {
                (Some(sketch_tools::next::Next::Line(line)), Some(last))
                    if !sketch_tools::reads_as_nothing((last[0] - line.from[0]).hypot(last[1] - line.from[1])) => {
                    let n = crate::fields::show_number;
                    format!(" and moves the last corner {} mm to ({}, {})", n((last[0] - line.from[0]).hypot(last[1] - line.from[1])), n(line.from[0]), n(line.from[1]))
                }
                _ => String::new(),
            };
            let what = if e.drawing.tool == SketchTool::Path { "path" } else { "outline" };
            return format!("{}. A click here closes the {what}{moved}", status.trim_end_matches('.'));
        }
        let Some(on) = self.next_point_on() else { return status };
        let words = sketch_tools::on_curve::words(&self.s.doc, e.id, on);
        let end = if joins(on) { ", and the line ends there" } else { "" };
        format!("{}. The point goes {words}{end}{ON_CURVE_KEY}", status.trim_end_matches('.'))
    }
    /// The curve under the pointer has changed: light it, and name it before the first click
    /// of a tool too. `was` says a curve was named before, so the tool's words come back.
    pub(super) fn show_on_curve(&mut self, cx: &mut Cx, was: bool, view: Option<usize>) {
        let Some(e) = &self.s.editor else { return };
        // Off the curve, the tool's words come back only in place of the words said for it.
        let ours = was && self.status_text().ends_with(ON_CURVE_KEY);
        if !e.drawing.in_progress() && !self.input_is_held() && (e.on_curve.is_some() || ours) {
            let status = self.on_curve_status(e.drawing.status());
            self.cue_status(cx, status, view);
        }
        self.show_preview(cx);
    }
    pub(super) fn drawing_effect(&mut self, cx: &mut Cx, effect: Effect) {
        self.apply_drawing_effect(cx, effect);
    }

    /// A pick command starting in this act can keep the commit's omissions.
    /// A worker publishes its own receipt after the input hold.
    fn apply_drawing_effect(&mut self, cx: &mut Cx, effect: Effect) -> String {
        let mut omissions = String::new();
        // Every drawing's commit passes here too: the editor's gate (N-323).
        let input = match &effect {
            Effect::Delete => Some(edit_gate::Input::Delete),
            Effect::Preview | Effect::Say(_) | Effect::Pick(..) => None,
            _ => self.s.editor.as_ref().map(|e| edit_gate::Input::Click(e.drawing.tool)),
        };
        if input.is_some_and(|input| self.refuse_unchecked_edit(cx, input)) { return omissions; }
        self.s.begin_interaction(Interaction::Canvas);
        // Delete while Trim or Tangent is armed ends it, and says so: the next click selects,
        // it does not cut or pick for the relation, and what the command had picked is not
        // what is deleted (trim2, round four, ruling 5; finding 7).
        if effect == Effect::Delete {
            if let Some(name) = self.trim_or_tangent_armed() {
                if let Some(e) = &mut self.s.editor { e.drawing.choose(SketchTool::Pick); }
                self.cancel_sketch_picks(cx);
                let message = format!("{name} ended. {}", self.s.delete_sketch_picks());
                self.sketch_status(cx, &message, None);
                self.document_changed(cx);
                return omissions;
            }
        }
        let pose=self.s.editor.as_ref().and_then(|e|self.s.display_pose(e.id));
        let Some(e) = &mut self.s.editor else { return omissions };
        let message = match effect {
            effect @ (Effect::CheckJoin | Effect::Add(_) | Effect::Path { .. } | Effect::Slot(..) | Effect::Centreline(..) | Effect::Point(_)) => {
                if sketch(&self.s.doc, e.id).is_some_and(|sk| e.drawing.needs_worker(sk, &effect))
                    && !crate::dimension_edit::drawn_here() {
                    let id = e.id;
                    let mut drawing = Box::new(e.drawing.clone());
                    self.spawn_sketch_edit(cx, id, None, move |doc| {
                        #[cfg(test)]
                        sketch_tools::closework::on_worker();
                        let message = match pose {
                            Some(pose) => doc.edit_on_part(id, Some(&pose), |doc| Ok(drawing.commit(doc, id, effect))).unwrap_or_else(|e| e),
                            None => drawing.commit(doc, id, effect),
                        };
                        #[cfg(test)]
                        drawing.collect_probes();
                        (message, Some(drawing))
                    });
                    return omissions;
                }
                let receipt = if let Some(pose) = pose {
                    self.s.doc.edit_on_part(e.id, Some(&pose), |doc| Ok(e.drawing.commit_receipt(doc, e.id, effect)))
                        .unwrap_or_else(|words| sketch_tools::DrawingReceipt { words, ..Default::default() })
                } else { e.drawing.commit_receipt(&mut self.s.doc, e.id, effect) };
                omissions = receipt.omissions;
                receipt.words
            }
            Effect::Trim(at, reach) => {
                let answer = self.s.trim_at(at, reach);
                // A refusal that already says what to click is not told twice.
                if answer.trim_end_matches('.').ends_with("to trim") {
                    answer
                } else {
                    format!("{}. Click the next piece to trim.", answer.trim_end_matches('.'))
                }
            }
            Effect::Pick(p, reach) => self.s.pick_sketch_at(p, reach, false),
            Effect::Delete => self.s.delete_sketch_picks(),
            Effect::Preview => {
                let receipt = e.drawing.take_arc_receipt();
                let status = e.drawing.status();
                let joined = e.drawing.join_words();
                self.update_snap_points(cx);
                // The cue after the act, made whole as any other is (N-149, rule 3).
                self.place_the_cue(cx);
                let e = self.s.editor.as_ref().unwrap();
                let status = if e.drawing.in_progress() { self.on_curve_status(e.drawing.status()) } else { status };
                self.status(cx, receipt.or(joined).as_deref().unwrap_or(&status));
                self.refresh_title(cx);
                self.show_preview(cx);
                self.sync_sketch_tools(cx);
                return omissions;
            }
            Effect::Say(message) => {
                self.place_the_cue(cx);
                self.status(cx, &message);
                self.refresh_title(cx);
                self.show_preview(cx);
                self.sync_sketch_tools(cx);
                self.update_snap_points(cx);
                return omissions;
            }
        };
        self.sketch_status(cx, &message, None);
        self.document_changed(cx);
        omissions
    }
    /// "Trim" while Trim is armed, "Tangent" while the Tangent command gathers its picks.
    pub(super) fn trim_or_tangent_armed(&self) -> Option<&'static str> {
        let e = self.s.editor.as_ref()?;
        match e.pick_session.as_ref().map(|s| s.command()) {
            Some(picking::PickCommand::Relation(dimensions::Command::Tangent)) => Some("Tangent"),
            None if e.drawing.tool == SketchTool::Trim => Some("Trim"),
            _ => None,
        }
    }

    /// What Trim or Tangent, still armed, asks for next.
    pub(super) fn trim_or_tangent_prompt(&self) -> Option<&'static str> {
        match self.trim_or_tangent_armed()? {
            "Trim" => Some("Click a piece to trim."),
            _ => self.sketch_pick_prompt(),
        }
    }

    pub(super) fn sketch_key(&mut self, cx: &mut Cx, key: KeyCode, alt: bool) -> bool {
        // N-348: the key is asked as it enters, before any of its steps (the doors below stay).
        if let Some(input) = self.key_input(cx, key) {
            if self.refuse_unchecked_edit(cx, input) { return true; }
        }
        if self.hold_input(deferred_input::After::SketchKey(key, alt)) { return true; }
        if self.s.feature_pick.is_some() && self.feature_pick_key(cx, key) { return true; }
        if key == KeyCode::Escape && (self.cancel_sketch_picks(cx) || self.cancel_sketch_pattern(cx)) { return true; }
        if matches!(key, KeyCode::ReturnKey | KeyCode::NumpadEnter) {
            if self.apply_sketch_picks(cx) { return true; }
            if let Some(tool @ (sketch_copies::CopyTool::Row | sketch_copies::CopyTool::Ring)) =
                self.s.editor.as_ref().and_then(|e| e.pending_copy)
            {
                self.sketch_command(cx, SketchCommand::ApplyPattern(tool));
                return true;
            }
        }
        if key == KeyCode::Escape && self.cancel_dimension_tool(cx) { return true; }
        let Some(e) = &mut self.s.editor else { return false };
        if key == KeyCode::KeyA {
            return self.command(cx, Command::Sketch(SketchCommand::Arc));
        }
        if e.drag.is_some() || e.drawing.tool == SketchTool::Dimension {
            return false;
        }
        let field = self.ui.text_input(cx, ids!(sketch_size)).text();
        if matches!(key, KeyCode::ReturnKey | KeyCode::NumpadEnter) && e.drawing.reads_field() && e.pending_copy.is_none()
            && !field.trim().is_empty() {
            // Return answers for the field's text wherever the key focus is, as Escape does.
            self.size_returned(cx, &field, alt);
            return true;
        }
        let Some(e) = &mut self.s.editor else { return false };
        if key == KeyCode::Escape && e.drawing.reads_field()
            && !field.trim().is_empty() {
            // A text in the field is taken back first, wherever the key focus is; the chain
            // stays (N-148). The cue reads the empty field.
            self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
            self.show_drawing_cue(cx);
            return true;
        }
        // The gate is asked before the drawing has the key: Escape and Return end the chain in
        // hand, and a refusal must leave it as it was (N-343, 1).
        if edit_gate::KEYS.contains(&key) && self.refuse_unchecked_edit(cx, edit_gate::Input::Key(key)) { return true; }
        let e = self.s.editor.as_mut().unwrap();
        let effect = match key {
            KeyCode::Escape if !e.drawing.in_progress() && !e.drawing.arc_armed() && (!e.picked.is_empty() || !e.source_picks.is_empty() || e.choosing_reference) => {
                e.choosing_reference = false;
                e.source_picks.clear();
                e.picked.clear();
                self.refresh_panels(cx);
                self.refresh_edited_sketch(cx);
                Effect::Say("Picks cleared".into())
            }
            KeyCode::Escape => {
                let effect = e.drawing.escape();
                self.refresh_sketches(cx);
                effect
            },
            KeyCode::Backspace => e.drawing.backspace(),
            KeyCode::Delete => Effect::Delete,
            KeyCode::ReturnKey | KeyCode::NumpadEnter => e.drawing.close_with(alt),
            _ => return false,
        };
        self.drawing_effect(cx, effect);
        true
    }

    /// Return for the Size field's text, from the field or from wherever the key focus is
    /// (N-157, ruling 3): the size it reads is made, and text it cannot read makes nothing and
    /// says why.
    pub(super) fn size_returned(&mut self, cx: &mut Cx, text: &str, alt: bool) {
        if self.refuse_unchecked_edit(cx, edit_gate::Input::TypedSize) { return; }
        let Some(e) = &mut self.s.editor else { return };
        let free = alt || e.drawing.pointer_free();
        self.s.prepare_typed_join(Some(text), free);
        let e = self.s.editor.as_mut().unwrap();
        let effect = e.drawing.typed_with(text, alt);
        e.drawing.record_return(alt);
        let cleared = matches!(effect, Effect::Add(_) | Effect::Slot(..) | Effect::Path { .. } | Effect::Preview | Effect::CheckJoin);
        if cleared {
            self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
            e.drawing.set_field("");
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        }
        // Text it cannot read makes nothing and says why: the draft keeps its visit (law U (e)).
        self.answer_fields(cx, SIZE, if cleared { Answer::Took } else { Answer::Refused });
        self.drawing_effect(cx, effect);
    }

    /// Start numeric entry without taking the pointer off the intended heading.
    pub(super) fn start_line_entry(&mut self, cx: &mut Cx, text: &str) -> bool {
        if !text.starts_with(starts_line_size)
            || !cx.has_key_focus(self.ui.widget(cx, ids!(viewport)).area())
            || !self.s.editor.as_ref().is_some_and(|e| e.drawing.takes_line_size())
            || self.s.file.is_some() || self.s.confirm_discard.is_some() || self.s.open_elsewhere.is_some() {
            return false;
        }
        let input = self.ui.text_input(cx, ids!(sketch_size));
        input.set_text(cx, text);
        input.set_key_focus(cx);
        if let Some(mut field) = input.borrow_mut() { field.move_cursor_text_end(cx, false); }
        self.show_drawing_cue(cx);
        true
    }

    pub(super) fn size_action(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.feature_pick_actions(cx, actions) { return; }
        // N-348: Apply of a pick command and the bar's Return are asked as they enter.
        if self.ui.button(cx, ids!(sketch_pick_apply)).clicked(actions)
            && self.refuse_unchecked_edit(cx, edit_gate::Input::Picks) { return; }
        if self.ui.text_input(cx, ids!(sketch_size)).returned(actions).is_some() {
            if let Some(input) = self.size_return_input() {
                if self.refuse_unchecked_edit(cx, input) { return; }
            }
        }
        if self.ui.button(cx, ids!(sketch_pick_apply)).clicked(actions) && self.apply_sketch_picks(cx) { return; }
        if self.ui.button(cx, ids!(sketch_pick_cancel)).clicked(actions) && self.cancel_sketch_picks(cx) { return; }
        if self.sketch_pattern_actions(cx, actions) { return; }
        let input = self.ui.text_input(cx, ids!(sketch_size));
        if input.escaped(actions) && self.cancel_sketch_picks(cx) { return; }
        if input.returned(actions).is_some() && self.apply_sketch_picks(cx) { return; }
        let Some(e) = &mut self.s.editor else { return; };
        if let Some((text, modifiers)) = input.returned(actions) {
            if let Some(tool) = e.pending_copy {
                self.sketch_command(cx, SketchCommand::Copy(tool));
                return;
            }
            self.size_returned(cx, &text, modifiers.alt);
        } else if input.changed(actions).is_some() {
            // The cue follows the act the field now makes next (N-140).
            self.show_drawing_cue(cx);
        } else if input.escaped(actions) {
            e.pending_copy = None;
            input.set_text(cx, "");
            e.drawing.set_field("");
            self.sync_pattern_fields(cx);
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.show_drawing_cue(cx);
        }
    }
}

pub(super) fn body_params(state: &State, item: &solid_model::Item) -> Vec<(&'static str, String)> {
    let doc = &state.doc;
    let mut fields = params(item,None);
    if matches!(item.kind,solid_model::Kind::Mirror {..}) {
        if let Some(plane)=item.plane_link.and_then(|link| doc.item(link.plane)) { fields[0].1=plane.name.clone(); }
    }
    if let solid_model::Kind::Pattern { source, pattern: solid_model::PatternKind::CircularPick { .. }, .. } = item.kind {
        if let Some(name) = item.pick_names.first().and_then(Option::as_ref) {
            let mesh = |id| state.history.row(id).and_then(|row| row.mesh.as_deref())
                .or_else(|| state.bodies.get(&id).filter(|b| b.current).map(|b| b.mesh.as_ref()));
            let root = combine::root_of(doc, item.id).and_then(|root| mesh(root.id));
            let round = name.round_pattern_axis(item.id, root, mesh(source)).unwrap_or(false);
            fields[0].1 = format!("{} {}", if round { "the axis of" } else { "about" }, doc.pick_description(name));
        }
    }
    fields
}

/// A picked path's Corners field: each coordinate written as every length field writes it
/// ([`crate::fields::field_number`]; smalls1 item 10a: "60,0.000000000000000024000478382742..."
/// where the corner is at (60, 0)). The corners are taken to the field's digits, then written
/// and read back by the sketch tools' own `path_text` and `parse_path`.
fn corners_text(o: &Outline) -> String {
    let shown = |v: f64| crate::fields::field_number(v).parse::<f64>().unwrap_or(v);
    let pair = |[u, v]: solid_engine::P2| [shown(u), shown(v)];
    let Outline::Path { start, segments } = o else { return sketch_tools::path_text(o) };
    sketch_tools::path_text(&Outline::Path { start: pair(*start), segments: segments.iter().map(|s| match *s {
        solid_engine::Segment::Line { to } => solid_engine::Segment::Line { to: pair(to) },
        solid_engine::Segment::Arc { through, to } => solid_engine::Segment::Arc { through: pair(through), to: pair(to) },
    }).collect() })
}

pub(super) fn outline_fields(o: &Outline) -> Vec<(&'static str, String)> {
    match o {
        Outline::Rect { center, size } => vec![
            ("Centre u", crate::fields::field_number(center[0])),
            ("Centre v", crate::fields::field_number(center[1])),
            ("Width", crate::fields::field_number(size[0])),
            ("Height", crate::fields::field_number(size[1])),
        ],
        Outline::Circle { center, radius } => vec![
            ("Centre u", crate::fields::field_number(center[0])),
            ("Centre v", crate::fields::field_number(center[1])),
            ("Diameter", crate::fields::field_number(*radius * 2.)),
        ],
        Outline::Path { .. } => vec![("Corners", corners_text(o))],
    }
}

pub(super) fn params(item: &solid_model::Item, picked: Option<&Outline>) -> Vec<(&'static str, String)> {
    use solid_model::Kind;
    if let Some(o) = picked {
        return outline_fields(o);
    }
    match &item.kind {
        Kind::Shape(shape) => shape
            .params()
            .into_iter()
            .map(|(caption, v)| (caption, crate::fields::field_number(v)))
            .collect(),
        Kind::Fillet { radius, .. } => vec![("Radius", crate::fields::field_number(*radius))],
        Kind::Chamfer { size, .. } => vec![("Size", crate::fields::field_number(*size))],
        Kind::Rib {thickness,..} | Kind::Shell { thickness, .. } => vec![("Thickness", crate::fields::field_number(*thickness))],
        Kind::Hole { diameter, depth, to_next, .. } => vec![
            ("Diameter", crate::fields::field_number(*diameter)),
            ("Depth", if *to_next { super::finish::UP_TO_NEXT.into() } else { depth.map(crate::fields::field_number).unwrap_or_else(|| super::finish::THROUGH_ALL.into()) }),
        ],
        Kind::Pattern { .. } | Kind::Mirror { .. } => super::patterns::params(item),
        Kind::Plane(plane) => super::planes::params(plane),
        Kind::Extrude { height, draft, .. } => vec![("Depth", crate::fields::field_number(height.abs())), ("Draft", crate::fields::field_number(*draft))],
        Kind::Revolve { angle, .. } => vec![("Angle", crate::fields::field_number(*angle))],
        _ => Vec::new(),
    }
}

/// Whether what a click lands on holds a point of its own (a point of the sketch, the origin, an
/// end or the centre of the part's edge, a crossing of two curves): the click goes there.
fn point_like(on: &sketch_tools::on_curve::OnCurve) -> bool {
    joinable(on) || on.ties.len() >= 2
}

/// Whether a corner can be put on what a click lands on by identity or a coincidence: a point of
/// the sketch, the origin, an end or the centre of the part's edge (N-160, 3).
pub(super) fn joinable(on: &sketch_tools::on_curve::OnCurve) -> bool {
    use sketch_tools::on_curve::Tie;
    on.ties.iter().any(|t| matches!(t, Tie::Point(_) | Tie::Origin | Tie::Edge(_, solid_model::EdgeAnchor::First | solid_model::EdgeAnchor::Last | solid_model::EdgeAnchor::Center)))
}

fn near(p: solid_engine::P2, q: solid_engine::P2) -> bool {
    (p[0] - q[0]).abs() <= 1e-9 && (p[1] - q[1]).abs() <= 1e-9
}

fn typed_outlines(doc: &Document, id: ItemId, sk: &solid_model::Sketch) -> Vec<(solid_model::OutlineId, Outline)> {
    sk.outlines
        .iter()
        .filter_map(|(key, _)| Some((*key, doc.sketch_outline(id, *key)?)))
        .collect()
}

impl Editor {
    pub fn snap_points(&self, doc: &Document) -> Vec<solid_engine::P2> {
        let sk = sketch(doc, self.id).unwrap();
        // Keep the point IDs in the document's order, including the moving point.
        // The viewport excludes that one index while snapping a drag.
        let (positions, outlines) = match &self.drag {
            Some(dimensions::Drag::Point(d)) => {
                let outlines = sk
                    .outlines
                    .iter()
                    .filter_map(|(key, curves)| {
                        let pose = d.preview.outline(curves).ok()?;
                        Some((*key, pose))
                    })
                    .collect();
                (&d.preview.points, outlines)
            }
            _ => (&sk.points, typed_outlines(doc, self.id, sk)),
        };
        let mut points: Vec<_> = positions.iter().filter(|(id, _)| !sk.is_datum_point(*id)).map(|(_, p)| *p).collect();
        if !points.contains(&[0.; 2]) { points.push([0.; 2]); }
        for p in self
            .drawing
            .snaps(&outlines)
            .into_iter()
            .chain(self.face_snaps.iter().copied())
        {
            if !points.contains(&p) {
                points.push(p);
            }
        }
        points
    }
}
