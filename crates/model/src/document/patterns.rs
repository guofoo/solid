use super::{transform_bounds, valid_angle, Document, ItemId, Kind};
use solid_engine::{placement_matrix, BoolMode, Plane3, Solid, P3};

/// A positive axis in the feature's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// The instances to union with the source body, in the feature's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternKind {
    /// `count` bodies in all, including the source. Negative spacing reverses the direction.
    Linear {
        axis: Axis,
        spacing: f64,
        count: u32,
    },
    /// `count` bodies in all, starting with the source and rotating by `angle` degrees about
    /// the line through `center` along `axis`. A partial sweep includes both ends.
    /// A full circle omits the duplicate at 360°.
    Circular {
        axis: Axis,
        center: P3,
        angle: f64,
        count: u32,
    },
}

impl PatternKind {
    fn count(self) -> u32 {
        match self {
            Self::Linear { count, .. } | Self::Circular { count, .. } => count,
        }
    }

    pub(crate) fn invalid_property(self) -> Option<&'static str> {
        if !(2..=200).contains(&self.count()) {
            return Some("count (must be from 2 to 200)");
        }
        match self {
            Self::Linear { spacing, .. } if !spacing.is_finite() || spacing == 0. => {
                Some("spacing (must be finite and nonzero)")
            }
            Self::Circular { angle, .. } if !valid_angle(angle) => {
                Some("angle (must be greater than 0 and at most 360 degrees)")
            }
            Self::Circular { center, .. } if !center.iter().all(|v| v.is_finite()) => {
                Some("center (must have three finite coordinates)")
            }
            _ => None,
        }
    }

    fn copies(self) -> impl Iterator<Item = (P3, P3)> {
        (1..self.count()).map(move |i| match self {
            Self::Linear { axis, spacing, .. } => {
                let mut position = [0.; 3];
                position[axis.index()] = spacing * f64::from(i);
                (position, [0.; 3])
            }
            Self::Circular {
                axis,
                center,
                angle,
                count,
            } => {
                let intervals = if angle == 360. { count } else { count - 1 };
                let mut rotation = [0.; 3];
                rotation[axis.index()] = angle * f64::from(i) / f64::from(intervals);
                // Turning about C maps P to R(P - C) + C.
                let matrix = placement_matrix([0.; 3], rotation);
                let position = std::array::from_fn(|j| {
                    center[j] - (0..3).map(|k| matrix[j][k] * center[k]).sum::<f64>()
                });
                (position, rotation)
            }
        })
    }

    pub(super) fn solid(self, source: Box<Solid>) -> Solid {
        let tools = self
            .copies()
            .map(|(position, rotation)| Solid::Placed {
                solid: source.clone(),
                position,
                rotation,
            })
            .collect();
        Solid::Boolean {
            mode: BoolMode::Union,
            a: source,
            tools,
        }
    }

    pub(super) fn bounds(self, source: [P3; 2]) -> [P3; 2] {
        self.copies().fold(source, |bounds, (position, rotation)| {
            union_bounds(bounds, transform_bounds(position, rotation, source))
        })
    }
}

fn union_bounds(a: [P3; 2], b: [P3; 2]) -> [P3; 2] {
    [
        std::array::from_fn(|i| a[0][i].min(b[0][i])),
        std::array::from_fn(|i| a[1][i].max(b[1][i])),
    ]
}

pub(super) fn mirror_bounds(source: [P3; 2], plane: Plane3, offset: f64, keep: bool) -> [P3; 2] {
    let axis = match plane {
        Plane3::Yz => 0,
        Plane3::Xz => 1,
        Plane3::Xy => 2,
    };
    let mut reflected = source;
    reflected[0][axis] = 2. * offset - source[1][axis];
    reflected[1][axis] = 2. * offset - source[0][axis];
    if keep {
        union_bounds(source, reflected)
    } else {
        reflected
    }
}

impl Document {
    /// Patterns a root body along an axis in the document frame. One undo step.
    pub fn pattern(&mut self, body: ItemId, pattern: PatternKind) -> Option<ItemId> {
        self.modify(
            body,
            "Pattern",
            Kind::Pattern {
                source: body,
                pattern,
            },
        )
    }

    /// Edits the pattern parameters, preserving the source. One undo step.
    pub fn set_pattern(&mut self, id: ItemId, pattern: PatternKind) -> bool {
        pattern.invalid_property().is_none()
            && self.change(id, |item| {
                if let Kind::Pattern { pattern: old, .. } = &mut item.kind {
                    *old = pattern;
                }
            })
    }

    /// Reflects a root body in the document frame, optionally keeping the original. One undo step.
    pub fn mirror(
        &mut self,
        body: ItemId,
        plane: Plane3,
        offset: f64,
        keep: bool,
    ) -> Option<ItemId> {
        self.modify(
            body,
            "Mirror",
            Kind::Mirror {
                source: body,
                plane,
                offset,
                keep,
            },
        )
    }

    /// Edits the mirror plane, offset and keep flag, preserving the source. One undo step.
    pub fn set_mirror(&mut self, id: ItemId, plane: Plane3, offset: f64, keep: bool) -> bool {
        offset.is_finite()
            && self.change(id, |item| {
                if let Kind::Mirror { source, .. } = item.kind {
                    item.kind = Kind::Mirror {
                        source,
                        plane,
                        offset,
                        keep,
                    };
                }
            })
    }
}
