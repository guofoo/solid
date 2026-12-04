//! Sketch-local copies operate on the ordered picks in the active sketch.
use super::*;
use dimensions::Pick;
use solid_model::{SketchPatternLayout, SketchPatternMember, SketchRowDirection};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyTool {
    Mirror,
    Row,
    Ring,
    Offset,
}

impl CopyTool {
    fn hint(self) -> &'static str {
        match self {
            Self::Offset => "Pick a chain. Enter a signed distance in Size, positive outside a loop or to the left of a path, then press Return",
            Self::Mirror => "Pick curves or free-standing points, then pick a sketch axis or centreline, or pick a straight mirror line last",
            Self::Row => "Pick curves to copy or free-standing points, then choose Apply Row. For Line, pick the direction line last",
            Self::Ring => "Pick curves or free-standing points, then pick the origin or a curve point as the centre. Choose Apply Ring",
        }
    }
}

mod panel;

#[derive(Clone, Copy)]
enum CopyInput<'a> {
    Size(&'a str),
    RowFields { count: &'a str, spacing: &'a str, direction: &'a str, second: usize, second_spacing: f64 },
}

impl<'a> CopyInput<'a> {
    fn row(self) -> Result<(usize, f64, &'a str), String> {
        match self {
            Self::RowFields { count, spacing, direction, .. } => {
                let count = read_value(count, Quantity::Count)
                    .map_err(|e| e.explain(count, || "Count must be a whole number from 2 to 200".into()))?;
                let spacing = read_value(spacing, Quantity::Length)
                    .map_err(|e| e.explain(spacing, || "Enter a length for Spacing".into()))?;
                Ok((count as usize, spacing, direction.trim()))
            }
            Self::Size(text) => {
                let hint = "Enter a whole count, spacing and direction, for example 5 8 X or 5, 8, X";
                let text = text.trim();
                let at = text.rfind(|c: char| c == ',' || c.is_whitespace()).ok_or(hint)?;
                let (prefix, end) = text.split_at(at);
                let (values, axis) = if let Some(axis) = end.strip_prefix(',') {
                    (prefix, axis)
                } else {
                    (prefix.trim_end().strip_suffix(',').unwrap_or(prefix), end.trim())
                };
                let [count, spacing] = field_number::read_pair(values, Quantity::Count, Quantity::Length, hint)?;
                Ok((count as usize, spacing, axis))
            }
        }
    }
}

impl State {
    pub fn copy_sketch_picks(&mut self, tool: CopyTool, size: &str) -> String {
        self.apply_copy(tool, CopyInput::Size(size))
    }

    pub fn offset_picked_chain(&mut self, size: &str) -> String {
        let e = self.editor.as_mut().unwrap();
        let [Pick::Curve(curve)] = e.picked[..] else {
            return "Click a drawing curve to offset its chain.".into();
        };
        let curves = match features::sketch(&self.doc, e.id).unwrap().offset_chain(curve) {
            Ok(curves) => curves,
            Err(reason) => return reason.into(),
        };
        e.picked = curves.into_iter().map(Pick::Curve).collect();
        let message = self.copy_sketch_picks(CopyTool::Offset, size);
        self.editor.as_mut().unwrap().picked = vec![Pick::Curve(curve)];
        message
    }

    fn apply_copy(&mut self, tool: CopyTool, input: CopyInput<'_>) -> String {
        let pose = self.editor.as_ref().and_then(|e| self.display_pose(e.id));
        let Some(e) = self.editor.as_mut() else {
            return tool.hint().into();
        };
        e.drawing.choose(SketchTool::Pick);
        e.pending_copy = (!matches!(tool, CopyTool::Mirror)).then_some(tool);
        let number = |s: &str, q| read_value(s, q).map_err(|err| err.explain(s, || tool.hint().into()));
        let copy = |doc: &mut Document| {
            let mut curves = Vec::new();
            let mut points = Vec::new();
            for &pick in &e.picked {
                let pick = match (tool, pick) {
                    (CopyTool::Row, Pick::Datum(solid_model::SketchDatum::Origin)) =>
                        return Err("The origin is a datum. Pick a free-standing point or curve to copy.".into()),
                    (CopyTool::Mirror, Pick::Datum(_)) | (CopyTool::Ring, Pick::Datum(solid_model::SketchDatum::Origin)) =>
                        pick.materialize(doc, e.id)?,
                    _ => pick,
                };
                match pick {
                    Pick::Curve(id) => curves.push(id),
                    Pick::Point(id) => points.push(id),
                    _ => return Err(tool.hint().into()),
                }
            }
            let members = |curves: Vec<_>, points: Vec<_>| {
                curves.into_iter().map(SketchPatternMember::Curve)
                    .chain(points.into_iter().map(SketchPatternMember::Point)).collect::<Vec<_>>()
            };
            let curve_copies = |result: Result<Vec<u32>, String>| {
                result.map(|ids| ids.into_iter().map(SketchPatternMember::Curve).collect::<Vec<_>>())
            };
            match (tool, input) {
                (CopyTool::Offset, CopyInput::Size(size)) if points.is_empty() => {
                    curve_copies(doc.sketch_offset(e.id, &curves, number(size, Quantity::Length)?))
                }
                (CopyTool::Mirror, _) if !curves.is_empty() => {
                    let sk = features::sketch(doc, e.id).unwrap();
                    let mut axes = curves.iter().copied().filter(|&id| sk.is_construction(id));
                    let axis = match (axes.next(), axes.next()) {
                        (None, _) => curves.pop().unwrap(),
                        (Some(axis), None) => { curves.retain(|&id| id != axis); axis }
                        _ => return Err("Pick one mirror axis".into()),
                    };
                    doc.sketch_mirror_members(e.id, &members(curves, points), axis)
                }
                (CopyTool::Row, _) => {
                    let (count, spacing, axis) = input.row()?;
                    let direction = match axis.to_ascii_lowercase().as_str() {
                        "x" => SketchRowDirection::X,
                        "y" => SketchRowDirection::Y,
                        "line" if curves.len() > 1 || !curves.is_empty() && !points.is_empty() => {
                            let Some(Pick::Curve(last)) = e.picked.last() else {
                                return Err("Pick the direction line last, after the points or curves to copy".into());
                            };
                            debug_assert_eq!(curves.last(), Some(last));
                            SketchRowDirection::Line(curves.pop().unwrap())
                        }
                        "line" => return Err("Pick the direction line last, after the points or curves to copy".into()),
                        _ => return Err("Enter X, Y or Line for the row direction".into()),
                    };
                    let (second, second_spacing) = match input {
                        CopyInput::RowFields { second: count, second_spacing, .. } => (count, second_spacing),
                        CopyInput::Size(_) => (1, 10.),
                    };
                    doc.create_sketch_pattern_members(e.id, &members(curves, points), SketchPatternLayout::Row {
                        direction, count: [count, second], spacing: [spacing, second_spacing],
                    })
                }
                (CopyTool::Ring, CopyInput::Size(size)) if !points.is_empty() => {
                    let count = read_value(size, Quantity::Count)
                        .map_err(|e| e.explain(size, || "Count must be a whole number from 2 to 200".into()))?;
                    let sk = features::sketch(doc, e.id).unwrap();
                    let centre = points.iter().position(|&p| sk.is_datum_point(p)).unwrap_or(points.len() - 1);
                    let pivot = points.remove(centre);
                    doc.create_sketch_pattern_members(e.id, &members(curves, points), SketchPatternLayout::Ring { count: count as usize, pivot })
                }
                _ => Err(tool.hint().into()),
            }
        };
        let result = if pose.is_some() || e.picked.iter().any(|pick| matches!(pick, Pick::Datum(_))) {
            self.doc.edit_on_part(e.id, pose.as_deref(), copy)
        } else {
            copy(&mut self.doc)
        };
        match result {
            Ok(new) => {
                e.pending_copy = None;
                e.picked = new.iter().copied().map(member_pick).collect();
                let points = new.iter().filter(|m| matches!(m, SketchPatternMember::Point(_))).count();
                let curves = new.len() - points;
                let label = |number, name| format!("{number} {name}{}", if number == 1 { "" } else { "s" });
                let members = match (curves, points) {
                    (_, 0) => label(curves, "linked sketch curve"),
                    (0, _) => label(points, "linked sketch point"),
                    _ => format!("{} and {}", label(curves, "linked sketch curve"), label(points, "linked sketch point")),
                };
                format!("Created {members}")
            }
            Err(message) => message,
        }
    }
}

fn member_pick(member: SketchPatternMember) -> Pick {
    match member {
        SketchPatternMember::Point(p) => Pick::Point(p),
        SketchPatternMember::Curve(c) => Pick::Curve(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::{Outline, Plane};

    fn selected_circle() -> (State, ItemId) {
        let mut state = State::default();
        state.new_sketch(Plane::Xy);
        let sketch = state.editor.as_ref().unwrap().id;
        state.doc.sketch_add(sketch, Outline::Circle { center: [16., 10.], radius: 2. }).unwrap();
        state.editor.as_mut().unwrap().picked = vec![Pick::Curve(1)];
        (state, sketch)
    }

    #[test]
    fn row_entries_accept_spaces_commas_expressions_and_units() {
        for input in ["5 8 X", "5, 8, X", "(2 + 3) 0.8 cm y", "2 + 3, 4 * 2 mm, Y"] {
            let (mut state, _) = selected_circle();
            assert_eq!(state.copy_sketch_picks(CopyTool::Row, input), "Created 4 linked sketch curves", "{input}");
        }
        for input in ["5,,8,X", "5,8,,X", "5, 8, , X", "5 X", "5 8 Z", "2.5 8 X", "5 8 X extra", "5 8 Line"] {
            let (mut state, _) = selected_circle();
            let rev = state.doc.revision();
            let why = state.copy_sketch_picks(CopyTool::Row, input);
            assert!(!why.is_empty() && !why.starts_with("Created"), "{input}: {why}");
            assert_eq!(state.doc.revision(), rev);
        }
    }

    #[test]
    fn mirror_uses_either_sketch_axis_with_one_undo_and_no_datum_left_on_refusal() {
        use solid_model::SketchDatum::*;
        for (axis, at) in [(HorizontalAxis, [16., -10.]), (VerticalAxis, [-16., 10.])] {
            let (mut state, id) = selected_circle();
            let before = state.doc.to_json();
            state.editor.as_mut().unwrap().picked = vec![Pick::Datum(axis), Pick::Curve(1)];
            assert_eq!(state.copy_sketch_picks(CopyTool::Mirror, ""), "Created 1 linked sketch curve");
            let [Pick::Curve(copy)] = state.editor.as_ref().unwrap().picked[..] else { panic!() };
            let g = state.doc.sketch_geometry(id).unwrap();
            let center = dimensions::lookup(&g.curves, copy).unwrap().center().unwrap();
            assert_eq!(dimensions::lookup(&g.points, center), Some(at));
            assert_eq!(state.doc.undo_description().as_deref(), Some("Sketch Mirror"));
            let saved = state.doc.to_json();
            assert_eq!(Document::from_json(&saved).unwrap().to_json(), saved);
            state.doc.undo();
            assert_eq!(state.doc.items(), Document::from_json(&before).unwrap().items());
            let rev = state.doc.revision();
            for picks in [vec![Pick::Datum(axis)], vec![Pick::Curve(1), Pick::Datum(Origin)],
                          vec![Pick::Curve(1), Pick::Datum(HorizontalAxis), Pick::Datum(VerticalAxis)]] {
                state.editor.as_mut().unwrap().picked = picks;
                assert!(!state.copy_sketch_picks(CopyTool::Mirror, "").starts_with("Created"));
                assert_eq!(state.doc.revision(), rev);
            }
        }
    }

    #[test]
    fn mirror_uses_the_last_drawing_line_and_refuses_a_round_as_the_last_pick() {
        let (mut state, id) = selected_circle();
        let line = state.doc.sketch_add_path(id, [2., 2.], &[solid_engine::Segment::Line { to: [9., 9.] }], &[]).unwrap()[0];
        for (i, picks) in [vec![Pick::Curve(line)], vec![Pick::Curve(line), Pick::Curve(1)]].into_iter().enumerate() {
            let rev = state.doc.revision();
            state.editor.as_mut().unwrap().picked = picks;
            let why = state.copy_sketch_picks(CopyTool::Mirror, "");
            assert!(!why.starts_with("Created"));
            // A round picked last is refused as a mirror line, not as a row's direction.
            if i == 1 {
                assert!(why.contains("straight line last") && !why.contains("direction"), "{why}");
            }
            assert_eq!(state.doc.revision(), rev);
        }
        state.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), Pick::Curve(line)];
        assert_eq!(state.copy_sketch_picks(CopyTool::Mirror, ""), "Created 1 linked sketch curve");
        let g = state.doc.sketch_geometry(id).unwrap();
        assert!(g.points.iter().any(|(_, [x, y])| (x-10.).abs()<1e-9 && (y-16.).abs()<1e-9));
        assert!(!features::sketch(&state.doc, id).unwrap().is_construction(line));
    }

    #[test]
    fn coordinate_pairs_accept_spaces_including_on_both_sides_of_an_arc() {
        let spaced = "0 0; 1 cm 0; 15 3 ~ 12 6; 0 6";
        let comma = "0,0; 10,0; 15,3 ~ 12,6; 0,6";
        assert_eq!(sketch_tools::parse_path(spaced), sketch_tools::parse_path(comma));
    }
}

#[cfg(test)]
mod panel_tests;
