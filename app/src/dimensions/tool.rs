//! Command-first dimension gestures use the same constraints as selected operands.
use super::*;
use solid_model::RevolveAxis;

pub(crate) const TOOL_HINT: &str = "Dimension: click a round curve for size, or pick a point or line for distance or angle. Click a line then empty space for length.";
/// The first words of a Dimension click that lands on nothing it can measure (sketch9).
pub(crate) const MISSED: &str = "Nothing to dimension here.";

/// Law 8 of N-357: one function decides what the picks measure, for the tool and for picks then
/// the command: two parallel lines measure their gap (with the Parallel that keeps it one).
pub(super) fn dimension_kind(cmd: Command, g: &SketchGeometry, picks: &[Pick]) -> Result<Vec<Constraint>, String> {
    let between = (cmd == Command::Dimension).then(|| parallel_distance(g, picks)).flatten();
    between.map_or_else(|| cmd.constraints(g, picks), Ok)
}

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

struct AxisPlacement {
    point: u32,
    guide: Pick,
    line: Option<u32>,
    axis: [P2; 2],
}

impl State {
    fn axis_placement(&self) -> Option<AxisPlacement> {
        let e = self.editor.as_ref()?;
        let [source, guide] = *e.picked.as_slice() else { return None };
        let sketch = features::sketch(&self.doc, e.id)?;
        let axis = match guide {
            Pick::Datum(SketchDatum::HorizontalAxis) => RevolveAxis::Horizontal,
            Pick::Datum(SketchDatum::VerticalAxis) => RevolveAxis::Vertical,
            Pick::Curve(id) => self.doc.revolve_axis_named(e.id, Some(id)),
            _ => return None,
        };
        if !self.doc.is_axis_dimension_guide(e.id, axis) || !e.source_picks.is_empty() { return None; }
        let g = self.display_geometry(e.id)?;
        let axis = match axis {
            RevolveAxis::Line(curve) => {
                let Curve::Line { a, b } = lookup(&g.curves, curve)? else { return None };
                [lookup(&g.points, a)?, lookup(&g.points, b)?]
            }
            axis => self.doc.revolve_axis_line(e.id, axis).ok()?,
        };
        let (point, line) = match source {
            Pick::Point(p) if !sketch.is_datum_point(p) => (p, None),
            Pick::Curve(c) if !sketch.is_construction(c) => {
                (g.axis_dimension_endpoint(c, axis)?, Some(c))
            }
            _ => return None,
        };
        Some(AxisPlacement { point, guide, line, axis })
    }

    fn place_axis_dimension(&mut self, place: AxisPlacement, label: P2) -> String {
        let id = self.editor.as_ref().unwrap().id;
        let g = self.display_geometry(id).unwrap();
        let Some((radius, diameter)) = g.axis_dimension_measure(place.point, place.axis, label) else {
            return "Pick a point or a parallel line and a centreline.".into();
        };
        let value = crate::fields::without_noise(if diameter { radius * 2. } else { radius });
        let pose = self.display_pose(id);
        let added = self.doc.edit_on_part(id, pose.as_deref(), |doc| {
            let Pick::Curve(axis) = place.guide.materialize(doc, id)? else { return Err("Pick a centreline.".into()); };
            let c = if diameter { Constraint::DiameterToLine(place.point, axis, value) }
                else { Constraint::DistanceToLine(place.point, axis, value) };
            doc.sketch_constrain_dimension(id, c, place.line.map(|line| (line, axis)))
        });
        let message = match added {
            Ok(label) => {
                self.editor.as_mut().unwrap().picked = vec![Pick::Label(label)];
                self.doc.sketch_constraint_name(id, label).unwrap()
            }
            Err(reason) => {
                self.editor.as_mut().unwrap().picked.clear();
                reason
            }
        };
        with_state(&self.doc, id, message)
    }

    pub(crate) fn dimension_click(
        &mut self,
        pick: Option<Pick>,
        plane: Option<(P2, f64)>,
        datum: Option<Pick>,
        _additive: bool,
    ) -> String {
        if let Some(place) = self.axis_placement() {
            return plane.map_or_else(|| "Click to place the label, across the axis for Diameter or on the near side for Radius.".into(),
                |(at, _)| self.place_axis_dimension(place, at));
        }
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
                return "Dimension: pick a different support edge or click empty space to measure this one.".into();
            }
            if e.source_picks.len() == previous.len() {
                return message;
            }
            if e.picked.is_empty() && e.source_picks.len() == 1 {
                return match e.source_picks[0].curve {
                    Some(solid_engine::ProjectedCurve::Line { .. }) =>
                        "Dimension: click a sketch point, a parallel edge, or empty space for length.".into(),
                    Some(_) => "Dimension: click another round edge for a centre distance, a sketch point or line, or empty space for size.".into(),
                    None => {
                        e.source_picks.clear();
                        solid_engine::ProjectedEdge::round_dimension_refusal().into()
                    }
                };
            }
            if e.picked.is_empty() && e.source_picks.len() == 2 {
                if let Err(reason) = e.source_picks[0].dimension_gap(&e.source_picks[1]) {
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
        } else {
            let e = self.editor.as_ref().unwrap();
            let line = matches!(e.picked.as_slice(), [Pick::Curve(id)] if self.display_geometry(e.id)
                .is_some_and(|g| matches!(lookup(&g.curves, *id), Some(Curve::Line { .. }))));
            if line || e.picked.is_empty() && e.source_picks.len() == 1 {
                return self.finish_dimension_picks();
            }
            if self.doc.item(e.id).is_some_and(|i| i.is_fixed_face_sketch()) {
                return part_sketch::FIXED.into();
            }
            // A click that picks nothing says so, and what the tool wants next (sketch9).
            let wanted = match e.picked.as_slice() {
                [Pick::Point(_) | Pick::Datum(SketchDatum::Origin)] => "Dimension: click another point, a line or a support edge",
                [Pick::Datum(SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis)] => "Dimension: click a point or line",
                _ => TOOL_HINT,
            };
            return format!("{MISSED} {wanted}");
        }
        if self.axis_placement().is_some() {
            return "Click to place the label, across the axis for Diameter or on the near side for Radius. Change it with Measure as.".into();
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
        if e.source_picks.is_empty() {
            if let [Pick::Curve(id)] = e.picked.as_slice() {
                if self
                    .display_geometry(e.id)
                    .is_some_and(|g| matches!(lookup(&g.curves, *id), Some(Curve::Line { .. })))
                {
                    return "Dimension: click another line, a point, a support edge or empty space for length.".into();
                }
            }
        }
        self.finish_dimension_picks()
    }

    fn finish_dimension_picks(&mut self) -> String {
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
    pub(crate) fn dimension_at(&mut self, cx: &mut Cx, projection: &impl super::Projects, at: P2, on_label: bool) {
        let pick = self
            .s
            .editor
            .as_ref()
            .and_then(|e| self.s.pick_geometry(e.id))
            .and_then(|g| hit_projected(&g, at, |p| projection.project(p)));
        let revision = self.s.doc.revision();
        let datum = hit_datum_projected(at, |p| projection.project(p));
        let receipt = self.click_receipt(if on_label {
            ask::Click::LabelOnce
        } else if pick.is_some() || datum.is_some() {
            ask::Click::Curve
        } else {
            ask::Click::Empty
        });
        let message = self
            .s
            .dimension_click(pick, projection.hit(at), datum, false);
        self.status(cx, &message);
        self.document_changed(cx);
        if revision != self.s.doc.revision() { self.open_ask(cx, receipt); }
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
