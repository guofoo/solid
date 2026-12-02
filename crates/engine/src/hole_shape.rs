//! Geometry of the recess at the entry to a drilled hole, in millimetres.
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
                    return Err(BuildError::new(
                        "The countersink included angle must be between 0 and 180 degrees.",
                    ));
                }
                (
                    diameter,
                    drill / 2.,
                    (diameter - drill) / (2. * (angle.to_radians() / 2.).tan()),
                )
            }
        };
        if !diameter.is_finite() || diameter <= drill {
            return Err(BuildError::new(
                "The recess diameter must be larger than the drill diameter.",
            ));
        }
        if !depth.is_finite() || depth <= 0. || blind.is_some_and(|d| d < depth) {
            return Err(BuildError::new(
                "The recess needs a positive depth within the drilled hole.",
            ));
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
        entries: &[FacePick],
        seed: Option<FacePick>,
        stop: &dyn Fn() -> bool,
    ) -> Result<Cutters, BuildError> {
        let shift = seed.map(|s| crate::finish::seed_shift(mesh, s)).transpose()?;
        let bounds = mesh.bounding_box();
        let length = depth.unwrap_or_else(|| (bounds.max - bounds.min).length() + 2.);
        let radius = diameter / 2.;
        let recess = self.recess(diameter, depth)?;
        let mut locations = crate::finish::DrillLocations::default();
        let mut shafts = Vec::with_capacity(entries.len());
        let mut heads = Vec::new();
        for (index, &at) in entries.iter().enumerate() {
            crate::mesh_engine::check_cancelled(stop)?;
            let (start, normal, clearance) = crate::finish::drill_entry(mesh, at, shift, index, radius)?;
            locations.record(start, normal);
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
                    return Err(BuildError::new(
                        "The countersink opens into the supporting face at this angle.",
                    ));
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
