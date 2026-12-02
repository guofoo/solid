//! Exact support edges in an attached sketch's local coordinates.
mod solve;
use crate::display::{cross, dot, sub, unit};
use crate::{BuildError, Mesh, PickName, SketchFrame, P2, P3};
pub use solve::{hold_external, ReferenceSketch};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProjectedCurve {
    Line {
        a: P2,
        b: P2,
    },
    Arc {
        center: P2,
        start: P2,
        end: P2,
        clockwise: bool,
    },
    Circle {
        center: P2,
        radius: f64,
    },
}

impl ProjectedCurve {
    pub fn nearest(self, p: P2) -> P2 {
        let delta = |a: P2, b: P2| [a[0] - b[0], a[1] - b[1]];
        let length = |v: P2| v[0].hypot(v[1]);
        let radial = |c: P2, r: f64| {
            let d = delta(p, c);
            let n = length(d);
            if n == 0. {
                [c[0] + r, c[1]]
            } else {
                [c[0] + r * d[0] / n, c[1] + r * d[1] / n]
            }
        };
        match self {
            Self::Line { a, b } => {
                let d = delta(b, a);
                let t = delta(p, a);
                let f = ((t[0] * d[0] + t[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0., 1.);
                [a[0] + f * d[0], a[1] + f * d[1]]
            }
            Self::Circle { center, radius } => radial(center, radius),
            Self::Arc {
                center,
                start,
                end,
                clockwise,
            } => {
                let angle = |a: P2| (a[1] - center[1]).atan2(a[0] - center[0]);
                let sweep = |a: P2| {
                    ((angle(a) - angle(start)) * if clockwise { -1. } else { 1. })
                        .rem_euclid(std::f64::consts::TAU)
                };
                if sweep(p) <= sweep(end) {
                    radial(center, length(delta(start, center)))
                } else if length(delta(p, start)) < length(delta(p, end)) {
                    start
                } else {
                    end
                }
            }
        }
    }
    pub fn ends(self) -> Option<[P2; 2]> {
        match self {
            Self::Line { a, b } => Some([a, b]),
            Self::Arc { start, end, .. } => Some([start, end]),
            _ => None,
        }
    }
    pub fn center(self) -> Option<P2> {
        match self {
            Self::Circle { center, .. } | Self::Arc { center, .. } => Some(center),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedEdge {
    pub name: PickName,
    pub curve: Option<ProjectedCurve>,
    pub boundary: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum SpatialCurve {
    Line(P3, P3),
    Round {
        a: P3,
        mid: P3,
        b: P3,
        closed: bool,
        radius: f64,
    },
    Other,
}

impl SpatialCurve {
    pub(crate) fn from_entity(edge: &makepad_csg_graph::BrepEntity, reversed: bool) -> Self {
        let pts = &edge.points;
        if pts.len() < 2 {
            return Self::Other;
        }
        let (mut a, mut b) = (pts[0], pts[pts.len() - 1]);
        if reversed {
            std::mem::swap(&mut a, &mut b);
        }
        if edge.kind == "line" {
            return Self::Line(a, b);
        }
        let Some(radius) = edge.radius.filter(|r| *r > 0.) else {
            return Self::Other;
        };
        if edge.kind != "circle" || pts.len() < 3 {
            return Self::Other;
        }
        let d = sub(a, b);
        let closed = dot(d, d) < 1e-18;
        let (mid, b) = if closed {
            (pts[pts.len() / 3], pts[2 * pts.len() / 3])
        } else {
            (pts[pts.len() / 2], b)
        };
        Self::Round {
            a,
            mid,
            b,
            closed,
            radius,
        }
    }

    fn project(&self, frame: SketchFrame) -> Option<ProjectedCurve> {
        let (u, v, n) = frame.axes();
        let on = |p| {
            let d = sub(p, frame.position);
            [dot(d, u), dot(d, v)]
        };
        match *self {
            Self::Line(a, b) => {
                let (a, b) = (on(a), on(b));
                ((b[0] - a[0]).hypot(b[1] - a[1]) > 1e-8).then_some(ProjectedCurve::Line { a, b })
            }
            Self::Round {
                a,
                mid,
                b,
                closed,
                radius,
            } => {
                let normal = unit(cross(sub(mid, a), sub(b, a)))?;
                if dot(normal, n).abs() < 1. - 1e-10 {
                    return None;
                }
                let (a, mid, b) = (on(a), on(mid), on(b));
                let (center, clockwise) = crate::arc_center(a, mid, b).ok()?;
                Some(if closed {
                    ProjectedCurve::Circle { center, radius }
                } else {
                    ProjectedCurve::Arc {
                        center,
                        start: a,
                        end: b,
                        clockwise,
                    }
                })
            }
            Self::Other => None,
        }
    }
}

impl Mesh {
    pub fn project_edges(
        &self,
        face: &PickName,
        frame: SketchFrame,
    ) -> Result<Vec<ProjectedEdge>, BuildError> {
        if !self.exact {
            return Err(BuildError::new(
                "Part references need an exact support body.",
            ));
        }
        Ok(self
            .part_edges
            .iter()
            .map(|(name, curve)| ProjectedEdge {
                boundary: face.faces.iter().any(|s| name.faces.contains(s)),
                name: name.clone(),
                curve: curve.project(frame),
            })
            .collect())
    }
}

impl Mesh {
    pub(crate) fn project_face_fill(&self,face:&PickName,frame:SketchFrame)->Vec<[P2;3]>{
        let (u,v,_)=frame.axes();
        self.face_triangles().filter(|(i,_)|self.face_name(*i as usize).is_some_and(|f|f.faces==face.faces))
            .map(|(_,tri)|tri.map(|p|{let d=sub(p,frame.position); [dot(d,u),dot(d,v)]})).collect()
    }
}
