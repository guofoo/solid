//! External curves have ordinary sketch ids. Their exact source names follow the face name in the item.
use super::*;
use solid_engine::{ProjectedCurve, ProjectedEdge, ReferenceSketch};

impl Sketch {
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
        let owns = |curve: Curve, p| curve.center() == Some(p)
            || curve.ends().is_some_and(|(a,b)| a == p || b == p);
        let mut links = Vec::new();
        for &(id, _) in &self.part_curves {
            let Some(curve) = self.curve(id) else { continue };
            if point.is_some_and(|p| owns(curve,p)) { links.push((id,None)); continue; }
            for &(k, relation) in &self.constraints {
                if label.is_some_and(|wanted| wanted != k) { continue; }
                let linked = match relation {
                    Constraint::PointOn(p, c) | Constraint::DistanceToLine(p,c,_) =>
                        c == id && point.is_none_or(|hit| hit == p),
                    Constraint::Coincident(a,b) =>
                        (owns(curve, a) && point.is_none_or(|p| p == b))
                        || (owns(curve, b) && point.is_none_or(|p| p == a)),
                    _ => false,
                };
                if linked { links.push((id,Some(k))); }
            }
        }
        links
    }

    pub(super) fn hold_part(&self, g: &mut SketchGeometry) {
        solid_engine::hold_external(g, &self.part_curves.iter().map(|r| r.0).collect::<Vec<_>>());
    }
    fn part_point(&mut self, p: P2, drawing: bool, ids: &mut SketchIds) -> Result<u32, String> {
        if drawing {
            // Only visible outline geometry shares points. Two independently
            // referenced construction lines may cross or finish at the same coordinates.
            if let Some(&(id,_)) = self.points.iter().find(|(id,q)| {
                (p[0]-q[0]).hypot(p[1]-q[1]) < 1e-8 && self.curves.iter().any(|(c,curve)|
                    !self.is_construction(*c) && curve.ends().is_some_and(|(a,b)| a==*id || b==*id))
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
    pub(crate) fn part_recipe(
        &self,
        item: &Item,
    ) -> Result<Option<std::sync::Arc<ReferenceSketch>>, String> {
        let sk = item.sketch().unwrap();
        if sk.part_curves.is_empty() {
            return Ok(None);
        }
        let mut curves = vec![];
        for (i, &(curve, first)) in sk.part_curves.iter().enumerate() {
            let mut name = item
                .pick_names
                .get(i + 1)
                .cloned()
                .flatten()
                .unwrap_or_else(|| solid_engine::PickName::new(vec![], format!("the saved support edge of {}",
                    sk.curve_name(curve).unwrap_or_else(|| "the curve".into()))));
            if !name.faces.is_empty() { self.describe_pick(&mut name); }
            curves.push((curve, first, name));
        }
        let dimensions = sk
            .dimension_numbers
            .keys()
            .filter_map(|id| Some((*id, sk.constraint_name(*id)?)))
            .collect();
        let axis = self
            .parent_of(item.id)
            .and_then(|id| self.item(id))
            .and_then(|i| match i.kind {
                Kind::Revolve { axis, .. } => axis,
                _ => None,
            });
        Ok(Some(std::sync::Arc::new(ReferenceSketch {
            geometry: sk.geometry(),
            curves,
            dimensions,
            axis,
            path: sk.path_curve_order(),
            outlines: sk.outlines.iter().map(|r| r.1.clone()).collect(),
        })))
    }

    /// A selection is validated on a single candidate and adds one undo step.
    pub fn convert_edges(
        &mut self,
        id: ItemId,
        edges: &[ProjectedEdge],
        construction: bool,
    ) -> Result<Vec<CurveId>, String> {
        if self.sketch_attachment(id).is_none() {
            return Err("Sketch on a named flat face of an exact body first.".into());
        }
        if edges.is_empty() {
            return Err("Pick an edge of the support body or its face.".into());
        }
        let item = self.item(id).unwrap();
        let sk = item.sketch().unwrap();
        let mut names = item.pick_names.clone();
        names.resize(sk.part_curves.len() + 1, None);
        let mut known = sk.part_curves.iter().map(|r| r.0).collect::<Vec<_>>();
        self.begin_group();
        let result = self
            .edit_sketch(id, None, |s, ids| {
                let mut result = vec![];
                for edge in edges {
                    let geometry = edge.curve.ok_or(
                        "This edge does not project to a line, arc or circle in this sketch.",
                    )?;
                    if let Some(index) = names.iter().skip(1).enumerate().find_map(|(i, stored)| {
                        let n = stored.as_ref()?;
                        (n.faces == edge.name.faces && n.ends == edge.name.ends
                            && n.corner_first() == edge.name.corner_first()
                            && (construction || !s.is_construction(known[i]))).then_some(i)
                    }) {
                        result.push(known[index]);
                        continue;
                    }
                    let curve = s.part_curve(geometry, !construction, ids)?;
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

    pub fn release_part_edge(&mut self, id: ItemId, curve: CurveId) -> Result<(), String> {
        let index = self
            .sketch(id)
            .and_then(|s| s.part_curves.iter().position(|r| r.0 == curve))
            .ok_or("Select a referenced sketch curve first.")?;
        self.change(id, |item| {
            let Kind::Sketch(sk) = &mut item.kind else {
                unreachable!()
            };
            sk.part_curves.remove(index);
            if index + 1 < item.pick_names.len() { item.pick_names.remove(index + 1); }
        });
        Ok(())
    }

    /// Detach just the picked constraint. Other points using the same external edge still follow it.
    pub fn release_part_link(&mut self, id: ItemId, curve: CurveId, label: u32) -> Result<(), String> {
        let sk = self.sketch(id).ok_or("Select a sketch first.")?;
        if !sk.part_links(None, Some(label)).contains(&(curve,Some(label))) {
            return Err("Pick a relation to a support edge.".into());
        }
        let source = sk.curve(curve).unwrap();
        let mut points: std::collections::HashSet<_> = source.center().into_iter().collect();
        if let Some((a,b)) = source.ends() { points.extend([a,b]); }
        let curves = [curve].into_iter().collect();
        let unused = sk.is_construction(curve) && !sk.constraints.iter().any(|&(k,r)|
            k != label && super::loops::uses_removed(r,&points,&curves));
        self.sketch_remove_entities(id, &[], if unused { std::slice::from_ref(&curve) } else { &[] }, &[label])
    }

    pub fn replace_part_edge(
        &mut self,
        id: ItemId,
        curve: CurveId,
        edge: &ProjectedEdge,
        hit: Option<(P2, f64)>,
        catalogue: &[ProjectedEdge],
    ) -> Result<(), String> {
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
                | (
                    Some(Curve::Circle { .. }),
                    Some(ProjectedCurve::Circle { .. })
                )
        ) {
            return Err("Pick a replacement edge of the same curve type.".into());
        }
        let mut names = item.pick_names.clone();
        names.resize(sk.part_curves.len() + 1, None);
        let mut candidate = item.clone();
        if let Some(first) = names[i + 1].as_ref().and_then(solid_engine::PickName::corner_first) {
            let corner = hit.and_then(|(p,reach)| {
                let [a,b] = edge.curve?.ends()?;
                let distance = |q: P2| (p[0]-q[0]).hypot(p[1]-q[1]);
                let (da,db) = (distance(a),distance(b));
                (da.min(db) <= reach).then(|| edge.corner(da <= db)).flatten()
            }).ok_or("Pick a named corner of the support body.")?;
            if corner.name.corner_first() != Some(first) {
                let (a,b) = sk.curve(curve).and_then(Curve::ends).ok_or("Pick a support edge with two ends.")?;
                let Kind::Sketch(fixed) = &mut candidate.kind else { unreachable!() };
                let end = &mut fixed.part_curves[i].1;
                *end = Some(if *end == Some(a) { b } else { a });
            }
            names[i + 1] = Some(corner.name);
        } else {
            names[i + 1] = Some(edge.name.clone());
        }
        candidate.pick_names = names;
        let recipe = self.part_recipe(&candidate)?.ok_or("Select a referenced curve.")?;
        let solved = recipe.evaluate_repick(catalogue,curve).map_err(|e| e.message)?;
        recipe.profile(&solved).map_err(|e| e.message)?;
        let Kind::Sketch(sketch) = &mut candidate.kind else { unreachable!() };
        sketch.points = solved.points;
        sketch.curves = solved.curves;
        self.change(id, |item| *item = candidate);
        Ok(())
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
        candidate.sketch_ids = self.sketch_ids.clone();
        candidate.next_outline_id = self.next_outline_id;
        let i = candidate
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or("Select a sketch first.")?;
        let Kind::Sketch(s) = &mut i.kind else {
            return Err("Select a sketch first.".into());
        };
        if let Some(g) = pose {
            if !s
                .points
                .iter()
                .map(|r| r.0)
                .eq(g.points.iter().map(|r| r.0))
                || !s
                    .curves
                    .iter()
                    .map(|r| r.0)
                    .eq(g.curves.iter().map(|r| r.0))
                || s.constraints != g.constraints
            {
                return Err("The sketch has changed. Pick the geometry again.".into());
            }
            s.points.clone_from(&g.points);
            s.curves.clone_from(&g.curves);
        }
        let before = candidate.revision();
        let value = edit(&mut candidate)?;
        if candidate.revision() != before {
            let result = candidate.item(id).unwrap().clone();
            self.change(id, |item| *item = result);
            self.sketch_ids = candidate.sketch_ids;
            self.next_outline_id = candidate.next_outline_id;
        }
        Ok(value)
    }
}
