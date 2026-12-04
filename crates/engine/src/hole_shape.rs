//! Geometry of the recess at the entry to a drilled hole, in millimetres.
use crate::FeatureRefusal;
use crate::BuildError;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum HoleShape {
    #[default]
    Straight,
    Counterbore {
        diameter: f64,
        depth: f64,
    },
    Countersink {
        diameter: f64,
        angle: f64,
    },
}

/// Radii at the bottom and mouth of the recess and its axial depth.
#[derive(Clone, Copy)]
pub(crate) struct Recess {
    pub bottom: f64,
    pub mouth: f64,
    pub depth: f64,
}

impl HoleShape {
    pub(crate) fn recess(self, drill: f64, blind: Option<f64>) -> Result<Option<Recess>, BuildError> {
        let (diameter, bottom, depth) = match self {
            Self::Straight => return Ok(None),
            Self::Counterbore { diameter, depth } => (diameter, diameter / 2., depth),
            Self::Countersink { diameter, angle } => {
                if !(angle > 0. && angle < 180.) {
                    return Err(FeatureRefusal::CountersinkAngle.into());
                }
                (
                    diameter,
                    drill / 2.,
                    (diameter - drill) / (2. * (angle.to_radians() / 2.).tan()),
                )
            }
        };
        if !diameter.is_finite() || diameter <= drill {
            return Err(FeatureRefusal::RecessDiameter.into());
        }
        if !depth.is_finite() || depth <= 0. || blind.is_some_and(|d| d < depth) {
            return Err(FeatureRefusal::RecessDepth.into());
        }
        Ok(Some(Recess {
            bottom,
            mouth: diameter / 2.,
            depth,
        }))
    }

    pub fn validate(self, drill: f64, blind: Option<f64>) -> Result<(), BuildError> {
        self.recess(drill, blind).map(|_| ())
    }
}

impl Recess {
    /// Extend the sloping surface past the entry without changing the diameter on the face.
    pub fn outer_radius(self, clearance: f64) -> f64 {
        self.mouth + clearance * (self.mouth - self.bottom) / self.depth
    }
}

use crate::{BuiltHoleRow, FacePick, P3};
use makepad_csg_mesh::TriMesh;

#[derive(Clone)]
pub(crate) struct RoundCutter {
    pub center: P3,
    pub normal: P3,
    pub height: f64,
    pub bottom: f64,
    pub top: f64,
}

pub(crate) struct Cutters {
    pub shafts: Vec<RoundCutter>,
    pub heads: Vec<RoundCutter>,
    pub row: BuiltHoleRow,
}

impl HoleShape {
    /// Both backends use the same axial limits and the same seed displacement.
    /// Check every entry against the original stock before subtracting any tool.
    pub(crate) fn cutters(
        self,
        mesh: &TriMesh,
        diameter: f64,
        depth: Option<f64>,
        ends: &[f64],
        entries: &[FacePick],
        seed: Option<FacePick>,
        along: bool,
        stop: &dyn Fn() -> bool,
    ) -> Result<Cutters, BuildError> {
        let bounds = mesh.bounding_box();
        self.cutters_at(diameter, depth, ends, entries, seed, along, (bounds.max - bounds.min).length(),
            |point, normal, along| if along { crate::finish::axis_start(mesh, point, normal) } else { crate::finish::hole_start(mesh, point, normal) }, stop)
    }

    pub(crate) fn cutters_at(
        self, diameter: f64, depth: Option<f64>, ends: &[f64], entries: &[FacePick], seed: Option<FacePick>, along: bool,
        span: f64, mut surface_at: impl FnMut(P3, P3, bool) -> Result<FacePick, BuildError>, stop: &dyn Fn() -> bool,
    ) -> Result<Cutters, BuildError> {
        // `along`: each entry is an axis (N-083), found on this body by itself, and the hole
        // starts where the line first enters the part from outside, wherever the stored point
        // is along it. Mirrored and patterned copies of such entries are axes too.
        let mut surface_at = |p, n| surface_at(p, n, along);
        use crate::display::{dot, sub};
        let shift = seed.map(|s| {
            let n = crate::finish::normal(s)?;
            Ok::<_, BuildError>(dot(sub(surface_at(s.point, n)?.point, s.point), n))
        }).transpose()?;
        let radius = diameter / 2.;
        // Up to Next gives each entry its own depth; a seat must fit within the shortest.
        let shortest = ends.iter().copied().reduce(f64::min);
        let recess = self.recess(diameter, shortest.or(depth))?;
        let mut locations = crate::finish::DrillLocations::default();
        let mut shafts = Vec::with_capacity(entries.len());
        let mut heads = Vec::new();
        for (index, &at) in entries.iter().enumerate() {
            crate::mesh_engine::check_cancelled(stop)?;
            let (start, normal, mut clearance) = crate::finish::drill_entry(&mut surface_at, at, shift, index, radius).map_err(|e| {
                if along && matches!(e.kind, crate::BuildErrorKind::General) { BuildError::new(format!(
                    // The same words as a face Hole's copy that misses (the true-ups' wording).
                    "Hole copy {} does not land on the part. Move the seed hole, change the mirror plane or the pattern, or delete the repeat.",
                    index + 1)) } else { e }
            })?;
            let mut start = start;
            if along {
                // An entry found along its axis (N-083) may be round and steep there: the
                // drill reaches back to where it was put, outside the surface, and no further
                // than across the part.
                let lift = dot(sub(at.point, start), normal);
                if lift > crate::hole_copies::along_window() {
                    // No face where it was put (a copy over a pocket, a hole or a lower
                    // step): the copy is its seed's drill moved, and begins where it was put
                    // (`hole_copies`).
                    start = at.point;
                    clearance = clearance.min(span);
                } else if lift > 0. { clearance = clearance.min(span) + lift; }
            }
            locations.record(start, normal);
            let length = ends.get(index).copied().or(depth).unwrap_or(span + 2.);
            let cutter = |bottom, top, length, extension| RoundCutter {
                bottom,
                top,
                normal,
                height: length + extension,
                center: std::array::from_fn(|i| start[i] + normal[i] * (extension - length) / 2.),
            };
            shafts.push(cutter(radius, radius, length, clearance));
            if let Some(r) = recess {
                // On an inclined entry, the uphill lip of the wider seat needs
                // more clearance. A cone's radius also grows with that extension.
                let slope = clearance / radius;
                let fraction = 1. - slope * (r.mouth - r.bottom) / r.depth;
                if fraction <= 0. {
                    return Err(FeatureRefusal::CountersinkOpensIntoFace.into());
                }
                let extension = r.mouth * slope / fraction;
                heads.push(cutter(r.bottom, r.outer_radius(extension), r.depth, extension));
            }
        }
        Ok(Cutters {
            shafts,
            heads,
            row: locations.row(entries.len()),
        })
    }
}
