//! Compare the two supporting surfaces in drill coordinates. Rotation about a
//! round drill and reflection in a plane containing it preserve its entire ring.
use super::{intersections, Body, BrepError, FaceId, FacePick, Kernel, P3};
use crate::display::{cross, dot, sub, unit};
use crate::hole_copies::{SeatOn, SeatRing, ROUND_ENTRY_MM as ENTRY_MM};
use makepad_csg_brep::{
    surface::surface::{Surface, SurfaceKind},
    topology::brep::p1,
};

const ANGLE: f64 = 1e-12; // projection of unit axes
type Faces = Vec<(FaceId, Option<P3>)>;

#[derive(Clone, Copy)]
enum SurfaceOfRevolution {
    Ball {
        center: P3,
        radius: f64,
    },
    Cone {
        center: P3,
        axis: P3,
        radius: f64,
        slope: f64,
    },
}

impl SurfaceOfRevolution {
    fn read(k: &Kernel, surface: &Surface) -> Result<Option<Self>, BrepError> {
        let recognized;
        let cone = match surface.kind() {
            SurfaceKind::Sphere(s) => {
                return Ok(Some(Self::Ball {
                    center: s.base().position().origin().to_array(),
                    radius: s.radius(),
                }))
            }
            SurfaceKind::Cone(c) => c.as_ref(),
            SurfaceKind::SurfOfRevolution(_) => {
                let SurfaceKind::SurfOfRevolution(rev) = surface.kind_with_nurb(k)? else {
                    return Ok(None);
                };
                recognized = makepad_csg_brep::surface::cone::Cone::is_nurb_surface_cone(k, rev.base(), 1.)?;
                let Some(c) = recognized.as_ref() else {
                    return Ok(None);
                };
                c
            }
            _ => return Ok(None),
        };
        let f = cone.rev().position();
        let slope = cone.semi_angle_deg().to_radians().tan();
        let axis = f.z_axis().to_array();
        Ok(Some(Self::Cone {
            center: f.origin().to_array(),
            axis: if slope < 0. { axis.map(|v| -v) } else { axis },
            radius: cone.base_radius(),
            slope: slope.abs(),
        }))
    }

    // Half the gradient of the implicit quadric. This is affine in p, so its
    // projection on the drill separates the two sheets along every drill ray.
    fn gradient(self, p: P3) -> P3 {
        match self {
            Self::Ball { center, .. } => sub(p, center),
            Self::Cone {
                center,
                axis,
                radius,
                slope,
            } => {
                let v = sub(p, center);
                let h = dot(v, axis);
                std::array::from_fn(|i| v[i] - (h + slope * (radius + h * slope)) * axis[i])
            }
        }
    }

    fn ring_signature(self, at: FacePick, surface: FacePick) -> [f64; 4] {
        let (radius, slope, along) = match self {
            Self::Ball { radius, .. } => (radius, f64::INFINITY, 0.),
            Self::Cone {
                center,
                axis,
                radius,
                slope,
            } => {
                let along = dot(at.normal, axis);
                (
                    radius + slope * dot(sub(surface.point, center), axis),
                    slope,
                    if slope == 0. { along.abs() } else { along },
                )
            }
        };
        let outward = dot(self.gradient(surface.point), surface.normal).signum();
        [radius * outward, slope, along, dot(at.normal, surface.normal)]
    }

    /// Shortest distance from the drill line to the centre of a ball or
    /// the axis of a shaft. It is unchanged by the surface's symmetries.
    fn line_offset(self, drill: FacePick) -> f64 {
        let center = match self {
            Self::Cone { center, axis, .. } => {
                if let Some(normal) = unit(cross(axis, drill.normal)) {
                    return dot(sub(drill.point, center), normal).abs();
                }
                center
            }
            Self::Ball { center, .. } => center,
        };
        let radial = cross(sub(drill.point, center), drill.normal);
        dot(radial, radial).sqrt()
    }

    /// Adjacent patches of one surface share trims. Cancel these internal edges
    /// even when an imported or cut shaft consists of several faces.
    fn same_surface(self, other: Self) -> bool {
        match (self, other) {
            (Self::Ball { center: a, radius: r }, Self::Ball { center: b, radius: s }) => {
                (r - s).abs() <= ENTRY_MM && dot(sub(a, b), sub(a, b)) <= ENTRY_MM.powi(2)
            }
            (
                Self::Cone {
                    center: a,
                    axis: u,
                    radius: r,
                    slope: k,
                },
                Self::Cone {
                    center: b,
                    axis: v,
                    radius: s,
                    slope: l,
                },
            ) => {
                let delta = sub(b, a);
                let along = dot(delta, u);
                let radial = std::array::from_fn(|i| delta[i] - along * u[i]);
                let turn = if k == 0. { dot(u, v).abs() } else { dot(u, v) };
                (1. - turn).abs() <= ANGLE
                    && (k - l).abs() <= ANGLE
                    && (r + k * along - s).abs() <= ENTRY_MM
                    && dot(radial, radial) <= ENTRY_MM.powi(2)
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Front {
    surface: SurfaceOfRevolution,
    direction: P3,
}

impl Front {
    pub(super) fn side(self, p: P3) -> f64 {
        dot(self.surface.gradient(p), self.direction)
    }
}

pub(super) fn support(
    k: &Kernel,
    body: &mut Body,
    seed: FacePick,
    ring: SeatRing,
) -> Result<Result<(Faces, Front), SeatOn>, BrepError> {
    let mut surfaces = Vec::new();
    let mut source = None;
    let target = FacePick {
        point: ring.center,
        normal: ring.axis,
    };
    let mut crossings = Vec::new();
    for id in p1::faces(body, None)? {
        if makepad_csg_brep_model::tess::face_kind(k, body, id)?.1.is_some() {
            continue;
        }
        let Some(surface) = body.face(id)?.surface.as_ref() else {
            continue;
        };
        let Some(round) = SurfaceOfRevolution::read(k, surface)? else {
            continue;
        };
        surfaces.push((id, round));
        let mut crossing = |at: FacePick| -> Result<_, BrepError> {
            Ok(intersections(k, body, &[(id, None)], at.point, at.normal)?
                .into_iter()
                .filter(|(_, f, _)| dot(f.normal, at.normal) > 0.)
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs())))
        };
        if let Some((t, f, _)) = crossing(seed)? {
            if t.abs() <= ENTRY_MM {
                source = Some((round, round.ring_signature(seed, f)));
            }
        }
        if let Some((t, f, _)) = crossing(target)? {
            crossings.push((t, round, f));
        }
    }
    let Some((source, a)) = source else {
        return Ok(Err(SeatOn::Unverified));
    };
    for &(_, surface, f) in crossings.iter().filter(|(t, _, _)| t.abs() <= ENTRY_MM) {
        let b = surface.ring_signature(target, f);
        if (a[0] - b[0]).abs() > ENTRY_MM
            || (a[1] != b[1] && (a[1] - b[1]).abs() > ANGLE)
            || (a[2] - b[2]).abs() > ANGLE
            || (a[3] - b[3]).abs() > ANGLE
        {
            continue;
        }
        let faces = surfaces
            .iter()
            .filter(|(_, s)| surface.same_surface(*s))
            .map(|(id, _)| (*id, None))
            .collect();
        let sign = dot(unit(surface.gradient(f.point)).unwrap_or(f.normal), f.normal).signum();
        return Ok(Ok((
            faces,
            Front {
                surface,
                direction: ring.axis.map(|v| sign * v),
            },
        )));
    }
    // Retain the crossing even when it is above or below the entry. Its
    // signed distance measures depth; the separation of the lines measures
    // a lateral miss. A translation along a cone can change its local radius.
    let Some((t, surface, face)) = crossings
        .into_iter()
        .filter(|(_, s, _)| source.same_surface(*s))
        .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
    else {
        return Ok(Err(SeatOn::MissingRoundFace));
    };
    let offset = (surface.line_offset(target) - source.line_offset(seed)).abs();
    let b = surface.ring_signature(target, face);
    let (seed_radius, copy_radius) = (a[0].abs(), b[0].abs());
    Ok(Err(if offset > ENTRY_MM {
        SeatOn::OffLine(offset)
    } else if (seed_radius - copy_radius).abs() > ENTRY_MM {
        SeatOn::OtherRadius { seed: seed_radius, copy: copy_radius }
    } else if t.abs() > ENTRY_MM {
        SeatOn::RoundLevel(t)
    } else if (a[2] - b[2]).abs() > ANGLE || (a[3] - b[3]).abs() > ANGLE {
        SeatOn::OtherAngle
    } else {
        SeatOn::Unverified
    }))
}
