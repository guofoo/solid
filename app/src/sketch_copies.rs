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
                let fields: Vec<_> = size.split(',').map(str::trim).collect();
                let [count, spacing, axis] = fields[..] else {
                    return Err(tool.hint().into());
                };
                let direction = match axis.to_ascii_lowercase().as_str() {
                    "x" => SketchRowDirection::X,
                    "y" => SketchRowDirection::Y,
                    "line" if curves.len() > 1 => SketchRowDirection::Line(curves.pop().unwrap()),
                    _ => return Err(tool.hint().into()),
                };
                doc.sketch_row(
                    e.id,
                    &curves,
                    number(count, Quantity::Count)? as usize,
                    number(spacing, Quantity::Length)?,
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
