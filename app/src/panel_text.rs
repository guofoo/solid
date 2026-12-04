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
/// means is set by the panel's own description of itself: the caption of every row (which
/// rows there are, and what each is called), the value of every row chosen from a list
/// (`field_choices`: End, a Hole's Kind, Size and depth rule, an Axis, a Plane, Measure as)
/// and of every check box the panel shows, and the end a cylinder's Hole is measured from.
/// When any of these other than the row's own value changes, the row's binding changes, so
/// `publish_panel_text` drops the draft and shows what is now true; a later Return, blur or
/// Escape then commits nothing stale. This is the one place a draft is dropped for that.
#[derive(Default, Clone, PartialEq, Debug)]
pub(crate) struct Meaning {
    pub(crate) captions: Vec<String>,
    /// Each control by its widget's key, and its value as shown.
    pub(crate) controls: Vec<(LiveId, String)>,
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
    /// What the row `key` means: every caption and every control but the row itself. A field
    /// outside the rows (a name, a placement, a density) has no control and means itself.
    pub(crate) fn of(&self, key: LiveId) -> u64 {
        use std::hash::{Hash, Hasher};
        if !ROWS.contains(&key) {
            return 0;
        }
        let mut hasher = std::hash::DefaultHasher::new();
        self.captions.hash(&mut hasher);
        for (control, value) in self.controls.iter().filter(|(control, _)| *control != key) {
            control.0.hash(&mut hasher);
            value.hash(&mut hasher);
        }
        hasher.finish()
    }
}

#[derive(Default)]
pub(crate) struct PanelText {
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
        if self.s.selection != [owner] {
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
        &mut self,
        cx: &mut Cx,
        key: LiveId,
        owner: ItemId,
        field: Field,
        shown: &str,
        exit: &FieldExit,
    ) -> bool {
        if self.defer_hole_coordinate(owner, key, field, shown, exit) {
            return true;
        }
        self.end_panel_input(cx, key, exit);
        self.start_dimension_edit(cx, owner, field, shown, exit)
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
