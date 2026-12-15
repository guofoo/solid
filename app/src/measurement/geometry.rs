//! Presentation of engine measurements in the status bar and guide.
use super::*;

#[derive(Debug)]
pub(super) enum Geometry {
    Line(Line, String),
    Round(Line, f64, String),
    Seat(Line, f64, String),
}

impl Geometry {
    fn name(&self) -> &str {
        match self {
            Self::Line(_, name) | Self::Round(_, _, name) | Self::Seat(_, _, name) => name,
        }
    }

    fn axis(&self) -> Option<Line> {
        match self {
            Self::Round(line, ..) | Self::Seat(line, ..) => Some(*line),
            Self::Line(..) => None,
        }
    }

    pub fn describe(&self) -> Option<String> {
        let (Self::Round(line, diameter, name) | Self::Seat(line, diameter, name)) = self else {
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

pub(crate) struct Distance {
    pub points: [P3; 2],
    pub status: String,
    pub label: String,
}

pub(super) fn distance(a: &Endpoint, b: &Endpoint) -> Distance {
    // The centre of a fitted circular edge can be a few floating-point
    // steps off its axis, even on a concentric pair.
    let axis_distance = |mm| {
        let scale = length(a.anchor.hit.point).max(length(b.anchor.hit.point));
        crate::fields::computed_component(mm, scale)
    };
    // A flat seat also serves as its bounded face for depths, angles and points.
    if let (Some(x), Some(y)) = (&a.geometry, &b.geometry) {
        if let (Some(first), Some(second)) = (x.axis(), y.axis()) {
            let points = MeasureShape::line(first).measure(&MeasureShape::line(second)).points;
            let label = format!("{} mm", show_number(axis_distance(length(sub(points[1], points[0])))));
            return Distance { points, status: format!("{} to {}: {label}", x.name(), y.name()), label };
        }
    }
    let gap = a.shape.measure(&b.shape);
    let points = gap.points;
    let delta = sub(points[1], points[0]);
    let mm = if [a, b].iter().any(|e| e.geometry.as_ref().and_then(Geometry::axis).is_some()) {
        axis_distance(length(delta))
    } else { length(delta) };
    let prefix = if gap.approximate { "about " } else { "" };
    let value = format!("{prefix}{}", show_number(mm));
    let point_pair = [a, b]
        .iter()
        .all(|e| e.anchor.hit.part.is_none() && e.geometry.is_none());
    let name = |e: &Endpoint| match &e.geometry {
        Some(Geometry::Seat(..)) => e.name.clone(),
        Some(g) => g.name().to_owned(),
        None if e.anchor.hit.part.is_none() => format!("Point on {}", e.name),
        None => e.name.clone(),
    };
    let mut status = if point_pair {
        let [x, y, z] = delta.map(show_number);
        format!("Distance {value} mm (dX {x}, dY {y}, dZ {z})")
    } else {
        format!("{} to {}: {value} mm", name(a), name(b))
    };
    for (other, target, label) in [(a, b, "second"), (b, a, "first")] {
        if let Some(plane) = &target.face {
            let (gap, approximate) = other.shape.distance_to_plane(solid_engine::FacePick {
                point: plane.point,
                normal: plane.normal,
            });
            if (mm - gap).abs() > 1e-8 {
                let prefix = if approximate { "about " } else { "" };
                if other.face.is_some() {
                    status.push_str(&format!(
                        "; {prefix}{} mm to the {label} face's plane",
                        show_number(gap)
                    ));
                } else {
                    status.push_str(&format!(
                        " to the face; {prefix}{} mm to its plane",
                        show_number(gap)
                    ));
                }
            }
        }
    }
    if let (Some(x), Some(y)) = (&a.face, &b.face) {
        let sine = length(cross(x.normal, y.normal));
        let degrees = sine.atan2(dot(x.normal, y.normal)).to_degrees();
        status.push_str(&format!(". Face angle {}°", show_number(degrees)));
        if let Some(gap) = x.parallel_gap(y) {
            let label = if (gap - mm).abs() <= 1e-8 {
                "Faces"
            } else {
                "Planes"
            };
            status.push_str(&format!(
                ". {label} parallel, {} mm apart",
                show_number(gap)
            ));
        }
    }
    if let (Some(Geometry::Line(x, _)), Some(Geometry::Line(y, _))) = (&a.geometry, &b.geometry) {
        let sine = length(cross(x.along, y.along));
        if sine > 1e-8 {
            let angle = sine.atan2(dot(x.along, y.along).abs()).to_degrees();
            status.push_str(&format!(
                " shortest distance. Edge angle {}°",
                show_number(angle)
            ));
        }
    }
    for end in [a, b] {
        if end.geometry.is_none() {
            end.append_edge(&mut status);
        }
    }
    Distance { points, status, label: format!("{value} mm") }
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
                shape: MeasureShape::line(Line::edge(a, b)),
                geometry: Some(Geometry::Line(Line::edge(a, b), name.into())),
            }
        }
        let a = edge("Line 1", [0., 0., 0.], [4., 0., 0.]);
        let parallel = edge("Line 2", [1., 3., 4.], [5., 3., 4.]);
        assert_eq!(distance(&a, &parallel).status, "Line 1 to Line 2: 5 mm");
        let skew = edge("Line 3", [2., -2., 3.], [2., 2., 3.]);
        let result = distance(&a, &skew);
        assert_eq!(
            result.status,
            "Line 1 to Line 3: 3 mm shortest distance. Edge angle 90°"
        );
        assert_eq!(result.points, [[2., 0., 0.], [2., 0., 3.]]);
    }
}
