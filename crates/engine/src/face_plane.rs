//! A face sketch needs an oriented plane. A point pick for a hole additionally needs a particular piece.
use crate::display::{cross, dot, sub, unit};
use crate::{
    placement_from_matrix, plane_axes, sketch_placement_on_face, BuildError, FacePick, Mesh, PickName, Plane,
    SketchFrame, Solid, P3,
};
use std::sync::Arc;

/// Sketch origin, horizontal axis and outward normal, in the generating item's coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGrid {
    pub origin: P3,
    pub u: P3,
    pub normal: P3,
}

impl FaceGrid {
    pub fn is_valid(&self) -> bool {
        self.origin.iter().all(|n| n.is_finite())
            && (dot(self.u, self.u) - 1.).abs() <= 1e-7
            && (dot(self.normal, self.normal) - 1.).abs() <= 1e-7
            && dot(self.u, self.normal).abs() <= 1e-7
    }
}

/// A tagged body in one immutable document revision. The caller supplies a revision
/// unique to that snapshot and identifies any failed operations left out. Comparing this reference never walks the shared history.
#[derive(Clone, Debug)]
pub struct SketchSource {
    revision: u64,
    body: u64,
    omitted: Option<Arc<[u64]>>,
    pub(crate) recipe: Arc<Solid>,
}

impl SketchSource {
    pub fn revision(&self) -> u64 { self.revision }

    pub fn new(revision: u64, body: u64, recipe: Arc<Solid>) -> Self {
        Self { revision, body, recipe, omitted: None }
    }

    pub fn omitting(mut self, ids: Arc<[u64]>) -> Self {
        self.omitted = Some(ids);
        self
    }
}

impl PartialEq for SketchSource {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision && self.body == other.body && self.omitted == other.omitted
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OnFace {
    pub source: SketchSource,
    pub name: PickName,
    pub grid: FaceGrid,
    pub plane: Plane,
    pub source_placement: (P3, P3),
    pub id: u64,
    pub sketch: String,
    pub usage: SketchPlaneUse,
    pub references: Option<Arc<crate::ReferenceSketch>>,
    /// Only a sketch on a divided face needs this to locate its drawn outline.
    pub outline_bounds: Option<[crate::P2;2]>,
}

impl OnFace {
    /// Compare the grid and placement after the caller has established that the stock is unchanged.
    pub fn same_support_grid(&self, other: &Self) -> bool {
        self.name == other.name && self.outline_bounds == other.outline_bounds && self.grid == other.grid && self.plane == other.plane
            && self.source_placement == other.source_placement && self.source.body == other.source.body
            && self.source.omitted == other.source.omitted
    }
}

/// A sketch projected from one or more named bodies, with an independent drawing plane.
#[derive(Clone, Debug, PartialEq)]
pub struct OnPlane {
    pub revision: u64,
    pub frame: ProjectionFrame,
    pub stocks: Vec<ProjectionStock>,
    pub usage: SketchPlaneUse,
    pub sketch: String,
    /// The sketch's row: the owner of the notices of its lines (N-294).
    pub id: u64,
    pub references: Option<Arc<crate::ReferenceSketch>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProjectionFrame {
    Fixed(SketchFrame),
    Reference(Box<OnFace>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectionStock {
    /// The body originally chosen, even when a later operation supplies today's surface.
    pub owner: u64,
    pub source: SketchSource,
    pub placement: (P3, P3),
}

impl OnPlane {
    pub fn same_projection(&self, other: &Self) -> bool {
        let same_frame = match (&self.frame, &other.frame) {
            (ProjectionFrame::Fixed(a), ProjectionFrame::Fixed(b)) => a == b,
            (ProjectionFrame::Reference(a), ProjectionFrame::Reference(b)) => {
                a.same_support_grid(b) && a.usage == b.usage
            }
            _ => false,
        };
        same_frame && self.stocks.len() == other.stocks.len() && self.stocks.iter().zip(&other.stocks).all(|(a, b)| {
            a.owner == b.owner && a.source.body == b.source.body && a.source.omitted == b.source.omitted
                && a.placement == b.placement
        })
    }
}

/// Which input of a recipe receives the evaluated sketch frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum SketchPlaneUse {
    #[default]
    Draw,
    Reference {
        offset: f64,
        other: Option<Box<OnFace>>,
        local: (P3, P3),
        usage: Box<SketchPlaneUse>,
    },
    Mirror { source: Box<Solid>, repeat: Box<crate::Repeat>, owner: Option<u64>, offset: f64, keep: bool },
    Place(Box<Solid>),
    Section {
        index: usize,
        feature: Box<Solid>,
    },
}

pub(crate) enum SketchSection<'a> {
    Profile(&'a mut crate::ProfileSection),
    Path(&'a mut crate::SweepPath),
}

impl Solid {
    pub(crate) fn sketch_section(&mut self, index: usize) -> Result<SketchSection<'_>, BuildError> {
        match self {
            Solid::Loft { sections } => sections.get_mut(index).map(SketchSection::Profile),
            Solid::Sweep { profile, .. } if index == 0 => Some(SketchSection::Profile(profile)),
            Solid::Sweep { path, .. } if index == 1 => Some(SketchSection::Path(path)),
            Solid::Rib { path, .. } if index == 0 => Some(SketchSection::Path(path)),
            _ => None,
        }.ok_or_else(|| BuildError::new("This feature has no such sketch section."))
    }
}

impl SketchFrame {
    /// The first check of a proposed pair has no earlier plane to refer to.
    pub fn midway(self, other: Self) -> Result<Self, BuildError> {
        self.reference_frame(0., Some(other), "The two plane faces are not parallel.")
    }

    /// Resolve an existing reference after its supports have moved.
    pub fn reference(self, offset: f64, other: Option<Self>) -> Result<Self, BuildError> {
        self.reference_frame(offset, other, "The two plane faces are no longer parallel.")
    }

    /// Keep the first face's grid. The other face contributes only its signed height.
    fn reference_frame(self, offset: f64, other: Option<Self>, mismatch: &'static str) -> Result<Self, BuildError> {
        let (u, v, n) = self.axes();
        let distance = if let Some(other) = other {
            let (_, _, nn) = other.axes();
            if dot(n, nn).abs() < 1. - 1e-8 {
                return Err(BuildError::new(mismatch));
            }
            dot(n, sub(other.position, self.position)) * 0.5
        } else { offset };
        let matrix = std::array::from_fn(|i| [u[i], v[i], n[i], self.position[i] + n[i] * distance]);
        let (position, rotation) = placement_from_matrix(matrix);
        Ok(Self { plane: Plane::Xy, position, rotation })
    }

    pub fn in_frame(self, local: (P3, P3)) -> Self {
        let (position, rotation) = crate::compose_placements(local, (self.position, self.rotation));
        Self { position, rotation, ..self }
    }

    /// Apply an evaluated frame to a feature in the same parent coordinates.
    pub fn place_feature(self, usage: SketchPlaneUse) -> Result<Solid, BuildError> {
        let Self {position, rotation, ..} = self;
        match usage {
            // Sketch holes keep the stock's frame and take the sketch frame as data.
            SketchPlaneUse::Place(feature) => match *feature {
                Solid::SketchHoles(mut holes) => {
                    holes.frame = Some(self);
                    Ok(Solid::SketchHoles(holes))
                }
                feature => Ok(Solid::Placed { solid: Box::new(feature), position, rotation }),
            },
            SketchPlaneUse::Section { index, mut feature } => {
                match feature.sketch_section(index)? {
                    SketchSection::Profile(profile) => profile.frame = self,
                    SketchSection::Path(path) => path.frame = self,
                }
                Ok(*feature)
            }
            SketchPlaneUse::Mirror { source, mut repeat, offset, keep, owner } => {
                let (_, _, normal) = self.axes();
                let point = std::array::from_fn(|i| self.position[i] + normal[i] * offset);
                repeat.operation = crate::RepeatOperation::Across { face: FacePick { point, normal }, keep };
                repeat.solid_for(*source, owner).ok_or_else(|| BuildError::new("The input cannot be repeated as a feature."))
            }
            _ => Err(BuildError::new("This plane has no feature to place.")),
        }
    }
}

impl Mesh {
    pub fn sketch_support(&self, face: usize) -> Option<(PickName, FaceGrid, Plane)> {
        let surface = self.face_info.get(face)?;
        let normal = surface.normal?;
        let name = self.face_name(face)?.clone();
        let (axes, origin) = self.item_frames.get(&self.face_owner(face)?)?;
        let local = |p: P3| std::array::from_fn(|j| (0..3).map(|i| axes[i][j] * p[i]).sum());
        let (plane, position, rotation) = sketch_placement_on_face(FacePick {
            point: surface.middle,
            normal,
        });
        let (u, _, _) = SketchFrame {
            plane,
            position,
            rotation,
        }
        .axes();
        let grid = FaceGrid {
            origin: local(sub(position, *origin)),
            u: local(u),
            normal: local(normal),
        };
        self.resolve_sketch_plane(&name, &grid, plane).ok()?;
        Some((name, grid, plane))
    }

    /// A sketch only consumes a plane. A stored piece may now be the single
    /// undivided face of the same generator (including its outline and copy).
    pub(crate) fn sketch_face_index(&self, name: &PickName) -> Result<usize, BuildError> {
        let name = self.resolve_saved_pick(name);
        self.face_index(&name, "Sketch face", "The saved pick needs a replacement.").or_else(|reason| {
            if !self.exact || name.ends.is_empty() { return Err(reason); }
            let mut same = self.face_names.iter().enumerate().filter_map(|(i, n)| {
                let n = n.as_ref()?;
                (n.faces == name.faces).then_some((i, n))
            });
            match (same.next(), same.next()) {
                (Some((i, n)), None) if n.ends.is_empty() => Ok(i),
                _ => Err(reason),
            }
        })
    }

    pub fn resolve_sketch_plane(
        &self,
        name: &PickName,
        grid: &FaceGrid,
        plane: Plane,
    ) -> Result<SketchFrame, BuildError> {
        if !self.exact && self.named_face_index(name).is_err() {
            return Err(BuildError::new("The sketch face needs exact geometry."));
        }
        self.sketch_plane_with_normal(name, grid, plane, None)
    }

    pub(crate) fn sketch_plane_with_normal(
        &self,
        name: &PickName,
        grid: &FaceGrid,
        plane: Plane,
        preview_normal: Option<P3>,
    ) -> Result<SketchFrame, BuildError> {
        let name = self.resolve_saved_pick(name);
        let missing = || BuildError::stale_pick(format!("{} is gone. Pick a flat face.", name.description));
        let owner = name.faces.first().ok_or_else(missing)?.item;
        let &(axes, origin) = self.item_frames.get(&owner).ok_or_else(missing)?;
        let turn = |p| axes.map(|row| dot(row, p));
        let expected = turn(grid.normal);
        // A named piece can be the entire surface again. Unqualified surfaces
        // must agree in both orientation and height before they supply a plane.
        let piece = if self.exact && !name.ends.is_empty() {
            Some(self.sketch_face_index(&name)?)
        } else { None };
        let mut support = None;
        for (i, face) in self.face_info.iter().enumerate() {
            if piece.is_some_and(|index| index != i) { continue; }
            if (self.exact || preview_normal.is_none())
                && !self
                    .face_names
                    .get(i)
                    .and_then(Option::as_ref)
                    .is_some_and(|n| n.faces == name.faces)
            {
                continue;
            }
            let Some(normal) = face.normal else { continue };
            if preview_normal.is_some_and(|n| dot(normal, n) < 1. - 1e-8) {
                continue;
            }
            let h = dot(normal, face.middle);
            if let Some((n, height)) = support {
                if dot(n, normal) < 1. - 1e-8 || f64::abs(height - h) > 1e-7 + 32. * f64::EPSILON * h.abs() {
                    return Err(BuildError::new(format!(
                        "{} has more than one plane. Pick a flat face.",
                        name.description
                    )));
                }
            }
            support = Some((normal, h));
        }
        let (n, h) = support.ok_or_else(missing)?;
        let anchor = std::array::from_fn(|i| origin[i] + dot(axes[i], grid.origin));
        let distance = h - dot(anchor, n);
        let p: P3 = std::array::from_fn(|i| anchor[i] + distance * n[i]);
        let old_u = turn(grid.u);
        let project = |a: P3| unit(std::array::from_fn(|i| a[i] - dot(a, n) * n[i]));
        let u = project(old_u)
            .or_else(|| unit(cross(cross(expected, old_u), n)))
            .ok_or_else(missing)?;
        let v = cross(n, u);
        let (bu, bv, bn) = plane_axes(plane);
        let m = std::array::from_fn(|i| {
            [0, 1, 2, 3].map(|j| {
                if j == 3 {
                    p[i]
                } else {
                    u[i] * bu[j] + v[i] * bv[j] + n[i] * bn[j]
                }
            })
        });
        let (position, rotation) = placement_from_matrix(m);
        Ok(SketchFrame {
            plane,
            position,
            rotation,
        })
    }
}

impl Solid {
    /// The triangle build can locate a primitive's planes or a single extrusion's
    /// original cap. A changed line or another island can be parallel to the missing side.
    pub(crate) fn preview_plane_normal(&self, name: &PickName) -> Option<P3> {
        let [face] = name.faces.as_slice() else { return None };
        let face = face.without_absent_originals(&|id| self.has_origin_item(id));
        let mut source = self;
        let mut owner = None;
        let mut pose = ([0.; 3], [0.; 3]);
        let normal = loop {
            match source {
                Solid::Tagged { tag, solid } => {
                    if tag.item == face.item {
                        owner = Some(tag);
                    }
                    source = solid;
                }
                Solid::Placed {
                    solid,
                    position,
                    rotation,
                } => {
                    pose = crate::compose_placements(pose, (*position, *rotation));
                    source = solid;
                }
                Solid::Box { .. } if owner.is_some() && face.parents.is_empty() => {
                    break match face.role.as_str() {
                        "left" => [-1., 0., 0.],
                        "right" => [1., 0., 0.],
                        "bottom" => [0., -1., 0.],
                        "top" => [0., 1., 0.],
                        "back" => [0., 0., -1.],
                        "front" => [0., 0., 1.],
                        _ => return None,
                    }
                }
                Solid::Cylinder { radius, top_radius, .. } if owner.is_some() && face.parents.is_empty() => {
                    break match face.role.as_str() {
                        "top" if *top_radius > 0. => [0., 1., 0.],
                        "bottom" if *radius > 0. => [0., -1., 0.],
                        _ => return None,
                    }
                }
                Solid::Extrude {
                    plane, profile, height, ..
                } if profile.outlines.len() == 1 => {
                    let tag = owner?;
                    let ([id], [parent]) = (tag.outline_ids.as_slice(), face.parents.as_slice()) else {
                        return None;
                    };
                    if parent.item != face.item || parent.role != format!("outline {id}") {
                        return None;
                    }
                    let sign = match face.role.as_str() {
                        "top" => height.signum(),
                        "bottom" => -height.signum(),
                        _ => return None,
                    };
                    break plane_axes(*plane).2.map(|v| v * sign);
                }
                _ => return None,
            }
        };
        let m = crate::placement_matrix([0.; 3], pose.1);
        Some(m.map(|r| dot([r[0], r[1], r[2]], normal)))
    }
}

#[test]
fn only_an_existing_midplane_can_lose_parallelism() {
    let a = SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] };
    let b = SketchFrame { position: [0., 0., 8.], ..a };
    let mid = a.midway(b).unwrap();
    assert_eq!(mid.position, [0., 0., 4.]);
    assert_eq!(a.reference(0., Some(b)).unwrap().position, mid.position);
    let turned = SketchFrame { plane: Plane::Xz, ..b };
    assert_eq!(a.midway(turned).unwrap_err().message, "The two plane faces are not parallel.");
    assert_eq!(a.reference(0., Some(turned)).unwrap_err().message, "The two plane faces are no longer parallel.");
}
