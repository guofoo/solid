//! Command-first dimension gestures use the same constraints as selected operands.
use super::*;

pub(crate) const TOOL_HINT: &str = "Dimension: click a curve for size or a point for distance. Pick support edges in pairs, or one edge then empty space for length.";

pub(super) fn parallel_distance(g: &SketchGeometry, picks: &[Pick]) -> Option<Vec<Constraint>> {
    let [Pick::Curve(a), Pick::Curve(b)] = *picks else {
        return None;
    };
    let Curve::Line {
        a: first,
        b: second,
    } = lookup(&g.curves, a)?
    else {
        return None;
    };
    let Curve::Line {
        a: third,
        b: fourth,
    } = lookup(&g.curves, b)?
    else {
        return None;
    };
    let p = point(g, first);
    let edge = [point(g, third), point(g, fourth)];
    let u = sub(point(g, second), p);
    let v = sub(edge[1], edge[0]);
    if a == b || cross(u, v).abs() > 1e-8 * length(u) * length(v) {
        return None;
    }
    Some(vec![
        Constraint::DistanceToLine(first, b, length(sub(p, foot(p, edge)))),
        Constraint::Parallel(a, b),
    ])
}

pub(super) fn axis_relation(
    cmd: Command,
    g: &SketchGeometry,
    picks: &[Pick],
    axis: usize,
) -> Result<Vec<Constraint>, String> {
    let Pick::Curve(line) = picks[axis] else {
        return Err(cmd.need().into());
    };
    let others = picks
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| *i != axis)
        .map(|(_, pick)| pick);
    if let [_, _] = picks {
        if let Some(Pick::Point(id)) = others.clone().next() {
            return Ok(vec![Constraint::PointOn(id, line)]);
        }
    }
    if picks.len() == 1 {
        return Err("The selected axis is fixed".into());
    }
    others
        .map(|pick| match pick {
            Pick::Curve(other) if matches!(lookup(&g.curves, other), Some(Curve::Line { .. })) => {
                Ok(Constraint::Parallel(other, line))
            }
            _ => Err(cmd.need().into()),
        })
        .collect()
}

impl State {
    pub(crate) fn dimension_click(
        &mut self,
        pick: Option<Pick>,
        plane: Option<(P2, f64)>,
        datum: Option<Pick>,
        pair: bool,
    ) -> String {
        let Some(e) = &mut self.editor else {
            return "Edit a sketch first".into();
        };
        if matches!(e.picked.as_slice(), [Pick::Label(_)]) {
            e.picked.clear();
        }
        let previous = e.source_picks.clone();
        let converted = matches!(pick, Some(Pick::Curve(curve)) if
            features::sketch(&self.doc, e.id).is_some_and(|s| s.is_part_curve(curve)));
        // The support edge gets the pick where it coincides with an axis or its own conversion.
        let support = if converted || pick.is_none() && datum != Some(Pick::Datum(SketchDatum::Origin)) {
            plane.and_then(|(at, reach)| self.pick_source_at(at, reach, true, false))
        } else {
            None
        };
        if let Some(message) = support {
            let e = self.editor.as_mut().unwrap();
            if e.source_picks.len() < previous.len() {
                e.source_picks = previous;
                return "Dimension: pick a different support edge or click empty space for its length.".into();
            }
            if e.source_picks.len() == previous.len() {
                return message;
            }
            if e.picked.is_empty() && e.source_picks.len() == 1 && (pair ||
                matches!(e.source_picks[0].curve, Some(solid_engine::ProjectedCurve::Line { .. })))
            {
                return "Dimension: click a sketch point, a parallel edge, or empty space for length.".into();
            }
            if e.picked.is_empty() && e.source_picks.len() == 2 {
                if let Err(reason) = part_sketch::support_gap(&e.source_picks[0], &e.source_picks[1]) {
                    e.source_picks.truncate(1);
                    return reason.into();
                }
            }
        } else if let Some(pick) = prefer_point(pick, datum) {
            let e = self.editor.as_mut().unwrap();
            if e.picked.contains(&pick) {
                return "Dimension: click a different point or line".into();
            }
            e.picked.push(pick);
        } else if !self.editor.as_ref().is_some_and(|e| e.picked.is_empty() && e.source_picks.len() == 1) {
            if self.editor.as_ref().is_some_and(|e| self.doc.item(e.id).is_some_and(|i| i.is_fixed_face_sketch())) {
                return part_sketch::FIXED.into();
            }
            return TOOL_HINT.into();
        }
        let e = self.editor.as_ref().unwrap();
        if e.picked.is_empty() && e.source_picks.is_empty() {
            return TOOL_HINT.into();
        }
        if matches!(
            e.picked.as_slice(),
            [Pick::Point(_) | Pick::Datum(SketchDatum::Origin)]
        ) && e.source_picks.is_empty()
        {
            return "Dimension: click another point, a line or a support edge".into();
        }
        if matches!(
            e.picked.as_slice(),
            [Pick::Datum(
                SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis
            )]
        ) && e.source_picks.is_empty()
        {
            return "Dimension: click a point or line".into();
        }
        if pair && e.source_picks.is_empty() {
            if let [Pick::Curve(id)] = e.picked.as_slice() {
                if self
                    .display_geometry(e.id)
                    .is_some_and(|g| matches!(lookup(&g.curves, *id), Some(Curve::Line { .. })))
                {
                    return "Dimension: click the second line, a point or a support edge".into();
                }
            }
        }
        let msg = self.constrain_picked(Command::Dimension);
        let e = self.editor.as_mut().unwrap();
        if !matches!(e.picked.as_slice(), [Pick::Label(_)]) {
            e.picked.clear();
            e.source_picks.clear();
        }
        msg
    }
}

impl App {
    pub(crate) fn dimension_at(&mut self, cx: &mut Cx, projection: &solid_viewport::view::SketchProjection, at: P2, pair: bool) {
        let pick = self
            .s
            .editor
            .as_ref()
            .and_then(|e| self.s.pick_geometry(e.id))
            .and_then(|g| hit_projected(&g, at, |p| projection.project(p)));
        let revision = self.s.doc.revision();
        let datum = hit_datum(at, 8., |p| projection.project(p));
        let message = self
            .s
            .dimension_click(pick, projection.hit(at), datum, pair);
        self.status(cx, &message);
        self.document_changed(cx);
        self.dimension_value_focus = revision != self.s.doc.revision();
    }

    pub(crate) fn focus_dimension_value(&mut self, cx: &mut Cx) {
        self.dimension_value_focus = false;
        if !self.s.editor.as_ref().is_some_and(|e| {
            matches!(e.picked.as_slice(), [Pick::Label(k)] if features::sketch(&self.s.doc,e.id)
                .and_then(|sk| lookup(&sk.constraints,*k).map(|c| value(c).is_some() && !sk.is_reference_dimension(c))) == Some(true))
        }) {
            return;
        }
        // A Value row that was hidden until this click has a key-focus area after drawing.
        let input = self.ui.text_input(cx, ids!(param0));
        input.take_key_focus_from_user(cx);
        if let Some(mut field) = input.borrow_mut() {
            field.select_all(cx);
        };
    }

    pub(crate) fn cancel_dimension_tool(&mut self, cx: &mut Cx) -> bool {
        if self
            .s
            .editor
            .as_ref()
            .is_none_or(|e| e.drawing.tool != SketchTool::Dimension)
        {
            return false;
        }
        self.sketch_command(cx, SketchCommand::Tool(SketchTool::Pick));
        self.status(cx, "Dimension cancelled");
        true
    }
}
