//! Sketch-local copies use the active picks and the sketch toolbar's Size field.
use super::*;
use dimensions::Pick;
use solid_model::SketchRowDirection;

#[derive(Clone, Copy, Debug)]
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
            Self::Mirror => "Pick curves and one centreline, then press Sketch Mirror",
            Self::Row => "Pick curves. Enter count, spacing, X or Y in Size and press Return. For Line, pick the direction line last",
            Self::Ring => "Pick curves and a centre point. Enter the count in Size and press Return",
        }
    }
}

impl State {
    pub fn copy_sketch_picks(&mut self, tool: CopyTool, size: &str) -> String {
        let pose = self.editor.as_ref().and_then(|e| self.display_pose(e.id));
        let Some(e) = self.editor.as_mut() else {
            return tool.hint().into();
        };
        e.drawing.choose(SketchTool::Pick);
        e.pending_copy = (!matches!(tool, CopyTool::Mirror)).then_some(tool);
        let mut curves = Vec::new();
        let mut points = Vec::new();
        for pick in &e.picked {
            match *pick {
                Pick::Curve(id) => curves.push(id),
                Pick::Point(id) => points.push(id),
                Pick::Label(_) | Pick::Datum(_) => return tool.hint().into(),
            }
        }
        if curves.is_empty() {
            return tool.hint().into();
        }
        let number = |s: &str, q| read_value(s, q).map_err(|err| err.explain(s, || tool.hint().into()));
        let mut copy = |doc: &mut Document| match tool {
            CopyTool::Offset if points.is_empty() => {
                doc.sketch_offset(e.id, &curves, number(size, Quantity::Length)?)
            }
            CopyTool::Mirror if points.is_empty() => {
                let sk = features::sketch(doc, e.id).unwrap();
                let axes: Vec<_> = curves.iter().copied().filter(|&id| sk.is_construction(id)).collect();
                let [axis] = axes[..] else {
                    return Err(tool.hint().into());
                };
                curves.retain(|&id| id != axis);
                doc.sketch_mirror(e.id, &curves, axis)
            }
            CopyTool::Row if points.is_empty() => {
                let hint = "Enter a whole count, spacing and direction, for example 5 8 X or 5, 8, X";
                let text = size.trim();
                let at = text.rfind(|c: char| c == ',' || c.is_whitespace()).ok_or(hint)?;
                let (prefix, end) = text.split_at(at);
                let (values, axis) = if let Some(axis) = end.strip_prefix(',') {
                    (prefix, axis)
                } else {
                    (prefix.trim_end().strip_suffix(',').unwrap_or(prefix), end.trim())
                };
                let [count, spacing] = field_number::read_pair(values, Quantity::Count, Quantity::Length, hint)?;
                let direction = match axis.to_ascii_lowercase().as_str() {
                    "x" => SketchRowDirection::X,
                    "y" => SketchRowDirection::Y,
                    "line" if curves.len() > 1 => SketchRowDirection::Line(curves.pop().unwrap()),
                    "line" => return Err("Pick the direction line last, after the curves to copy".into()),
                    _ => return Err("Enter X, Y or Line for the row direction".into()),
                };
                doc.sketch_row(
                    e.id,
                    &curves,
                    count as usize,
                    spacing,
                    direction,
                )
            }
            CopyTool::Ring if points.len() == 1 => {
                doc
                    .sketch_ring(e.id, &curves, number(size, Quantity::Count)? as usize, points[0])
            }
            _ => Err(tool.hint().into()),
        };
        let result = match pose {
            Some(g) => self.doc.edit_on_part(e.id, Some(&g), copy),
            None => copy(&mut self.doc),
        };
        match result {
            Ok(new) => {
                e.pending_copy = None;
                e.picked = new.iter().map(|&id| Pick::Curve(id)).collect();
                format!(
                    "Created {} linked sketch curve{}",
                    new.len(),
                    if new.len() == 1 { "" } else { "s" }
                )
            }
            Err(message) => message,
        }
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
    fn coordinate_pairs_accept_spaces_including_on_both_sides_of_an_arc() {
        let spaced = "0 0; 1 cm 0; 15 3 ~ 12 6; 0 6";
        let comma = "0,0; 10,0; 15,3 ~ 12,6; 0,6";
        assert_eq!(sketch_tools::parse_path(spaced), sketch_tools::parse_path(comma));
    }
}
