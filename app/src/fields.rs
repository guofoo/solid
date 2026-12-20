//! The properties panel's fields: what each one edits, and how leaving one commits or restores it.

use super::*;

/// N-387. Computed readings below the modelling floor are zero. Keep
/// three decimals unless that would hide a measurable difference.
pub(crate) fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if below_half_thousandth(v) { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

// The original three-decimal tolerance is also used for construction
// decisions (N-181) and copy names. A finer label must not move a point.
pub(crate) fn below_half_thousandth(v: f64) -> bool { v.abs() < 0.0005 }

pub(crate) fn point_words(name: &str, point: [f64; 2]) -> String {
    let [x, y] = point.map(show_number);
    format!("{name} at ({x}, {y})")
}

// Constraint names in the model and their Value fields use the same digits.
pub(crate) use solid_model::field_number;

/// N-415. The model chooses these constructions before display rounding.
/// The same words belong beside the tree name, the size fields and the
/// receipt for the controlling number. Ordinary unambiguous sizes need none.
pub(crate) fn construction(kind: &solid_model::Kind) -> &'static str {
    use solid_model::{Kind, PatternKind, Shape};
    match kind {
        Kind::Pattern { pattern: PatternKind::Circular { angle, .. }
            | PatternKind::CircularPick { angle, .. }, .. } => sweep_note(*angle),
        Kind::Revolve { angle, .. } if field_number(*angle) == "360" =>
            if *angle == 360. { "full turn" } else { "partial turn" },
        Kind::Extrude { draft, .. } if field_number(*draft) == "0" =>
            if *draft == 0. { "no draft" } else if *draft > 0. { "positive draft" } else { "negative draft" },
        Kind::Shape(Shape::Cone { radius, top_radius, .. }) => {
            if *top_radius == 0. { "pointed" }
            else if field_number(*top_radius) == field_number(*radius) {
                if top_radius == radius { "cylindrical" } else if top_radius > radius { "widens" } else { "narrows" }
            } else if field_number(*top_radius) == "0" { "flat top" }
            else { "" }
        }
        _ => "",
    }
}

pub(crate) fn sweep_note(angle: f64) -> &'static str {
    if field_number(angle) != "360" { "" }
    else if angle == 360. { "full circle" }
    else { "stops short" }
}

pub(crate) fn qualified(words: String, note: &str) -> String {
    if note.is_empty() { words } else { format!("{words} ({note})") }
}

/// Fields made outside a row kind's own builder. The table of fields
/// reaches these too (review AJ F2).
pub(crate) mod shown {
    use super::field_number;

    /// A part's or an attached sketch's placement: X, Y, Z, then the three rotations.
    pub(crate) fn placement(position: [f64; 3], rotation: [f64; 3]) -> [String; 6] {
        let [x, y, z] = position.map(field_number);
        let [a, b, c] = rotation.map(field_number);
        [x, y, z, a, b, c]
    }

    /// A Hole on a flat face: its distances from two edges, or its X and Y on the face.
    pub(crate) fn hole_place(uv: Option<[f64; 2]>, edges: bool) -> [(&'static str, String); 2] {
        let labels = if edges { ["Edge 1", "Edge 2"] } else { ["X", "Y"] };
        [0, 1].map(|i| (labels[i], uv.map(|v| field_number(v[i])).unwrap_or_default()))
    }

    /// A Hole on a round face: From end and Angle.
    pub(crate) fn radial_hole(from_end: f64, angle: f64) -> [(&'static str, String); 2] {
        [("From end", field_number(from_end)), ("Angle", field_number(angle))]
    }

    /// The sentence beside a round face's Hole, with its Angle as the field shows it (item 3a).
    pub(crate) fn radial_angle_words(angle: f64, zero_direction: &str) -> String {
        format!("Angle {}° from 0°, which is along {zero_direction} of the face's maker", field_number(angle))
    }

    /// A sketch point picked: U and V.
    pub(crate) fn point(u: f64, v: f64) -> Vec<(&'static str, String)> {
        vec![("U", field_number(u)), ("V", field_number(v))]
    }

    /// The section view's Offset.
    pub(crate) fn section_offset(offset: f64) -> String { field_number(offset) }
}

/// A body or face measure, or a centre coordinate with its axis span.
/// The engine decides whether the written step leaves a digit (N-425).
pub(crate) fn measure_text(measure: solid_engine::Bounded, span: Option<f64>) -> Option<String> {
    measure.readable(span).map(show_number)
}

/// The same edge is named on hover and on the first Measure pick.
pub(crate) fn edge_length(value: f64, approximate: bool) -> String {
    let qualifier = if approximate { "about " } else { "" };
    measure_text(solid_engine::Bounded { value, error: 0. }, None)
        .map_or_else(|| "length unavailable".into(), |n| format!("{qualifier}{n} mm"))
}

/// A measure of the geometry without the solver's noise: rounded to the model's smallest
/// length, 0.000001 mm (and an angle to 0.000001 degree, the same number of decimals), so a
/// side the solver left at 19.999999998 is 20. A measure that would round to 0 keeps its value.
pub(crate) fn without_noise(v: f64) -> f64 {
    debug_assert_eq!(solid_engine::SMALLEST_LENGTH, solid_engine::SMALLEST_ANGLE);
    match format!("{v:.6}").parse::<f64>() {
        Ok(rounded) if rounded != 0. || v == 0. => if rounded == 0. { 0. } else { rounded },
        _ => v,
    }
}

/// A dimension made from the geometry (a click with Dimension, a distance to a part's edge),
/// holding its measure [`without_noise`]. Relations and other constraints pass unchanged.
pub(crate) fn dimension_from_geometry(c: solid_engine::Constraint) -> solid_engine::Constraint {
    use solid_engine::Constraint::*;
    match c {
        Length(a, v) => Length(a, without_noise(v)),
        Distance(a, b, v) => Distance(a, b, without_noise(v)),
        DistanceToLine(a, b, v) => DistanceToLine(a, b, without_noise(v)),
        DistanceToRound(spec, v) => DistanceToRound(spec, without_noise(v)),
        DiameterToLine(a, b, v) => DiameterToLine(a, b, without_noise(v)),
        Diameter(a, v) => Diameter(a, without_noise(v)),
        Radius(a, v) => Radius(a, without_noise(v)),
        Angle(a, b, v) => Angle(a, b, without_noise(v)),
        other => other,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Name,
    PartName,
    Driving(ItemId, feature_dimensions::Driver),
    Size(usize),
    Position(usize),
    Rotation(usize),
    Outline(solid_model::OutlineId, usize),
    Point(u32, usize),
    Dimension(u32),
    AxisMeasure(u32),
    RoundMeasure(u32),
    Density,
    ExtrusionEnd,
}

fn fixed_extrusion_status(doc: &Document, id: ItemId, depth: String) -> String {
    let settings = doc.extrusion_settings(id).or_else(|| {
        doc.extrusion_settings(doc.parent_of(id)?).filter(|s| s.tool == id)
    });
    let tool = settings.map_or(id, |s| s.tool);
    let Some(solid_model::Kind::Extrude { sketch, .. }) = doc.item(tool).map(|i| &i.kind) else { return depth };
    if !doc.item(*sketch).is_some_and(|i| i.is_fixed_face_sketch()) { return depth; }
    let Some(s) = settings else { return format!("{depth}. Separate body"); };
    let Some(stock) = doc.item(s.stock) else { return depth };
    let effect = if s.mode == solid_model::CombineMode::Cut { "Cuts" } else { "Adds to" };
    format!("{depth}. {effect} {}", stock.name)
}

pub(super) fn stays(value: &str, holds: &str, reason: &str) -> String {
    let mut message = format!("{value}.");
    if !holds.is_empty() {
        message.push_str(&format!(" Related constraints: {holds}."));
    }
    if !reason.is_empty() {
        message.push(' ');
        message.push_str(reason);
    } else if holds.is_empty() {
        message.push_str(" The sketch cannot take that value.");
    }
    message
}

pub(crate) fn apply_field(doc: &mut Document, id: ItemId, field: Field, text: &str) -> String {
    if let Field::Driving(owner, driver) = field { return apply_field(doc, owner, driver.field(), text); }
    // A Revolve Cut's row edits its Revolve's Angle and Axis (decision N-093).
    if let (Field::Size(0 | 1), Some((_, tool))) = (field, doc.revolve_feature_inputs(id)) {
        return apply_field(doc, tool, field, text);
    }
    let Some(item) = doc.item(id) else { return "Object no longer exists".into() };
    let text = text.trim();
    if let Field::AxisMeasure(k) = field {
        let diameter = match text {
            "Radius" => false,
            "Diameter" => true,
            _ => return "Choose Radius or Diameter.".into(),
        };
        let message = match doc.sketch_set_axis_measure(id, k, diameter) {
            Ok(()) => doc.sketch_constraint_name(id, k).unwrap(),
            Err(reason) => reason,
        };
        return dimensions::with_state(doc, id, message);
    }
    if let Field::RoundMeasure(k) = field {
        let Some(measure) = solid_engine::RoundMeasure::ALL.into_iter().find(|mode| mode.label() == text) else {
            return "Choose Centre, Nearest side, or Farthest side.".into();
        };
        let message = match doc.sketch_set_round_measure(id, k, measure, without_noise) {
            Ok(()) => doc.sketch_constraint_name(id, k).unwrap(),
            Err(reason) => reason,
        };
        return dimensions::with_state(doc, id, message);
    }
    if matches!(field, Field::PartName) {
        return match doc.rename_part_row(id, text) {
            Ok(()) => format!("Renamed part to {}", text.trim()),
            Err(reason) => reason,
        };
    }
    if matches!(field, Field::ExtrusionEnd) {
        return extrusion_ends::edit_end(doc, id, text, None);
    }
    if matches!(field, Field::Name) {
        return match doc.rename_row(id, text) {
            Ok(()) => format!("Renamed to {}", text.trim()),
            Err(reason) => reason,
        };
    }
    if let Field::Outline(outline, i) = field {
        return features::edit_outline(doc, id, outline, i, text);
    }
    if let (Field::Size(1), solid_model::Kind::Revolve { sketch, .. }) = (field, &item.kind) {
        return features::edit_axis(doc, id, *sketch, text);
    }
    if let Field::Size(index) = field {
        if let solid_model::Kind::Rib {flipped,..} = item.kind {
            return match read_value(text,Quantity::Length) {
                Ok(t) if t > 0. => {doc.set_rib(id,t,flipped);format!("Thickness {} mm", field_number(t))}
                Ok(_) => "Rib thickness must be positive".into(), Err(e)=>e.message(text)
            };
        }
        if item.reference_plane().is_some() { return planes::edit(doc, id, index, text); }
        if matches!(item.kind, solid_model::Kind::Pattern { .. } | solid_model::Kind::Mirror { .. }) {
            return patterns::edit_size(doc, id, index, text);
        }
        if item.kind.is_modifier() {
            return finish::edit_size(doc, id, index, text, None);
        }
    }
    let quantity = match (field, &item.kind) {
        (Field::Density, _) => Quantity::Scalar,
        (Field::Size(1), solid_model::Kind::Combine { .. }) => Quantity::Length,
        (Field::Rotation(_), _) | (Field::Size(0), solid_model::Kind::Revolve { .. })
        | (Field::Size(1), solid_model::Kind::Extrude { .. }) => Quantity::Angle,
        (Field::Dimension(k), _) if features::sketch(doc, id).is_some_and(|sketch| {
            matches!(dimensions::lookup(&sketch.constraints, k), Some(solid_engine::Constraint::Angle(..)))
        }) => Quantity::Angle,
        _ => Quantity::Length,
    };
    let value = match read_value(text, quantity) {
        Ok(value) => value,
        Err(error) => {
            let message = error.message(text);
            if let Field::Dimension(k) = field {
                return dimensions::ask::receipt(doc, id, k, Some(&message));
            }
            return if matches!(field, Field::Point(..)) {
                dimensions::with_state(doc, id, message)
            } else {
                message
            };
        }
    };
    // A size in a receipt is the size as the panel's field shows it, by the field's own function
    // (smalls2 D.10: "Depth 20 mm" of a depth the field showed as 19.9996).
    let shown = field_number(value);
    match field {
        Field::Point(p, axis) => {
            let Some(mut target) = features::sketch(doc, id).and_then(|s| dimensions::lookup(&s.points, p)) else {
                return "Point no longer exists".into();
            };
            let old = field_number(target[axis]);
            target[axis] = value;
            let name = features::sketch(doc, id).unwrap().point_name(p);
            let result = if doc.sketch_state(id).is_some_and(|s| s.free_points.contains(&p)) {
                doc.sketch_point_field(id, p, target, |at| field_number(at[axis]) == field_number(value))
            } else {
                Err(format!("{name} is fully constrained"))
            };
            let sketch = features::sketch(doc, id).unwrap();
            let message = match result {
                Ok(became_path) => {
                    let [u, v] = dimensions::lookup(&sketch.points, p).unwrap().map(field_number);
                    let mut message = format!("{name} at ({u}, {v})");
                    if became_path {
                        message.push_str(". The outline is no longer a rectangle, so Width and Height are gone from Properties.");
                    }
                    message
                }
                Err(reason) => stays(
                    &format!("{name} {} stays {old} mm", ["U", "V"][axis]),
                    &sketch.field_holds(None, Some(p)), &reason,
                ),
            };
            dimensions::with_state(doc, id, message)
        }
        Field::Dimension(k) => {
            #[cfg(test)]
            dimension_edit::EDITS.set(dimension_edit::EDITS.get() + 1);
            sketch_timing::dimension();
            let refusal = doc.sketch_set_dimension(id, k, value).err();
            dimensions::ask::receipt(doc, id, k, refusal.as_deref())
        }
        Field::Size(i) => {
            if i == 1 && doc.extrusion_settings(id).is_some() {
                return match doc.set_extrusion_depth(id, value) {
                    // The words name the End that is set: a Mid Plane stays Mid Plane (N-090).
                    Ok(()) => fixed_extrusion_status(doc, id, format!("{} depth {} mm",
                        if doc.extrusion_settings(id).is_some_and(|s| s.both) { "Mid Plane" } else { "Blind" },
                        shown)),
                    Err(reason) => reason,
                };
            }
            if matches!(item.kind, solid_model::Kind::Extrude { .. }) {
                if i == 1 {
                    return match doc.set_extrude_draft(id, value) {
                        Ok(()) => qualified(format!("Draft {shown} degrees"), construction(&doc.item(id).unwrap().kind)),
                        Err(reason) => reason,
                    };
                }
                return match doc.set_extrusion_depth(id, value) {
                    Ok(()) => fixed_extrusion_status(doc, id, format!("Depth {shown} mm")),
                    Err(reason) => reason,
                };
            }
            if matches!(item.kind, solid_model::Kind::Revolve { .. }) {
                if value <= 0. || value > 360. {
                    return "Angle must be greater than zero and at most 360 degrees".into();
                }
                doc.set_revolve(id, value);
                return qualified(format!("Angle {shown} degrees"), construction(&doc.item(id).unwrap().kind));
            }
            let Some(primitive) = item.shape() else { return "A combination has no size fields".into() };
            let (caption, old) = primitive.params()[i];
            let Some(shape) = primitive.with_param(i, value) else {
                return format!("{caption} cannot be \"{text}\"; it stays {}", field_number(old));
            };
            doc.set_shape(id, shape);
            let words = format!("{caption} {shown} mm");
            if i < 2 { qualified(words, construction(&doc.item(id).unwrap().kind)) } else { words }
        }
        Field::Position(i) => {
            let mut p = item.position;
            p[i] = value;
            doc.set_position(id, p);
            format!("Position {} {shown} mm", ["X", "Y", "Z"][i])
        }
        Field::Rotation(i) => {
            let mut r = item.rotation;
            r[i] = value;
            doc.set_rotation(id, r);
            format!("Rotation {} {shown} degrees", ["X", "Y", "Z"][i])
        }
        Field::Density => {
            if value <= 0. { return "Density must be greater than zero".into(); }
            doc.set_density(id, value);
            format!("Density {shown} g/cm³")
        }
        Field::ExtrusionEnd | Field::Driving(..) | Field::Outline(..) | Field::Name | Field::PartName | Field::AxisMeasure(_) | Field::RoundMeasure(_) => unreachable!(),
    }
}

/// A submitted edit or a cancellation. An untouched control never
/// submits, so replay does not need its former display text.
#[derive(Clone)]
pub(crate) enum FieldExit {
    Return(String),
    Blur(String),
    Escape,
}

impl FieldExit {
    pub(crate) fn focuses_view(&self) -> bool {
        !matches!(self, Self::Blur(_))
    }

    pub(crate) fn finish_displayed(self, state: &mut State, id: ItemId, field: Field) -> Option<String> {
        if state.editor.as_ref().is_some_and(|editor| {
            matches!(field, Field::Position(_) | Field::Rotation(_))
                || editor.id != id && matches!(field, Field::Size(_) | Field::ExtrusionEnd)
        }) {
            return None;
        }
        // The editor's gate for every field (N-323): nothing is taken, the field shows again
        // what it showed.
        if !matches!(self, Self::Escape) {
            if let Some(words) = state.edit_refusal(crate::edit_gate::Input::Field(field)) { return Some(words.into()); }
        }
        if let (Field::Outline(..), Self::Return(text) | Self::Blur(text)) = (field, &self) {
            if state.already_solved(id, field, text) {
                return Some("Outline unchanged".into());
            }
            let before = state.doc.revision();
            let apply = |doc: &mut Document| apply_field(doc, id, field, text);
            let answer = match state.display_pose(id) {
                Some(pose) => state.doc.edit_on_part(id, Some(&pose), |doc| Ok(apply(doc))).unwrap_or_else(|e| e),
                None => apply(&mut state.doc),
            };
            if state.doc.revision() != before { state.remember_outline(id, field, text); }
            return Some(answer);
        }
        if matches!(field, Field::Point(..) | Field::Dimension(_) | Field::RoundMeasure(_)) {
            if let Some(pose) = state.display_pose(id) {
                return state
                    .doc
                    .edit_on_part(id, Some(&pose), |d| Ok(self.finish(d, id, field)))
                    .unwrap_or_else(Some);
            }
        }
        if let (Field::ExtrusionEnd, Self::Return(text) | Self::Blur(text)) = (field, &self) {
            return Some(extrusion_ends::edit_end(&mut state.doc, id, text, None));
        }
        if let (Field::Size(i @ 2..=3), Self::Return(text) | Self::Blur(text)) = (field, &self) {
            if state.doc.cylinder_hole(id).is_some() {
                let Some(guide) = state.cylinder_hole_guide(id) else {
                    return Some("Wait for the cylindrical Hole’s input before changing its position".into());
                };
                return finish::edit_cylinder_hole_position(&mut state.doc, id, i, text.trim(), guide.measured);
            }
        }
        self.finish_on_face(
            &mut state.doc,
            id,
            field,
            state.shown_hole_face.as_ref(),
            &mut state.hole_draft,
        )
    }

    pub(crate) fn finish_on_face(
        self,
        doc: &mut Document,
        id: ItemId,
        field: Field,
        face: Option<&finish::HoleFace>,
        draft: &mut Option<(ItemId, u64, [f64; 2])>,
    ) -> Option<String> {
        if matches!(self, Self::Escape) {
            *draft = None;
        }
        if let (Some(face), Field::Size(i @ (0..=1 | 4..=7)), Self::Return(text) | Self::Blur(text)) = (face, field, &self) {
            if matches!(doc.item(id)?.kind, solid_model::Kind::Hole { .. }) {
                return Some(finish::edit_size(doc, id, i, text.trim(), Some(&face.0)));
            }
        }
        if let (Field::Size(i @ 2..=3), Self::Return(text) | Self::Blur(text)) = (field, &self) {
            if let solid_model::Kind::Hole { at, sketch, .. } = doc.item(id)?.kind {
                if sketch.is_some() {
                    return Some("The holes are at the points of the sketch. Press Edit points to move them".into());
                }
                let Some(face) = face else {
                    return Some("Press Use Pick, then click the new flat face on the input to place the hole".into());
                };
                let value = match read_value(text.trim(), Quantity::Length) {
                    Ok(value) => value,
                    Err(error) => return Some(error.message(text)),
                };
                let edge_distances = doc.hole_edge_distances(id);
                if edge_distances.is_some() && value < 0. {
                    return Some("An edge distance must be zero or greater.".into());
                }
                let mut uv = draft
                    .filter(|(hole, rev, _)| *hole == id && *rev == doc.revision())
                    .map_or_else(
                        || edge_distances.unwrap_or_else(|| face.coordinates(at)),
                        |(_, _, uv)| uv,
                    );
                uv[i - 2] = value;
                let message = format!(
                    "{} {} mm",
                    (if edge_distances.is_some() {
                        ["Edge 1", "Edge 2"]
                    } else {
                        ["X", "Y"]
                    })[i - 2],
                    field_number(value)
                );
                if edge_distances.is_some() {
                    return Some(match face.0.at_edge_distances(&doc.item(id)?.pick_names, uv) {
                        Ok((pick, names)) => {
                            doc.begin_group();
                            doc.set_hole_pick(id, pick);
                            doc.set_pick_names(id, names);
                            doc.end_group();
                            *draft = None;
                            message
                        }
                        Err(err) => {
                            *draft = Some((id, doc.revision(), uv));
                            format!(
                                "{}. Edit the distances or press Escape to cancel.",
                                err.message.trim_end_matches('.')
                            )
                        }
                    });
                }
                return Some(match face.commit_offset(doc, id, uv, message) {
                    Ok(message) => {
                        *draft = None;
                        message
                    }
                    Err(_) => {
                        *draft = Some((id, doc.revision(), uv));
                        "Centre outside the face. Edit the other coordinate or press Escape to cancel.".into()
                    }
                });
            }
        }
        self.finish(doc, id, field)
    }

    pub(crate) fn finish(self, doc: &mut Document, id: ItemId, field: Field) -> Option<String> {
        match self {
            Self::Escape => Some("Edit cancelled".into()),
            Self::Return(text) | Self::Blur(text) => Some(apply_field(doc, id, field, &text)),
        }
    }
}

/// The status (decision N-137): the last command's own words (its receipt), then the health
/// of every part, then its own row's full count where the tree shows one (N-165), then what a
/// worker reported meanwhile. Each piece is a value, joined once when the status is written.
pub(crate) struct EditStatus {
    /// A refused tree click is not a selection. Keep its target only
    /// as long as this receipt stands, for a following support press.
    pub(crate) refused_hidden_row: Option<ItemId>,
    /// The document's revision when the receipt was written.
    pub(crate) revision: u64,
    pub(crate) answer: String,
    /// Earlier presses in this replay. Each retains its own answer.
    pub(crate) earlier: Vec<String>,
    /// A still pointer can finish this camera answer on the next draw.
    pub(crate) view_answer: Option<(usize, [f64; 2])>,
    /// The edit's addition about newly idle repeats survives a worker
    /// replacing the receipt's own words.
    pub(crate) idle_words: Option<String>,
    /// The receipt is an edit's (or Save's, Undo's, Redo's): it was written before the display
    /// had drawn its revision, or stands for that revision whatever the display has drawn.
    pub(crate) edit: bool,
    /// What the receipt itself says of a row, as values.
    pub(crate) holds: crate::health::Holds,
    /// The words of a tool the command left ("Fillet cancelled"), after the command's own.
    pub(crate) visit: Option<String>,
    /// Whose figures Properties shows for a failed selection.
    pub(crate) stock: Option<String>,
    pub(crate) health: Vec<crate::health::RowPiece>,
    /// The receipt's own row's full count, as the tree shows it (N-165, point 4).
    pub(crate) notices: Vec<String>,
    /// The selected row's own notice or failure, said after the receipt as a row's piece that
    /// the bar may leave out (N-283, ruling 3; `State::gesture_status`).
    pub(crate) row: Option<crate::selection::PickedRow>,
    /// What a worker reported after the receipt: a worker that stopped, a moved centreline.
    pub(crate) events: Vec<String>,
}

impl EditStatus {
    pub(crate) fn new(revision: u64, answer: String, edit: bool, holds: crate::health::Holds) -> Self {
        Self { revision, answer, refused_hidden_row: None, earlier: Vec::new(), view_answer: None, edit, holds, idle_words: None, visit: None, stock: None, health: Vec::new(), notices: Vec::new(), row: None, events: Vec::new() }
    }

    pub(crate) fn follows(&self) -> bool { !(self.health.is_empty() && self.notices.is_empty() && self.events.is_empty()) }

    /// The receipt as said: the command's words, and Delete's hint while nothing follows them.
    pub(crate) fn receipt(&self) -> String {
        let last = self.last_answer();
        if self.earlier.is_empty() { return last; }
        refresh::join_status(&self.earlier.iter().chain([&last]).collect::<Vec<_>>())
    }

    pub(crate) fn last_answer(&self) -> String {
        let hint = (self.holds.hint && !self.follows()).then_some(crate::health::DELETE_HINT);
        refresh::join_status(&[Some(self.answer.as_str()), self.idle_words.as_deref(), hint, self.visit.as_deref(), self.stock.as_deref()].into_iter().flatten().collect::<Vec<_>>())
    }

    pub(crate) fn message(&self) -> String {
        let receipt = self.receipt();
        let pieces: Vec<&str> = std::iter::once(receipt.as_str()).chain(self.row.iter().map(|r| r.piece.words.as_str()))
            .chain(self.row.as_ref().and_then(|r| r.prompt)).chain(self.health.iter().map(|p| p.words.as_str()))
            .chain(self.notices.iter().map(String::as_str)).chain(self.events.iter().map(String::as_str)).collect();
        refresh::join_status(&pieces)
    }
}

#[cfg(test)]
mod tests;
