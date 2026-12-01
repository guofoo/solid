use super::{Curve, CurveId, SketchGeometry};
use crate::BuildError;

/// A half turn reverses the incoming side so both rays leave their common endpoint.
pub(super) fn corner_offset<T: PartialEq>((a, b): (T, T), (c, d): (T, T)) -> Option<f64> {
    if a == c || b == d {
        Some(0.)
    } else if a == d || b == c {
        Some(180.)
    } else {
        None
    }
}
pub(super) fn wrapped(value: f64) -> f64 {
    if (-180. ..=180.).contains(&value) {
        value
    } else {
        (value + 180.).rem_euclid(360.) - 180.
    }
}
pub(super) fn directed(a: [f64; 2], b: [f64; 2]) -> f64 {
    // Normalize before multiplying so short, distinct lines still have a measurable angle.
    let u = a.map(|x| x / a[0].hypot(a[1]));
    let v = b.map(|x| x / b[0].hypot(b[1]));
    (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).to_degrees()
}
impl SketchGeometry {
    fn coincident_ids(&self) -> std::collections::HashMap<u32, u32> {
        let mut parents = std::collections::HashMap::new();
        let root = |mut id, parents: &std::collections::HashMap<u32, u32>| {
            while let Some(&p) = parents.get(&id) { id = p; }
            id
        };
        for (_, c) in &self.constraints {
            if let super::Constraint::Coincident(a, b) = *c {
                let (x, y) = (root(a, &parents), root(b, &parents));
                if x != y { parents.insert(x, y); }
            }
        }
        parents.keys().map(|&id| (id, root(id, &parents))).collect()
    }

    /// For each dimension at a shared corner, which lines must be reversed to point away
    /// from that corner. Retained fillet corners count as the overall endpoints.
    pub fn angle_guide_reversals(&self) -> std::collections::HashMap<(CurveId, CurveId), [bool; 2]> {
        use std::collections::HashMap;
        let roots = self.coincident_ids();
        let root = |p| roots.get(&p).copied().unwrap_or(p);
        let retained: HashMap<_, _> = self.constraints.iter().filter_map(|(_, c)| match *c {
            super::Constraint::FilletCorner(corner, side, contact) => Some(((side, contact), corner)),
            _ => None,
        }).collect();
        let ends: HashMap<_, _> = self.curves.iter().filter_map(|(k, c)| {
            let (p, q) = c.ends()?;
            let end = |p| root(*retained.get(&(*k, p)).unwrap_or(&p));
            Some((*k, (end(p), end(q))))
        }).collect();
        self.constraints.iter().filter_map(|(_, c)| {
            let super::Constraint::Angle(a, b, _) = *c else { return None };
            let (&(p, q), &(r, s)) = (ends.get(&a)?, ends.get(&b)?);
            corner_offset((p, q), (r, s))?;
            Some(((a, b), [q == r || q == s, s == p || s == q]))
        }).collect()
    }

    pub fn corner_angle_offset(&self, a: CurveId, b: CurveId) -> Option<f64> {
        let (l, m) = (self.dimension_ends(a)?.into(), self.dimension_ends(b)?.into());
        if let Some(offset) = corner_offset(l, m) { return Some(offset); }
        let ids = self.coincident_ids();
        let id = |p| *ids.get(&p).unwrap_or(&p);
        corner_offset((id(l.0), id(l.1)), (id(m.0), id(m.1)))
    }

    /// Ends that can turn about the corner, including a corner joined by Coincident.
    /// Separate directed lines turn about their respective starts.
    pub fn angle_far_ends(&self, a: CurveId, b: CurveId) -> Option<[super::PointId; 2]> {
        let [p, q] = self.dimension_ends(a)?;
        let [r, s] = self.dimension_ends(b)?;
        let roots = self.coincident_ids();
        let root = |p| roots.get(&p).copied().unwrap_or(p);
        Some([
            if root(q) == root(r) || root(q) == root(s) { p } else { q },
            if root(s) == root(p) || root(s) == root(q) { r } else { s },
        ])
    }

    /// Measure an unsigned corner at a shared vertex, or the CCW turn (0 to 360 degrees) between
    /// the stored directions of two separate lines, in degrees.
    pub fn line_angle(&self, a: CurveId, b: CurveId) -> Result<f64, BuildError> {
        let line = |id| {
            let Curve::Line { a, b } = self.curve(id)? else {
                return Err(BuildError::new("Angle needs two lines."));
            };
            let (p, q) = (self.point(a)?, self.point(b)?);
            Ok([q[0] - p[0], q[1] - p[1]])
        };
        let u = line(a)?;
        let v = line(b)?;
        let phi = directed(u, v);
        if !phi.is_finite() {
            return Err(BuildError::new("Angle needs two nonzero finite lines."));
        }
        Ok(self.corner_angle_offset(a, b).map_or(phi.rem_euclid(360.), |offset| wrapped(phi + offset).abs()))
    }
}
