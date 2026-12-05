//! Revolve asks for its axis (N-088). One centreline in the sketch is the axis, as before.
//! With none or several, Revolve says what to pick and waits: a centreline from the list,
//! the sketch's Vertical axis or Horizontal axis, or a straight line picked last in the
//! sketch being edited. Nothing is chosen silently.
use super::*;
use solid_model::{RevolveAxis, SketchDatum};

/// Revolve is waiting for its axis: the sketch, at this revision, and the choices in order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RevolveAsk {
    pub revision: u64,
    pub sketch: ItemId,
    pub choices: Vec<(String, RevolveAxis)>,
    /// Revolve, or Revolve Cut, which asks in the same words (decision N-093).
    pub feature: features::Feature,
    /// What was selected when it asked: the sketch, and for Revolve Cut perhaps the part.
    pub input_rows: Vec<ItemId>,
    /// The list has not been shown yet.
    pub show: bool,
}

impl State {
    /// The axis Revolve takes without asking: the line or axis picked last in the sketch
    /// being edited, else the one centreline of the sketch.
    pub(super) fn revolve_axis_given(&self, sketch: ItemId) -> Option<RevolveAxis> {
        if let Some(e) = self.editor.as_ref().filter(|e| e.id == sketch) {
            if let Some(axis) = e.picked.last().and_then(|pick| self.picked_revolve_axis(sketch, *pick)) {
                return Some(axis);
            }
        }
        if let Some((revision, chosen_sketch, axis)) = self.revolve_chosen {
            if revision == self.doc.revision() && chosen_sketch == sketch { return Some(axis); }
        }
        match self.doc.revolve_centrelines(sketch)[..] {
            [one] => Some(RevolveAxis::Line(one)),
            _ => None,
        }
    }

    pub(super) fn picked_revolve_axis(&self, sketch: ItemId, pick: dimensions::Pick) -> Option<RevolveAxis> {
        match pick {
            dimensions::Pick::Datum(SketchDatum::VerticalAxis) => Some(RevolveAxis::Vertical),
            dimensions::Pick::Datum(SketchDatum::HorizontalAxis) => Some(RevolveAxis::Horizontal),
            dimensions::Pick::Curve(id) => {
                let s = features::sketch(&self.doc, sketch)?;
                match s.datum_axis(id) {
                    Some(SketchDatum::VerticalAxis) => Some(RevolveAxis::Vertical),
                    Some(_) => Some(RevolveAxis::Horizontal),
                    None => self.doc.revolve_centrelines(sketch).contains(&id).then_some(RevolveAxis::Line(id)),
                }
            }
            _ => None,
        }
    }

    /// The choices offered when Revolve asks, and the sentence that asks. An axis the whole
    /// profile stays on one side of comes before one it crosses.
    #[cfg(test)]
    pub(super) fn revolve_question(&self, sketch: ItemId) -> (Vec<(String, RevolveAxis)>, String) {
        self.turn_question(sketch, "Revolve")
    }

    fn turn_question(&self, sketch: ItemId, command: &str) -> (Vec<(String, RevolveAxis)>, String) {
        let name = |axis| self.doc.revolve_axis_name(sketch, axis);
        let fits = |axis| self.doc.check_revolve_axis(sketch, axis).is_ok();
        let lines = self.doc.revolve_centrelines(sketch);
        let mut choices: Vec<RevolveAxis> = lines.iter().map(|&id| RevolveAxis::Line(id)).collect();
        choices.extend([RevolveAxis::Vertical, RevolveAxis::Horizontal]);
        choices.sort_by_key(|&axis| !fits(axis));
        let sketch_name = self.doc.item(sketch).map_or("The sketch", |i| i.name.as_str());
        let mut text = if lines.is_empty() {
            format!("{command} needs an axis: {sketch_name} has no centreline. Choose Vertical axis or Horizontal axis from the list, or pick a line in the sketch and press {command}")
        } else {
            format!("{command} needs an axis: {sketch_name} has {} centrelines. Choose one from the list, or Vertical axis or Horizontal axis", lines.len())
        };
        match (fits(RevolveAxis::Vertical), fits(RevolveAxis::Horizontal)) {
            (true, false) => text.push_str(". The profile crosses the Horizontal axis, so Vertical axis is first"),
            (false, true) => text.push_str(". The profile crosses the Vertical axis, so Horizontal axis is first"),
            (false, false) if !choices.iter().any(|&a| fits(a)) =>
                text.push_str(". The profile crosses both axes: draw a centreline beside it"),
            _ => {}
        }
        (choices.into_iter().map(|axis| (name(axis), axis)).collect(), text)
    }

    /// Revolve has no axis to take: say what to pick and wait.
    pub(super) fn ask_revolve_axis(&mut self, sketch: ItemId, feature: features::Feature) -> String {
        let command = if feature == features::Feature::RevolveCut { "Revolve Cut" } else { "Revolve" };
        let (choices, text) = self.turn_question(sketch, command);
        self.revolve_ask = Some(RevolveAsk { revision: self.doc.revision(), sketch, choices, feature, input_rows: self.inputs().rows().to_vec(), show: true });
        text
    }

    pub(crate) fn revolve_waiting(&self) -> bool {
        self.revolve_ask.as_ref().is_some_and(|ask| ask.revision == self.doc.revision() && self.inputs().rows() == ask.input_rows && self.editor.is_none())
    }

    /// The person chose the axis Revolve waited for: build about it.
    pub(crate) fn choose_revolve_axis(&mut self, axis: RevolveAxis) -> String {
        let waiting = self.revolve_waiting();
        let Some(ask) = self.revolve_ask.take().filter(|_| waiting) else {
            return "Press Revolve again to choose its axis".into();
        };
        self.set_input_rows(ask.input_rows.clone());
        self.revolve_chosen = Some((self.doc.revision(), ask.sketch, axis));
        if let Err(reason) = self.doc.check_revolve_axis(ask.sketch, axis) {
            let name = self.doc.revolve_axis_name(ask.sketch, axis);
            let mut chars = reason.chars();
            let reason: String = chars.next().map(|c| c.to_lowercase().chain(chars).collect()).unwrap_or_default();
            self.revolve_chosen = None;
            self.revolve_ask = Some(ask);
            return format!("{name} cannot be the axis: {}. Choose another", reason.trim_end_matches('.'));
        }
        self.make_feature(ask.feature)
    }
}

impl App {
    /// Open the list of axes under Revolve when Revolve has just asked for one.
    pub(super) fn show_revolve_question(&mut self, cx: &mut Cx) {
        let Some(ask) = self.s.revolve_ask.as_mut().filter(|ask| ask.show) else { return };
        ask.show = false;
        let entries = ask.choices.clone();
        let button = if ask.feature == features::Feature::RevolveCut { ids!(revolve_cut) } else { ids!(revolve) };
        let rect = self.ui.widget(cx, button).area().rect(cx);
        self.open_revolve_choices(cx, rect.pos + dvec2(0., rect.size.y), entries);
    }

    pub(crate) fn revolve_axis_chosen(&mut self, cx: &mut Cx, axis: RevolveAxis) {
        let message = self.s.choose_revolve_axis(axis);
        self.status(cx, &message);
        self.document_changed(cx);
    }
}

#[cfg(test)]
mod tests;
