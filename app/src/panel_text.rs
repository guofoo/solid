//! Edit state bound to the value each panel control edits.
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
    texts: HashMap<LiveId, (Binding, std::cell::Cell<bool>)>,
    pub(crate) meaning: Meaning,
    solved: Option<SolvedOutline>,
}

// A constrained outline stores the solved points. A second solve with
// identical targets can move them by roundoff or reject the former
// solution. Remember the actual numbers accepted for this revision,
// never a rounded reading of its geometry.
struct SolvedOutline {
    document: u64,
    revision: u64,
    owner: ItemId,
    field: Field,
    target: Target,
}

#[derive(PartialEq)]
enum Target {
    Length(f64),
    Corners(solid_engine::Outline),
}

impl Target {
    fn parse(text: &str) -> Option<Self> {
        if text.contains(';') {
            sketch_tools::parse_path(text).ok().map(Self::Corners)
        } else {
            read_value(text, Quantity::Length).ok().map(Self::Length)
        }
    }
}

impl State {
    pub(crate) fn remember_outline(&mut self, owner: ItemId, field: Field, text: &str) {
        if !matches!(field, Field::Outline(..)) { return; }
        self.panel_text.solved = Target::parse(text).map(|target| SolvedOutline {
            document: self.doc.identity(), revision: self.doc.revision(), owner, field, target,
        });
    }

    pub(crate) fn already_solved(&self, owner: ItemId, field: Field, text: &str) -> bool {
        self.panel_text.solved.as_ref().is_some_and(|last| {
            last.document == self.doc.identity() && last.revision == self.doc.revision()
                && last.owner == owner && last.field == field
                && Target::parse(text).as_ref() == Some(&last.target)
        })
    }
}

impl PanelText {
    /// Only a change event touches the bound value. The characters can
    /// end up identical after replacing the selection or undoing typing.
    pub(crate) fn edited(&self, key: LiveId) -> bool {
        self.texts.get(&key).is_some_and(|(_, edited)| edited.get())
    }

    pub(crate) fn touch(&self, key: LiveId) {
        if let Some((_, edited)) = self.texts.get(&key) { edited.set(true); }
    }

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
                .is_some_and(|(old, edited)| *old == binding && edited.get())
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
    // A full replacement by an accessibility client can be accepted
    // without emitting Changed when it replaces text with itself. Use
    // the same widget's verdict here and in deferred_input's replay.
    pub(crate) fn panel_replacement(&self, cx: &mut Cx, event: &Event) -> bool {
        use a11y_tree::{Actions as A, ActionResult};
        let Event::A11yAction(request) = event else { return false };
        if !matches!(request.action, A::SET_VALUE | A::REPLACE_TEXT) { return false; }
        let uid = cx.a11y.action_owner(request.node).uid();
        for &key in self.s.panel_text.texts.keys() {
            let input = self.ui.text_input(cx, &[key]);
            if input.widget_uid().0 != uid { continue; }
            let Some(mut field) = input.borrow_mut() else { return false };
            let result = field.handle_action(cx, request, &mut Scope::empty());
            if result == ActionResult::Handled { self.s.panel_text.touch(key); }
            cx.a11y.record_action(request.req, result);
            return true;
        }
        false
    }

    pub(crate) fn note_panel_changes(&self, cx: &Cx, actions: &Actions) {
        for action in actions.iter().filter_map(|a| a.downcast_ref::<WidgetAction>()) {
            if matches!(action.action.downcast_ref::<TextInputAction>(), Some(TextInputAction::Changed(_))) {
                self.touch_panel_input(cx, action.widget_uid.0);
            }
        }
    }

    pub(crate) fn touch_panel_input(&self, cx: &Cx, uid: u64) {
        for &key in self.s.panel_text.texts.keys() {
            if self.ui.text_input(cx, &[key]).widget_uid().0 == uid {
                self.s.panel_text.touch(key);
                break;
            }
        }
    }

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
                .insert(path[0], (binding, Default::default()));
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

    /// The exit now owns the edit. A later keystroke, even on the
    /// same binding while the first one solves, starts a fresh edit.
    pub(crate) fn end_panel_input(&self, key: LiveId) {
        if let Some((_, edited)) = self.s.panel_text.texts.get(&key) { edited.set(false); }
    }

    pub(crate) fn start_field_edit(
        &mut self, cx: &mut Cx,
        key: LiveId, owner: ItemId, field: Field, exit: &FieldExit,
    ) -> bool {
        if !matches!(exit, FieldExit::Escape) { self.end_visit(cx); }
        self.enter_field(cx, key, owner, field, exit)
    }

    // Save uses the same blur and solve as an ordinary click without ending a visit.
    pub(crate) fn enter_field(
        &mut self, cx: &mut Cx, key: LiveId, owner: ItemId, field: Field, exit: &FieldExit,
    ) -> bool {
        self.end_panel_input(key);
        if field == Field::ExtrusionEnd && self.start_end_pick(cx, owner, exit)
            || self.defer_hole_coordinate(owner, key, field, exit)
        { return true; }
        self.start_dimension_edit(cx, owner, field, exit)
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
