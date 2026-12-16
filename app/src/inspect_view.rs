//! View settings live outside the document and its history.
use super::*;
use solid_engine::Plane3;
use solid_viewport::{
    math::{axis, dot, scale, V3},
    view::selection_pivot,
    Display, Part, Section,
};

#[derive(Clone, Copy)]
enum SectionField {
    Plane,
    Offset,
}

// Keep the full plane equation in both cases. A projected or dragged
// offset is an editable coordinate. A typed one repeats the input.
#[derive(Clone, Copy)]
enum Offset {
    Geometry(f64),
    Typed(f64),
}

impl Offset {
    fn value(self) -> f64 {
        match self { Self::Geometry(v) | Self::Typed(v) => v }
    }

    fn text(self) -> String {
        match self {
            Self::Geometry(v) => crate::fields::geometry_field(v),
            Self::Typed(v) => crate::fields::shown::section_offset(v),
        }
    }
}

pub(super) struct SectionSettings {
    enabled: bool,
    plane: Plane3,
    face_normal: Option<V3>,
    reference_name: Option<String>,
    offset: Offset,
    drag_start: Offset,
    flipped: bool,
    initialized: bool,
    pub(super) picking_face: bool,
}

impl Default for SectionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            plane: Plane3::Xy,
            face_normal: None,
            reference_name: None,
            offset: Offset::Geometry(0.),
            drag_start: Offset::Geometry(0.),
            flipped: false,
            initialized: false,
            picking_face: false,
        }
    }
}

impl State {
    pub(super) fn set_display(&mut self, mode: Display) {
        self.display = mode;
    }

    pub(super) fn toggle_section(&mut self) {
        if !self.section.initialized {
            self.section.offset =
                Offset::Geometry(selection_pivot(self.scene_bodies().iter()).unwrap_or_default()[2]);
            self.section.initialized = true;
        }
        self.section.enabled = !self.section.enabled;
        self.section.picking_face = false;
    }

    pub(super) fn end_section_face(&mut self) -> bool {
        std::mem::take(&mut self.section.picking_face)
    }

    pub(super) fn section_face_pending(&self) -> bool {
        self.section.picking_face && self.editor.is_none()
    }

    pub(super) fn view_section(&self) -> Option<Section> {
        (self.section.enabled && self.editor.is_none() && !self.section.picking_face)
            .then(|| self.section.to_world())
    }

    fn section_on_face(&mut self, body: ItemId, part: Part) -> Result<(), &'static str> {
        let Part::Face(index) = part else { return Err(PICK_SECTION_FACE) };
        let (item, mesh) = self.pickable_body(body)?;
        let matrix = self.scene_matrix(item);
        let face = mesh.face(index)
            .and_then(|face| measurement::PlaneAt::from_face(&matrix, face))
            .ok_or("Section needs a flat face")?;
        self.section.face_normal = Some(face.normal);
        self.section.reference_name = None;
        self.section.offset = Offset::Geometry(dot(face.normal, face.point));
        self.section.flipped = false;
        Ok(())
    }

    fn drag_section(&mut self, by: f64) -> bool {
        let offset = self.section.offset.value() + if self.section.flipped { -by } else { by };
        if self.view_section().is_none() || !offset.is_finite() || offset == self.section.offset.value() {
            return false;
        }
        self.section.offset = Offset::Geometry(offset);
        true
    }
}

impl SectionSettings {
    pub(super) fn begin_drag(&mut self) {
        self.drag_start = self.offset;
    }

    fn field_text(&self, field: SectionField) -> String {
        match field {
            SectionField::Plane => {
                self.reference_name.clone().unwrap_or_else(|| {
                    if self.face_normal.is_some() { "Face".into() } else { patterns::plane_name(self.plane).into() }
                })
            }
            SectionField::Offset => self.offset.text(),
        }
    }

    fn edit(&mut self, field: SectionField, text: &str) -> Result<String, String> {
        Ok(match field {
            SectionField::Plane => {
                self.plane = patterns::read_plane(text.trim())
                    .ok_or("Section Plane must be Front, Top or Right")?;
                self.face_normal = None;
                self.reference_name = None;
                format!("Section Plane {}", self.field_text(field))
            }
            SectionField::Offset => {
                self.offset = Offset::Typed(read_value(text, Quantity::Length)
                    .map_err(|error| error.explain(text, || "Section Offset must be a number".into()))?);
                // The receipt says the number as the field shows it (review AS, 6).
                format!("Section Offset {} mm", self.offset.text())
            }
        })
    }

    fn to_world(&self) -> Section {
        let normal = self.face_normal.unwrap_or_else(|| axis(match self.plane {
            Plane3::Xy => 2,
            Plane3::Xz => 1,
            Plane3::Yz => 0,
        }));
        Section {
            point: scale(normal, self.offset.value()),
            normal: if self.flipped {
                scale(normal, -1.)
            } else {
                normal
            },
        }
    }
}

const PICK_SECTION_FACE: &str = "Pick a flat face for Section";

const SECTION_FIELDS: [(&[LiveId], SectionField); 2] = [
    (ids!(section_plane), SectionField::Plane),
    (ids!(section_offset), SectionField::Offset),
];
pub(super) const DISPLAY_BUTTONS: [(&[LiveId], Display, &str); 3] = [
    (
        ids!(display_shaded_edges),
        Display::ShadedEdges,
        "Shaded Edges",
    ),
    (ids!(display_shaded), Display::Shaded, "Shaded"),
    (ids!(display_wireframe), Display::Wireframe, "Wireframe"),
];

impl App {
    pub(super) fn sync_view_settings(&mut self, cx: &mut Cx) {
        self.sync_section(cx);
        self.sync_display(cx);
        self.sync_perspective(cx);
        self.sync_sketch_tools(cx);
        for (path, tool) in [
            (ids!(tool_select), Tool::Select),
            (ids!(tool_move), Tool::Move),
            (ids!(tool_rotate), Tool::Rotate),
        ] {
            self.ui
                .button(cx, path)
                .set_open_with(cx, self.s.editor.is_none() && self.s.tool == tool, Animate::No);
        }
        self.ui
            .button(cx, ids!(tool_measure))
            .set_open_with(cx, self.s.measuring(), Animate::No);
    }

    pub(super) fn sync_perspective(&self, cx: &mut Cx) {
        let on = self.ui.solid_viewport(cx, ids!(viewport)).perspective();
        self.ui.button(cx, ids!(perspective)).set_open_with(cx, on, Animate::No);
    }

    fn sync_display(&self, cx: &mut Cx) {
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .set_display(cx, self.s.display);
        for (path, mode, _) in DISPLAY_BUTTONS {
            self.ui
                .button(cx, path)
                .set_open_with(cx, self.s.display == mode, Animate::No);
        }
    }

    pub(super) fn set_display(&mut self, cx: &mut Cx, mode: Display) {
        self.s.set_display(mode);
        self.sync_display(cx);
        let (_, _, name) = DISPLAY_BUTTONS
            .iter()
            .find(|(_, candidate, _)| *candidate == mode)
            .unwrap();
        self.view_status(cx, name);
    }

    pub(super) fn display_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        for (path, mode, _) in DISPLAY_BUTTONS {
            if self.ui.button(cx, path).clicked(actions) {
                self.command(cx, Command::Display(mode));
            }
        }
    }

    pub(super) fn sync_section(&self, cx: &mut Cx) {
        let picking = self.s.section_face_pending();
        let view = self.ui.solid_viewport(cx, ids!(viewport));
        view.set_section(cx, self.s.view_section());
        view.set_face_only_picking(cx, picking || self.s.mirror_waiting() || self.s.plane_waiting());
        self.ui.button(cx, ids!(section_on_face)).set_open_with(cx, picking, Animate::No);
        self.ui
            .view(cx, ids!(section_bar))
            .set_visible(cx, self.s.section.enabled);
        self.ui.button(cx, ids!(section_toggle)).set_open_with(
            cx,
            self.s.section.enabled,
            Animate::No,
        );
    }

    fn sync_section_fields(&mut self, cx: &mut Cx) {
        for (path, field) in SECTION_FIELDS {
            self.publish_panel_text(cx, path, Some(panel_text::Binding::Section), &self.s.section.field_text(field));
        }
        self.ui.check_box(cx, ids!(section_flip)).set_active(cx, self.s.section.flipped, Animate::No);
    }

    pub(super) fn toggle_section(&mut self, cx: &mut Cx) {
        self.s.toggle_section();
        if self.s.section.enabled {
            self.sync_section_fields(cx);
        } else {
            for (path, _) in SECTION_FIELDS { self.s.panel_text.forget(path[0]); }
        }
        self.sync_section(cx);
        self.view_status(
            cx,
            if self.s.section.enabled {
                "Section on"
            } else {
                "Section off"
            },
        );
    }

    // A view change leaves the feature picker in hand. Sketch on Face
    // has no panel, so repeat its cue after the view's own words.
    pub(super) fn view_answer(&mut self, cx: &mut Cx, message: &str) {
        if self.s.picking_sketch_support() && !self.s.section_face_pending() {
            self.status(cx, &self.s.feature_pick_message(message.into()));
        } else {
            self.status(cx, message);
        }
    }

    pub(super) fn cancel_section_face(&mut self, cx: &mut Cx) {
        self.s.end_section_face();
        self.sync_section(cx);
        self.view_answer(cx, "Section face pick cancelled");
    }

    pub(super) fn choose_section_reference(&mut self, cx: &mut Cx, id: ItemId) {
        let Some(frame) = self.s.plane_frame(id) else {
            self.status(cx, "Wait for the plane, or repair it with Use Pick");
            return;
        };
        let (_, _, normal) = frame.axes();
        self.s.section.face_normal = Some(normal);
        self.s.section.reference_name = Some(self.s.doc.item(id).unwrap().name.clone());
        self.s.section.offset = Offset::Geometry(dot(normal, frame.position));
        self.s.section.flipped = false;
        self.s.end_section_face();
        self.sync_section(cx);
        self.sync_section_fields(cx);
        self.view_answer(cx, &format!("Section on {}", self.s.doc.item(id).unwrap().name));
    }

    pub(super) fn choose_section_face(&mut self, cx: &mut Cx, hit: Option<(ItemId, Part)>) {
        let result = hit.ok_or(PICK_SECTION_FACE)
            .and_then(|(body, part)| self.s.section_on_face(body, part));
        if let Err(reason) = result {
            self.status(cx, reason);
            return;
        }
        self.s.end_section_face();
        self.sync_section(cx);
        self.sync_section_fields(cx);
        self.view_answer(cx, "Section on face");
    }

    pub(super) fn move_section(&mut self, cx: &mut Cx, by: f64) {
        if self.s.drag_section(by) {
            self.show_section_offset(cx);
        }
    }

    pub(super) fn restore_section_drag(&mut self, cx: &mut Cx) {
        self.s.section.offset = self.s.section.drag_start;
        self.show_section_offset(cx);
    }

    fn show_section_offset(&mut self, cx: &mut Cx) {
        let offset = self.s.section.field_text(SectionField::Offset);
        self.publish_panel_text(cx, ids!(section_offset), Some(panel_text::Binding::Section), &offset);
        self.sync_section(cx);
        self.view_status(cx, &format!("Section Offset {offset} mm"));
    }

    pub(crate) fn enter_save_section(&mut self, cx: &mut Cx) -> Option<String> {
        self.s.view_section()?;
        for (path, field) in SECTION_FIELDS {
            let text = self.ui.text_input(cx, path).text();
            let shown = self.s.section.field_text(field);
            if text == shown { continue; }
            self.end_panel_input(cx, path[0], &FieldExit::Blur(text.clone()));
            let answer = self.s.section.edit(field, &text)
                .unwrap_or_else(|_| crate::save_hand::kept(&shown));
            self.sync_section(cx);
            self.sync_section_fields(cx);
            return Some(answer);
        }
        None
    }

    fn apply_section_field(&mut self, cx: &mut Cx, field: SectionField, text: &str) {
        if text == self.s.section.field_text(field) { return; }
        match self.s.section.edit(field,text) {
            Ok(message) => { self.sync_section(cx); self.view_status(cx,&message); }
            Err(reason) => self.status(cx,&reason),
        }
    }

    pub(super) fn choose_section_plane(&mut self, cx: &mut Cx, text: &str) {
        self.s.panel_text.forget(live_id!(section_plane));
        self.apply_section_field(cx,SectionField::Plane,text);
        self.sync_section_fields(cx);
    }

    pub(super) fn section_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if !self.s.section.enabled {
            return;
        }
        for (path, field) in SECTION_FIELDS {
            let input = self.ui.text_input(cx, path);
            let exit = if input.escaped(actions) {
                FieldExit::Escape
            } else if let Some((text, _)) = input.returned(actions) {
                FieldExit::Return(text)
            } else if input.key_focus_lost(actions) {
                FieldExit::Blur(input.text())
            } else {
                continue;
            };
            self.end_panel_input(cx, path[0], &exit);
            if exit.focuses_view() {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            if let FieldExit::Return(text) | FieldExit::Blur(text) = exit {
                self.apply_section_field(cx, field, &text);
            }
            self.publish_panel_text(cx, path, Some(panel_text::Binding::Section), &self.s.section.field_text(field));
        }
        if self.ui.button(cx, ids!(section_on_face)).clicked(actions) && self.s.accepts_commands() {
            if self.s.editor.is_some() {
                self.status(cx, "Finish the sketch first");
            } else if self.s.section.picking_face {
                self.cancel_section_face(cx);
            } else if let Some(plane) = self.s.selected_plane() {
                self.choose_section_reference(cx, plane);
            } else {
                self.s.section.picking_face = true;
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
                self.sync_section(cx);
                self.status(cx, PICK_SECTION_FACE);
            }
        }
        if let Some(flipped) = self.ui.check_box(cx, ids!(section_flip)).changed(actions) {
            self.s.section.flipped = flipped;
            self.sync_section(cx);
            self.view_status(
                cx,
                if flipped {
                    "Section flipped"
                } else {
                    "Section flip cleared"
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Engine;
    use solid_viewport::math::V3;

    fn built_box(state: &mut State, at: V3, turn: V3) -> ItemId {
        let id = state.doc.add(ShapeKind::Box);
        state.doc.set_position(id, at);
        state.doc.set_rotation(id, turn);
        state.accept_body(
            id,
            MeshEngine::new().build(&state.doc.solid_of(id).unwrap()),
        );
        id
    }

    #[test]
    fn the_first_section_cuts_towards_front_through_the_shown_bodies() {
        let mut state = State::default();
        built_box(&mut state, [10., 10., 30.], [0., 90., 0.]);
        built_box(&mut state, [10., 10., 50.], [0.; 3]);
        let hidden = built_box(&mut state, [10., 10., 500.], [0.; 3]);
        state.doc.set_visible(hidden, false);
        assert!(state.view_section().is_none());
        state.toggle_section();
        assert_eq!(state.section.plane, Plane3::Xy);
        assert_eq!(state.section.offset.value(), 37.5);
        let cut = state.view_section().unwrap();
        assert_eq!(cut.point, [0., 0., 37.5]);
        assert_eq!(cut.normal, [0., 0., 1.]);
    }

    #[test]
    fn on_face_sets_an_oblique_section_without_changing_the_document_or_its_history() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let body = built_box(&mut app.s, [2., 10., 7.], [0., 35., 0.]);
        app.document_changed(&mut cx);
        let revision = app.s.doc.revision();
        let viewport = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
        app.command(&mut cx, Command::Section);
        let button = app.ui.button(&cx, ids!(section_on_face));
        assert_eq!(button.text(), "On Face");
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
        });
        app.handle_actions(&mut cx, &actions);
        assert!(app.s.view_section().is_none());
        let face = app.s.bodies[&body].mesh.face_info.iter()
            .position(|face| face.normal == Some([0., 0., 1.])).unwrap();
        let point = [0., 0., 15.];
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(viewport, ViewportAction::Pick { id: Some(body), additive: false });
            cx.widget_action(viewport, ViewportAction::PickPart {
                body, part: solid_viewport::Part::Face(face as u32), point,
                normal: [0., 0., 1.], additive: false,
            });
        });
        app.handle_actions(&mut cx, &actions);
        let matrix = solid_engine::placement_matrix([2., 10., 7.], [0., 35., 0.]);
        let expected_normal = matrix.map(|row| row[2]);
        let cut = app.s.view_section().unwrap();
        for (actual, expected) in cut.normal.into_iter().zip(expected_normal) {
            assert!((actual - expected).abs() < 1e-12);
        }
        let point = solid_viewport::math::apply(&matrix, point);
        assert!(solid_viewport::math::dot(cut.normal, solid_viewport::math::sub(point, cut.point)).abs() < 1e-10);
        assert_eq!(app.ui.text_input(&cx, ids!(section_plane)).text(), "Face");
        // 15 + 2 sin(35°) + 7 cos(35°), projected onto the face normal.
        let offset = app.ui.text_input(&cx, ids!(section_offset));
        assert_eq!(offset.text(), "21.881217");
        let typed = "21.88121718";
        offset.set_text(&mut cx, typed);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(offset.widget_uid(), TextInputAction::Returned(typed.into(), Default::default()));
        });
        app.handle_actions(&mut cx, &actions);
        assert_eq!(offset.text(), typed);
        assert_eq!(app.status_text(), "Section Offset 21.88121718 mm");
        app.s.section.begin_drag();
        app.move_section(&mut cx, 1.);
        assert_eq!(offset.text(), "22.881217");
        app.restore_section_drag(&mut cx);
        assert_eq!(offset.text(), typed);
        assert_eq!(app.s.doc.revision(), revision);
        assert!(app.s.inputs().rows().is_empty());
        assert!(app.s.doc.undo());
        assert_eq!(app.s.doc.item(body).unwrap().rotation, [0.; 3]);
    }

    #[test]
    fn on_face_waits_for_a_flat_face_after_a_miss_and_escape_restores_the_cut() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.toggle_section(&mut cx);
        let before = app.s.view_section();
        let button = app.ui.button(&cx, ids!(section_on_face)).widget_uid();
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button, ButtonAction::Clicked(Default::default()));
        });
        app.handle_actions(&mut cx, &actions);
        assert!(app.s.section_face_pending());
        app.choose_section_face(&mut cx, None);
        assert!(app.s.section_face_pending());
        assert!(app.s.view_section().is_none());
        app.cancel_section_face(&mut cx);
        assert_eq!(app.s.view_section(), before);
        assert!(!app.s.section_face_pending());
    }

    #[test]
    fn section_fields_accept_named_planes_and_finite_offsets_and_refuse_other_values() {
        let mut section = SectionSettings::default();
        for (text, plane, name) in [
            ("top", Plane3::Xz, "Top"),
            (" RIGHT ", Plane3::Yz, "Right"),
            ("fRoNt", Plane3::Xy, "Front"),
        ] {
            assert_eq!(
                section.edit(SectionField::Plane, text),
                Ok(format!("Section Plane {name}"))
            );
            assert_eq!(section.plane, plane);
        }
        assert_eq!(
            section.edit(SectionField::Plane, "Back"),
            Err("Section Plane must be Front, Top or Right".into())
        );
        assert_eq!(section.plane, Plane3::Xy);
        assert_eq!(
            section.edit(SectionField::Offset, " -2,34567 "),
            Ok("Section Offset -2.34567 mm".into())
        );
        for input in ["", "NaN", "inf"] {
            assert_eq!(
                section.edit(SectionField::Offset, input),
                Err("Section Offset must be a number".into())
            );
            assert_eq!(section.offset.value(), -2.34567);
        }
        assert_eq!(
            section.edit(SectionField::Offset, "1e999"),
            Err("'1e999': the result is not finite".into()),
        );
        assert_eq!(section.offset.value(), -2.34567);
        assert_eq!(section.edit(SectionField::Offset, "2 mm"), Ok("Section Offset 2 mm".into()));
        assert_eq!(section.edit(SectionField::Offset, "1in - 2mm"), Ok("Section Offset 23.4 mm".into()));
    }

    #[test]
    fn the_section_is_world_aligned_and_flip_leaves_its_point_in_place() {
        let mut section = SectionSettings {
            offset: Offset::Geometry(-7.),
            ..Default::default()
        };
        for (plane, point, normal) in [
            (Plane3::Xy, [0., 0., -7.], [0., 0., 1.]),
            (Plane3::Xz, [0., -7., 0.], [0., 1., 0.]),
            (Plane3::Yz, [-7., 0., 0.], [1., 0., 0.]),
        ] {
            section.plane = plane;
            section.flipped = false;
            assert_eq!(section.to_world().point, point);
            assert_eq!(section.to_world().normal, normal);
            section.flipped = true;
            assert_eq!(section.to_world().point, point);
            assert_eq!(section.to_world().normal, normal.map(|v| -v));
        }
    }

    #[test]
    fn section_survives_edits_and_toggles_and_is_suspended_while_a_sketch_is_open() {
        let mut state = State::default();
        let id = built_box(&mut state, [10., 10., 30.], [0.; 3]);
        state.toggle_section();
        state.section.edit(SectionField::Plane, "Right").unwrap();
        state.section.edit(SectionField::Offset, "7").unwrap();
        state.section.flipped = true;
        state.toggle_section();
        assert!(state.view_section().is_none());
        state.toggle_section();
        state.doc.set_position(id, [20., 5., 40.]);
        assert_eq!(state.view_section().unwrap().point, [7., 0., 0.]);
        state.new_sketch(Plane::Xy);
        assert!(state.view_section().is_none());
        state.finish_sketch();
        let cut = state.view_section().unwrap();
        assert_eq!(cut.point, [7., 0., 0.]);
        assert_eq!(cut.normal, [-1., 0., 0.]);
    }

    #[test]
    fn section_changes_leave_revision_and_both_history_stacks_alone() {
        let mut state = State::default();
        let id = state.doc.add(ShapeKind::Box);
        state.doc.set_position(id, [10., 10., 30.]);
        state.doc.set_position(id, [20., 10., 30.]);
        assert!(state.doc.undo());
        let revision = state.doc.revision();
        state.toggle_section();
        state.section.edit(SectionField::Offset, "15").unwrap();
        state.section.flipped = true;
        state.toggle_section();
        assert_eq!(state.doc.revision(), revision);
        assert!(state.doc.redo());
        assert_eq!(state.doc.item(id).unwrap().position, [20., 10., 30.]);
        assert!(state.doc.undo());
        assert_eq!(state.doc.item(id).unwrap().position, [10., 10., 30.]);
        assert!(state.doc.undo());
        assert!(state.doc.undo());
        assert!(state.doc.item(id).is_none());
        assert!(!state.doc.can_undo());
    }

    #[test]
    fn the_section_button_and_fields_edit_the_view_and_restore_refused_or_cancelled_text() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let strip = app.ui.widget(&cx, ids!(section_bar));
        let toggle = app.ui.button(&cx, ids!(section_toggle)).widget_uid();
        let plane = app.ui.text_input(&cx, ids!(section_plane));
        let offset = app.ui.text_input(&cx, ids!(section_offset));
        let flip = app.ui.check_box(&cx, ids!(section_flip)).widget_uid();
        assert!(!strip.visible());
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(toggle, ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(&mut cx, &actions);
        assert!(strip.visible());
        assert_eq!(plane.text(), "Front");
        assert_eq!(offset.text(), "0");
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(
                plane.widget_uid(),
                TextInputAction::Returned("TOP".into(), Default::default()),
            );
        });
        app.handle_actions(&mut cx, &actions);
        assert_eq!(plane.text(), "Top");
        offset.set_text(&mut cx, "NaN");
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(offset.widget_uid(), TextInputAction::KeyFocusLost)
        });
        app.handle_actions(&mut cx, &actions);
        assert_eq!(offset.text(), "0");
        assert_eq!(
            app.ui.widget(&cx, ids!(status)).text(),
            "Section Offset must be a number"
        );
        offset.set_text(&mut cx, "2");
        let actions = cx
            .capture_actions(|cx| cx.widget_action(offset.widget_uid(), TextInputAction::Escaped));
        app.handle_actions(&mut cx, &actions);
        assert_eq!(offset.text(), "0");
        let actions = cx.capture_actions(|cx| cx.widget_action(flip, CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.s.view_section().unwrap().normal, [0., -1., 0.]);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(toggle, ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(&mut cx, &actions);
        assert!(!strip.visible());
    }

    #[test]
    fn display_switches_during_sketching_without_changing_revision_or_history() {
        let mut state = State::default();
        assert_eq!(state.display, Display::ShadedEdges);
        state.new_sketch(Plane::Xy);
        state.doc.add(ShapeKind::Box);
        assert!(state.doc.undo());
        let revision = state.doc.revision();
        for mode in [Display::Wireframe, Display::Shaded, Display::ShadedEdges] {
            state.set_display(mode);
            assert_eq!(state.display, mode);
        }
        assert_eq!(state.doc.revision(), revision);
        assert!(state.doc.redo());
        assert!(state.doc.undo());
        assert!(state.doc.undo());
        assert!(!state.doc.can_undo());
    }

    #[test]
    fn the_display_buttons_latch_one_mode_and_keep_the_mode_selected_in_a_sketch() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.document_changed(&mut cx);
        let edges = app.ui.button(&cx, ids!(display_shaded_edges));
        let shaded = app.ui.button(&cx, ids!(display_shaded));
        let wire = app.ui.button(&cx, ids!(display_wireframe));
        let colour = |button: &ButtonRef, cx: &mut Cx| {
            let mut rgba = [0.; 4];
            button
                .borrow()
                .unwrap()
                .draw_bg
                .get_uniform(cx, id!(color), &mut rgba);
            rgba
        };
        assert!(edges.open());
        assert!(!shaded.open() && !wire.open());
        assert_ne!(colour(&edges, &mut cx), colour(&wire, &mut cx));
        assert!(app.ui.button(&cx, ids!(tool_select)).open());
        app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xy)));
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(wire.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(&mut cx, &actions);
        assert!(app.s.editor.is_some());
        assert_eq!(app.s.display, Display::Wireframe);
        assert!(wire.open());
        assert!(!edges.open() && !shaded.open());
        assert_eq!(colour(&edges, &mut cx), colour(&shaded, &mut cx));
        assert_ne!(colour(&edges, &mut cx), colour(&wire, &mut cx));
        assert_eq!(app.ui.widget(&cx, ids!(status)).text(), "Wireframe");
        app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
        assert!(wire.open());
    }
}

#[cfg(test)]
#[test]
fn choosing_another_command_ends_the_section_face_pick_before_the_next_canvas_click() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.toggle_section();
    for command in [Command::Tool(Tool::Measure), Command::View(StandardView::Top),
        Command::Discard(Discard::New), Command::Sketch(SketchCommand::Tool(SketchTool::Rectangle)), Command::Section] {
        app.s.section.picking_face = true;
        app.command(&mut cx, command);
        assert!(!app.s.section.picking_face, "{command:?}");
    }
}
