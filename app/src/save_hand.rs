//! Ordinary Save with a destination (N-297). Capture the words with the
//! snapshot. The tool may have finished by the time the file worker answers.
use super::*;
use commands::picking::FeaturePicker;
use patterns::PatternTool;
use sketch_copies::CopyTool;
use sketch_ui::picking::PickCommand;

#[derive(Clone, Default)]
pub(crate) struct Entry {
    words: Vec<String>,
    solving: Option<(u64, String)>,
}

pub(crate) struct Receipt {
    pub(crate) pending: bool,
    before: Vec<String>,
    path: Option<String>,
    after: Option<String>,
}

impl Receipt {
    // Save As, close and file-conflict decisions retain their own note order.
    pub(crate) fn ordinary(note: String) -> Self {
        Self {
            pending: false,
            before: vec![],
            path: None,
            after: Some(note),
        }
    }

    pub(crate) fn words(mut self, app: &App, saved: String) -> String {
        if let Some(path) = self.path.filter(|p| !app.carries_path_note(p)) {
            self.before.push(path);
        }
        self.before.push(saved);
        if let Some(note) = self.after.filter(|n| !app.carries_path_note(n)) {
            self.before.push(note);
        }
        refresh::join_status(&self.before)
    }
}

impl App {
    pub(crate) fn is_save_event(&self, cx: &Cx, event: &Event) -> bool {
        if self.s.path.is_none() || self.close_prompt.is_some() {
            return false;
        }
        let button = self.ui.widget(cx, ids!(save_doc));
        let hit = |pos| button.area().rect(cx).contains(pos);
        match event {
            Event::MouseDown(m) => m.button.is_primary() && hit(m.abs),
            Event::MouseUp(m) => m.button.is_primary() && hit(m.abs),
            Event::TouchUpdate(t) => t.touches.iter().any(|p| hit(p.abs)),
            Event::A11yAction(a) => {
                a.action == a11y_tree::Actions::PRESS && button.widget_uid().0 == cx.a11y.action_owner(a.node).uid()
            }
            Event::KeyDown(k) => matches!(
                shortcut(k.key_code, k.modifiers, cx.key_focus_takes_text()),
                Some(Command::Save)
            ),
            _ => false,
        }
    }

    pub(crate) fn enter_save_field(&mut self, cx: &mut Cx) -> Entry {
        let mut entry = Entry::default();
        // The Save button does not take focus on mouse down. Both routes
        // deliver exactly one blur to the rendered owner here, on activation.
        if let Some(id) = self.s.props_item {
            for (key, field, shown) in self.s.shown_fields.clone() {
                let text = self.ui.text_input(cx, &[key]).text();
                if !self.s.panel_text.edited(key) {
                    // N-393, law A: Save takes the open ask's text, here its value as shown.
                    if self.ask_owns(field) { self.end_ask(cx, crate::dimensions::ask::AskEnd::TakenBySave); }
                    continue;
                }
                let revision = self.s.doc.revision();
                let exit = FieldExit::Blur(text);
                // N-393, law A: Save takes the open ask's text, and the ask ends.
                let asking = self.ask_owns(field);
                if self.enter_field(cx, key, id, field, &exit, dimensions::ask::WorkerExit::Independent) {
                    if self.s.end_face_target() == Some(id) {
                        entry.words.push("Click the flat face to extrude up to".into());
                    } else {
                        entry.solving = Some((revision, shown));
                    }
                    if asking { self.end_ask(cx, crate::dimensions::ask::AskEnd::TakenBySave); }
                    break;
                }
                let draft = self.s.hole_draft;
                let message = exit.finish_displayed(&mut self.s, id, field);
                entry.words.extend(message);
                // A different spelling of the same value can also leave the
                // revision alone. Retain the field's own answer either way.
                if self.s.doc.revision() == revision && self.s.hole_draft == draft {
                    entry.words.push(retained(&shown));
                }
                // Re-publish the rendered value, just as for an ordinary blur.
                self.document_changed(cx);
                if asking { self.end_ask(cx, crate::dimensions::ask::AskEnd::TakenBySave); }
                break;
            }
        }
        if let Some(message) = self.enter_save_section(cx) {
            entry.words.push(message);
        }
        self.enter_form(cx, &mut entry);
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        entry
    }

    pub(crate) fn save_receipt(&self, cx: &Cx, entry: &Entry, note: Option<String>) -> Receipt {
        let mut before = entry.words.clone();
        if let Some((revision, shown)) = &entry.solving {
            if let Some(edit) = &self.edit_status {
                before.push(edit.answer.clone());
            }
            if self.s.doc.revision() == *revision {
                before.push(retained(shown));
            }
        }
        let building = self.pending_save_name();
        let (path, after) = match note {
            Some(words)
                if self
                    .s
                    .editor
                    .as_ref()
                    .is_some_and(|e| e.drawing.tool == SketchTool::Path && !e.drawing.in_progress()) =>
            {
                (Some(words), None)
            }
            Some(words) => (None, Some(words)),
            None => (None, self.omission(cx, building.as_deref())),
        };
        // A build answers with its own next step. Otherwise repeat the
        // active picker's cue, even for an empty picker with no omission.
        let pending = building.is_some();
        let after = if !pending && self.s.feature_pick.is_some() && !self.s.section_face_pending() {
            Some(self.s.feature_pick_message(after.unwrap_or_default()))
        } else {
            after
        };
        Receipt {
            pending,
            before,
            path,
            after,
        }
    }

    fn pending_save_name(&self) -> Option<String> {
        let s = &self.s;
        let next = |label: &str| s.doc.new_feature_tag(label).label;
        if self.pending_plane.is_some() {
            return Some(next("Plane"));
        }
        if self.pending_face_sketch.is_some() {
            return Some(
                s.sketch_pick_target
                    .and_then(|id| s.doc.item(id))
                    .map(|i| i.name.clone())
                    .unwrap_or_else(|| next("Sketch")),
            );
        }
        if self.pending_hole_points.is_some() {
            return Some(next("Hole"));
        }
        if self.edge_reply.is_some() {
            return Some("Hole edge placement".into());
        }
        let name = s.pending_feature_name()?;
        if s.repairing() {
            if let Some(item) = s.props_item.and_then(|id| s.doc.item(id)) {
                return Some(item.name.clone());
            }
        }
        Some(next(match s.pending_extrusion.as_ref().map(|p| p.mode) {
            Some(CombineMode::Cut) => "Cut",
            Some(CombineMode::Union) => "Union",
            _ => &name,
        }))
    }

    fn omission(&self, cx: &Cx, building: Option<&str>) -> Option<String> {
        if let Some(name) = building {
            return Some(format!("{name} was still being made and is not in the file."));
        }
        let s = &self.s;
        if let Some(edit) = s.edge_edit.as_ref().filter(|_| !s.edges_unchanged()) {
            let name = &s.doc.item(edit.id)?.name;
            return Some(format!("The edge changes to {name} are not in the file."));
        }
        let parts = !s.inputs().parts().is_empty();
        let name = if let Some(pick) = s.feature_pick {
            // A repeating Hole keeps the drilled body selected. The next
            // Hole has no placement yet. A sketch waiting for its part does.
            let operands = match pick.tool {
                FeaturePicker::Hole => s.selected_hole_sketch().is_some(),
                FeaturePicker::Finish(Finish::Shell) => s
                    .inputs()
                    .rows()
                    .iter()
                    .any(|id| s.doc.item(*id).is_some_and(|item| item.is_body())),
                _ => !s.inputs().rows().is_empty(),
            };
            if !parts && !operands && !self.form_changed(cx) {
                return None;
            }
            pick.tool.name()
        } else if s.plane_waiting() && parts {
            "Plane".into()
        } else if s.mirror_waiting() {
            "Mirror".into()
        } else if s.circular_waiting() {
            "Circular Pattern".into()
        } else if let Some(ask) = &s.revolve_ask {
            if ask.feature == Feature::RevolveCut {
                "Revolve Cut".into()
            } else {
                "Revolve".into()
            }
        } else if s.edge_hole.as_ref().is_some_and(|h| h.first.is_some()) {
            "Hole edge placement".into()
        } else if s.hole_draft.is_some() {
            "Hole position".into()
        } else if s.end_face_target().is_some() {
            "Up to Face".into()
        } else if s.repairing() && parts {
            "Use Pick".into()
        } else {
            self.sketch_omission(cx)?
        };
        Some(format!("{name} is still open and is not in the file."))
    }

    fn sketch_omission(&self, cx: &Cx) -> Option<String> {
        let e = self.s.editor.as_ref()?;
        if e.drawing.tool == SketchTool::Dimension && e.picked.len() > 1 {
            return Some("Dimension".into());
        }
        if e.choosing_reference {
            return Some("Replace Edge".into());
        }
        if !e.source_picks.is_empty() {
            return Some("Convert".into());
        }
        if self.ui.view(cx, ids!(sketch_pattern_fields)).visible() && self.form_changed(cx) {
            return Some(self.ui.label(cx, ids!(copy_heading)).text());
        }
        let cmd = e
            .pick_session
            .as_ref()
            .map(|p| p.command())
            .or_else(|| e.pending_copy.map(PickCommand::Copy))?;
        if e.picked.is_empty() && self.ui.text_input(cx, ids!(sketch_size)).text().is_empty() {
            return None;
        }
        Some(match cmd {
            PickCommand::Copy(tool) => format!("Sketch {tool:?}"),
            PickCommand::Fillet => "Sketch Fillet".into(),
            PickCommand::Relation(r) => format!("{r:?}"),
            PickCommand::Convert => "Convert".into(),
        })
    }
}

pub(crate) fn kept(value: &str) -> String {
    format!("Entry not applied. {}", retained(value))
}

fn retained(value: &str) -> String {
    format!("Kept {}", if value.is_empty() { "the blank field" } else { value })
}

impl App {
    pub(crate) fn remember_form(&mut self, cx: &Cx, keys: &[LiveId]) {
        let form = &mut self.s.panel_text.form;
        form.clear();
        for &key in keys {
            let text = self.ui.text_input(cx, &[key]).text();
            form.insert(key, (text.clone(), text));
        }
    }

    fn form_changed(&self, cx: &Cx) -> bool {
        self.s
            .panel_text
            .form
            .iter()
            .any(|(&key, (initial, _))| self.ui.text_input(cx, &[key]).text() != *initial)
    }

    fn enter_form(&mut self, cx: &mut Cx, entry: &mut Entry) {
        use Quantity::{Angle, Length};
        use crate::panel_text::Answer;
        let mut answers = Vec::new();
        let mut enter =
            |cx: &mut Cx, key: LiveId, label: &str, unit: Option<Quantity>, valid: &dyn Fn(&str) -> bool| {
                let Some((_, last)) = self.s.panel_text.form.get_mut(&key) else {
                    return;
                };
                let input = self.ui.text_input(cx, &[key]);
                let text = input.text();
                // Keep the expression in the form. Say its value in document
                // units, including when the designer supplied a different unit.
                let display = |text: &str| match unit.and_then(|q| read_value(text.trim(), q).ok()) {
                    Some(n) => format!(
                        "{}{}",
                        fields::field_number(n),
                        if matches!(unit, Some(Angle)) { "°" } else { " mm" }
                    ),
                    None => text.to_owned(),
                };
                // Save never applies the form. Unchanged or accepted text
                // stays a draft, even when Save moves the focus. Replacing
                // invalid input ends the visit of the discarded text.
                let answer = if text == *last {
                    Answer::Refused
                } else if valid(text.trim()) {
                    let value = if text.is_empty() {
                        "cleared".into()
                    } else {
                        display(&text)
                    };
                    entry.words.push(format!("{label} {value}"));
                    *last = text;
                    Answer::Refused
                } else {
                    input.set_text(cx, last);
                    entry.words.push(kept(&display(last)));
                    Answer::Closed
                };
                answers.push((key, answer));
            };
        let count = |t: &str| read_value(t, Quantity::Count).is_ok_and(|n| (2. ..=200.).contains(&n));
        let spacing = |t: &str| read_value(t, Quantity::Length).is_ok_and(|n| n.abs() >= solid_engine::SMALLEST_LENGTH);
        if let Some(p) = self.s.feature_pick {
            let label = p.tool.field().0;
            if !label.is_empty() {
                let unit = match p.tool {
                    FeaturePicker::Pattern(PatternTool::Mirror) => None,
                    FeaturePicker::Pattern(PatternTool::Circular) => Some(Angle),
                    _ => Some(Length),
                };
                enter(cx, live_id!(feature_pick_value), label, unit, &|t| match p.tool {
                    FeaturePicker::Pattern(PatternTool::Mirror) => t.is_empty() || patterns::read_plane(t).is_some(),
                    FeaturePicker::Pattern(PatternTool::Linear) => t.is_empty() || spacing(t),
                    FeaturePicker::Pattern(PatternTool::Circular) => {
                        read_value(t, Quantity::Angle).is_ok_and(|n| n > 0. && n <= 360.)
                    }
                    _ => read_value(t, Quantity::Length).is_ok_and(|n| n > 0.),
                });
            }
            if p.tool.count().is_some() {
                enter(cx, live_id!(feature_pick_count), "Count", None, &count);
            }
        } else if self.s.editor.is_some() && self.ui.view(cx, ids!(sketch_pattern_fields)).visible() {
            enter(cx, live_id!(copy_count), "Count", None, &count);
            if self.ui.view(cx, ids!(copy_row_fields)).visible() {
                enter(cx, live_id!(copy_spacing), "Spacing", Some(Length), &spacing);
                enter(cx, live_id!(copy_direction), "Direction", None, &|t| {
                    matches!(t.to_ascii_lowercase().as_str(), "x" | "y" | "line")
                });
                if self.ui.view(cx, ids!(copy_grid_fields)).visible() {
                    enter(cx, live_id!(copy_second_count), "Second Count", None, &count);
                    enter(
                        cx,
                        live_id!(copy_second_spacing),
                        "Second Spacing",
                        Some(Length),
                        &spacing,
                    );
                }
            }
        } else if let Some(session) = self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref()) {
            match session.command() {
                PickCommand::Fillet => enter(cx, live_id!(sketch_size), "Radius", Some(Length), &|t| {
                    read_value(t, Quantity::Length).is_ok_and(|n| n > 0.)
                }),
                PickCommand::Copy(CopyTool::Offset) => {
                    enter(cx, live_id!(sketch_size), "Offset", Some(Length), &spacing)
                }
                _ => {}
            }
        }
        for (key, answer) in answers { self.answer_fields(cx, &[key], answer); }
    }
}
