//! Lower document repeats to the existing body operations. A direction attached
//! to an edge is resolved against the seed before lowering its copies.
use crate::{placement_matrix, FacePick, PatternStep, PickName, Plane3, Solid, P3};

#[derive(Clone, Debug, PartialEq)]
pub enum RepeatOperation {
    Pattern { step: PatternStep, count: u32 },
    AlongEdge { name: Box<PickName>, spacing: f64, count: u32 },
    Mirror { plane: Plane3, offset: f64, keep: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Repeat {
    pub operation: RepeatOperation,
    pub position: P3,
    pub rotation: P3,
    pub whole_body: bool,
}

impl Repeat {
    pub fn solid(self, source: Solid) -> Option<Solid> {
        let mut seed = &source;
        while let Solid::Tagged { solid, .. } = seed { seed = solid; }
        if matches!(self.operation, RepeatOperation::AlongEdge { .. })
            || (!self.whole_body && matches!(seed, Solid::DeferredRepeat { .. }))
        {
            return Some(Solid::DeferredRepeat { solid: Box::new(source), repeat: Box::new(self) });
        }
        if self.whole_body {
            return self.copy(self.place(source));
        }
        self.feature(source)
    }

    fn place(&self, solid: Solid) -> Solid {
        Solid::Placed { solid: Box::new(solid), position: self.position, rotation: self.rotation }
    }

    fn copy(&self, solid: Solid) -> Option<Solid> {
        let solid = Box::new(solid);
        match self.operation {
            RepeatOperation::Pattern { step, count } => Some(Solid::Pattern { solid, step, count }),
            RepeatOperation::Mirror { plane, offset, keep } => Some(Solid::Mirror { solid, plane, offset, keep }),
            RepeatOperation::AlongEdge { .. } => None,
        }
    }

    fn feature(&self, source: Solid) -> Option<Solid> {
        match source {
            Solid::Tagged { solid, mut tag } => {
                let repeated = self.feature(*solid)?;
                if !tag.picks.is_empty() && matches!(repeated, Solid::Holes { .. }) {
                    let rotation = |r| placement_matrix([0.; 3], r).map(|[x, y, z, _]| [x, y, z]);
                    match self.operation {
                        RepeatOperation::Pattern { step, count } =>
                            tag.repeat_copy_axes(self.rotation, (0..count).map(|i| rotation(step.placement(i).1))),
                        RepeatOperation::Mirror { plane, keep, .. } => {
                            let axis = mirror_axis(plane);
                            let same = rotation([0.; 3]);
                            let mut image = same;
                            image[axis][axis] = -1.;
                            tag.repeat_copy_axes(self.rotation, keep.then_some(same).into_iter().chain([image]));
                        }
                        RepeatOperation::AlongEdge { .. } => return None,
                    }
                }
                Some(repeated.tagged(*tag))
            }
            Solid::Boolean { mode, a, tools } => Some(Solid::Boolean {
                mode,
                a: Box::new(self.place(*a)),
                tools: tools.into_iter().map(|tool| self.copy(self.place(tool))).collect::<Option<_>>()?,
            }),
            Solid::Hole { solid, diameter, depth, at } => self.holes(*solid, diameter, depth, at, &[at]),
            Solid::Holes { solid, diameter, depth, seed, picks } => self.holes(*solid, diameter, depth, seed, &picks),
            passthrough @ Solid::Placed { .. } => Some(self.place(passthrough)),
            error @ Solid::Invalid(_) => Some(error),
            _ => None,
        }
    }

    fn holes(&self, solid: Solid, diameter: f64, depth: Option<f64>, seed: FacePick, entries: &[FacePick]) -> Option<Solid> {
        let place = |at| placed_pick(at, self.position, self.rotation);
        let mut picks = Vec::new();
        match self.operation {
            RepeatOperation::Pattern { step, count } => {
                for i in 0..count {
                    let (position, rotation) = step.placement(i);
                    picks.extend(entries.iter().map(|&at| placed_pick(place(at), position, rotation)));
                }
            }
            RepeatOperation::Mirror { plane, offset, keep } => {
                let axis = mirror_axis(plane);
                if keep { picks.extend(entries.iter().copied().map(place)); }
                picks.extend(entries.iter().map(|&entry| {
                    let mut at = place(entry);
                    at.point[axis] = 2. * offset - at.point[axis];
                    at.normal[axis] *= -1.;
                    at
                }));
            }
            RepeatOperation::AlongEdge { .. } => return None,
        }
        Some(Solid::Holes { solid: Box::new(self.place(solid)), diameter, depth, seed: place(seed), picks })
    }
}

fn mirror_axis(plane: Plane3) -> usize {
    match plane { Plane3::Yz => 0, Plane3::Xz => 1, Plane3::Xy => 2 }
}

fn placed_pick(at: FacePick, position: P3, rotation: P3) -> FacePick {
    let matrix = placement_matrix(position, rotation);
    let turn = |v: P3| matrix.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
    let point = turn(at.point);
    FacePick { point: std::array::from_fn(|i| point[i] + position[i]), normal: turn(at.normal) }
}

/// The edge is undirected. Pick a consistent positive end in the seed frame;
/// rotating the seed rotates this vector too. Negative spacing reverses it.
pub(crate) fn straight_direction(points: &[P3]) -> Option<P3> {
    use crate::display::{dot, sub};
    let origin = *points.first()?;
    let delta = sub(*points.last()?, origin);
    let length = dot(delta, delta).sqrt();
    if length <= 1e-12 { return None; }
    let direction = delta.map(|x| x / length);
    let sign = direction.iter().find(|x| x.abs() > 1e-9)?.signum();
    points.iter().all(|&point| {
        let offset = sub(point, origin);
        let along = dot(offset, direction);
        let remainder = std::array::from_fn(|i| offset[i] - along * direction[i]);
        dot(remainder, remainder) < 1e-16 * length * length
    }).then(|| direction.map(|x| x * sign))
}
