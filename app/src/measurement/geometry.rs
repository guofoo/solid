//! Closest locations on finite edges and infinite cylindrical axes.
use super::*;

#[derive(Debug)]
pub(super) enum Geometry {
    Line(Line, String),
    Round(Line, f64, String),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Line {
    pub at: P3,
    pub along: P3,
    extent: Option<f64>,
}

impl Line {
    pub fn edge(a: P3, b: P3) -> Self {
        let delta = sub(b, a);
        Self {
            at: a,
            along: normalize(delta),
            extent: Some(length(delta)),
        }
    }

    pub fn axis(at: P3, along: P3) -> Self {
        Self {
            at,
            along: normalize(along),
            extent: None,
        }
    }

    /// Give a family of equally short lines a location close to the click.
    pub fn with_anchor_near(self, point: P3) -> Self {
        debug_assert!(self.extent.is_none());
        Self {
            at: self.nearest(point),
            ..self
        }
    }

    fn place(self, distance: f64) -> P3 {
        let distance = self.extent.map_or(distance, |end| distance.clamp(0., end));
        add(self.at, scale(self.along, distance))
    }

    fn nearest(self, point: P3) -> P3 {
        self.place(dot(sub(point, self.at), self.along))
    }

    fn closest(self, other: Self) -> [P3; 2] {
        let delta = sub(self.at, other.at);
        let b = dot(self.along, other.along);
        let d = dot(self.along, delta);
        let e = dot(other.along, delta);
        let cross2 = dot(
            cross(self.along, other.along),
            cross(self.along, other.along),
        );
        let s = if cross2 > 1e-16 {
            (b * e - d) / cross2
        } else {
            0.
        };
        let a = self.place(s);
        let y = other.nearest(a);
        let x = self.nearest(y);
        let mut best = [x, y];
        let mut distance = length(sub(x, y));
        // A constrained minimum with either parameter on a segment endpoint.
        for k in 0..2 {
            let (line, opposite) = if k == 0 { (self, other) } else { (other, self) };
            if let Some(end) = line.extent {
                for t in [0., end] {
                    let a = line.place(t);
                    let b = opposite.nearest(a);
                    let candidate = length(sub(a, b));
                    if candidate < distance {
                        best = if k == 0 { [a, b] } else { [b, a] };
                        distance = candidate;
                    }
                }
            }
        }
        best
    }

    fn to_plane(self, face: &PlaneAt, picked: P3) -> [P3; 2] {
        let slope = dot(self.along, face.normal);
        let at = if slope.abs() > 1e-8 {
            self.place(dot(sub(face.point, self.at), face.normal) / slope)
        } else {
            self.nearest(picked)
        };
        [
            at,
            add(
                at,
                scale(face.normal, dot(sub(face.point, at), face.normal)),
            ),
        ]
    }
}

impl Geometry {
    fn line(&self) -> Line {
        match self {
            Self::Line(line, _) | Self::Round(line, _, _) => *line,
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::Line(_, name) | Self::Round(_, _, name) => name,
        }
    }

    pub fn describe(&self) -> Option<String> {
        let Self::Round(line, diameter, name) = self else {
            return None;
        };
        let anchor = line.nearest([0.; 3]).map(show_number);
        let along = line.along.map(show_number);
        Some(format!(
            "{name}: diameter {} mm. Through ({}, {}, {}) mm, direction ({}, {}, {})",
            show_number(*diameter),
            anchor[0],
            anchor[1],
            anchor[2],
            along[0],
            along[1],
            along[2]
        ))
    }
}

pub(super) struct Distance {
    pub points: [P3; 2],
    pub status: String,
}

pub(super) fn distance(a: &Endpoint, b: &Endpoint) -> Option<Distance> {
    let (points, angle) = match (&a.geometry, &b.geometry) {
        (Some(x), Some(y)) => {
            let u = x.line();
            let v = y.line();
            let sin = length(cross(u.along, v.along));
            let angle = (matches!((x, y), (Geometry::Line(..), Geometry::Line(..))) && sin > 1e-8)
                .then(|| sin.atan2(dot(u.along, v.along).abs()).to_degrees());
            (u.closest(v), angle)
        }
        (Some(x), None) => {
            let line = x.line();
            (
                if let (Geometry::Round(..), Some(face)) = (x, &b.face) {
                    line.to_plane(face, b.point)
                } else {
                    [line.nearest(b.point), b.point]
                },
                None,
            )
        }
        (None, Some(y)) => {
            let line = y.line();
            (
                if let (Geometry::Round(..), Some(face)) = (y, &a.face) {
                    let [p, q] = line.to_plane(face, a.point);
                    [q, p]
                } else {
                    [a.point, line.nearest(a.point)]
                },
                None,
            )
        }
        _ => return None,
    };
    let name = |p: &Endpoint| {
        p.geometry
            .as_ref()
            .map(|g| g.name().to_owned())
            .unwrap_or_else(|| {
                if p.face.is_some() {
                    p.name.clone()
                } else {
                    format!("Point on {}", p.name)
                }
            })
    };
    let mut status = format!(
        "{} to {}: {} mm",
        name(a),
        name(b),
        show_number(length(sub(points[0], points[1])))
    );
    if let Some(degrees) = angle {
        status.push_str(&format!(
            " shortest distance. Edge angle {}°",
            show_number(degrees)
        ));
    }
    Some(Distance { points, status })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_edges_report_parallel_distance_or_angle_and_shortest_distance() {
        fn edge(name: &str, a: P3, b: P3) -> Endpoint {
            Endpoint {
                anchor: Anchor {
                    hit: Hit {
                        body: 0,
                        point: a,
                        part: None,
                    },
                    section: None,
                },
                revision: 0,
                point: a,
                face: None,
                edge: None,
                name: String::new(),
                geometry: Some(Geometry::Line(Line::edge(a, b), name.into())),
            }
        }
        let a = edge("Line 1", [0., 0., 0.], [4., 0., 0.]);
        let parallel = edge("Line 2", [1., 3., 4.], [5., 3., 4.]);
        assert_eq!(
            distance(&a, &parallel).unwrap().status,
            "Line 1 to Line 2: 5 mm"
        );
        let skew = edge("Line 3", [2., -2., 3.], [2., 2., 3.]);
        let result = distance(&a, &skew).unwrap();
        assert_eq!(
            result.status,
            "Line 1 to Line 3: 3 mm shortest distance. Edge angle 90°"
        );
        assert_eq!(result.points, [[2., 0., 0.], [2., 0., 3.]]);
    }

    #[test]
    fn finite_edges_clamp_but_axes_can_meet_beyond_the_picked_points() {
        let a = Line::edge([0., 0., 0.], [4., 0., 0.]);
        let b = Line::edge([5., -2., 3.], [5., 2., 3.]);
        let closest = a.closest(b);
        assert_eq!(closest, [[4., 0., 0.], [5., 0., 3.]]);
        let axis = Line::axis([0., 0., 0.], [1., 0., 0.]);
        assert_eq!(axis.closest(b), [[5., 0., 0.], [5., 0., 3.]]);
        let parallel = Line::axis([7., 2., 0.], [-1., 0., 0.]);
        assert!(
            (length(sub(axis.closest(parallel)[0], axis.closest(parallel)[1])) - 2.).abs() < 1e-10
        );
        let plane = PlaneAt {
            point: [0., 4., 0.],
            normal: [0., 1., 0.],
        };
        assert_eq!(
            axis.to_plane(&plane, [2., 4., 0.]),
            [[2., 0., 0.], [2., 4., 0.]]
        );
        let normal = Line::axis([0., 0., 0.], [0., 1., 0.]);
        assert_eq!(normal.to_plane(&plane, [0., 4., 0.]), [[0., 4., 0.]; 2]);
    }
}
