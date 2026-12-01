//! View settings live outside the document and its history.
use super::*;
use solid_engine::Plane3;
use solid_viewport::{
    math::{axis, scale},
    view::selection_pivot,
    Display, Section,
};

#[derive(Clone, Copy)]
enum SectionField {
    Plane,
    Offset,
}

pub(super) struct SectionSettings {
    enabled: bool,
    plane: Plane3,
    offset: f64,
    flipped: bool,
    initialized: bool,
}

impl Default for SectionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            plane: Plane3::Xy,
            offset: 0.,
            flipped: false,
            initialized: false,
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
                selection_pivot(self.scene_bodies().iter()).unwrap_or_default()[2];
            self.section.initialized = true;
        }
        self.section.enabled = !self.section.enabled;
    }

    pub(super) fn view_section(&self) -> Option<Section> {
        (self.section.enabled && self.editor.is_none()).then(|| self.section.to_world())
    }
}

impl SectionSettings {
    fn field_text(&self, field: SectionField) -> String {
        match field {
            SectionField::Plane => patterns::plane_name(self.plane).into(),
            SectionField::Offset => show_number(self.offset),
        }
    }

    fn edit(&mut self, field: SectionField, text: &str) -> Result<String, &'static str> {
        Ok(match field {
            SectionField::Plane => {
                self.plane = patterns::read_plane(text.trim())
                    .ok_or("Section Plane must be Front, Top or Right")?;
                format!("Section Plane {}", self.field_text(field))
            }
            SectionField::Offset => {
                self.offset = read_number(text).ok_or("Section Offset must be a number")?;
                format!("Section Offset {} mm", self.field_text(field))
            }
        })
    }

    fn to_world(&self) -> Section {
        let normal = axis(match self.plane {
            Plane3::Xy => 2,
            Plane3::Xz => 1,
            Plane3::Yz => 0,
        });
        Section {
            point: scale(normal, self.offset),
            normal: if self.flipped {
                scale(normal, -1.)
            } else {
                normal
            },
        }
    }
}

const SECTION_FIELDS: [(&[LiveId], SectionField); 2] = [
    (ids!(section_plane), SectionField::Plane),
    (ids!(section_offset), SectionField::Offset),
];
const DISPLAY_BUTTONS: [(&[LiveId], Display, &str); 3] = [
    (
        ids!(display_shaded_edges),
        Display::ShadedEdges,
        "Shaded Edges",
    ),
    (ids!(display_shaded), Display::Shaded, "Shaded"),
    (ids!(display_wireframe), Display::Wireframe, "Wireframe"),
];

impl App {
    pub(super) fn sync_view_settings(&self, cx: &mut Cx) {
        self.sync_section(cx);
        self.sync_display(cx);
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

    fn sync_section(&self, cx: &mut Cx) {
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .set_section(cx, self.s.view_section());
        self.ui
            .view(cx, ids!(section_bar))
            .set_visible(cx, self.s.section.enabled);
        self.ui.button(cx, ids!(section_toggle)).set_open_with(
            cx,
            self.s.section.enabled,
            Animate::No,
        );
    }

    pub(super) fn toggle_section(&mut self, cx: &mut Cx) {
        self.s.toggle_section();
        let section = &self.s.section;
        if section.enabled {
            for (path, field) in SECTION_FIELDS {
                self.ui
                    .text_input(cx, path)
                    .set_text(cx, &section.field_text(field));
            }
            self.ui
                .check_box(cx, ids!(section_flip))
                .set_active(cx, section.flipped, Animate::No);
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

    pub(super) fn section_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if !self.s.section.enabled {
            return;
        }
        for (path, field) in SECTION_FIELDS {
            let input = self.ui.text_input(cx, path);
            if input.changed(actions).is_some() {
                self.s.confirm_discard = None;
            }
            let exit = if input.escaped(actions) {
                FieldExit::Escape
            } else if let Some((text, _)) = input.returned(actions) {
                FieldExit::Return(text)
            } else if input.key_focus_lost(actions) {
                FieldExit::Blur(input.text())
            } else {
                continue;
            };
            if exit.focuses_view() {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            if let FieldExit::Return(text) | FieldExit::Blur(text) = exit {
                if text != self.s.section.field_text(field) {
                    match self.s.section.edit(field, &text) {
                        Ok(message) => {
                            self.sync_section(cx);
                            self.view_status(cx, &message);
                        }
                        Err(reason) => self.status(cx, reason),
                    }
                }
            }
            input.set_text(cx, &self.s.section.field_text(field));
        }
        if let Some(flipped) = self.ui.check_box(cx, ids!(section_flip)).changed(actions) {
            self.s.confirm_discard = None;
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
        assert_eq!(state.section.offset, 37.5);
        let cut = state.view_section().unwrap();
        assert_eq!(cut.point, [0., 0., 37.5]);
        assert_eq!(cut.normal, [0., 0., 1.]);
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
            Err("Section Plane must be Front, Top or Right")
        );
        assert_eq!(section.plane, Plane3::Xy);
        assert_eq!(
            section.edit(SectionField::Offset, " -2,34567 "),
            Ok("Section Offset -2.346 mm".into())
        );
        for input in ["", "NaN", "inf", "1e999", "2 mm"] {
            assert_eq!(
                section.edit(SectionField::Offset, input),
                Err("Section Offset must be a number")
            );
            assert_eq!(section.offset, -2.34567);
        }
    }

    #[test]
    fn the_section_is_world_aligned_and_flip_leaves_its_point_in_place() {
        let mut section = SectionSettings {
            offset: -7.,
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
