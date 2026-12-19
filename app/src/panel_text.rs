//! The text last published to a panel control, scoped to the value it edits.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Binding {
    /// The item, the field, and what the panel's other controls said the field meant when
    /// its text was published (`Meaning::of`).
    Property(ItemId, Field, u64),
    SketchPattern(ItemId, solid_model::SketchPatternMember),
    Section,
}

/// A typed value belongs to the field as it was when typed (draft2). What a property row
/// means is set by the controls of its panel that it depends on (`depends_on`): a row chosen
/// from a list (End, a Hole's Kind and screw Size, an Axis, a Plane, Measure as), a check box,
/// or the end a cylinder's Hole is measured from. When one of those changes, the row's
/// binding changes, so `publish_panel_text` drops the draft and shows what is now true; a
/// later Return, blur or Escape then commits nothing stale. A control the row does not depend
/// on leaves the draft alone, and Return commits it. A row that names no dependency falls back
/// to the whole panel: every caption and every control but itself. This is the one place a
/// draft is dropped for that.
#[derive(Default, Clone, PartialEq, Debug)]
pub(crate) struct Meaning {
    /// Each row's caption and what it depends on (None: the whole panel), in row order.
    pub(crate) rows: Vec<(String, Option<&'static [LiveId]>)>,
    /// Each control by its widget's key, and its value as shown.
    pub(crate) controls: Vec<(LiveId, String)>,
}

const ROW_0: LiveId = live_id!(param0);
const BOTH: LiveId = live_id!(both_sides);
const REVERSE: LiveId = live_id!(reverse_direction);
const OTHER_END: LiveId = live_id!(cylinder_other_end);

/// The controls of its panel that a row depends on: those that change what the row means or
/// whether it applies. `None` is a row whose dependencies are not written down here; it is
/// taken to depend on the whole panel. `extrusion` is a Cut or a boss on a part (End in the
/// first row), `radial` a Hole on a cylinder.
pub(crate) fn depends_on(kind: &solid_model::Kind, field: Field, extrusion: bool, radial: bool) -> Option<&'static [LiveId]> {
    use solid_model::{Kind, PatternKind};
    const END_2: LiveId = live_id!(param2);
    const KIND: LiveId = live_id!(param4);
    const SIZE: LiveId = live_id!(param5);
    if extrusion {
        return match field {
            Field::ExtrusionEnd => Some(&[BOTH]),
            Field::Size(1) => Some(&[ROW_0, BOTH, REVERSE]),
            _ => None,
        };
    }
    match (kind, field) {
        (Kind::Extrude { .. }, Field::ExtrusionEnd) => Some(&[BOTH]),
        (Kind::Extrude { .. }, Field::Size(0)) => Some(&[END_2, BOTH, REVERSE]),
        (Kind::Extrude { .. }, Field::Size(1)) => Some(&[END_2, BOTH]),
        // A Hole's sizes are preset by its kind and screw size.
        (Kind::Hole { .. }, Field::Size(0 | 6 | 7)) => Some(&[KIND, SIZE]),
        (Kind::Hole { .. }, Field::Size(2 | 3)) if radial => Some(&[OTHER_END]),
        (Kind::Pattern { pattern: PatternKind::Linear { .. } | PatternKind::LinearGrid { .. }, .. }, Field::Size(1 | 2)) => Some(&[]),
        (Kind::Pattern { pattern: PatternKind::LinearGrid { .. }, .. }, Field::Size(4 | 5)) => Some(&[live_id!(pattern_second)]),
        (Kind::Revolve { .. }, Field::Size(0)) => Some(&[live_id!(param1)]),
        (Kind::Mirror { .. }, Field::Size(1)) => Some(&[ROW_0]),
        (Kind::Fillet { .. } | Kind::Chamfer { .. }, Field::Size(0)) => Some(&[]),
        (Kind::Sketch(_), Field::Dimension(_)) => Some(&[live_id!(param1)]),
        _ => None,
    }
}

/// The check boxes of the properties panel, each a control of the rows beside it.
pub(crate) const TOGGLES: [LiveId; 8] = [
    live_id!(both_sides),
    live_id!(reverse_direction),
    live_id!(pattern_second),
    live_id!(whole_body),
    live_id!(keep_original),
    live_id!(separate_body),
    live_id!(rib_flip),
    live_id!(suppressed),
];

/// The property rows, in panel order.
pub(crate) const ROWS: [LiveId; 8] = [
    live_id!(param0),
    live_id!(param1),
    live_id!(param2),
    live_id!(param3),
    live_id!(param4),
    live_id!(param5),
    live_id!(param6),
    live_id!(param7),
];

impl Meaning {
    /// What the row `key` means: its caption and the controls it depends on, or, for a row
    /// that names none, every caption and every control but the row itself. A field outside
    /// the rows (a name, a placement, a density) has no control and means itself.
    pub(crate) fn of(&self, key: LiveId) -> u64 {
        use std::hash::{Hash, Hasher};
        let Some(index) = ROWS.iter().position(|row| *row == key) else {
            return 0;
        };
        let mut hasher = std::hash::DefaultHasher::new();
        let depends = self.rows.get(index).and_then(|(_, depends)| *depends);
        match depends {
            Some(depends) => {
                self.rows[index].0.hash(&mut hasher);
                for (control, value) in self.controls.iter().filter(|(control, _)| depends.contains(control)) {
                    control.0.hash(&mut hasher);
                    value.hash(&mut hasher);
                }
            }
            None => {
                for (caption, _) in &self.rows {
                    caption.hash(&mut hasher);
                }
                for (control, value) in self.controls.iter().filter(|(control, _)| *control != key) {
                    control.0.hash(&mut hasher);
                    value.hash(&mut hasher);
                }
            }
        }
        hasher.finish()
    }
}

#[derive(Default)]
pub(crate) struct PanelText {
    // A form's initial values and those last accepted by Save. Neither
    // belongs to the document until the user applies the form.
    pub(crate) form: HashMap<LiveId, (String, String)>,
    texts: HashMap<LiveId, (Binding, String)>,
    pub(crate) meaning: Meaning,
}

impl PanelText {
    pub(crate) fn is_draft(
        &self,
        cx: &Cx,
        key: LiveId,
        binding: Binding,
        input: &TextInputRef,
    ) -> bool {
        let area = input.area();
        (cx.has_key_focus(area) || cx.next_key_focus() == area)
            && self
                .texts
                .get(&key)
                .is_some_and(|(old, baseline)| *old == binding && input.text() != *baseline)
    }

    pub(crate) fn forget_pattern(&mut self) {
        self.texts
            .retain(|_, (binding, _)| !matches!(binding, Binding::SketchPattern(..)));
    }

    pub(crate) fn forget(&mut self, key: LiveId) {
        self.texts.remove(&key);
    }

    /// The binding of a property row of `id` as the panel now describes it.
    pub(crate) fn property(&self, id: ItemId, key: LiveId, field: Field) -> Binding {
        Binding::Property(id, field, self.meaning.of(key))
    }
}

impl App {
    /// A refresh can advance the committed value in shown_fields while the user
    /// still owns the widget's text, caret and selection. A re-bound widget
    /// always takes its new owner's value.
    pub(crate) fn publish_panel_text(
        &mut self,
        cx: &mut Cx,
        path: &[LiveId],
        binding: Option<Binding>,
        value: &str,
    ) {
        let input = self.ui.text_input(cx, path);
        if let Some(binding) = binding {
            if self.s.panel_text.is_draft(cx, path[0], binding, &input) {
                return;
            }
            self.s
                .panel_text
                .texts
                .insert(path[0], (binding, value.to_owned()));
        } else {
            self.s.panel_text.texts.remove(&path[0]);
        }
        if input.text() != value {
            input.set_text(cx, value);
        }
    }

    pub(crate) fn has_focused_property_draft(&self, cx: &Cx) -> bool {
        let Some(owner) = self.s.props_item else {
            return false;
        };
        // A selection click may already have left this item before Makepad
        // delivers its blur. In that case commit to the rendered owner.
        if self.s.properties_row().map(|row| row.0) != Some(owner) {
            return false;
        }
        self.s.shown_fields.iter().any(|(key, field, _)| {
            let input = self.ui.text_input(cx, &[*key]);
            let binding = self.s.panel_text.property(owner, *key, *field);
            self.s.panel_text.is_draft(cx, *key, binding, &input)
        })
    }

    /// Return, Escape or blur ended this draft. A later keystroke can already
    /// be waiting behind the submitted value when a dimension solves.
    pub(crate) fn end_panel_input(&mut self, cx: &Cx, key: LiveId, exit: &FieldExit) {
        if let Some((_, baseline)) = self.s.panel_text.texts.get_mut(&key) {
            let current = self.ui.text_input(cx, &[key]).text();
            match exit {
                FieldExit::Escape => *baseline = current,
                FieldExit::Return(text) | FieldExit::Blur(text) if current == *text => {
                    *baseline = current
                }
                _ => {}
            }
        }
    }

    pub(crate) fn start_field_edit(
        &mut self, cx: &mut Cx,
        key: LiveId, owner: ItemId, field: Field,
        shown: &str, exit: &FieldExit, response: dimensions::ask::WorkerExit,
    ) -> bool {
        if matches!(exit, FieldExit::Return(text) | FieldExit::Blur(text) if text != shown) { self.end_visit(cx); }
        self.enter_field(cx, key, owner, field, shown, exit, response)
    }

    // Save uses the same blur and solve as an ordinary click without ending a visit.
    pub(crate) fn enter_field(
        &mut self, cx: &mut Cx, key: LiveId, owner: ItemId, field: Field,
        shown: &str, exit: &FieldExit, response: dimensions::ask::WorkerExit,
    ) -> bool {
        if field == Field::ExtrusionEnd && self.start_end_pick(cx, key, owner, shown, exit)
            || self.defer_hole_coordinate(owner, key, field, shown, exit)
        { return true; }
        self.end_panel_input(cx, key, exit);
        self.start_dimension_edit(cx, owner, field, shown, exit, response)
    }

    pub(crate) fn forget_hidden_properties(&mut self) {
        self.s
            .panel_text
            .texts
            .retain(|key, (binding, _)| match binding {
                Binding::Property(id, field, _) => {
                    self.s.props_item == Some(*id)
                        && self
                            .s
                            .shown_fields
                            .iter()
                            .any(|(k, f, _)| k == key && f == field)
                }
                _ => true,
            });
    }
}
