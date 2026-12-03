//! The text last published to a panel control, scoped to the value it edits.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Binding {
    Property(ItemId, Field),
    SketchPattern(ItemId, solid_model::SketchPatternMember),
    Section,
}

#[derive(Default)]
pub(crate) struct PanelText(HashMap<LiveId, (Binding, String)>);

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
                .0
                .get(&key)
                .is_some_and(|(old, baseline)| *old == binding && input.text() != *baseline)
    }

    pub(crate) fn forget_pattern(&mut self) {
        self.0
            .retain(|_, (binding, _)| !matches!(binding, Binding::SketchPattern(..)));
    }

    pub(crate) fn forget(&mut self, key: LiveId) {
        self.0.remove(&key);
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
                .0
                .insert(path[0], (binding, value.to_owned()));
        } else {
            self.s.panel_text.0.remove(&path[0]);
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
            self.s
                .panel_text
                .is_draft(cx, *key, Binding::Property(owner, *field), &input)
        })
    }

    /// Return, Escape or blur ended this draft. A later keystroke can already
    /// be waiting behind the submitted value when a dimension solves.
    pub(crate) fn end_panel_input(&mut self, cx: &Cx, key: LiveId, exit: &FieldExit) {
        if let Some((_, baseline)) = self.s.panel_text.0.get_mut(&key) {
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
            .0
            .retain(|key, (binding, _)| match binding {
                Binding::Property(id, field) => {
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
