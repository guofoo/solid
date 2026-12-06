//! Geometry of the recess at the entry to a drilled hole, in millimetres.
pub(crate) mod parallel;
use crate::BuildError;
use crate::FeatureRefusal;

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
                (diameter, drill / 2., (diameter - drill) / (2. * (angle.to_radians() / 2.).tan()))
            }
        };
        if !diameter.is_finite() || diameter <= drill {
            return Err(FeatureRefusal::RecessDiameter.into());
        }
        if !depth.is_finite() || depth <= 0. || blind.is_some_and(|d| d < depth) {
            return Err(FeatureRefusal::RecessDepth.into());
        }
        Ok(Some(Recess { bottom, mouth: diameter / 2., depth }))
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
    /// A single picked Hole. Rows reach the backends only after placement.
    pub(crate) fn single(
        self,
        diameter: f64,
        depth: Option<f64>,
        at: FacePick,
        face: FacePick,
        span: f64,
    ) -> Result<Cutters, BuildError> {
        let radius = diameter / 2.;
        let n = crate::finish::normal(at)?;
        let tangent = crate::display::cross(face.normal, n);
        let clearance =
            radius * crate::display::dot(tangent, tangent).sqrt() / crate::display::dot(face.normal, n);
        let (shaft, head) = drill_parts(
            face.point,
            n,
            depth.unwrap_or(span + 2.),
            clearance,
            radius,
            self.recess(diameter, depth)?,
        )?;
        Ok(Cutters {
            shafts: vec![shaft],
            heads: head.into_iter().collect(),
            row: BuiltHoleRow { entries: 1, all_coincide: false },
        })
    }
}

/// Generate cutters from placements already accepted by the row. Neither backend
/// searches for a face or changes an axial limit here.
impl crate::HoleLayout {
    pub(crate) fn cutters(&self, shape: HoleShape, diameter: f64) -> Result<Cutters, BuildError> {
        let mut shafts = Vec::with_capacity(self.cuts.len());
        let mut heads = Vec::new();
        for (_, drill) in &self.cuts {
            let recess = shape.recess(diameter, None)?;
            let (shaft, head) = drill_parts(
                drill.at.point,
                drill.at.normal,
                drill.length,
                drill.clearance,
                diameter / 2.,
                recess,
            )?;
            shafts.push(shaft);
            heads.extend(head);
        }
        Ok(Cutters { shafts, heads, row: self.entries })
    }
}

/// The physical tools used for both constructing and measuring a drill.
pub(crate) fn drill_parts(
    start: P3,
    normal: P3,
    length: f64,
    clearance: f64,
    radius: f64,
    recess: Option<Recess>,
) -> Result<(RoundCutter, Option<RoundCutter>), BuildError> {
    let cutter = |bottom, top, length, extension| RoundCutter {
        bottom,
        top,
        normal,
        height: length + extension,
        center: std::array::from_fn(|i| start[i] + normal[i] * (extension - length) / 2.),
    };
    let shaft = cutter(radius, radius, length, clearance);
    let head = if let Some(r) = recess {
        // On an inclined entry, the uphill lip of the wider seat needs
        // more clearance. A cone's radius also grows with that extension.
        // Up to Next may stop inside the recess. Truncate its actual cone at
        // that section, keeping the designed mouth radius and taper.
        let h = length.min(r.depth);
        let r = Recess { depth: h, bottom: r.mouth - (r.mouth - r.bottom) * (h / r.depth), ..r };
        let slope = clearance / radius;
        let fraction = 1. - slope * (r.mouth - r.bottom) / r.depth;
        if fraction <= 0. {
            return Err(FeatureRefusal::CountersinkOpensIntoFace.into());
        }
        let extension = r.mouth * slope / fraction;
        Some(cutter(r.bottom, r.outer_radius(extension), r.depth, extension))
    } else {
        None
    };
    Ok((shaft, head))
}

impl RoundCutter {
    pub(crate) fn rotation(&self) -> P3 {
        let [x, y, z] = self.normal;
        [z.atan2(x.hypot(y)).to_degrees(), 0., (-x).atan2(y).to_degrees()]
    }
}
