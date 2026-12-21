//! Finite property values share the context popup and the field's normal edit path.
use super::*;
use solid_model::Kind;

#[derive(Clone, Copy)]
pub(super) enum Choices {
    End(Option<CombineMode>),
    HoleDepth,
    HoleKind,
    Metric,
    Axis,
    CircularAxis,
    Plane,
    Revolve(ItemId),
    AxisMeasure,
    RoundMeasure,
}

impl Choices {
    pub(super) fn for_field(kind: &Kind, field: Field) -> Option<Self> {
        Some(match (kind, field) {
            (Kind::Combine { mode, .. }, Field::ExtrusionEnd) => Self::End(Some(*mode)),
            (Kind::Extrude { .. }, Field::ExtrusionEnd) => Self::End(None),
            (Kind::Hole { .. }, Field::Size(1)) => Self::HoleDepth,
            (Kind::Hole { .. }, Field::Size(4)) => Self::HoleKind,
            (Kind::Hole { .. }, Field::Size(5)) => Self::Metric,
            (Kind::Pattern { pattern: solid_model::PatternKind::Circular { .. } | solid_model::PatternKind::CircularPick { .. }, .. },
                Field::Size(0)) => Self::CircularAxis,
            (Kind::Pattern { .. }, Field::Size(0)) => Self::Axis,
            (Kind::Pattern { pattern: solid_model::PatternKind::LinearGrid { .. }, .. }, Field::Size(3)) => Self::Axis,
            (Kind::Mirror { .. }, Field::Size(0)) => Self::Plane,
            // A plane on picked faces is re-picked, not chosen from the standard three.
            (
                Kind::Plane(solid_model::ReferencePlane {
                    support: solid_model::PlaneSupport::Base(_),
                    ..
                }),
                Field::Size(0),
            ) => Self::Plane,
            (Kind::Revolve { sketch, .. }, Field::Size(1)) => Self::Revolve(*sketch),
            (Kind::Sketch(_), Field::AxisMeasure(_)) => Self::AxisMeasure,
            (Kind::Sketch(_), Field::RoundMeasure(_)) => Self::RoundMeasure,
            _ => return None,
        })
    }

    /// The name of the button that opens this list, as a screen reader and the scripts see it:
    /// named for its field, never for the slot the field happens to sit in.
    pub(super) fn button_name(self, kind: &Kind, field: Field) -> &'static str {
        match (self, field) {
            (Self::End(_), _) => "Choose end",
            (Self::HoleDepth, _) => "Choose depth",
            (Self::HoleKind, _) => "Choose hole kind",
            (Self::Metric, _) => "Choose screw size",
            (Self::Axis, Field::Size(3)) => "Choose second axis",
            (Self::Axis | Self::CircularAxis, _) => "Choose axis",
            (Self::Plane, _) if matches!(kind, Kind::Mirror { .. }) => "Choose mirror plane",
            (Self::Plane, _) => "Choose base plane",
            (Self::Revolve(_), _) => "Choose revolve axis",
            (Self::AxisMeasure, _) => "Choose radius or diameter",
            (Self::RoundMeasure, _) => "Choose what to measure to",
        }
    }

    pub(super) fn labels(self, doc: &Document, shown: &str) -> Vec<String> {
        use solid_model::{ExtrusionEnd, HoleKind, Metric};
        let mut labels: Vec<&str> = match self {
            Self::End(mode) => {
                let mut ends = vec![ExtrusionEnd::Blind.label(), extrusion_ends::MID_PLANE];
                if let Some(mode) = mode {
                    if mode == CombineMode::Cut { ends.push(ExtrusionEnd::ThroughAll.label()); }
                    ends.extend([ExtrusionEnd::UpToFace.label(), ExtrusionEnd::UpToNext.label()]);
                }
                ends
            }
            Self::HoleDepth => vec!["Blind", super::finish::THROUGH_ALL, super::finish::UP_TO_NEXT],
            Self::HoleKind => HoleKind::ALL.iter().map(|kind| kind.label()).collect(),
            Self::Metric => Metric::names().collect(),
            Self::CircularAxis => vec!["X", "Y", "Z", "Use Pick"],
            Self::Axis => vec!["X", "Y", "Z"],
            Self::Plane => vec!["Front", "Top", "Right"],
            Self::AxisMeasure => vec!["Radius", "Diameter"],
            Self::RoundMeasure => solid_engine::RoundMeasure::ALL.iter().map(|mode| mode.label()).collect(),
            Self::Revolve(sketch) => {
                return features::axis_choices(doc, sketch).into_iter().map(|(name, _)| name).collect();
            }
        };
        // A picked reference can be kept or replaced by one of the fixed directions.
        if matches!(self, Self::Axis | Self::CircularAxis | Self::Plane) && !labels.contains(&shown) {
            labels.insert(0, shown);
        }
        labels.into_iter().map(str::to_owned).collect()
    }
}

pub(super) fn mirror_plane_entries(doc: &Document) -> Vec<(String, Option<ItemId>, solid_model::Plane3)> {
    use solid_model::Plane3;
    let mut entries: Vec<_> = doc
        .items()
        .iter()
        .filter(|item| item.reference_plane().is_some())
        .map(|item| (item.name.clone(), Some(item.id), Plane3::Xy))
        .collect();
    entries.extend([("Front", Plane3::Xy), ("Top", Plane3::Xz), ("Right", Plane3::Yz)].map(|(n, p)| (n.to_owned(), None, p)));
    entries
}

pub(super) fn controls() -> [(LiveId, LiveId); 6] {
    [
        (live_id!(param0), live_id!(choice0)),
        (live_id!(param1), live_id!(choice1)),
        (live_id!(param2), live_id!(choice2)),
        (live_id!(param3), live_id!(choice3)),
        (live_id!(param4), live_id!(choice4)),
        (live_id!(param5), live_id!(choice5)),
    ]
}

/// The kind whose fields a row shows: a Cut or Union made by Revolve Cut, or by a Revolve
/// that joined its part, shows its Revolve's Angle and Axis (decision N-093).
pub(super) fn field_kind(doc: &Document, id: ItemId) -> Option<&Kind> {
    let id = doc.revolve_feature_inputs(id).map_or(id, |(_, tool)| tool);
    Some(&doc.item(id)?.kind)
}

impl App {
    fn field_choice(&self, key: LiveId) -> Option<(ItemId, Choices, Field, &str)> {
        let id = self.s.props_item?;
        let (_, field, text) = self.s.shown_fields.iter().find(|(k, _, _)| *k == key)?;
        Some((
            id,
            Choices::for_field(field_kind(&self.s.doc, id)?, *field)?,
            *field,
            text,
        ))
    }

    pub(super) fn open_field_choice(&mut self, cx: &mut Cx, key: LiveId) {
        if self.commit_fields(cx, None) == crate::commands::FieldCommit::Refused { return; }
        if self.hold_input(deferred_input::After::FieldChoice(key)) { return; }
        let Some((id, choices, _, shown)) = self.field_choice(key) else {
            if self.replaying_input() { self.unapplied(cx, "The field is no longer available"); }
            return;
        };
        let labels = choices.labels(&self.s.doc, shown);
        let rect = self.ui.widget(cx, &[key]).area().rect(cx);
        self.open_choices(
            cx,
            rect.pos + dvec2(0., rect.size.y),
            tree_menu::Target::Choice(id, key),
            labels,
            shown.to_owned(),
        );
    }

    pub(super) fn choose_field_value(
        &mut self,
        cx: &mut Cx,
        owner: ItemId,
        key: LiveId,
        value: String,
    ) {
        let Some((id, choices, field, shown)) = self.field_choice(key).filter(|c| c.0 == owner) else {
            if self.replaying_drawing() { self.unapplied(cx, "The field is no longer available"); }
            return;
        };
        if value == shown && !(field == Field::ExtrusionEnd && value == "Up to Face") {
            return;
        }
        if matches!(choices, Choices::CircularAxis) && value == "Use Pick" {
            self.command(cx, Command::UsePick);
            return;
        }
        let exit = FieldExit::Return(value);
        if self.start_field_edit(cx, key, id, field, &exit, dimensions::ask::WorkerExit::Independent) { return; }
        if let Some(message) = exit.finish_displayed(&mut self.s, id, field) {
            self.field_answer(cx, &message);
            self.document_changed(cx);
        }
    }

    pub(super) fn open_section_planes(&mut self, cx: &mut Cx) {
        if self.hold_input(deferred_input::After::SectionPlanes) { return; }
        let shown = self.ui.text_input(cx, ids!(section_plane)).text();
        let labels = Choices::Plane.labels(&self.s.doc, &shown);
        let rect = self.ui.widget(cx, ids!(section_plane)).area().rect(cx);
        self.open_choices(
            cx,
            rect.pos + dvec2(0., rect.size.y),
            tree_menu::Target::SectionPlane,
            labels,
            shown,
        );
    }

    /// Sketch Row's Direction is chosen here and applied with the other fields by Apply Row.
    pub(super) fn open_copy_directions(&mut self, cx: &mut Cx) {
        if self.hold_input(deferred_input::After::CopyDirections) { return; }
        let shown = self.ui.text_input(cx, ids!(copy_direction)).text();
        let rect = self.ui.widget(cx, ids!(copy_direction)).area().rect(cx);
        let labels = ["X", "Y", "Line"].map(str::to_owned).to_vec();
        let shown = labels.iter().find(|l| l.eq_ignore_ascii_case(shown.trim())).cloned().unwrap_or(shown);
        self.open_choices(cx, rect.pos + dvec2(0., rect.size.y), tree_menu::Target::CopyDirection, labels, shown);
    }

    pub(super) fn choose_copy_direction(&mut self, cx: &mut Cx, text: &str) {
        self.ui.text_input(cx, ids!(copy_direction)).set_text(cx, text);
        self.status(cx, &format!("Direction {text}. Press Apply Row"));
    }

    /// While Mirror waits for its plane: the document's reference planes, then the standard three.
    /// A face is picked in the view, or with Select Other.
    fn open_mirror_planes(&mut self, cx: &mut Cx) {
        let rect = self.ui.widget(cx, ids!(choose_mirror_plane)).area().rect(cx);
        let entries = mirror_plane_entries(&self.s.doc);
        self.open_mirror_choices(cx, rect.pos + dvec2(0., rect.size.y), entries);
    }

    pub(super) fn choice_clicked(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if self.s.mirror_waiting() && self.ui.button(cx, ids!(choose_mirror_plane)).clicked(actions) {
            self.open_mirror_planes(cx);
            return true;
        }
        if self.ui.button(cx, ids!(choose_copy_direction)).clicked(actions) {
            self.open_copy_directions(cx);
            return true;
        }
        if self
            .ui
            .button(cx, ids!(choose_section_plane))
            .clicked(actions)
        {
            self.open_section_planes(cx);
            return true;
        }
        for (field, button) in controls() {
            if self.ui.button(cx, &[button]).clicked(actions) {
                self.open_field_choice(cx, field);
                return true;
            }
        }
        false
    }

    pub(super) fn click_choice_field(&mut self, cx: &mut Cx, event: &Event) -> bool {
        let Event::MouseDown(m) = event else {
            return false;
        };
        if !m.button.is_primary() || self.s.file.is_some() {
            return false;
        }
        if self.s.menu_target_selected(tree_menu::Target::CopyDirection)
            && self.ui.widget(cx, ids!(copy_direction)).area().rect(cx).contains(m.abs)
        {
            self.open_copy_directions(cx);
            self.choice_field_takes_keys(cx, live_id!(copy_direction));
            return true;
        }
        if !self.s.accepts_commands() {
            return false;
        }
        if self.s.view_section().is_some()
            && self
                .ui
                .widget(cx, ids!(section_plane))
                .area()
                .rect(cx)
                .contains(m.abs)
        {
            self.open_section_planes(cx);
            self.choice_field_takes_keys(cx, live_id!(section_plane));
            return true;
        }
        for (key, _) in controls() {
            if self.field_choice(key).is_some()
                && self.ui.widget(cx, &[key]).area().rect(cx).contains(m.abs)
            {
                if !self.hold_input(deferred_input::After::Interaction(Interaction::Command))
                    && self.s.begin_interaction(Interaction::Command) {
                    self.sync_section(cx);
                }
                self.open_field_choice(cx, key);
                self.choice_field_takes_keys(cx, key);
                return true;
            }
        }
        false
    }

    /// N-633: a click in a choice field opens its list and gives the field the keys, as a click
    /// in any field does: what is typed goes in the field, not to the document, while the list is
    /// open and after.
    fn choice_field_takes_keys(&mut self, cx: &mut Cx, key: LiveId) {
        if self.tree_menu_open(cx) {
            self.give_field_keys_from_user(cx, key, crate::field_keys::Caret::Keep);
        }
    }

    /// N-633: the key focus is on a button that opens a list (a choice field's, where Tab stops
    /// beside the field, or the Mirror's Plane; a press on it opens the list): a key goes to the
    /// panel alone, so it does what a button does and nothing to the document.
    pub(super) fn keys_held_by_choice_button(&self, cx: &Cx) -> bool {
        // A button never drawn has no area, and the focus on nothing is not on it.
        let focus = cx.key_focus();
        !focus.is_empty() && CHOICE_BUTTONS.iter().chain(&LIST_BUTTONS).any(|b| self.ui.widget(cx, &[*b]).area() == focus)
    }
}

/// The buttons beside the choice fields (`ChoiceButton` in `layout.rs`; `tests::focus_held`
/// holds that the lists agree).
pub(crate) const CHOICE_BUTTONS: [LiveId; 8] = [
    live_id!(choose_section_plane), live_id!(choose_copy_direction),
    live_id!(choice0), live_id!(choice1), live_id!(choice2), live_id!(choice3), live_id!(choice4), live_id!(choice5),
];

/// The buttons that open a list with no field beside them (N-643: to a person the same as a
/// choice field's): the ▾ buttons of `layout.rs` that are not `ChoiceButton`s (N-656, law C:
/// `tests::focus_held` finds them there and fails for one missing here or held by no row).
pub(crate) const LIST_BUTTONS: [LiveId; 2] = [live_id!(choose_mirror_plane), live_id!(choose_circular_axis)];

#[cfg(test)]
mod tests {
    use super::*;
    use solid_model::{Axis, FacePick, Plane3};
    use solid_model::{PatternKind, ShapeKind};

    fn values(doc: &Document, id: ItemId, field: Field, shown: &str) -> Vec<String> {
        Choices::for_field(&doc.item(id).unwrap().kind, field)
            .map_or_else(Vec::new, |c| c.labels(doc, shown))
    }

    #[test]
    fn the_panel_offers_the_words_each_feature_accepts_and_leaves_numeric_fields_alone() {
        let mut doc = Document::default();
        let plate = doc.add(ShapeKind::Box);
        let hole = doc
            .hole(
                plate,
                2.,
                None,
                FacePick {
                    point: [0., 10., 0.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap();
        assert_eq!(
            values(&doc, hole, Field::Size(4), "Simple"),
            ["Simple", "Counterbore", "Countersink", "Tapped"]
        );
        let sizes = values(&doc, hole, Field::Size(5), "custom");
        assert_eq!(sizes[..9], ["M2", "M2.5", "M3", "M4", "M5", "M6", "M8", "M10", "M12"]);
        for rare in ["M2.2", "M4.5", "M5.5", "M9", "M11"] {
            assert!(!sizes.contains(&rare.to_string()), "{rare} offered");
        }
        // A size the list no longer offers can still be typed.
        assert_eq!(crate::finish::edit_size(&mut doc, hole, 5, "m4.5", None), "M4.5 simple");
        // A Hole's Depth is a list since v0.32 (N-077): Blind, a length; Through All.
        assert_eq!(values(&doc, hole, Field::Size(1), "Through All"), ["Blind", "Through All", "Up to Next"]);
        for i in [0, 2, 3, 6, 7] {
            assert!(values(&doc, hole, Field::Size(i), "2").is_empty());
        }
        let row = doc
            .pattern(
                hole,
                PatternKind::Linear {
                    axis: Axis::X,
                    spacing: 3.,
                    count: 2,
                },
            )
            .unwrap();
        assert_eq!(values(&doc, row, Field::Size(0), "X"), ["X", "Y", "Z"]);
        assert!(values(&doc, row, Field::Size(1), "3").is_empty());
        let mirror = doc.mirror(row, Plane3::Xy, 0., true).unwrap();
        assert_eq!(
            values(&doc, mirror, Field::Size(0), "Front"),
            ["Front", "Top", "Right"]
        );
        for mode in [CombineMode::Cut, CombineMode::Union] {
            let stock = doc.add(ShapeKind::Box);
            let tool = doc.add(ShapeKind::Cylinder);
            let feature = doc.combine(mode, &[stock, tool]).unwrap();
            let choices = values(&doc, feature, Field::ExtrusionEnd, "Blind");
            assert!(choices.iter().any(|s| s == "Up to Face"));
            assert_eq!(
                choices.iter().any(|s| s == "Through All"),
                mode == CombineMode::Cut
            );
        }
    }
    #[test]
    fn every_list_button_is_named_for_its_field_not_for_its_slot() {
        // The README's reader: the button that opens a Hole's Depth list was named "Choose axis".
        let mut doc = Document::default();
        let plate = doc.add(ShapeKind::Box);
        let hole = doc.hole(plate, 2., None, FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 3., count: 2 }).unwrap();
        let mirror = doc.mirror(row, Plane3::Xy, 0., true).unwrap();
        let stock = doc.add(ShapeKind::Box);
        let tool = doc.add(ShapeKind::Cylinder);
        let cut = doc.combine(CombineMode::Cut, &[stock, tool]).unwrap();
        let name = |id: ItemId, field: Field| {
            let kind = &doc.item(id).unwrap().kind;
            Choices::for_field(kind, field).map(|c| c.button_name(kind, field))
        };
        assert_eq!(name(hole, Field::Size(1)), Some("Choose depth"));
        assert_eq!(name(hole, Field::Size(4)), Some("Choose hole kind"));
        assert_eq!(name(hole, Field::Size(5)), Some("Choose screw size"));
        assert_eq!(name(row, Field::Size(0)), Some("Choose axis"));
        assert_eq!(name(mirror, Field::Size(0)), Some("Choose mirror plane"));
        assert_eq!(name(cut, Field::ExtrusionEnd), Some("Choose end"));
        // Every slot's names differ by field, so no two fields of one feature share a name.
        let names: Vec<_> = (0..8).filter_map(|i| name(hole, Field::Size(i))).collect();
        assert_eq!(names.len(), 3);
        assert!(names.iter().all(|n| !n.contains("axis") && !n.contains("value")), "{names:?}");
    }

    #[test]
    fn a_construction_plane_offers_standard_supports_only_when_its_from_field_is_editable() {
        use solid_engine::{FaceGrid, Plane};
        use solid_model::{PlaneFace, PlaneSupport, ReferencePlane};
        let face = PlaneFace {
            target: 1, plane: Plane::Xy,
            grid: FaceGrid { origin: [0.; 3], u: [1., 0., 0.], normal: [0., 0., 1.] },
        };
        let kind = |support| Kind::Plane(ReferencePlane { support, offset: 0. });
        let base = kind(PlaneSupport::Base(Plane::Xy));
        let options = Choices::for_field(&base, Field::Size(0)).map(|c| c.labels(&Document::new(), "Front"));
        assert_eq!(options.unwrap_or_default(), ["Front", "Top", "Right"]);
        assert!(Choices::for_field(&base, Field::Size(1)).is_none());
        for support in [PlaneSupport::Face(face), PlaneSupport::Midway([face; 2])] {
            assert!(Choices::for_field(&kind(support), Field::Size(0)).is_none());
        }
    }
    #[test]
    fn a_picked_direction_stays_available_and_a_revolve_lists_its_own_loose_lines() {
        use solid_model::{LooseCurve, SketchPoint::At};
        let mut doc = Document::new();
        for (kind, current) in [
            (Choices::Axis, "Edge"),
            (Choices::Axis, "Picked axis"),
            (Choices::Plane, "Picked face"),
        ] {
            let labels = kind.labels(&doc, current);
            assert_eq!(labels[0], current);
            assert_eq!(labels.len(), 4);
        }
        let sketch = doc.add_sketch(solid_engine::Plane::Xy);
        doc.sketch_add(
            sketch,
            solid_engine::Outline::Rect {
                center: [12., 0.],
                size: [6., 8.],
            },
        )
        .unwrap();
        let line = doc
            .sketch_add_curve(
                sketch,
                LooseCurve::Line {
                    a: At([0., 0.]),
                    b: At([0., 5.]),
                },
            )
            .unwrap();
        let rev = doc.revolve(sketch, 360.).unwrap();
        assert_eq!(
            values(&doc, rev, Field::Size(1), "Vertical axis"),
            [
                "Vertical axis".to_owned(),
                "Horizontal axis".to_owned(),
                doc.sketch_curve_name(sketch, line).unwrap()
            ]
        );
    }

    #[test]
    fn choosing_a_word_from_the_list_edits_the_field_as_typing_it_would() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let plate = app.s.doc.add(ShapeKind::Box);
        let pick = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
        let hole = app.s.doc.hole(plate, 2., None, pick).unwrap();
        let mirror = app.s.doc.mirror(hole, Plane3::Xy, 0., true).unwrap();
        app.document_changed(&mut cx);
        app.pick_row(&mut cx, mirror, false, false);
        let menu = app.ui.widget(&cx, ids!(tree_menu)).widget_uid();
        app.open_field_choice(&mut cx, live_id!(param0));
        let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(1)));
        assert!(app.take_menu_command(&mut cx, &actions));
        assert!(matches!(app.s.doc.item(mirror).unwrap().kind, Kind::Mirror { plane: Plane3::Xz, .. }));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Plane Top");
        // A numeric field opens no list, and a list for another row is not applied.
        app.open_field_choice(&mut cx, live_id!(param1));
        let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(0)));
        assert!(!app.take_menu_command(&mut cx, &actions));
        app.open_field_choice(&mut cx, live_id!(param0));
        app.pick_row(&mut cx, hole, false, false);
        let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(0)));
        app.take_menu_command(&mut cx, &actions);
        assert!(matches!(app.s.doc.item(mirror).unwrap().kind, Kind::Mirror { plane: Plane3::Xz, .. }));
    }

    #[test]
    fn mirror_waiting_for_its_plane_lists_reference_planes_and_the_standard_three_and_a_choice_ends_the_wait() {
        use crate::patterns::PatternTool;
        use solid_model::{PlaneSupport, ReferencePlane};
        for choice in ["Top", "Plane 1"] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let box_id = app.s.doc.add(ShapeKind::Box);
            let plane = app.s.doc
                .add_reference_plane(ReferencePlane { support: PlaneSupport::Base(solid_engine::Plane::Yz), offset: 5. }, vec![])
                .unwrap();
            app.document_changed(&mut cx);
            app.s.set_input_rows(vec![box_id]);
            app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
            assert!(app.s.mirror_waiting());
            let entries = mirror_plane_entries(&app.s.doc);
            let labels: Vec<_> = entries.iter().map(|e| e.0.as_str()).collect();
            assert_eq!(labels, ["Plane 1", "Front", "Top", "Right"]);
            assert_eq!(entries[0].1, Some(plane));
            app.open_mirror_choices(&mut cx, dvec2(10., 10.), entries.clone());
            let index = labels.iter().position(|l| *l == choice).unwrap();
            let menu = app.ui.widget(&cx, ids!(tree_menu)).widget_uid();
            let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(index)));
            assert!(app.take_menu_command(&mut cx, &actions));
            assert!(!app.s.mirror_waiting(), "{choice} ends the wait");
            let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
            while app.s.pending_pattern.is_some() {
                assert!(std::time::Instant::now() < until, "the Mirror about {choice} was not built");
                app.take_built(&mut cx);
                std::thread::yield_now();
            }
            let mirror = app.s.doc.items().iter().find(|i| matches!(i.kind, Kind::Mirror { .. })).expect("a mirror");
            if choice == "Top" {
                assert!(matches!(mirror.kind, Kind::Mirror { plane: Plane3::Xz, .. }));
            } else {
                assert_eq!(mirror.plane_link.map(|link| link.plane), Some(plane), "the mirror follows the chosen plane");
            }
        }
    }

    #[test]
    fn sketch_row_direction_is_chosen_from_x_y_or_line_and_waits_for_apply() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.open_copy_directions(&mut cx);
        let menu = app.ui.widget(&cx, ids!(tree_menu)).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(2)));
        // With no Sketch Row open the list is stale and changes nothing.
        app.take_menu_command(&mut cx, &actions);
        assert_eq!(app.ui.text_input(&cx, ids!(copy_direction)).text(), "");
        app.choose_copy_direction(&mut cx, "Line");
        assert_eq!(app.ui.text_input(&cx, ids!(copy_direction)).text(), "Line");
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Direction Line. Press Apply Row");
    }
}
