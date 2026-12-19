//! A repeat carries the frame of its seed just as it carries the solid.
//! Sharing the path across makers avoids expanding nested copy counts.
use super::{product, translated, Axes, PickName, IDENTITY};
use crate::{placement_matrix, Mesh, PatternStep, PlacementMatrix, Plane3, Solid, P3};
use std::collections::HashMap;

type Frame = (Axes, P3);
type Path = Option<usize>;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ItemFrames {
    // Earlier files used this single frame, even for a pick on a copy.
    legacy: HashMap<u64, Frame>,
    paths: HashMap<u64, Path>,
    steps: Vec<(Step, Path)>,
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Place(PlacementMatrix),
    Pattern(u64, PatternStep, u32),
    Mirror(u64, Plane3, f64),
    Drills(DrillStep),
}

// A feature repeat flattens drills into one Hole node. Save the placements
// beside its instance paths, bitwise like the rest of the tag's cache key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct DrillStep {
    item: u64,
    seed: [[u64; 4]; 3],
    copies: Vec<(u32, [[u64; 4]; 3])>,
}

impl DrillStep {
    pub(crate) fn new(
        item: u64,
        seed: PlacementMatrix,
        copies: impl Iterator<Item = (u32, PlacementMatrix)>,
    ) -> Self {
        let bits = |m: PlacementMatrix| m.map(|row| row.map(f64::to_bits));
        Self {
            item,
            seed: bits(seed),
            copies: copies.map(|(i, m)| (i, bits(m))).collect(),
        }
    }
}

pub(crate) fn reflection(plane: Plane3, offset: f64) -> PlacementMatrix {
    let mut m = placement_matrix([0.; 3], [0.; 3]);
    let i = crate::repeat::mirror_axis(plane);
    m[i][i] = -1.;
    m[i][3] = 2. * offset;
    m
}

fn carry(m: PlacementMatrix, (axes, origin): Frame) -> Frame {
    let turn = m.map(|[x, y, z, _]| [x, y, z]);
    (
        product(turn, axes),
        translated(turn, m.map(|row| row[3]), origin),
    )
}

impl ItemFrames {
    pub(crate) fn is_empty(&self) -> bool {
        self.legacy.is_empty()
    }
    pub(crate) fn get(&self, id: &u64) -> Option<&Frame> {
        self.legacy.get(id)
    }

    fn push(&mut self, step: Step, parent: Path) -> Path {
        self.steps.push((step, parent));
        Some(self.steps.len() - 1)
    }

    fn path(&self, item: u64) -> impl Iterator<Item = &Step> {
        let mut path = self.paths.get(&item).copied().flatten();
        std::iter::from_fn(move || {
            let (step, next) = &self.steps[path?];
            path = *next;
            Some(step)
        })
    }
}

impl Step {
    fn owner(&self) -> Option<u64> {
        match self {
            Self::Place(_) => None,
            Self::Pattern(id, ..) | Self::Mirror(id, ..) => Some(*id),
            Self::Drills(step) => Some(step.item),
        }
    }
}

impl Mesh {
    /// Used only when a command takes a new face reference. A sketch point
    /// also has an instance number but has no repeat on the maker's path.
    pub(crate) fn datum_name(&self, name: &PickName) -> PickName {
        let mut name = name.clone();
        if let [face] = name.faces.as_slice() {
            let slots = face.slots();
            name.fixed_to = self
                .item_frames
                .path(face.item)
                .filter_map(Step::owner)
                .filter(|id| slots.iter().any(|(item, _)| item == id))
                .collect();
        }
        name
    }

    pub(crate) fn datum_frame(&self, name: &PickName) -> Option<Frame> {
        let face = name.faces.first()?;
        if name.fixed_to.is_empty() {
            return self.item_frames.get(&face.item).copied();
        }
        let slots = face.slots();
        let mut frame = (IDENTITY, [0.; 3]);
        let mut matched = 0;
        for step in self.item_frames.path(face.item) {
            let id = match step {
                Step::Place(m) => {
                    frame = carry(*m, frame);
                    continue;
                }
                Step::Drills(d) => {
                    frame = carry(d.seed.map(|r| r.map(f64::from_bits)), frame);
                    d.item
                }
                Step::Pattern(id, ..) | Step::Mirror(id, ..) => *id,
            };
            if !name.fixed_to.contains(&id) {
                continue;
            }
            let slot = slots.iter().find(|(item, _)| *item == id)?.1;
            let m = match step {
                Step::Pattern(_, step, count) => {
                    let index = (1..*count).find(|&i| step.slot(i) == slot)?;
                    let (p, r) = step.placement(index);
                    placement_matrix(p, r)
                }
                Step::Mirror(_, plane, offset) if slot == 1 => reflection(*plane, *offset),
                Step::Drills(d) => d
                    .copies
                    .iter()
                    .find(|(s, _)| *s == slot)?
                    .1
                    .map(|r| r.map(f64::from_bits)),
                _ => return None,
            };
            matched += 1;
            frame = carry(m, frame);
        }
        (matched == name.fixed_to.len()).then_some(frame)
    }
}

impl Solid {
    pub(crate) fn item_frames(&self) -> ItemFrames {
        let mut frames = ItemFrames {
            legacy: self.legacy_frames(),
            ..Default::default()
        };
        let mut todo = vec![(self, None, None)];
        while let Some((node, mut path, tag)) = todo.pop() {
            match node {
                Self::Placed {
                    solid,
                    position,
                    rotation,
                } => {
                    path = frames.push(Step::Place(placement_matrix(*position, *rotation)), path);
                    todo.push((solid, path, tag));
                    continue;
                }
                Self::Tagged { solid, tag } => {
                    todo.push((solid, path, Some(tag.as_ref())));
                    continue;
                }
                _ => {}
            }
            if let Some(tag) = tag {
                let mut maker = path;
                if let Self::Loft { sections } = node {
                    if let Some(s) = sections.first() {
                        maker = frames.push(
                            Step::Place(placement_matrix(s.frame.position, s.frame.rotation)),
                            maker,
                        );
                    }
                }
                for drill in tag.drill_steps.iter().rev() {
                    maker = frames.push(Step::Drills(drill.clone()), maker);
                }
                frames.paths.insert(tag.item, maker);
                // An Across mirror has already become Place / Mirror / Place.
                match node {
                    Self::Mirror { plane, offset, .. } => {
                        path = frames.push(Step::Mirror(tag.item, *plane, *offset), path)
                    }
                    Self::Pattern { step, count, .. } => {
                        path = frames.push(Step::Pattern(tag.item, *step, *count), path)
                    }
                    _ => {}
                }
            }
            match node {
                Self::Mirror { solid, .. }
                | Self::Pattern { solid, .. }
                | Self::Rib { solid, .. }
                | Self::Fillet { solid, .. }
                | Self::Chamfer { solid, .. }
                | Self::Shell { solid, .. }
                | Self::Holes { solid, .. }
                | Self::Hole { solid, .. } => todo.push((solid, path, None)),
                Self::Boolean { a, tools, .. } => {
                    todo.push((a, path, None));
                    todo.extend(tools.iter().map(|tool| (tool, path, None)));
                }
                _ => {}
            }
        }
        frames
    }
}
