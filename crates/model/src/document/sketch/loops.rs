use super::*;
use solid_engine::{arc_center, Segment};
use std::collections::{HashMap, HashSet};

enum Edge {
    Line,
    Circle(f64),
    Arc { center: P2, clockwise: bool, through: Option<P2> },
}
struct LoopSeed {
    vertices: Vec<P2>,
    edges: Vec<Edge>,
    rectangle: bool,
    explicit_close: bool,
}

struct SlotGeometry {
    length: f64,
    vertices: [P2; 4],
    cap_tips: [P2; 2],
}

impl SlotGeometry {
    fn new(a: P2, b: P2, width: f64) -> Self {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        let nx = -dy / length * (width / 2.);
        let ny = dx / length * (width / 2.);
        Self {
            length,
            vertices: [
                [a[0] - nx, a[1] - ny],
                [b[0] - nx, b[1] - ny],
                [b[0] + nx, b[1] + ny],
                [a[0] + nx, a[1] + ny],
            ],
            cap_tips: [[b[0] + ny, b[1] - nx], [a[0] - ny, a[1] + nx]],
        }
    }
}

impl Document {
    /// The slot's outline before solving relations, including a zero-width pointer preview.
    pub fn slot_outline(a: P2, b: P2, width: f64) -> Outline {
        let SlotGeometry { vertices: [start, bottom, end, top], cap_tips, .. } = SlotGeometry::new(a, b, width);
        Outline::Path { start, segments: vec![
            Segment::Line { to: bottom },
            Segment::Arc { through: cap_tips[0], to: end },
            Segment::Line { to: top },
            Segment::Arc { through: cap_tips[1], to: start },
        ] }
    }
}

// Only the loop being retyped participates in coordinate matching. New outlines share
// vertices with other geometry exclusively through a point ID supplied by the tool.
#[derive(Default)]
struct PreviousLoop {
    vertices: Vec<(PointId, P2)>,
    sides: HashMap<(PointId, PointId), (CurveId, Curve, Option<P2>, Option<P2>)>,
}
impl PreviousLoop {
    fn read(sketch: &Sketch, id: OutlineId, curves: &[CurveId]) -> Result<Self, String> {
        let mut old = Self::default();
        if curves.is_empty() {
            return Ok(old);
        }
        if let Outline::Path { segments, .. } = sketch.outline(&sketch.geometry(), id, curves).map_err(|e| e.message)? {
            for (i, &id) in curves.iter().enumerate() {
                let curve = sketch.curve(id).unwrap();
                let ends = curve.ends().unwrap();
                old.vertices.push((ends.0, sketch.point(ends.0)?));
                let click = match segments.get(i) {
                    Some(Segment::Arc { through, .. }) => Some(*through),
                    _ => None,
                };
                let center = curve.center().map(|p| sketch.point(p)).transpose()?;
                old.sides.insert(ends, (id, curve, center, click));
            }
        }
        Ok(old)
    }
    fn match_side(&self, a: PointId, b: PointId, edge: &Edge) -> Option<(CurveId, Curve, bool)> {
        for (ends, flip) in [((a, b), false), ((b, a), true)] {
            let Some(&(id, curve, center, click)) = self.sides.get(&ends) else { continue };
            let same = match (curve, edge) {
                (Curve::Line { .. }, Edge::Line) => true,
                // Reconstructing a through point and converting it back can round the centre.
                (Curve::Arc { clockwise, .. }, Edge::Arc { center: xy, clockwise: cw, through }) => {
                    (clockwise ^ flip) == *cw && (center == Some(*xy) || (click.is_some() && click == *through))
                }
                _ => false,
            };
            if same {
                return Some((id, curve, flip));
            }
        }
        None
    }
}

impl LoopSeed {
    fn from_outline(outline: &Outline, indexed: bool, stored: bool) -> Result<Self, String> {
        if stored { outline.validate_stored() } else { outline.validate() }.map_err(|e| e.message)?;
        let mut vertices = vec![];
        let mut edges = vec![];
        match outline {
            Outline::Rect { .. } => {
                let [[l, b], [r, t]] = outline.bounds();
                vertices.extend([[l, b], [r, b], [r, t], [l, t]]);
                edges.extend((0..4).map(|_| Edge::Line));
            }
            Outline::Circle { center, radius } => {
                vertices.push(*center);
                edges.push(Edge::Circle(*radius));
            }
            Outline::Path { start, segments } => {
                let mut from = *start;
                for segment in segments {
                    let (edge, to) = match *segment {
                        Segment::Line { to } if to == from => {
                            // Legacy paths skip these. Never renumber a tool's indexed relations.
                            if indexed {
                                return Err("A related outline cannot contain a zero-length segment.".into());
                            }
                            continue;
                        }
                        Segment::Line { to } => (Edge::Line, to),
                        Segment::Arc { through, to } => {
                            let (center, clockwise) = arc_center(from, through, to).map_err(|e| e.message)?;
                            (Edge::Arc { center, clockwise, through: Some(through) }, to)
                        }
                    };
                    vertices.push(from);
                    edges.push(edge);
                    from = to;
                }
                if from != *start {
                    vertices.push(from);
                    edges.push(Edge::Line);
                }
            }
        }
        let explicit_close = matches!(outline, Outline::Path { start, segments }
            if matches!(segments.last(), Some(Segment::Line { to }) if to == start));
        Ok(Self { vertices, edges, rectangle: matches!(outline, Outline::Rect { .. }), explicit_close })
    }

    fn append(
        &self,
        sketch: &mut Sketch,
        id: OutlineId,
        relations: &[DrawRelation],
        old_curves: &[CurveId],
        ids: &mut SketchIds,
    ) -> Result<(), String> {
        let first = ids[0];
        let mut vertices = vec![None; self.vertices.len()];
        for &rel in relations {
            if let DrawRelation::Shared(i, p) = rel {
                sketch.point(p)?;
                let slot = vertices.get_mut(i).ok_or_else(|| format!("No new corner at index {i}."))?;
                if slot.replace(p).is_some_and(|old| old != p) {
                    return Err("A corner cannot share two different point IDs.".into());
                }
            }
        }
        let old = PreviousLoop::read(sketch, id, old_curves)?;
        let vertices = vertices
            .into_iter()
            .zip(&self.vertices)
            .map(|(shared, &at)| {
                if let Some(id) = shared {
                    return Ok(id);
                }
                match old.vertices.iter().find(|(_, xy)| *xy == at) {
                    Some(&(id, _)) => Ok(id),
                    None => sketch.add_point(at, ids),
                }
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut curves = vec![];
        let mut reversed = HashSet::new();
        for (i, edge) in self.edges.iter().enumerate() {
            let a = vertices[i];
            let b = vertices[(i + 1) % vertices.len()];
            let retained = old.match_side(a, b, edge);
            let c = if let Some((id, curve, flip)) = retained {
                if flip {
                    if sketch.outlines.iter().any(|(_, loop_ids)| loop_ids.contains(&id)) {
                        return Err("Another outline uses this side in its original direction.".into());
                    }
                    let new = match curve {
                        Curve::Line { .. } => Curve::Line { a, b },
                        Curve::Arc { center, clockwise, .. } => {
                            Curve::Arc { center, start: a, end: b, clockwise: !clockwise }
                        }
                        Curve::Circle { .. } => unreachable!(),
                    };
                    sketch.curves.iter_mut().find(|(k, _)| *k == id).unwrap().1 = new;
                    reversed.insert(id);
                }
                id
            } else {
                let curve = match *edge {
                    Edge::Line => Curve::Line { a, b },
                    Edge::Circle(radius) => Curve::Circle { center: a, radius },
                    Edge::Arc { center, clockwise, .. } => {
                        Curve::Arc { center: sketch.add_point(center, ids)?, start: a, end: b, clockwise }
                    }
                };
                sketch.add_curve(curve, ids)?
            };
            if let Edge::Arc { through: Some(p), .. } = *edge {
                sketch.arc_through.insert(c, p);
            }
            curves.push(c);
            if self.rectangle {
                let relation = if i % 2 == 0 { Constraint::Horizontal(c) } else { Constraint::Vertical(c) };
                if retained.is_none() || !sketch.constraints.iter().any(|(_, r)| *r == relation) {
                    sketch.add_constraint(relation, ids)?;
                }
            }
        }
        if self.rectangle {
            sketch.rectangles.insert(id);
        }
        if self.explicit_close {
            sketch.explicit_closures.insert(id);
        }
        sketch.reverse_directed_angles(&reversed);
        sketch.draw_relations(&curves, &vertices, relations, first, ids)?;
        sketch.outlines.push((id, curves));
        Ok(())
    }

    fn matches(&self, sketch: &Sketch, id: OutlineId, curves: &[CurveId], ordered: bool) -> bool {
        // A rectangle whose user removed relations can become a four-line path.
        // Use the shape the typed editor actually shows when keeping its vertex ids.
        let same_tool = self.rectangle == sketch.rectangles.contains(&id)
            || (!self.rectangle && matches!(sketch.typed_outline(id), Some(Outline::Path { .. })));
        // A surviving corner in a different slot identifies a reordering. Match
        // physical endpoints and edges just as we do for an inserted corner.
        let old: Vec<_> = curves.iter().filter_map(|&id| {
            sketch.curve(id)?.ends().and_then(|(a, _)| sketch.point(a).ok())
        }).collect();
        same_tool
            // In a field, slot order is explicit. Moving one whole width can put
            // the new left corners exactly on the old right corners (N-352).
            && (ordered || !self.vertices.iter().enumerate().any(|(i, xy)| old.get(i) != Some(xy) && old.contains(xy)))
            && curves.len() == self.edges.len()
            && curves.iter().zip(&self.edges).all(|(&id, edge)| {
                matches!(
                    (sketch.curve(id), edge),
                    (Some(Curve::Line { .. }), Edge::Line)
                        | (Some(Curve::Circle { .. }), Edge::Circle(_))
                        | (Some(Curve::Arc { .. }), Edge::Arc { .. })
                )
            })
    }

    fn retype(&self, sketch: &mut Sketch, outline: OutlineId, curves: &[CurveId]) {
        if self.explicit_close {
            sketch.explicit_closures.insert(outline);
        } else {
            sketch.explicit_closures.remove(&outline);
        }
        for (i, &id) in curves.iter().enumerate() {
            let curve = sketch.curve(id).unwrap();
            let vertex = curve.ends().map(|(a, _)| a).or(curve.center()).unwrap();
            sketch.seed_point(vertex, self.vertices[i]);
            let replacement = match (&self.edges[i], curve) {
                (Edge::Circle(radius), Curve::Circle { center, .. }) => Curve::Circle { center, radius: *radius },
                (Edge::Arc { center: xy, clockwise, through }, Curve::Arc { center, start, end, .. }) => {
                    if let Some(p) = through {
                        sketch.arc_through.insert(id, *p);
                    }
                    sketch.seed_point(center, *xy);
                    Curve::Arc { center, start, end, clockwise: *clockwise }
                }
                _ => continue,
            };
            sketch.curves.iter_mut().find(|(k, _)| *k == id).unwrap().1 = replacement;
        }
    }
}

pub(super) fn curve_points(curve: Curve) -> impl Iterator<Item = PointId> {
    curve.center().into_iter().chain(curve.ends().into_iter().flat_map(|(a, b)| [a, b]))
}

impl Sketch {
    pub(super) fn add_point(&mut self, p: P2, ids: &mut SketchIds) -> Result<PointId, String> {
        let id = take_id(&mut ids[0])?;
        self.points.push((id, p));
        Ok(id)
    }
    pub(super) fn reverse_directed_angles(&mut self, reversed: &HashSet<CurveId>) {
        if reversed.is_empty() {
            return;
        }
        let geometry = self.geometry();
        for (_, constraint) in &mut self.constraints {
            if let Constraint::Angle(a, b, value) = constraint {
                if (reversed.contains(a) ^ reversed.contains(b)) && geometry.corner_angle_offset(*a, *b).is_none()
                    && geometry.arc_angle_rays(*a, *b).is_none() {
                    *value = (*value + 180.).rem_euclid(360.);
                }
            }
        }
    }
    fn seed_point(&mut self, id: PointId, p: P2) {
        if !self.constraints.iter().any(|(_, c)| *c == Constraint::Fix(id)) {
            self.points.iter_mut().find(|(k, _)| *k == id).unwrap().1 = p;
        }
    }
    pub(crate) fn append_outline(
        &mut self,
        id: OutlineId,
        o: &Outline,
        relations: &[DrawRelation],
        ids: &mut SketchIds,
        stored: bool,
    ) -> Result<(), String> {
        LoopSeed::from_outline(o, !relations.is_empty(), stored)?.append(self, id, relations, &[], ids)
    }
    pub(super) fn append_slot(
        &mut self,
        id: OutlineId,
        a: P2,
        b: P2,
        width: f64,
        keep_shape: bool,
        relations: &[DrawRelation],
        ids: &mut SketchIds,
    ) -> Result<(), String> {
        let first = ids[0];
        let SlotGeometry { length, vertices, .. } = SlotGeometry::new(a, b, width);
        if !length.is_finite() || length == 0. {
            return Err("A slot needs two different finite centres.".into());
        }
        if !width.is_finite() || width <= 0. {
            return Err("A slot needs a finite width greater than zero.".into());
        }
        let cap = |center| Edge::Arc { center, clockwise: false, through: None };
        LoopSeed {
            vertices: vertices.into(),
            edges: vec![Edge::Line, cap(b), Edge::Line, cap(a)],
            rectangle: false,
            explicit_close: false,
        }
        .append(self, id, &[], &[], ids)?;
        let edges = &self.outlines.last().unwrap().1;
        let [bottom, right, top, left] = edges[..] else { unreachable!() };
        let centers = [self.curve(left).unwrap().center().unwrap(), self.curve(right).unwrap().center().unwrap()];
        self.draw_relations(&[bottom, right, top, left], &centers, relations, first, ids)?;
        if !keep_shape { return Ok(()); }
        for rel in [
            Constraint::Tangent(bottom, right),
            Constraint::Tangent(right, top),
            Constraint::Tangent(top, left),
            Constraint::Tangent(left, bottom),
            Constraint::Parallel(bottom, top),
        ] {
            self.add_constraint(rel, ids)?;
        }
        Ok(())
    }
    pub(super) fn set_outline(&mut self, id: OutlineId, o: &Outline, ids: &mut SketchIds, ordered: bool) -> Result<(), String> {
        let mut seed = LoopSeed::from_outline(o, false, false)?;
        let index = self.outlines.iter().position(|(k, _)| *k == id).ok_or("Missing outline.")?;
        let curves = self.outlines[index].1.clone();
        if seed.matches(self, id, &curves, ordered) {
            // A rectangle can have crossed an axis in an earlier drag. Preserve
            // which corner each point occupies, even then.
            if ordered && seed.rectangle {
                let Some(Outline::Rect { center, .. }) = self.typed_outline(id) else {
                    return Err("The rectangle has changed.".into());
                };
                let bounds = o.bounds();
                for (xy, &edge) in seed.vertices.iter_mut().zip(&curves) {
                    let p = self.point(self.curve(edge).unwrap().ends().unwrap().0)?;
                    *xy = [0, 1].map(|i| bounds[usize::from(p[i] > center[i])][i]);
                }
            }
            if let (Some(p), Outline::Rect { center, .. }) = (self.rectangle_center_point(&curves), o) {
                self.seed_point(p, *center);
            }
            seed.retype(self, id, &curves);
        } else {
            self.outlines.remove(index);
            self.rectangles.remove(&id);
            self.explicit_closures.remove(&id);
            seed.append(self, id, &[], &curves, ids)?;
            self.remove_unowned_curves(curves);
            let outline = self.outlines.pop().unwrap();
            self.outlines.insert(index, outline);
        }
        Ok(())
    }
    pub(super) fn remove_outline(&mut self, id: OutlineId) -> Result<(), String> {
        let index = self.outlines.iter().position(|(k, _)| *k == id).ok_or("Missing outline.")?;
        let (_, curves) = self.outlines.remove(index);
        self.rectangles.remove(&id);
        self.explicit_closures.remove(&id);
        self.remove_unowned_curves(curves);
        Ok(())
    }
    fn remove_unowned_curves(&mut self, curves: Vec<CurveId>) {
        let mut removed: HashSet<_> = curves.into_iter().collect();
        for (_, ids) in &self.outlines {
            for c in ids {
                removed.remove(c);
            }
        }
        self.remove_curves(&removed);
    }

    pub(super) fn remove_curves(&mut self, removed: &HashSet<CurveId>) {
        self.remove_curves_keep_points(removed, &BTreeSet::new());
    }

    pub(super) fn remove_curves_keep_points(&mut self, removed: &HashSet<CurveId>, keep: &BTreeSet<PointId>) {
        let mut points = HashSet::new();
        for &(_, c) in &self.constraints {
            if let Constraint::FilletCorner(corner, line, _) = c {
                if removed.contains(&line) { points.insert(corner); }
            }
        }
        for &(_, c) in &self.constraints {
            if let Constraint::FilletCorner(corner, line, _) = c {
                if !removed.contains(&line) { points.remove(&corner); }
            }
        }
        self.curves.retain(|(c, curve)| {
            if removed.contains(c) {
                points.extend(curve_points(*curve));
                false
            } else {
                true
            }
        });
        for (_, curve) in &self.curves {
            for p in curve_points(*curve) {
                points.remove(&p);
            }
        }
        points.retain(|point| !keep.contains(point));
        self.arc_through.retain(|id, _| !removed.contains(id));
        self.points.retain(|(p, _)| !points.contains(p));
        self.constraints.retain(|(_, c)| !uses_removed(*c, &points, removed));
    }
}

pub(super) fn uses_removed(c: Constraint, points: &HashSet<PointId>, curves: &HashSet<CurveId>) -> bool {
    use Constraint::*;
    match c {
        Fix(p) => points.contains(&p),
        TranslationX(a,b,_) | TranslationY(a,b,_) | Coincident(a, b) | Distance(a, b, _)
        | HorizontalPoints(a, b) | VerticalPoints(a, b) => points.contains(&a) || points.contains(&b),
        Symmetric(p,end,c) | FilletCorner(p, c, end) => points.contains(&p) || points.contains(&end) || curves.contains(&c),
        ArcContact(p,c) | Midpoint(p,c) | PointOn(p, c) | DistanceToLine(p, c, _) | DiameterToLine(p, c, _) => points.contains(&p) || curves.contains(&c),
        DistanceToRound(spec, _) => curves.contains(&spec.rim) || match spec.from {
            solid_engine::RoundDistanceFrom::Point(p) => points.contains(&p),
            solid_engine::RoundDistanceFrom::Line(line) => curves.contains(&line),
        },
        Horizontal(c) | Vertical(c) | Length(c, _) | Diameter(c,_) | Radius(c, _) => curves.contains(&c),
        // A Tangent at a point says its point is on both curves: it goes with the point.
        TangentAt(a, b, p) => points.contains(&p) || curves.contains(&a) || curves.contains(&b),
        OffsetRadius(a,b,_) | Parallel(a, b) | Perpendicular(a, b) | Tangent(a, b) | Equal(a, b) | Angle(a, b, _) => {
            curves.contains(&a) || curves.contains(&b)
        }
    }
}
