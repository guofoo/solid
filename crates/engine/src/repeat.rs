//! Lower document repeats to the existing body operations. A direction attached
//! to an edge is resolved against the seed before lowering its copies.
use crate::{
    placement_matrix, BuildError, Engine, FacePick, Mesh, MeshEngine, MeshHit, MeshPart,
    PatternStep, PickName, Plane3, Solid, P3,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatReferenceKind {
    LinearDirection,
    CircularAxis,
    MirrorPlane,
}

#[derive(Debug)]
pub enum RepeatReference {
    AlongEdge { edge: StraightEdge, spacing: f64 },
    AboutAxis(PickName),
    AcrossFace(PickName),
}

/// The name of an edge that the engine found straight on an exact body: a Linear Pattern's
/// direction. Only the engine makes one, so a round edge cannot reach the document as a
/// direction (review H, finding 5).
#[derive(Clone, Debug, PartialEq)]
pub struct StraightEdge(PickName);

impl StraightEdge {
    pub fn name(&self) -> &PickName { &self.0 }
    pub fn into_name(self) -> PickName { self.0 }
}

impl RepeatReferenceKind {
    /// Whether a click on `part` can be this reference, answered at the click (N-089). A body
    /// that is not exact does not know which of its edges are straight, so its open edges wait
    /// for `resolve`; a closed edge is never straight. Mirror planes are `mirror_face_candidate`.
    pub fn candidate(self, mesh: Option<&Mesh>, part: MeshPart) -> Result<(), String> {
        if self == Self::CircularAxis {
            return mesh.filter(|m| m.exact).ok_or("Wait for the exact part before picking its axis")?
                .pattern_axis(part).map(|_| ()).ok_or_else(|| "Click a round face, a round edge or a straight edge for the pattern axis".into());
        }
        let (Self::LinearDirection, MeshPart::Edge(edge), Some(mesh)) = (self, part, mesh) else {
            return Ok(());
        };
        let edge = edge as usize;
        let known = mesh.exact && mesh.straight_segments.len() == mesh.edge_info.len();
        let closed = mesh.edge_info.get(edge).is_some_and(|info| info.closed);
        if !closed && (!known || mesh.straight_edge(edge).is_some()) { return Ok(()); }
        let what = mesh.edge_info.get(edge).and_then(|info| mesh.edge_name_at(edge, info.middle))
            .map_or_else(|| "That edge".to_owned(), |name| name.description);
        Err(format!("{what} is not a straight edge."))
    }

    /// Whether the pick can be submitted; resolving the exact reference may still refuse it.
    pub fn takes(self, part: MeshPart) -> bool {
        match self {
            Self::LinearDirection => matches!(part, MeshPart::Edge(_)),
            Self::CircularAxis => true,
            Self::MirrorPlane => matches!(part, MeshPart::Face(_)),
        }
    }

    /// The initial face classification for command-first picking, including previews.
    pub fn mirror_face_candidate(mesh: Option<&Mesh>, part: MeshPart) -> Result<(), &'static str> {
        mesh.and_then(|mesh| mesh.flat_face_normal(part)).map(|_| ())
            .ok_or("Pick a flat face on the part being mirrored, or choose a plane")
    }

    /// A displayed seed can be refined on the worker. A reference from its enclosing
    /// body must already come from that body's exact result.
    pub fn can_use_displayed(mesh: &Mesh, is_seed: bool) -> bool {
        is_seed || mesh.exact
    }

    pub fn resolve(
        self,
        displayed: &Mesh,
        seed: &Solid,
        hit: MeshHit,
        seed_label: &str,
        feature_owners: Option<&[u64]>,
        stop: &dyn Fn() -> bool,
    ) -> Result<RepeatReference, BuildError> {
        let rebuilt;
        let (mesh, part) = if displayed.exact {
            (displayed, Some(hit.part))
        } else {
            rebuilt = MeshEngine::new().build_cancellable(seed, stop)?;
            let part = match hit.part {
                MeshPart::Edge(_) => rebuilt.edge_at(hit.point).map(MeshPart::Edge),
                MeshPart::Face(_) => rebuilt.face_at(hit.point, hit.normal).map(MeshPart::Face),
            };
            (rebuilt.as_ref(), part)
        };
        let part = part.ok_or_else(|| BuildError::stale_pick("The part is no longer at the picked point. Pick it again."))?;
        // Some approximate bodies retain names for other commands.
        let name = mesh.exact.then(|| match part {
            MeshPart::Edge(i) => mesh.edge_name_at(i as usize, hit.point),
            MeshPart::Face(i) => mesh.face_name(i as usize).cloned(),
        }).flatten().ok_or_else(|| BuildError::new("Pick a part with a unique name on an exact body."))?;
        match (self, part) {
            (Self::MirrorPlane, _) if mesh.flat_face_normal(part).is_some() =>
                Ok(RepeatReference::AcrossFace(name)),
            (Self::CircularAxis, _) if mesh.pattern_axis(part).is_some() => {
                mesh.check_seed_axis(seed_label, feature_owners, part).map_err(BuildError::new)?;
                Ok(RepeatReference::AboutAxis(name))
            }
            (Self::LinearDirection, MeshPart::Edge(i)) if mesh.straight_edge(i as usize).is_some() => {
                // The named recipe checks straightness again on its evaluated input.
                let spacing = if feature_owners.is_none() {
                    let span = mesh.max.into_iter().zip(mesh.min).map(|(hi, lo)| f64::from(hi) - f64::from(lo));
                    (span.map(|width| width * width).sum::<f64>().sqrt() + 10.).ceil()
                } else {
                    (mesh.edge_info[i as usize].length / 6.).round().max(1.)
                };
                Ok(RepeatReference::AlongEdge { edge: StraightEdge(name), spacing })
            }
            (Self::MirrorPlane, _) => Err(BuildError::new("Pick a flat face to set the mirror plane.")),
            (Self::CircularAxis, _) => Err(BuildError::new("Click a round face, a round edge or a straight edge for the pattern axis.")),
            (Self::LinearDirection, MeshPart::Edge(_)) =>
                Err(BuildError::new(format!("{} is not a straight edge. Pick a straight edge for the pattern direction.", name.description))),
            (Self::LinearDirection, _) => Err(BuildError::new("Pick a straight edge for the pattern direction.")),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RepeatOperation {
    AlongCylinder { name: Box<PickName>, spacing: f64, count: u32 },
    Pattern { step: PatternStep, count: u32 },
    AlongEdge { name: Box<PickName>, spacing: f64, count: u32 },
    GridAlongEdge { name: Box<PickName>, spacing: f64, columns: u32, second: P3, rows: u32 },
    Mirror { plane: Plane3, offset: f64, keep: bool },
    OnFace { name: Box<PickName>, offset: f64, keep: bool },
    AboutPick { name: Box<PickName>, angle: f64, count: u32 },
    Across { face: FacePick, keep: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Repeat {
    pub operation: RepeatOperation,
    pub position: P3,
    pub rotation: P3,
    pub whole_body: bool,
    /// The chain's seed, as the document walks it: the first row below this repeat that is not
    /// a feature repeat. Handed for every feature repeat, `None` for a whole body. A placed
    /// input is repeated only when what lies under the placement is this row's (seedoff).
    pub seed: Option<u64>,
    /// This repeat's name and how it names its copies (N-367), the kind from the document's one
    /// maker (`solid_model::Kind::repeat_kind`): a Hole's notices name an entry by it (copysay1).
    pub name: crate::RepeatName,
}

impl Repeat {
    pub fn solid(self, source: Solid) -> Option<Solid> {
        self.solid_for(source, None)
    }

    /// The repeat item and copy ordinal distinguish faces made from the same seed.
    pub fn solid_for(self, source: Solid, owner: Option<u64>) -> Option<Solid> {
        if let RepeatOperation::Pattern { step, count } = self.operation {
            if let Err(reason) = step.check_grid(count) { return Some(Solid::Invalid(reason.message)); }
        }
        let seed = Self::seed_feature(&source);
        if matches!(self.operation, RepeatOperation::AlongEdge { .. } | RepeatOperation::AlongCylinder { .. } | RepeatOperation::GridAlongEdge { .. } | RepeatOperation::OnFace { .. } | RepeatOperation::AboutPick { .. })
            || (!self.whole_body && matches!(seed, Solid::Hole { .. } | Solid::Holes { .. } | Solid::DeferredRepeat { .. } | Solid::ExtrudeUntil { .. } | Solid::OnPlane(_) | Solid::OnFace(_) | Solid::SketchHoles(_) | Solid::RadialHole(_) | Solid::HoleToNext(_)))
        {
            return Some(Solid::DeferredRepeat { solid: Box::new(source), repeat: Box::new(self), owner });
        }
        self.resolved(source, owner)
    }

    pub(crate) fn seed_feature(mut seed: &Solid) -> &Solid {
        while let Solid::Tagged { solid, .. } = seed { seed = solid; }
        seed
    }

    pub(crate) fn resolved(self, source: Solid, owner: Option<u64>) -> Option<Solid> {
        if self.whole_body {
            return self.copy(self.place(source));
        }
        self.feature(source, owner)
    }

    /// The named axis and its seed share a frame. Land the drills there and move the
    /// finished body once. For a second bolt circle also take the first circle's
    /// pose out of its tagged input, keeping the first circle's feature identities.
    pub(crate) fn take_attached_pose(&mut self, mut input: &mut Solid) -> Option<(P3, P3)> {
        if !matches!(self.operation, RepeatOperation::AboutPick { .. }) { return None; }
        let mut pose = (std::mem::take(&mut self.position), std::mem::take(&mut self.rotation));
        loop {
            match input {
                Solid::Tagged { solid, .. } => input = solid,
                // A feature's placed input is taken apart only when it is the chain's own
                // seed's; another row's is repeated as nothing, by the `Placed` arm (seedoff).
                Solid::Placed { solid, .. } if !self.whole_body && !self.owns(solid) => break,
                Solid::Placed { solid, position, rotation } => {
                    pose = crate::compose_placements(pose, (*position, *rotation));
                    *input = std::mem::replace(solid.as_mut(), Solid::Invalid("Missing placed input.".into()));
                }
                _ => break,
            }
        }
        (pose != ([0.; 3], [0.; 3])).then_some(pose)
    }

    /// Whether what lies under a placement is the chain's own seed's: its first tag is the
    /// seed the document named. Another row's, an untagged one, or none named is not (seedoff).
    fn owns(&self, mut under: &Solid) -> bool {
        loop {
            match under {
                Solid::Tagged { tag, .. } => return self.seed == Some(tag.item),
                Solid::Placed { solid, .. } => under = solid,
                _ => return false,
            }
        }
    }

    pub(crate) fn place(&self, solid: Solid) -> Solid {
        Solid::Placed { solid: Box::new(solid), position: self.position, rotation: self.rotation }
    }

    fn copy(&self, solid: Solid) -> Option<Solid> {
        let solid = Box::new(solid);
        match self.operation {
            RepeatOperation::Pattern { step, count } => Some(Solid::Pattern { solid, step, count }),
            RepeatOperation::Mirror { plane, offset, keep } => Some(Solid::Mirror { solid, plane, offset, keep }),
            RepeatOperation::Across { face, keep } => Some(reflected_solid(*solid, face, keep)),
            _ => None,
        }
    }

    fn feature(&self, mut source: Solid, owner: Option<u64>) -> Option<Solid> {
        // Repeat a rib as an additive tool. Its prism keeps the generating
        // sketch tag, and the pattern or mirror owns the individual copies.
        let seed = match &mut source {
            Solid::Tagged { solid, .. } => solid.as_mut(),
            other => other,
        };
        if let Solid::Rib { solid: stock, include_stock, .. } = seed {
            if !*include_stock { return None; }
            *include_stock = false;
            source = Solid::Boolean {
                mode: crate::BoolMode::Union,
                a: stock.clone(),
                tools: vec![source],
            };
        }
        match source {
            Solid::Tagged { solid, mut tag } => {
                let hole = matches!(*solid, Solid::Hole { .. } | Solid::Holes { .. });
                let repeated = self.feature(*solid, owner)?;
                if let Some(item) = owner.filter(|_| hole) {
                    let (indices, step) = match self.operation {
                        RepeatOperation::Pattern { step, count } => (0..count, Some(step)),
                        RepeatOperation::Mirror { keep, .. } | RepeatOperation::Across { keep, .. } => (u32::from(!keep)..2, None),
                        _ => return None,
                    };
                    if !tag.instance_kinds.iter().any(|(id, _)| *id == item) { tag.instance_kinds.push((item, self.name.clone())); }
                    // The drill entries below lose their recipe nodes. Retain
                    // the same resolved poses for later picks on their faces.
                    let copies = indices.clone().filter(|&i| i != 0).map(|i| {
                        let m = match self.operation {
                            RepeatOperation::Pattern { step, .. } => {
                                let (p, r) = step.placement(i);
                                placement_matrix(p, r)
                            }
                            RepeatOperation::Mirror { plane, offset, .. } =>
                                crate::names::frames::reflection(plane, offset),
                            RepeatOperation::Across { face, .. } => {
                                let n = face.normal;
                                let h = crate::display::dot(face.point, n);
                                std::array::from_fn(|j| std::array::from_fn(|k| {
                                    if k == 3 { 2. * h * n[j] }
                                    else { f64::from(j == k) - 2. * n[j] * n[k] }
                                }))
                            }
                            _ => unreachable!("only resolved repeats place drills"),
                        };
                        (step.map_or(i, |step| step.slot(i)), m)
                    });
                    tag.drill_steps.push(crate::names::frames::DrillStep::new(
                        item, placement_matrix(self.position, self.rotation), copies,
                    ));
                    let previous = std::mem::take(&mut tag.hole_instances);
                    let previous = if previous.is_empty() { vec![vec![]] } else { previous };
                    for i in indices {
                        let slot = step.map_or(i, |step| step.slot(i));
                        for path in &previous {
                            let mut next = path.clone();
                            next.push((item, slot));
                            tag.hole_instances.push(next);
                        }
                    }
                }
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
                        RepeatOperation::Across { face, keep } => {
                            let same = rotation([0.; 3]);
                            let image = std::array::from_fn(|i| std::array::from_fn(|j| same[i][j] - 2. * face.normal[i] * face.normal[j]));
                            tag.repeat_copy_axes(self.rotation, keep.then_some(same).into_iter().chain([image]));
                        }
                        _ => return None,
                    }
                }
                Some(repeated.tagged(*tag))
            }
            Solid::Boolean { mode, a, tools } => Some(Solid::Boolean {
                mode,
                a: Box::new(self.place(*a)),
                tools: tools.into_iter().map(|tool| {
                    let copies = self.copy(self.place(tool))?;
                    Some(match owner {
                        Some(item) => {
                            let mut tag = crate::NodeTag::new(item, "Pattern");
                            tag.repeat_tool = true;
                            copies.tagged(tag)
                        }
                        None => copies,
                    })
                }).collect::<Option<_>>()?,
            }),
            Solid::Hole { solid, shape, diameter, depth, at } => self.holes(*solid, shape, diameter, depth, Some(at), &[at], &[], Default::default()),
            Solid::Holes { solid, shape, diameter, depth, seed, picks, ends, layout } => self.holes(*solid, shape, diameter, depth, seed, &picks, &ends, layout),
            Solid::Placed { solid, position, rotation } => {
                // A placed input is a picked-axis pattern's copies, landed in their turned seed's
                // frame and moved once. Repeat what lies under the placement only if it is the
                // chain's own seed's (its first tag); any other row's feature (the stock that a
                // switched-off row hands on) or one with no tag is passed through (seedoff).
                let mut core = solid.as_ref();
                while let Solid::Placed { solid, .. } | Solid::Tagged { solid, .. } = core { core = solid; }
                if self.owns(&solid) && matches!(core, Solid::Holes { .. } | Solid::Hole { .. } | Solid::Boolean { .. } | Solid::Rib { .. }) {
                    let (position, rotation) = crate::compose_placements((self.position, self.rotation), (position, rotation));
                    Self { position, rotation, ..self.clone() }.feature(*solid, owner)
                } else {
                    Some(self.place(Solid::Placed { solid, position, rotation }))
                }
            }
            error @ Solid::Invalid(_) => Some(error),
            _ => None,
        }
    }

    fn holes(&self, solid: Solid, shape: crate::HoleShape, diameter: f64, depth: Option<f64>, seed: Option<FacePick>, entries: &[FacePick], ends: &[f64], previous: crate::HoleLayout) -> Option<Solid> {
        let place = |at| placed_pick(at, self.position, self.rotation);
        let mut picks = Vec::new();
        // Each copy keeps the depth of the entry it copies.
        let copies;
        match self.operation {
            RepeatOperation::Pattern { step, count } => {
                copies = count as usize;
                for i in 0..count {
                    let (position, rotation) = step.placement(i);
                    picks.extend(entries.iter().map(|&at| placed_pick(place(at), position, rotation)));
                }
            }
            RepeatOperation::Mirror { plane, offset, keep } => {
                copies = 1 + usize::from(keep);
                let axis = mirror_axis(plane);
                if keep { picks.extend(entries.iter().copied().map(place)); }
                picks.extend(entries.iter().map(|&entry| {
                    let mut at = place(entry);
                    at.point[axis] = 2. * offset - at.point[axis];
                    at.normal[axis] *= -1.;
                    at
                }));
            }
            RepeatOperation::Across { face, keep } => {
                copies = 1 + usize::from(keep);
                if keep { picks.extend(entries.iter().copied().map(place)); }
                picks.extend(entries.iter().copied().map(place).map(|at| {
                    use crate::display::{dot, sub};
                    let shift = 2. * dot(sub(face.point, at.point), face.normal);
                    let turn = -2. * dot(at.normal, face.normal);
                    FacePick { point: std::array::from_fn(|i| at.point[i] + shift * face.normal[i]),
                        normal: std::array::from_fn(|i| at.normal[i] + turn * face.normal[i]) }
                }));
            }
            _ => return None,
        }
        let ends = ends.repeat(if ends.is_empty() { 0 } else { copies });
        let round_seeds: Vec<_> = previous.round_seeds.iter().map(|s| s.map(place)).collect();
        let supports: Vec<_> = previous.supports.iter().map(|s| s.map(place)).collect();
        let positions: Vec<_> = match self.operation {
            RepeatOperation::Pattern { step, count } => (0..count).map(|i| step.slot(i)).collect(),
            RepeatOperation::Mirror { keep, .. } | RepeatOperation::Across { keep, .. } => (u32::from(!keep)..2).collect(),
            _ => return None,
        };
        let originals = positions.iter().flat_map(|&slot| (0..entries.len()).map(|i|
            slot == 0 && previous.originals.get(i).copied().unwrap_or(true)).collect::<Vec<_>>()).collect();
        let slots = positions.into_iter().flat_map(|slot| std::iter::repeat_n(slot, entries.len())).collect();
        let points = if previous.points.is_empty() {
            (0..entries.len()).map(|i| (entries.len()>1).then_some(i as u32+1)).collect()
        } else { previous.points };
        let layout = crate::HoleLayout { slots, originals, sketch_points: previous.sketch_points, round_seeds: round_seeds.repeat(copies), points: points.repeat(copies), supports: supports.repeat(copies), ..Default::default() };
        Some(Solid::Holes { layout, solid: Box::new(self.place(solid)), shape, diameter, depth, seed: seed.map(place), picks, ends })
    }
}

impl Solid {
    pub(crate) fn has_feature_copies(&self) -> bool {
        self.boolean_tools().is_some_and(|tools| tools.iter().any(|tool|
            matches!(tool, Solid::Tagged { tag, .. } if tag.repeat_tool)))
    }

    // Inspect individual tools without changing the combined recipe or its face names.
    pub(crate) fn feature_copy_tools(&self) -> impl Iterator<Item = (Solid, bool)> + '_ {
        self.boolean_tools().into_iter().flatten().flat_map(|tool| match tool {
            Solid::Tagged { tag, solid } if tag.repeat_tool => separate_copies(solid),
            _ => vec![(tool.clone(), false)],
        })
    }

    fn boolean_tools(&self) -> Option<&[Solid]> {
        let mut solid = self;
        while let Solid::Tagged { solid: inner, .. } | Solid::Placed { solid: inner, .. } = solid {
            solid = inner;
        }
        match solid {
            Solid::Boolean { tools, mode: crate::BoolMode::Union | crate::BoolMode::Difference, .. } => Some(tools),
            _ => None,
        }
    }
}

fn separate_copies(solid: &Solid) -> Vec<(Solid, bool)> {
    match solid {
        Solid::Placed { solid, position, rotation } => separate_copies(solid).into_iter()
            .map(|(solid, copy)| (Solid::Placed { solid: Box::new(solid), position: *position, rotation: *rotation }, copy))
            .collect(),
        Solid::Mirror { solid, plane, offset, keep } => {
            let original = keep.then(|| ((**solid).clone(), false));
            let image = Solid::Mirror { solid: solid.clone(), plane: *plane, offset: *offset, keep: false };
            original.into_iter().chain([(image, true)]).collect()
        }
        Solid::Pattern { solid, step, count } => (0..*count).map(|index| {
            if index == 0 { return ((**solid).clone(), false); }
            let (position, rotation) = step.placement(index);
            (Solid::Placed { solid: solid.clone(), position, rotation }, true)
        }).collect(),
        _ => vec![(solid.clone(), false)],
    }
}

// Conjugate the existing exact and mesh mirrors by a rigid face frame.
fn reflected_solid(solid: Solid, face: FacePick, keep: bool) -> Solid {
    use crate::display::dot;
    let (plane, position, rotation) = crate::sketch_placement_on_face(face);
    let plane = match plane {
        crate::Plane::Xy => Plane3::Xy, crate::Plane::Xz => Plane3::Xz, crate::Plane::Yz => Plane3::Yz,
    };
    let matrix = placement_matrix(position, rotation);
    let inverse = std::array::from_fn(|i| {
        let axis = matrix.map(|row| row[i]);
        [axis[0], axis[1], axis[2], -dot(axis, position)]
    });
    let (local, turn) = crate::placement_from_matrix(inverse);
    let local_body = Solid::Placed { solid: Box::new(solid), position: local, rotation: turn };
    let image = Solid::Mirror { solid: Box::new(local_body), plane, offset: 0., keep };
    Solid::Placed { solid: Box::new(image), position, rotation }
}

pub(crate) fn mirror_axis(plane: Plane3) -> usize {
    match plane { Plane3::Yz => 0, Plane3::Xz => 1, Plane3::Xy => 2 }
}

fn placed_pick(at: FacePick, position: P3, rotation: P3) -> FacePick {
    let matrix = placement_matrix(position, rotation);
    let turn = |v: P3| matrix.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
    let point = turn(at.point);
    FacePick { point: std::array::from_fn(|i| point[i] + position[i]), normal: turn(at.normal) }
}

/// A nominal line whose samples disagree is a curved (uncertain) trim.
pub(crate) fn straight_edge(edge: &makepad_csg_graph::BrepEntity) -> bool {
    edge.kind == "line" && is_straight(&edge.points)
}

/// The trim's geometric tolerance in millimetres, independent of edge length.
pub(crate) fn is_straight(points: &[P3]) -> bool {
    use crate::display::{dot, sub};
    let (Some(&origin), Some(&end)) = (points.first(), points.last()) else { return false };
    let delta = sub(end, origin);
    let length = dot(delta, delta).sqrt();
    if length <= 1e-12 { return false; }
    let direction = delta.map(|x| x / length);
    const TOL: f64 = 1e-8;
    points.iter().all(|&point| {
        let offset = sub(point, origin);
        let along = dot(offset, direction);
        let remainder = std::array::from_fn(|i| offset[i] - along * direction[i]);
        (-TOL..=length+TOL).contains(&along) && dot(remainder, remainder) <= TOL*TOL
    })
}

impl crate::part_reference::PartEdge {
    pub(crate) fn repeat_direction(&self) -> Option<P3> {
        let crate::part_reference::SpatialCurve::Line(a,b) = self.shape else { return None };
        // Opposite named stock ends define left to right, bottom to top, or
        // back to front, even after rotating the part. Other straight members
        // follow the ordered intersection of their generating faces.
        if let ([start],[end]) = (&self.corner_faces[0][..], &self.corner_faces[1][..]) {
            if start.item == end.item && matches!((start.role.as_str(),end.role.as_str()),
                ("left","right") | ("bottom","top") | ("back","front")) {
                return Some(crate::display::sub(b,a));
            }
        }
        Some(crate::display::sub(a,b))
    }
}

pub(crate) fn circular_edge<'a>(points: &[P3], edges: impl Iterator<Item = &'a makepad_csg_graph::BrepEntity>)
    -> Option<crate::RoundGeometry>
{
    use crate::display::{cross, dot, sub, unit};
    if points.len() < 4 || !edges.into_iter().all(|edge| edge.kind == "circle") { return None; }
    let origin = points[0];
    let u = sub(points[points.len() / 3], origin);
    let v = sub(points[2 * points.len() / 3], origin);
    let n = cross(u, v);
    let axis = unit(n)?;
    let cross_u = cross(v, n);
    let cross_v = cross(n, u);
    let center = std::array::from_fn(|i| origin[i] + (cross_u[i] * dot(u, u) + cross_v[i] * dot(v, v)) / (2. * dot(n, n)));
    let radial = sub(origin, center);
    let radius = dot(radial, radial).sqrt();
    if !radius.is_finite() || radius <= 0. { return None; }
    points.iter().all(|&point| {
        let r = sub(point, center);
        dot(r, axis).abs() <= radius * 1e-6 && (dot(r, r).sqrt() - radius).abs() <= radius * 1e-6
    }).then_some(crate::RoundGeometry { center, axis, diameter: 2. * radius })
}

impl PickName {
    /// A circular pattern's reference turns about a surface/rim axis, or about the
    /// line itself. Prefer the edge resolved while building this feature, since
    /// the seed may be buried under later operations in the displayed result.
    pub fn round_pattern_axis(&self, owner: u64, result: Option<&Mesh>, seed: Option<&Mesh>) -> Option<bool> {
        if self.faces.len() == 1 { return Some(true); }
        result.and_then(|mesh| mesh.edge_pattern_axes.iter()
            .find(|(id, _)| *id == owner).map(|(_, round)| *round))
            .or_else(|| {
                let mesh = seed?;
                let edge = mesh.named_edge_index(self).ok()?;
                Some(mesh.round_edge(edge).is_some())
            })
    }
}

impl crate::Mesh {
    /// The actual line supplied by a selectable face, rim or straight edge, in mesh coordinates.
    pub fn pattern_axis(&self, part: MeshPart) -> Option<(P3, P3)> {
        match part {
            MeshPart::Face(i) => self.round_face(i as usize).map(|g| (g.center, g.axis))
                .or_else(|| self.surface_axes.get(&(i as usize)).copied()),
            MeshPart::Edge(i) => self.round_edge(i as usize).map(|g| (g.center, g.axis)).or_else(|| {
                Some((self.edge_info.get(i as usize)?.middle, self.straight_edges.get(i as usize).copied().flatten()?))
            }),
        }
    }

    /// A rotation around this line must preserve every face of the seed. Planar
    /// caps may be at different heights. Curved walls must have the very same line.
    /// For feature repeats inspect the generators of the tools, excluding the stock.
    pub fn check_seed_axis(&self, label: &str, owners: Option<&[u64]>, part: MeshPart) -> Result<(), String> {
        use crate::display::{cross, dot, sub};
        let Some((origin, direction)) = self.pattern_axis(part) else { return Ok(()) };
        let parallel = |v| { let c = cross(direction, v); dot(c,c) < 1e-18 };
        let mut saw_wall = false;
        let invariant = |i: usize, saw_wall: &mut bool| {
            if let Some(n) = self.face_info[i].normal { return parallel(n); }
            let Some((center, axis)) = self.pattern_axis(MeshPart::Face(i as u32)) else { return false };
            let apart = cross(direction, sub(center, origin));
            let scale = center.into_iter().chain(origin).map(f64::abs).fold(1., f64::max);
            *saw_wall = true;
            parallel(axis) && dot(apart, apart) < (1e-9 + 64. * f64::EPSILON * scale).powi(2)
        };
        let same = match owners {
            None => (0..self.face_info.len()).all(|i| invariant(i, &mut saw_wall)),
            Some(ids) => !ids.is_empty() && ids.iter().all(|id| {
                let mut faces = self.faces_made_by(|owner| owner == *id).peekable();
                faces.peek().is_some() && faces.all(|i| invariant(i as usize, &mut saw_wall))
            }),
        };
        if saw_wall && same {
            return Err(format!("{label} turns about its own axis there: every copy would land on it"));
        }
        Ok(())
    }

    pub fn pattern_axis_name(&self, hit: MeshHit) -> Result<PickName, String> {
        RepeatReferenceKind::CircularAxis.candidate(Some(self), hit.part)?;
        match hit.part {
            MeshPart::Edge(i) => self.edge_name_at(i as usize, hit.point),
            MeshPart::Face(i) => self.face_name(i as usize).cloned(),
        }.ok_or_else(|| "Pick a face or edge with a unique name for the axis".into())
    }

    pub fn straight_edge(&self, edge: usize) -> Option<[P3; 2]> {
        self.straight_segments.get(edge).copied().flatten()
    }
    /// The name of `edge` as a Linear Pattern's direction: refused, with the edge's name, when
    /// the edge is not straight or this body is not exact.
    pub fn straight_edge_name(&self, edge: usize) -> Result<StraightEdge, String> {
        let middle = self.edge_info.get(edge).ok_or("There is no such edge.")?.middle;
        let name = self.edge_name_at(edge, middle).filter(|_| self.exact)
            .ok_or("Pick a part with a unique name on an exact body.")?;
        if self.straight_edge(edge).is_none() { return Err(format!("{} is not a straight edge.", name.description)); }
        Ok(StraightEdge(name))
    }
    /// Whether display edge `edge` is a closed curve between a plane and a cylinder, a cone or a
    /// sphere: the whole of the one curve where its two faces meet (N-142).
    pub fn is_whole_rim(&self, edge: usize) -> bool {
        self.part_edges.iter().find(|p| p.display_edge == Some(edge)).is_some_and(|p| self.whole_rim(p))
    }
    pub fn round_edge(&self, edge: usize) -> Option<crate::RoundGeometry> {
        self.round_edges.get(edge).copied().flatten()
    }
    pub fn round_face(&self, face: usize) -> Option<crate::RoundGeometry> {
        self.round_faces.get(face).copied().flatten()
    }
}

#[cfg(test)]
#[test]
fn a_straight_trim_has_the_same_absolute_chord_tolerance_at_every_length() {
    for length in [10., 1_000_000.] {
        for (bow, straight) in [(0., true), (0.5e-8, true), (2e-8, false), (0.0001, false), (0.005, false)] {
            let line = [[0.;3], [0.5*length,bow,0.], [length,0.,0.]];
            assert_eq!(is_straight(&line), straight, "length {length}, bow {bow}");
        }
    }
}
