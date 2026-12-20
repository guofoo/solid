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
            name.fixed_to = self
                .item_frames
                .path(face.item)
                .filter_map(Step::owner)
                .filter(|id| face.placement_slots().any(|(item, _)| item == *id))
                .collect();
        }
        name
    }

    pub(crate) fn datum_frame(&self, name: &PickName) -> Option<Frame> {
        let face = name.faces.first()?;
        if name.fixed_to.is_empty() {
            return self.item_frames.get(&face.item).copied();
        }
        if !name.has_complete_copy_mark() {
            return None;
        }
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
            let slot = face.placement_slots().find(|(item, _)| *item == id)?.1;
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
            if let Self::Placed {
                solid,
                position,
                rotation,
            } = node
            {
                path = frames.push(Step::Place(placement_matrix(*position, *rotation)), path);
                todo.push((solid.as_ref(), path, tag));
                continue;
            }
            if let Self::Tagged { solid, tag } = node {
                todo.push((solid.as_ref(), path, Some(tag.as_ref())));
                continue;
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
            }
            // The exact builder normally lowers deferred operations first.
            // A recipe inspected before lowering must still reach its inputs.
            match node {
                Self::Tagged { .. } | Self::Placed { .. } => unreachable!("handled above"),
                Self::Mirror {
                    solid,
                    plane,
                    offset,
                    ..
                } => {
                    // Across has already become Place / Mirror / Place.
                    if let Some(tag) = tag {
                        path = frames.push(Step::Mirror(tag.item, *plane, *offset), path);
                    }
                    todo.push((solid, path, None));
                }
                Self::Pattern { solid, step, count } => {
                    if let Some(tag) = tag {
                        path = frames.push(Step::Pattern(tag.item, *step, *count), path);
                    }
                    todo.push((solid, path, None));
                }
                Self::Rib { solid, .. }
                | Self::Fillet { solid, .. }
                | Self::Chamfer { solid, .. }
                | Self::Shell { solid, .. }
                | Self::Holes { solid, .. }
                | Self::Hole { solid, .. }
                | Self::DeferredRepeat { solid, .. }
                | Self::HoleToNext(solid) => todo.push((solid, path, None)),
                Self::SketchHoles(holes) => todo.push((&holes.stock, path, None)),
                Self::RadialHole(hole) => todo.push((&hole.stock, path, None)),
                Self::ExtrudeUntil { stock, tool, .. } => {
                    todo.push((stock, path, None));
                    todo.push((tool, path, None));
                }
                Self::Boolean { a, tools, .. } => {
                    todo.push((a, path, None));
                    todo.extend(tools.iter().map(|tool| (tool, path, None)));
                }
                Self::OnFace(on) => {
                    sketch_inputs(&on.usage, |s| todo.push((s, path, None)));
                    todo.push((&on.source.recipe, path, None));
                }
                Self::OnPlane(on) => {
                    sketch_inputs(&on.usage, |s| todo.push((s, path, None)));
                    if let crate::ProjectionFrame::Reference(face) = &on.frame {
                        sketch_inputs(&face.usage, |s| todo.push((s, path, None)));
                        todo.push((&face.source.recipe, path, None));
                    }
                    for stock in &on.stocks {
                        todo.push((&stock.source.recipe, path, None));
                    }
                }
                Self::Imported(_)
                | Self::Embedded(_)
                | Self::Invalid(_)
                | Self::Box { .. }
                | Self::Cylinder { .. }
                | Self::Sphere { .. }
                | Self::Torus { .. }
                | Self::Extrude { .. }
                | Self::DraftedExtrude { .. }
                | Self::Sweep { .. }
                | Self::Loft { .. }
                | Self::Revolve { .. }
                | Self::RevolveAbout { .. } => {}
            }
        }
        frames
    }
}

fn sketch_inputs<'a>(usage: &'a crate::SketchPlaneUse, mut visit: impl FnMut(&'a Solid)) {
    use crate::SketchPlaneUse::*;
    let mut pending = vec![usage];
    while let Some(next) = pending.pop() {
        match next {
            Draw => {}
            Place(solid) | Section { feature: solid, .. } | Mirror { source: solid, .. } => {
                visit(solid)
            }
            Reference { other, usage, .. } => {
                if let Some(face) = other {
                    visit(&face.source.recipe);
                    pending.push(&face.usage);
                }
                pending.push(usage);
            }
        }
    }
}

#[test]
fn copy_path_before_hole_to_next_resolves_its_depth() {
    use crate::{FacePick, NodeTag};

    let seed = Solid::Box { size: [10.; 3] }.tagged(NodeTag::new(1, "Box"));
    let mirror = Solid::Mirror {
        solid: Box::new(seed),
        plane: Plane3::Yz,
        offset: 5.,
        keep: true,
    }
    .tagged(NodeTag::new(2, "Mirror"));
    let recipe = Solid::HoleToNext(Box::new(Solid::Hole {
        solid: Box::new(mirror),
        shape: Default::default(),
        diameter: 2.,
        depth: None,
        at: FacePick {
            point: [0., 0., 5.],
            normal: [0., 0., 1.],
        },
    }));
    let frames = recipe.item_frames();
    let path: Vec<_> = frames.path(1).filter_map(Step::owner).collect();
    assert_eq!(path, [2], "HoleToNext lost the stock's repeat path");
}
