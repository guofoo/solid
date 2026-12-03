//! Distances to an analytic support rim in the sketch plane.
use super::PartLine;
use crate::{Constraint, Curve, CurveId, PointId, Profile, SketchGeometry, P2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundDistanceFrom {
    Point(PointId),
    Line(CurveId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundMeasure {
    Centre,
    Nearest,
    Farthest,
}

impl RoundMeasure {
    pub const ALL: [Self; 3] = [Self::Centre, Self::Nearest, Self::Farthest];

    pub fn label(self) -> &'static str {
        match self {
            Self::Centre => "Centre",
            Self::Nearest => "Nearest side",
            Self::Farthest => "Farthest side",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundDistance {
    pub from: RoundDistanceFrom,
    pub rim: CurveId,
    pub measure: RoundMeasure,
    /// Nearest on the inside continues to hold the inside clearance if the rim grows.
    pub inside: bool,
}

impl RoundDistance {
    pub(crate) fn centre_gap(self, radius: f64, value: f64) -> Result<f64, String> {
        let target = match self.measure {
            RoundMeasure::Centre => value,
            RoundMeasure::Nearest if self.inside => radius - value,
            RoundMeasure::Nearest => radius + value,
            RoundMeasure::Farthest => value - radius,
        };
        if !(value >= 0. && target >= -crate::SMALLEST_LENGTH && value.is_finite() && target.is_finite()) {
            return Err("The distance cannot hold to that side of the rim. Edit its value or choose Centre.".into());
        }
        Ok(target.max(0.))
    }

    pub(crate) fn from_seeds(
        self, stored: &SketchGeometry, projected: &SketchGeometry, value: f64,
    ) -> Option<Vec<(PointId, P2)>> {
        let (old, old_radius) = stored.round_centre(self.rim)?;
        let (new, radius) = projected.round_centre(self.rim)?;
        if old == new && old_radius == radius {
            return None;
        }
        let gap = self.centre_gap(radius, value).ok()?;
        let [near, _] = stored.round_distance_witnesses(RoundDistance {
            measure: RoundMeasure::Centre,
            ..self
        })?;
        let direction = [near[0] - old[0], near[1] - old[1]];
        let norm = direction[0].hypot(direction[1]);
        let unit = if norm > 0. {
            direction.map(|d| d / norm)
        } else if let RoundDistanceFrom::Line(line) = self.from {
            let [a, b] = stored.line_points(line)?;
            let n = [a[1] - b[1], b[0] - a[0]];
            n.map(|d| d / n[0].hypot(n[1]))
        } else {
            [1., 0.]
        };
        match self.from {
            RoundDistanceFrom::Point(p) => Some(vec![(p, [new[0] + gap * unit[0], new[1] + gap * unit[1]])]),
            RoundDistanceFrom::Line(line) => {
                let (a, b) = stored.curve(line).ok()?.ends()?;
                let [p, q] = stored.line_points(line)?;
                let axis = PartLine::through(p, q)?;
                let new_foot = axis.foot(new);
                let shift = std::array::from_fn::<_, 2, _>(|i| new[i] + gap * unit[i] - new_foot[i]);
                Some(vec![
                    (a, [p[0] + shift[0], p[1] + shift[1]]),
                    (b, [q[0] + shift[0], q[1] + shift[1]]),
                ])
            }
        }
    }
}

impl SketchGeometry {
    fn round_centre(&self, rim: CurveId) -> Option<(P2, f64)> {
        match self.curve(rim).ok()? {
            Curve::Circle { center, radius } => Some((self.point(center).ok()?, radius)),
            Curve::Arc { center, start, .. } => {
                let c = self.point(center).ok()?;
                let p = self.point(start).ok()?;
                Some((c, (p[0] - c[0]).hypot(p[1] - c[1])))
            }
            Curve::Line { .. } => None,
        }
    }

    fn line_points(&self, line: CurveId) -> Option<[P2; 2]> {
        let Curve::Line { a, b } = self.curve(line).ok()? else { return None };
        Some([self.point(a).ok()?, self.point(b).ok()?])
    }

    /// The witnesses from the selected point or its line's normal to the support.
    pub fn round_distance_witnesses(&self, spec: RoundDistance) -> Option<[P2; 2]> {
        let (centre, radius) = self.round_centre(spec.rim)?;
        let (source, fallback) = match spec.from {
            RoundDistanceFrom::Point(p) => (self.point(p).ok()?, [1., 0.]),
            RoundDistanceFrom::Line(line) => {
                let [a, b] = self.line_points(line)?;
                (PartLine::through(a, b)?.foot(centre), [a[1] - b[1], b[0] - a[0]])
            }
        };
        let signed_radius = match spec.measure {
            RoundMeasure::Centre => return Some([source, centre]),
            RoundMeasure::Nearest => radius,
            RoundMeasure::Farthest => -radius,
        };
        let mut ray = [source[0] - centre[0], source[1] - centre[1]];
        if ray == [0., 0.] {
            ray = fallback;
        }
        let norm = ray[0].hypot(ray[1]);
        Some([source, std::array::from_fn(|i| centre[i] + signed_radius * (ray[i] / norm))])
    }

    pub fn dimension_to_round(&self, from: RoundDistanceFrom, rim: CurveId, measure: RoundMeasure) -> Option<Constraint> {
        let mut spec = RoundDistance { from, rim, measure, inside: false };
        if measure == RoundMeasure::Nearest {
            let [p, centre] = self.round_distance_witnesses(RoundDistance { measure: RoundMeasure::Centre, ..spec })?;
            spec.inside = (p[0] - centre[0]).hypot(p[1] - centre[1]) < self.round_centre(rim)?.1;
        }
        let [p, q] = self.round_distance_witnesses(spec)?;
        Some(Constraint::DistanceToRound(spec, (p[0] - q[0]).hypot(p[1] - q[1])))
    }

    /// Is the material on the outside of a cylindrical side of this Revolve?
    pub fn is_revolve_bore_wall(&self, profile: &Profile, curve: CurveId, axis: [P2; 2]) -> bool {
        if self.axis_dimension_endpoint(curve, axis).is_none() {
            return false;
        }
        let Some([a, b]) = self.line_points(curve) else { return false };
        let Some(axis) = PartLine::through(axis[0], axis[1]) else { return false };
        let middle = std::array::from_fn(|i| 0.5 * (a[i] + b[i]));
        let centre = axis.foot(middle);
        let radial = [middle[0] - centre[0], middle[1] - centre[1]];
        let radius = radial[0].hypot(radial[1]);
        if radius <= crate::SMALLEST_LENGTH {
            return false;
        }
        let step = crate::SMALLEST_LENGTH / radius;
        let footprint = crate::sketch::footprint::Footprint::new(profile);
        let area = footprint.area(&[]);
        area.contains(std::array::from_fn(|i| middle[i] + step * radial[i]))
            && !area.contains(std::array::from_fn(|i| middle[i] - step * radial[i]))
    }
}
