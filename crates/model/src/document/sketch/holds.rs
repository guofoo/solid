//! What holds a point on a curve, and what follows from it (trim2's third round).
//!
//! A Tangent at a point says three things: the point is on the first curve, on the second, and
//! the curves have one direction there. Its saved equation holds the third only; the first two
//! are held by the sketch's other relations. `held_on` is the one answer to "is this point held
//! on this curve", and `release_unheld_tangents` is the one place that keeps the file true: every
//! edit of a sketch passes it (`Document::edit_sketch`), and so does a sketch read from a file.
use super::*;

impl Sketch {
    /// The points joined to `p` by Coincident relations, `p` included.
    pub(crate) fn coincident_class(&self, p: PointId) -> BTreeSet<PointId> {
        let mut class = BTreeSet::from([p]);
        loop {
            let before = class.len();
            for &(_, c) in &self.constraints {
                if let Constraint::Coincident(a, b) = c {
                    if class.contains(&a) || class.contains(&b) {
                        class.extend([a, b]);
                    }
                }
            }
            if class.len() == before {
                return class;
            }
        }
    }

    /// Whether the sketch's own relations hold point `p` on curve `k`: `p`, or a point joined
    /// to it by Coincident, is an end of `k`, or lies on it by a Point on, a contact, a
    /// Midpoint or a fillet corner. Where a point merely lies is not a hold.
    pub(crate) fn held_on(&self, p: PointId, k: CurveId) -> bool {
        let Some(curve) = self.curve(k) else { return false };
        let ends = curve.ends();
        self.coincident_class(p).into_iter().any(|q| {
            ends.is_some_and(|(a, b)| a == q || b == q)
                || self.constraints.iter().any(|&(_, c)| {
                    use Constraint::*;
                    match c {
                        PointOn(x, on) | ArcContact(x, on) | Midpoint(x, on) | FilletCorner(x, on, _) => x == q && on == k,
                        Fix(_) | Coincident(..) | Horizontal(_) | Vertical(_) | HorizontalPoints(..) | VerticalPoints(..)
                        | Parallel(..) | Perpendicular(..) | Tangent(..) | TangentAt(..) | Equal(..) | Length(..)
                        | Distance(..) | DistanceToLine(..) | DistanceToRound(..) | DiameterToLine(..) | Radius(..)
                        | Angle(..) | Diameter(..) | Symmetric(..) | TranslationX(..) | TranslationY(..)
                        | OffsetRadius(..) => false,
                    }
                })
        })
    }

    /// Whether the Tangent at a point `p` of curves `a` and `b` is held: its point exists and
    /// is held on both curves. The curve it is not held on, if any.
    pub(crate) fn tangent_at_unheld_on(&self, a: CurveId, b: CurveId, p: PointId) -> Option<Option<CurveId>> {
        if self.point(p).is_err() {
            return Some(None);
        }
        [a, b].into_iter().find(|&k| !self.held_on(p, k)).map(Some)
    }

    /// Turn every Tangent at a point whose point is no longer held on both curves into the
    /// plain Tangent of the same two curves, under the same id. Returns what to tell the
    /// person, one sentence for each.
    pub(crate) fn release_unheld_tangents(&mut self) -> Vec<String> {
        let mut said = Vec::new();
        for i in 0..self.constraints.len() {
            let (k, c) = self.constraints[i];
            let Constraint::TangentAt(a, b, p) = c else { continue };
            let Some(off) = self.tangent_at_unheld_on(a, b, p) else { continue };
            let label = self.constraint_label(k, Constraint::Tangent(a, b)).unwrap_or_else(|| format!("Tangent {k}"));
            let name = |s: &Self, k: CurveId| s.curve_name(k).unwrap_or_else(|| format!("Curve {k}"));
            let why = match off {
                Some(curve) => format!("nothing holds Point {p} on {} now", name(self, curve)),
                None => format!("Point {p} is gone"),
            };
            said.push(format!("{label} no longer names Point {p}: {why}. The curves stay tangent"));
            self.constraints[i].1 = Constraint::Tangent(a, b);
        }
        said
    }
}
