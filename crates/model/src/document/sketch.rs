use super::{transform_bounds, Document, Item, ItemId, Kind, Solid};
use solid_engine::{
    plane_axes, solve_sketch, Constraint, ConstraintId, Curve, CurveId, Outline, Plane, PointId, Profile,
    SketchGeometry, Solved, P2,
};

mod loops;

/// Identifies an outline within its sketch. Address outlines by (ItemId, OutlineId).
pub type OutlineId = u64;
/// Next point, curve and constraint id. The exhausted sentinel is u32::MAX + 1.
pub(crate) type SketchIds = [u64; 3];
fn take_id(next: &mut u64) -> Result<u32, String> {
    let id = u32::try_from(*next).map_err(|_| "No sketch ids left.")?;
    *next += 1;
    Ok(id)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub plane: Plane,
    pub points: Vec<(PointId, P2)>,
    pub curves: Vec<(CurveId, Curve)>,
    pub constraints: Vec<(ConstraintId, Constraint)>,
    pub outlines: Vec<(OutlineId, Vec<CurveId>)>,
    // Preserve the rectangle tool's typed-size editor even after one of its relations is removed.
    pub(crate) rectangles: std::collections::BTreeSet<OutlineId>,
}

impl Sketch {
    pub fn new(plane: Plane) -> Self {
        Self {
            plane,
            points: vec![],
            curves: vec![],
            constraints: vec![],
            outlines: vec![],
            rectangles: Default::default(),
        }
    }
    pub(crate) fn minimum_ids(&self) -> SketchIds {
        fn next<T>(entries: &[(u32, T)]) -> u64 {
            entries.iter().map(|(id, _)| u64::from(*id) + 1).max().unwrap_or(1)
        }
        [next(&self.points), next(&self.curves), next(&self.constraints)]
    }
    fn geometry(&self) -> SketchGeometry {
        SketchGeometry {
            points: self.points.clone(),
            curves: self.curves.clone(),
            constraints: self.constraints.clone(),
        }
    }
    fn curve(&self, id: CurveId) -> Option<Curve> {
        self.curves.iter().find(|(k, _)| *k == id).map(|(_, c)| *c)
    }
    fn try_profile(&self, g: &SketchGeometry) -> Result<Profile, String> {
        let outlines = self
            .outlines
            .iter()
            .map(|(id, curves)| g.outline(curves).map_err(|e| format!("Outline {id}: {e}")))
            .collect::<Result<_, _>>()?;
        Ok(Profile { outlines })
    }
    pub(crate) fn profile(&self) -> Profile {
        self.try_profile(&self.geometry()).expect("committed loops are valid")
    }
    pub(crate) fn solve(&mut self, drag: Option<(PointId, P2)>) -> Result<Profile, String> {
        let mut g = self.geometry();
        let solved = solve_sketch(&g, drag).map_err(|e| {
            let names: Vec<_> = e.failing.iter().filter_map(|id| self.constraint_name(*id)).collect();
            if names.is_empty() {
                e.message
            } else {
                format!("{} Conflicts with {}.", e.message, names.join(", "))
            }
        })?;
        g.apply_solution(&solved);
        let profile = self.try_profile(&g)?;
        for ((id, _), o) in self.outlines.iter().zip(&profile.outlines) {
            o.validate().map_err(|e| format!("Outline {id}: {e}"))?;
        }
        self.points = g.points;
        self.curves = g.curves;
        Ok(profile)
    }
    fn typed_outline(&self, id: OutlineId) -> Option<Outline> {
        let (_, curves) = self.outlines.iter().find(|(k, _)| *k == id)?;
        let o = self.geometry().outline(curves).ok()?;
        if self.rectangles.contains(&id) {
            let [[l, b], [r, t]] = o.bounds();
            let scale = (r - l).max(t - b).max(1.);
            let close = |a: f64, b: f64| (a - b).abs() < 1e-9 * scale;
            let corner = |[x, y]: P2| (close(x, l) || close(x, r)) && (close(y, b) || close(y, t));
            if let Outline::Path { start, segments } = &o {
                if corner(*start)
                    && segments.iter().all(|s| matches!(s, solid_engine::Segment::Line { to } if corner(*to)))
                {
                    return Some(Outline::Rect { center: [l + (r - l) / 2., b + (t - b) / 2.], size: [r - l, t - b] });
                }
            }
        }
        Some(o)
    }

    fn curve_name(&self, id: CurveId) -> Option<String> {
        let name = match self.curve(id)? {
            Curve::Line { .. } => "Line",
            Curve::Circle { .. } => "Circle",
            Curve::Arc { .. } => "Arc",
        };
        Some(format!("{name} {id}"))
    }
    fn constraint_name(&self, id: ConstraintId) -> Option<String> {
        use Constraint::*;
        let curve = |k| self.curve_name(k).unwrap_or_else(|| format!("Curve {k}"));
        let &(_, c) = self.constraints.iter().find(|(k, _)| *k == id)?;
        Some(match c {
            Fix(p) => format!("Fix: Point {p}"),
            Coincident(a, b) => format!("Coincident: Point {a}, Point {b}"),
            PointOn(p, c) => format!("Point on: Point {p}, {}", curve(c)),
            Horizontal(c) => format!("Horizontal: {}", curve(c)),
            Vertical(c) => format!("Vertical: {}", curve(c)),
            Parallel(a, b) => format!("Parallel: {}, {}", curve(a), curve(b)),
            Perpendicular(a, b) => format!("Perpendicular: {}, {}", curve(a), curve(b)),
            Tangent(a, b) => format!("Tangent: {}, {}", curve(a), curve(b)),
            Equal(a, b) => format!("Equal: {}, {}", curve(a), curve(b)),
            Length(_, v) => format!("Length {id} = {} mm", shown(v)),
            Distance(_, _, v) => format!("Distance {id} = {} mm", shown(v)),
            DistanceToLine(_, _, v) => format!("Distance to line {id} = {} mm", shown(v)),
            Radius(_, v) => format!("Radius {id} = {} mm", shown(v)),
            Angle(_, _, v) => format!("Angle {id} = {}°", shown(v)),
        })
    }
}

/// A value in a name: up to three decimals, no trailing zeros (as the panels show numbers).
fn shown(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        text = "0".into();
    }
    text
}

pub(crate) fn valid_height(height: f64) -> bool {
    height.is_finite() && height != 0.
}
pub(crate) fn valid_angle(angle: f64) -> bool {
    angle > 0. && angle <= 360.
}

impl Document {
    /// A new, empty root sketch in the origin-based plane.
    pub fn add_sketch(&mut self, plane: Plane) -> ItemId {
        self.insert_feature("Sketch", Kind::Sketch(Sketch::new(plane)))
    }

    /// Insert and place a sketch in one undo step. Invalid coordinates leave the document alone.
    pub fn add_sketch_placed(&mut self, plane: Plane, position: [f64; 3], rotation: [f64; 3]) -> Option<ItemId> {
        position
            .iter()
            .chain(&rotation)
            .all(|x| x.is_finite())
            .then(|| self.insert_feature_placed("Sketch", Kind::Sketch(Sketch::new(plane)), position, rotation))
    }

    fn insert_feature(&mut self, label: &str, kind: Kind) -> ItemId {
        self.insert_feature_placed(label, kind, [0.; 3], [0.; 3])
    }

    fn insert_feature_placed(&mut self, label: &str, kind: Kind, position: [f64; 3], rotation: [f64; 3]) -> ItemId {
        self.insert(Item {
            id: self.next_id,
            name: format!("{label} {}", self.next_number(label)),
            kind,
            position,
            rotation,
            color: self.next_color(),
            visible: true,
            suppressed: false,
        })
    }

    fn sketch(&self, id: ItemId) -> Option<&Sketch> {
        self.item(id)?.sketch()
    }

    /// The current outlines, in drawing order and in sketch coordinates.
    pub fn profile_of(&self, sketch: ItemId) -> Option<Profile> {
        Some(self.sketch(sketch)?.profile())
    }

    /// Detached geometry for solving a preview on a worker.
    pub fn sketch_geometry(&self, sketch: ItemId) -> Option<SketchGeometry> {
        Some(self.sketch(sketch)?.geometry())
    }
    /// Current degrees of freedom, movable points and redundant constraints.
    pub fn sketch_state(&self, sketch: ItemId) -> Option<Solved> {
        solve_sketch(&self.sketch_geometry(sketch)?, None).ok()
    }
    pub fn sketch_curve_name(&self, sketch: ItemId, id: CurveId) -> Option<String> {
        self.sketch(sketch)?.curve_name(id)
    }
    pub fn sketch_constraint_name(&self, sketch: ItemId, id: ConstraintId) -> Option<String> {
        self.sketch(sketch)?.constraint_name(id)
    }

    /// The legacy typed-size editor can present rectangle fields while the four edges are axis-aligned.
    /// Other loops are returned in the same form as profile_of.
    pub fn sketch_outline(&self, sketch: ItemId, id: OutlineId) -> Option<Outline> {
        self.sketch(sketch)?.typed_outline(id)
    }

    // Allocation happens on the candidate too. Only a committed edit consumes ids, and undo
    // restores the geometry while leaving the high-water marks in the document.
    fn edit_sketch<T>(
        &mut self,
        id: ItemId,
        drag: Option<(PointId, P2)>,
        edit: impl FnOnce(&mut Sketch, &mut SketchIds) -> Result<T, String>,
    ) -> Result<(T, bool), String> {
        let mut sketch = self.sketch(id).ok_or("The selected item is not a sketch.")?.clone();
        let mut ids = self.sketch_next_ids(id, &sketch);
        let value = edit(&mut sketch, &mut ids)?;
        let profile = sketch.solve(drag)?;
        let parent = self.parent_of(id).and_then(|p| self.item(p));
        if parent.is_some_and(|p| matches!(p.kind, Kind::Revolve { .. }))
            && profile.outlines.iter().any(|o| o.bounds()[0][0] < 0.)
        {
            return Err("A revolved outline must stay on one side of its axis.".into());
        }
        let changed = self.change(id, |item| item.kind = Kind::Sketch(sketch));
        if changed {
            self.sketch_ids.insert(id, ids);
        }
        Ok((value, changed))
    }
    /// Append a tool's closed outline as one undo step.
    pub fn sketch_add(&mut self, sketch: ItemId, outline: Outline) -> Option<OutlineId> {
        self.try_sketch_add(sketch, outline).ok()
    }
    /// Append an outline, returning a displayable reason if it cannot be committed.
    pub fn try_sketch_add(&mut self, sketch: ItemId, outline: Outline) -> Result<OutlineId, String> {
        let id = self.next_outline_id;
        let next = id.checked_add(1).ok_or("No outline ids left.")?;
        self.edit_sketch(sketch, None, |s, ids| s.append_outline(id, &outline, ids))?;
        self.next_outline_id = next;
        Ok(id)
    }
    pub fn sketch_set(&mut self, sketch: ItemId, id: OutlineId, outline: Outline) -> bool {
        self.try_sketch_set(sketch, id, outline).unwrap_or(false)
    }
    /// Retype a loop. Ok(false) means the constraints kept the current geometry.
    pub fn try_sketch_set(&mut self, sketch: ItemId, id: OutlineId, outline: Outline) -> Result<bool, String> {
        self.edit_sketch(sketch, None, |s, ids| s.set_outline(id, &outline, ids)).map(|(_, changed)| changed)
    }
    pub fn sketch_remove(&mut self, sketch: ItemId, id: OutlineId) -> bool {
        self.try_sketch_remove(sketch, id).unwrap_or(false)
    }
    pub fn try_sketch_remove(&mut self, sketch: ItemId, id: OutlineId) -> Result<bool, String> {
        self.edit_sketch(sketch, None, |s, _| s.remove_outline(id)).map(|(_, changed)| changed)
    }
    /// Insert a relation or driving dimension, solve, and return its stable sketch-local id.
    pub fn sketch_constrain(&mut self, sketch: ItemId, c: Constraint) -> Result<ConstraintId, String> {
        Ok(self.sketch_constrain_many(sketch, &[c])?[0])
    }
    /// Apply one toolbar operation to several entities in a single solve and undo step.
    pub fn sketch_constrain_many(
        &mut self,
        sketch: ItemId,
        constraints: &[Constraint],
    ) -> Result<Vec<ConstraintId>, String> {
        self.edit_sketch(sketch, None, |s, ids| {
            constraints
                .iter()
                .map(|&c| {
                    let id = take_id(&mut ids[2])?;
                    s.constraints.push((id, c));
                    Ok(id)
                })
                .collect()
        })
        .map(|(ids, _)| ids)
    }
    pub fn sketch_unconstrain(&mut self, sketch: ItemId, id: ConstraintId) -> bool {
        self.edit_sketch(sketch, None, |s, _| {
            let index = s.constraints.iter().position(|(k, _)| *k == id).ok_or("Missing constraint.")?;
            s.constraints.remove(index);
            Ok(())
        })
        .is_ok()
    }
    /// Edit the driving value in millimetres or degrees. Return a panel-ready error on failure.
    pub fn sketch_set_dimension(&mut self, sketch: ItemId, id: ConstraintId, value: f64) -> Result<(), String> {
        use Constraint::*;
        self.edit_sketch(sketch, None, |s, _| {
            let (_, c) = s.constraints.iter_mut().find(|(k, _)| *k == id).ok_or("Missing dimension.")?;
            match c {
                Length(_, v) | Distance(_, _, v) | DistanceToLine(_, _, v) | Radius(_, v) | Angle(_, _, v) => {
                    *v = value
                }
                _ => return Err(format!("Constraint {id} is not a driving dimension.")),
            }
            Ok(())
        })
        .map(|_| ())
    }
    /// Commit a finished drag. A fixed point stays where it is and creates no undo step.
    pub fn sketch_move_point(&mut self, sketch: ItemId, p: PointId, to: P2) -> Result<(), String> {
        self.edit_sketch(sketch, Some((p, to)), |_, _| Ok(())).map(|_| ())
    }

    fn root_profile(&self, id: ItemId) -> Option<&Sketch> {
        let s = self.sketch(id)?;
        (!s.outlines.is_empty() && self.parent_of(id).is_none()).then_some(s)
    }

    /// Make a one-sided extrusion from a nonempty root sketch.
    pub fn extrude(&mut self, sketch: ItemId, height: f64) -> Option<ItemId> {
        self.root_profile(sketch)?;
        if !valid_height(height) {
            return None;
        }
        Some(self.insert_feature("Extrude", Kind::Extrude { sketch, height, both: false }))
    }

    /// Turn a nonempty root sketch about its v axis.
    pub fn revolve(&mut self, sketch: ItemId, angle: f64) -> Option<ItemId> {
        let s = self.root_profile(sketch)?;
        if !valid_angle(angle) || s.profile().outlines.iter().any(|o| o.bounds()[0][0] < 0.) {
            return None;
        }
        Some(self.insert_feature("Revolve", Kind::Revolve { sketch, angle }))
    }

    /// Set the total signed height and whether the extrusion straddles the plane.
    pub fn set_extrude(&mut self, id: ItemId, height: f64, both: bool) -> bool {
        valid_height(height)
            && self.change(id, |item| {
                if let Kind::Extrude { height: h, both: b, .. } = &mut item.kind {
                    *h = height;
                    *b = both;
                }
            })
    }

    /// Set the turn in degrees, greater than zero and at most 360.
    pub fn set_revolve(&mut self, id: ItemId, angle: f64) -> bool {
        valid_angle(angle)
            && self.change(id, |item| {
                if let Kind::Revolve { angle: a, .. } = &mut item.kind {
                    *a = angle;
                }
            })
    }

    pub(super) fn sketch_solid(&self, id: ItemId, feature: impl FnOnce(Profile, Plane) -> Solid) -> Option<Solid> {
        let item = self.item(id)?;
        let sketch = item.sketch()?;
        Some(item.place(feature(sketch.profile(), sketch.plane)))
    }

    /// Conservative bounds for adding a primitive, without building a solid on the UI thread.
    /// A partial revolve fits inside the full turn about v.
    pub(super) fn feature_bounds(&self, id: ItemId, extrusion: Option<(f64, bool)>) -> [[f64; 3]; 2] {
        let item = self.item(id).expect("a feature owns its sketch");
        let sketch = item.sketch().expect("a feature input is a sketch");
        let (u, v, n) = plane_axes(sketch.plane);
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for outline in &sketch.profile().outlines {
            let [[u0, v0], [u1, v1]] = outline.bounds();
            let (us, ns) = match extrusion {
                Some((h, true)) => ([u0, u1], [-h / 2., h / 2.]),
                Some((h, false)) => ([u0, u1], [0., h]),
                None => ([-u1, u1], [-u1, u1]),
            };
            // Each world axis is exactly one signed sketch axis, so opposite corners suffice.
            for (x, y, z) in [(us[0], v0, ns[0]), (us[1], v1, ns[1])] {
                for axis in 0..3 {
                    let p = x * u[axis] + y * v[axis] + z * n[axis];
                    min[axis] = min[axis].min(p);
                    max[axis] = max[axis].max(p);
                }
            }
        }
        if sketch.outlines.is_empty() {
            return [item.position; 2];
        }
        transform_bounds(item.position, item.rotation, [min, max])
    }
}
