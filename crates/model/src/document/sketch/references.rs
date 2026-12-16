//! External curves have ordinary sketch ids. Their exact source names follow the face name in the item.
use super::*;
use solid_engine::{PickName, ProjectedCurve, ProjectedEdge, ReferenceSketch, RoundDistance, RoundDistanceFrom, RoundMeasure};

impl Sketch {
    pub(super) fn round_distance_label(&self, spec: RoundDistance, value: f64, rim: &str) -> String {
        let from = match spec.from {
            RoundDistanceFrom::Point(p) => self.point_name(p),
            RoundDistanceFrom::Line(line) => self.curve_name(line).unwrap_or_else(|| format!("Line {line}")),
        };
        let locus = match spec.measure {
            RoundMeasure::Centre => format!("the centre of {rim}"),
            RoundMeasure::Nearest => format!("the nearest side of {rim}"),
            RoundMeasure::Farthest => format!("the farthest side of {rim}"),
        };
        format!("Distance {from} to {locus} = {} mm", shown(value))
    }

    // A reference dimension can become a driver within the edit (including
    // when Delete leaves a shared point). Its measure belongs to the pose
    // just as much as the points and radii do.
    fn take_part_pose(&mut self, pose: &SketchGeometry) {
        self.points.clone_from(&pose.points);
        self.curves.clone_from(&pose.curves);
        self.constraints.clone_from(&pose.constraints);
    }

    pub fn is_reference_dimension(&self, c: Constraint) -> bool {
        c.dimension_value().is_some() && self.operands_are_external(c)
    }
    pub(super) fn operands_are_external(&self, c: Constraint) -> bool {
        let (points, curves) = c.operands();
        (!curves.is_empty() || points.iter().any(|&p| self.is_part_point(p)))
            && curves.into_iter().all(|k| self.is_part_curve(k))
            && points.into_iter().all(|p| self.datum_ids()[0] == Some(p) || self.is_part_point(p))
    }
    pub fn is_part_curve(&self, id: CurveId) -> bool {
        self.part_curves.iter().any(|r| r.0 == id)
    }
    pub fn is_part_point(&self, id: PointId) -> bool {
        self.curves.iter().any(|(i, c)| {
            self.is_part_curve(*i)
                && (c.center() == Some(id) || c.ends().is_some_and(|(a, b)| a == id || b == id))
        })
    }
    /// The source curve(s) controlling a selected sketch point or relation.
    pub fn part_links(&self, point: Option<PointId>, label: Option<u32>) -> Vec<(CurveId, Option<u32>)> {
        let owns = |curve: Curve, p| {
            curve.center() == Some(p) || curve.ends().is_some_and(|(a, b)| a == p || b == p)
        };
        let mut links = Vec::new();
        for &(id, _) in &self.part_curves {
            let Some(curve) = self.curve(id) else { continue };
            if point.is_some_and(|p| owns(curve, p)) {
                links.push((id, None));
                continue;
            }
            for &(k, relation) in &self.constraints {
                if label.is_some_and(|wanted| wanted != k) {
                    continue;
                }
                let linked = match relation {
                    Constraint::PointOn(p, c) | Constraint::ArcContact(p, c) | Constraint::DistanceToLine(p, c, _) | Constraint::DiameterToLine(p, c, _) => {
                        c == id && point.is_none_or(|hit| hit == p)
                    }
                    Constraint::DistanceToRound(spec, _) =>
                        spec.rim == id && point.is_none_or(|hit| spec.from == RoundDistanceFrom::Point(hit)),
                    Constraint::Coincident(a, b) => {
                        (owns(curve, a) && point.is_none_or(|p| p == b))
                            || (owns(curve, b) && point.is_none_or(|p| p == a))
                    }
                    _ if label == Some(k) => {
                        let points = super::loops::curve_points(curve).collect();
                        super::loops::uses_removed(relation, &points, &[id].into_iter().collect())
                    }
                    _ => false,
                };
                if linked {
                    links.push((id, Some(k)));
                }
            }
        }
        links
    }

    /// All constraints between one drawn entity and one or more support curves.
    pub fn curve_part_links(&self, drawn: CurveId) -> Vec<(CurveId, Option<u32>)> {
        use super::loops::{curve_points, uses_removed};
        let Some(curve) = self.curve(drawn) else {
            return vec![];
        };
        let points = curve_points(curve).collect();
        let curves = [drawn].into_iter().collect();
        let mut links = Vec::new();
        for &(label, relation) in &self.constraints {
            if uses_removed(relation, &points, &curves) {
                links.extend(self.part_links(None, Some(label)));
            }
        }
        links
    }

    /// Make the source private to the selected relations before repicking. References
    /// held by a different point, or by a converted outline, stay on the original edge.
    fn separate_links(
        &mut self,
        curve: CurveId,
        labels: &[u32],
        ids: &mut SketchIds,
    ) -> Result<CurveId, String> {
        use super::loops::{curve_points, uses_removed};
        let old = self.curve(curve).ok_or("Select a referenced curve first.")?;
        let points = curve_points(old).collect();
        let curves = [curve].into_iter().collect();
        if self.is_construction(curve)
            && !self
                .constraints
                .iter()
                .any(|(id, c)| !labels.contains(id) && uses_removed(*c, &points, &curves))
        {
            return Ok(curve);
        }
        let mut copy = |id| self.add_point(self.point(id)?, ids);
        let geometry = match old {
            Curve::Line { a, b } => Curve::Line {
                a: copy(a)?,
                b: copy(b)?,
            },
            Curve::Circle { center, radius } => Curve::Circle {
                center: copy(center)?,
                radius,
            },
            Curve::Arc {
                center,
                start,
                end,
                clockwise,
            } => Curve::Arc {
                center: copy(center)?,
                start: copy(start)?,
                end: copy(end)?,
                clockwise,
            },
        };
        let copied = self.add_curve(geometry, ids)?;
        let point = |p| {
            curve_points(old)
                .zip(curve_points(geometry))
                .find(|r| r.0 == p)
                .map_or(p, |r| r.1)
        };
        let line = |c| if c == curve { copied } else { c };
        let first = self
            .part_curves
            .iter()
            .find(|r| r.0 == curve)
            .and_then(|r| r.1)
            .map(point);
        self.part_curves.push((copied, first));
        if let Some(source) = self.projected_sources.get(&curve).copied() {
            self.projected_sources.insert(copied, source);
        }
        self.construction.insert(copied);
        use Constraint::*;
        for (k, relation) in &mut self.constraints {
            if !labels.contains(k) {
                continue;
            }
            *relation = match *relation {
                Coincident(a, b) => Coincident(point(a), point(b)),
                HorizontalPoints(a, b) => HorizontalPoints(point(a), point(b)),
                VerticalPoints(a, b) => VerticalPoints(point(a), point(b)),
                PointOn(p, c) => PointOn(point(p), line(c)),
                ArcContact(p, c) => ArcContact(point(p), line(c)),
                DistanceToLine(p, c, v) => DistanceToLine(point(p), line(c), v),
                DiameterToLine(p, c, v) => DiameterToLine(point(p), line(c), v),
                Distance(a, b, v) => Distance(point(a), point(b), v),
                DistanceToRound(mut spec, v) => {
                    spec.rim = line(spec.rim);
                    spec.from = match spec.from {
                        RoundDistanceFrom::Point(p) => RoundDistanceFrom::Point(point(p)),
                        RoundDistanceFrom::Line(id) => RoundDistanceFrom::Line(line(id)),
                    };
                    DistanceToRound(spec, v)
                }
                Parallel(a, b) => Parallel(line(a), line(b)),
                Perpendicular(a, b) => Perpendicular(line(a), line(b)),
                Tangent(a, b) => Tangent(line(a), line(b)),
                Equal(a, b) => Equal(line(a), line(b)),
                Angle(a, b, v) => Angle(line(a), line(b), v),
                _ => return Err("Pick a relation between the sketch and its support.".into()),
            };
        }
        self.assign_names()?;
        Ok(copied)
    }

    pub fn hold_part(&self, g: &mut SketchGeometry) -> solid_engine::HeldExternal {
        solid_engine::hold_external_with_origin(g, &self.part_curves.iter().map(|r| r.0).collect::<Vec<_>>(), self.datum_ids()[0])
    }
    fn part_point(&mut self, p: P2, drawing: bool, ids: &mut SketchIds) -> Result<u32, String> {
        if drawing {
            // Only visible outline geometry shares points. Two independently
            // referenced construction lines may cross or finish at the same coordinates.
            if let Some(&(id, _)) = self.points.iter().find(|(id, q)| {
                (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-8
                    && self.curves.iter().any(|(c, curve)| {
                        !self.is_construction(*c) && curve.ends().is_some_and(|(a, b)| a == *id || b == *id)
                    })
            }) {
                return Ok(id);
            }
        }
        self.add_point(p, ids)
    }
    fn part_curve(
        &mut self,
        edge: ProjectedCurve,
        drawing: bool,
        ids: &mut SketchIds,
    ) -> Result<u32, String> {
        let curve = match edge {
            ProjectedCurve::Line { a, b } => Curve::Line {
                a: self.part_point(a, drawing, ids)?,
                b: self.part_point(b, drawing, ids)?,
            },
            ProjectedCurve::Circle { center, radius } => Curve::Circle {
                center: self.part_point(center, drawing, ids)?,
                radius,
            },
            ProjectedCurve::Arc {
                center,
                start,
                end,
                clockwise,
            } => Curve::Arc {
                center: self.part_point(center, drawing, ids)?,
                start: self.part_point(start, drawing, ids)?,
                end: self.part_point(end, drawing, ids)?,
                clockwise,
            },
        };
        let id = self.add_curve(curve, ids)?;
        self.part_curves.push((id, curve.ends().map(|e| e.0)));
        Ok(id)
    }
}
impl Document {
    pub(crate) fn part_recipe(&self, item: &Item, rib_path: bool) -> Option<std::sync::Arc<ReferenceSketch>> {
        let sk = item.sketch()?;
        if sk.part_curves.is_empty() {
            return None;
        }
        let mut curves = vec![];
        for (i, &(curve, first)) in sk.part_curves.iter().enumerate() {
            let mut name = item.pick_names.get(i + 1).cloned().flatten().unwrap_or_else(|| {
                solid_engine::PickName::new(
                    vec![],
                    format!(
                        "the saved support edge of {}",
                        sk.curve_name(curve).unwrap_or_else(|| "the curve".into())
                    ),
                )
            });
            if !name.faces.is_empty() {
                name.description = if sk.constraints.iter().any(|&(_, c)| matches!(c, Constraint::DistanceToRound(spec, _) if spec.rim == curve)) {
                    self.round_edge_description(&name)
                } else {
                    self.pick_description(&name)
                };
            }
            curves.push((curve, first, name));
        }
        let dimensions = sk
            .dimension_numbers
            .keys()
            .filter_map(|id| Some((*id, self.sketch_constraint_name(item.id, *id)?)))
            .collect();
        let axis = self
            .parent_of(item.id)
            .and_then(|id| self.item(id))
            .and_then(|i| match i.kind {
                Kind::Revolve { axis, .. } => axis,
                _ => None,
            });
        Some(std::sync::Arc::new(ReferenceSketch {
            geometry: sk.geometry(),
            origin: sk.datum_ids()[0],
            curves,
            sources: sk.projected_sources.iter().filter_map(|(&curve, &source)| Some((curve, source?))).collect(),
            dimensions,
            axis,
            path: if rib_path { sk.rib_curve_order() } else { sk.path_curve_order() },
            outlines: sk.outlines.iter().map(|r| r.1.clone()).collect(),
        }))
    }

    fn round_edge_description(&self, name: &PickName) -> String {
        // A live bore alone cannot name a rim on a removed copy. Use the
        // same saved pick as the other dimensions and the rebuild notice.
        if name.faces.iter().any(|f| f.slots().iter().any(|&(id, _)| self.item(id).is_none())) {
            return self.saved_pick(name).words();
        }
        for face in &name.faces {
            let Some(item) = self.item(face.item) else { continue };
            let label = || face.copy_label(&item.name, |id| self.repeat_name(id));
            match item.kind {
                Kind::Hole { .. } if matches!(face.role.as_str(), "wall" | "counterbore wall" | "countersink cone") =>
                    return format!("the rim of {}", label()),
                Kind::Revolve { sketch, .. } => {
                    let bore = (|| {
                        let axis = self.revolve_axis_line(sketch, self.revolve_axis(item.id)?).ok()?;
                        let s = self.sketch(sketch)?;
                        Some(s.geometry().is_revolve_bore_wall(&s.profile(), face.curve?, axis))
                    })();
                    if bore == Some(true) {
                        return format!("the rim of {}'s bore", label());
                    }
                }
                _ => {}
            }
        }
        format!("the round rim at {}", self.pick_description(name))
    }

    /// Use the part's current name even when the dimension is shown in a rebuilt pose.
    pub fn sketch_constraint_label(&self, id: ItemId, key: ConstraintId, c: Constraint) -> Option<String> {
        let item = self.item(id)?;
        let sk = item.sketch()?;
        if let Constraint::DistanceToLine(point, edge, value) = c {
            if sk.projected_sources.contains_key(&edge) {
                let reference = sk.part_curves.iter().position(|r| r.0 == edge)
                    .and_then(|i| item.pick_names.get(i + 1)).and_then(Option::as_ref);
                if let Some(reference) = reference {
                    let note = if sk.is_reference_dimension(c) { " (reference)" } else { "" };
                    return Some(format!("Distance {} to {} = {} mm{note}", sk.point_name(point),
                        self.pick_description(reference), shown(value)));
                }
            }
        }
        if let Constraint::DistanceToRound(spec, value) = c {
            let rim = sk.part_curves.iter().position(|r| r.0 == spec.rim)
                .and_then(|i| item.pick_names.get(i + 1)).and_then(Option::as_ref);
            if let Some(rim) = rim {
                return Some(sk.round_distance_label(spec, value, &self.round_edge_description(rim)));
            }
        }
        sk.constraint_label(key, c)
    }

    pub fn sketch_round_measure(&self, sketch: ItemId, id: ConstraintId) -> Option<RoundMeasure> {
        let s = self.sketch(sketch)?;
        let (_, Constraint::DistanceToRound(spec, _)) = *s.constraints.iter().find(|row| row.0 == id)? else { return None };
        Some(spec.measure)
    }

    /// Re-express the measured gap at the current pose, preserving the dimension's ID.
    pub fn sketch_set_round_measure(
        &mut self, sketch: ItemId, id: ConstraintId, measure: RoundMeasure, round: impl FnOnce(f64) -> f64,
    ) -> Result<(), String> {
        if self.sketch_round_measure(sketch, id).ok_or("Pick a distance to a round support edge.")? == measure {
            return Ok(());
        }
        self.edit_sketch(sketch, None, |s, _| {
            let index = s.constraints.iter().position(|row| row.0 == id).unwrap();
            let Constraint::DistanceToRound(spec, _) = s.constraints[index].1 else { unreachable!() };
            let Some(Constraint::DistanceToRound(next, value)) = s.geometry().dimension_to_round(spec.from, spec.rim, measure) else {
                return Err("Pick a round support edge in a plane parallel to the sketch.".into());
            };
            s.constraints[index].1 = Constraint::DistanceToRound(next, round(value));
            Ok(())
        })?;
        self.name_last_edit("Change Measure to");
        Ok(())
    }

    /// A selection is validated on a single candidate and adds one undo step.
    pub fn convert_edges(
        &mut self,
        id: ItemId,
        edges: &[ProjectedEdge],
        construction: bool,
    ) -> Result<Vec<CurveId>, String> {
        if edges.is_empty() {
            return Err("Pick an edge of the support body or its face.".into());
        }
        if edges.iter().any(|e| !e.unique) {
            return Err("This edge has no unique name on the support body. Pick a different edge.".into());
        }
        let item = self.item(id).ok_or("Select a sketch first.")?;
        let sk = item.sketch().ok_or("Select a sketch first.")?;
        for edge in edges { self.check_projection_source(id, edge)?; }
        let mut names = item.pick_names.clone();
        names.resize(sk.part_curves.len() + 1, None);
        let mut known = sk.part_curves.iter().map(|r| r.0).collect::<Vec<_>>();
        self.begin_group();
        let result = self
            .edit_sketch(id, None, |s, ids| {
                let mut result = vec![];
                for edge in edges {
                    let geometry = edge
                        .curve
                        .ok_or("This edge does not project to a line, arc or circle in this sketch.")?;
                    if let Some(index) = names.iter().skip(1).enumerate().find_map(|(i, stored)| {
                        let n = stored.as_ref()?;
                        (n.faces == edge.name.faces
                            && n.ends == edge.name.ends
                            && n.corner_first() == edge.name.corner_first()
                            && s.projected_sources.get(&known[i]).copied().flatten() == edge.source
                            && (construction || !s.is_construction(known[i])))
                        .then_some(i)
                    }) {
                        result.push(known[index]);
                        continue;
                    }
                    let curve = s.part_curve(geometry, !construction, ids)?;
                    if edge.source.is_some() || edge.seen_edge_on {
                        s.projected_sources.insert(curve, edge.source);
                    }
                    if construction {
                        s.construction.insert(curve);
                    }
                    known.push(curve);
                    names.push(Some(edge.name.clone()));
                    result.push(curve);
                }
                Ok(result)
            })
            .map(|(curves, _)| curves);
        if result.is_ok() {
            self.set_pick_names(id, names);
        }
        self.end_group();
        result
    }

    fn check_projection_source(&self, sketch: ItemId, edge: &ProjectedEdge) -> Result<(), String> {
        match (self.sketch_attachment(sketch), edge.source) {
            (Some(_), None) => Ok(()),
            (None, Some(source)) if self.item(source).is_some_and(Item::is_body)
                && !self.item(sketch).is_some_and(Item::is_fixed_face_sketch) => {
                self.check_reference(sketch, source, "That part depends on this sketch. Pick an edge from an earlier feature.")
            }
            _ => Err("Pick an edge projected from an exact part into this sketch.".into()),
        }
    }

    pub fn release_part_edge(&mut self, id: ItemId, curve: CurveId) -> Result<(), String> {
        let index = self
            .sketch(id)
            .and_then(|s| s.part_curves.iter().position(|r| r.0 == curve))
            .ok_or("Select a referenced sketch curve first.")?;
        if self.sketch(id).unwrap().constraints.iter().any(|&(_, c)|
            matches!(c, Constraint::DistanceToRound(spec, _) if spec.rim == curve)) {
            return Err("Release the dimension to the rim first, then release the support edge.".into());
        }
        self.change(id, |item| {
            let Kind::Sketch(sk) = &mut item.kind else {
                unreachable!()
            };
            sk.part_curves.remove(index);
            sk.projected_sources.remove(&curve);
            if index + 1 < item.pick_names.len() {
                item.pick_names.remove(index + 1);
            }
            // As when the curve is deleted: a sketch with no named pick keeps none (delete4).
            if item.pick_names.iter().all(Option::is_none) { item.pick_names.clear(); }
        });
        Ok(())
    }

    /// Detach just the picked constraint. Other points using the same external edge still follow it.
    pub fn release_part_links(&mut self, id: ItemId, curve: CurveId, labels: &[u32]) -> Result<(), String> {
        let sk = self.sketch(id).ok_or("Select a sketch first.")?;
        if labels.is_empty()
            || labels
                .iter()
                .any(|&label| !sk.part_links(None, Some(label)).contains(&(curve, Some(label))))
        {
            return Err("Pick a relation to a support edge.".into());
        }
        let points = super::loops::curve_points(sk.curve(curve).unwrap()).collect();
        let curves = [curve].into_iter().collect();
        let unused = sk.is_construction(curve)
            && !sk
                .constraints
                .iter()
                .any(|&(k, r)| !labels.contains(&k) && super::loops::uses_removed(r, &points, &curves));
        self.sketch_remove_entities(
            id,
            &[],
            if unused { std::slice::from_ref(&curve) } else { &[] },
            labels,
        )
    }

    pub fn replace_part_edge(
        &mut self,
        id: ItemId,
        curve: CurveId,
        links: &[u32],
        edge: &ProjectedEdge,
        hit: Option<(P2, f64)>,
        catalogue: &[ProjectedEdge],
    ) -> Result<String, String> {
        if !edge.unique {
            return Err("Pick a replacement edge with a unique name.".into());
        }
        self.check_projection_source(id, edge)?;
        let item = self.item(id).ok_or("Select a sketch first.")?;
        let sk = item.sketch().ok_or("Select a sketch first.")?;
        let i = sk
            .part_curves
            .iter()
            .position(|r| r.0 == curve)
            .ok_or("Select a referenced sketch curve first.")?;
        if !matches!(
            (sk.curve(curve), edge.curve),
            (Some(Curve::Line { .. }), Some(ProjectedCurve::Line { .. }))
                | (Some(Curve::Arc { .. }), Some(ProjectedCurve::Arc { .. }))
                | (Some(Curve::Circle { .. }), Some(ProjectedCurve::Circle { .. }))
        ) {
            return Err("Pick a replacement edge of the same curve type.".into());
        }
        if links
            .iter()
            .any(|&k| !sk.part_links(None, Some(k)).contains(&(curve, Some(k))))
        {
            return Err("Pick a relation to a support edge.".into());
        }
        let mut ids = self.sketch_next_ids(id, sk);
        let mut candidate = item.clone();
        let Kind::Sketch(fixed) = &mut candidate.kind else {
            unreachable!()
        };
        let chosen = if links.is_empty() {
            curve
        } else {
            fixed.separate_links(curve, links, &mut ids)?
        };
        let slot = if chosen == curve {
            i
        } else {
            fixed.part_curves.len() - 1
        };
        let names = &mut candidate.pick_names;
        names.resize(fixed.part_curves.len() + 1, None);
        if let Some(first) = names[i + 1]
            .as_ref()
            .and_then(solid_engine::PickName::corner_first)
        {
            let corner = hit
                .and_then(|(p, reach)| {
                    let [a, b] = edge.curve?.ends()?;
                    let distance = |q: P2| (p[0] - q[0]).hypot(p[1] - q[1]);
                    let (da, db) = (distance(a), distance(b));
                    (da.min(db) <= reach).then(|| edge.corner(da <= db)).flatten()
                })
                .ok_or("Pick a named corner of the support body.")?;
            if corner.name.corner_first() != Some(first) {
                let (a, b) = fixed
                    .curve(chosen)
                    .and_then(Curve::ends)
                    .ok_or("Pick a support edge with two ends.")?;
                let end = &mut fixed.part_curves[slot].1;
                *end = Some(if *end == Some(a) { b } else { a });
            }
            names[slot + 1] = Some(corner.name);
        } else {
            names[slot + 1] = Some(edge.name.clone());
        }
        if edge.source.is_some() || edge.seen_edge_on {
            fixed.projected_sources.insert(chosen, edge.source);
        } else {
            fixed.projected_sources.remove(&chosen);
        }
        let recipe = self.part_recipe(&candidate, false).ok_or("Select a referenced curve.")?;
        let solved = recipe.evaluate_repick(catalogue, chosen).map_err(|e| e.message)?;
        recipe.profile(&solved).map_err(|e| e.message)?;
        let Kind::Sketch(sketch) = &mut candidate.kind else {
            unreachable!()
        };
        sketch.take_part_pose(&solved);
        self.change(id, |item| *item = candidate);
        self.sketch_ids.insert(id, ids);
        Ok(recipe.curves[slot].2.description.clone())
    }
}

impl Document {
    /// Start a user's edit from the pose on screen. A refused edit discards the entire candidate,
    /// including any auxiliary construction curves and the IDs it allocated.
    pub fn edit_on_part<T>(
        &mut self,
        id: ItemId,
        pose: Option<&SketchGeometry>,
        edit: impl FnOnce(&mut Document) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut candidate = self.build_snapshot();
        let i = candidate
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or("Select a sketch first.")?;
        let Kind::Sketch(s) = &mut i.kind else {
            return Err("Select a sketch first.".into());
        };
        if let Some(g) = pose {
            if !s.points.iter().map(|r| r.0).eq(g.points.iter().map(|r| r.0))
                || !s.curves.iter().map(|r| r.0).eq(g.curves.iter().map(|r| r.0))
                || s.constraints.len() != g.constraints.len()
                || !s.constraints.iter().zip(&g.constraints).all(|(&(a, c), &(b, d))|
                    a == b && (c == d || (s.is_reference_dimension(c) && c.operands() == d.operands()
                        && std::mem::discriminant(&c) == std::mem::discriminant(&d))))
            {
                return Err("The sketch has changed. Pick the geometry again.".into());
            }
            s.take_part_pose(g);
        }
        let before = candidate.revision();
        // A tool can create a supporting datum and then its drawing geometry.
        // Keep its explicit undo name across all those edits and the outer commit.
        candidate.begin_group();
        let value = edit(&mut candidate)?;
        candidate.end_group();
        if candidate.revision() != before && !self.take_sketch_edit(id, candidate) {
            // The copy was cut here, so only an edit that changed more than this sketch, in
            // more than one step, is refused: said, rather than any of it dropped.
            return Err("The edit changed more than this sketch, and was not made.".into());
        }
        Ok(value)
    }

    /// Take an edit of sketch `id` made on a copy of this document ([`Document::build_snapshot`],
    /// this document unchanged since) as this document's own: the sketch's row, its undo step's
    /// name and motions, and the allocators that handed out its ids. A tool that solved an edit on
    /// a copy to ask a question takes that copy rather than solving the same edit again (N-156).
    /// The copy must hold one edit (one undo step) of sketch `id` and nothing else. Refused,
    /// changing nothing (false): a copy that was not cut from this document as it now stands
    /// (another document's, or this one's before a later change, Undo or Redo); one on which
    /// another row was changed, or another sketch's ids handed out; one holding more than one
    /// step (review Z: another sketch's edit was dropped while its id counters were kept, and
    /// two steps were named after the last).
    pub fn take_sketch_edit(&mut self, id: ItemId, mut candidate: Document) -> bool {
        if candidate.cut_from != Some(self.revision()) || candidate.undo.len() > 1 { return false; }
        fn others(d: &Document, id: ItemId) -> impl Iterator<Item = &Item> { d.items.iter().filter(move |item| item.id != id) }
        let other_ids = |d: &Document| d.sketch_ids.iter().filter(|(k, _)| **k != id).map(|(k, v)| (*k, *v)).collect::<std::collections::BTreeMap<_, _>>();
        if candidate.items.len() != self.items.len() || !others(&candidate, id).eq(others(self, id)) || other_ids(&candidate) != other_ids(self) {
            return false;
        }
        let Some(result) = candidate.item(id).cloned() else { return false };
        if self.change(id, |item| *item = result) {
            if let Some(step) = candidate.undo.pop_back() {
                if let Some(name) = step.name { self.name_last_edit(&name); }
                for motion in step.motions { self.record_sketch_motion(motion); }
            }
        }
        self.adopt_allocators(candidate);
        true
    }
}
