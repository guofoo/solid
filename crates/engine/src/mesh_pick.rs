use crate::{EdgeInfo, FaceInfo, Mesh, PickName, P3};

/// A display face or edge in one mesh revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshPart {
    Face(u32),
    Edge(u32),
}

/// A pick in the displayed body's local frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshHit {
    pub part: MeshPart,
    pub point: P3,
    pub normal: P3,
}

#[derive(Clone, Copy, Debug)]
pub enum PartGeometry<'a> {
    Face(&'a FaceInfo),
    Edge(&'a EdgeInfo),
}

/// Display facts for one pick, including provenance on pieces whose name is shared.
pub struct PartDetails<'a> {
    pub geometry: PartGeometry<'a>,
    pub description: Option<&'a str>,
    pub makers: Option<[u64; 2]>,
    /// The repeat instances the pick lies in, as (repeat item, slot) (`SurfaceName::slots`).
    pub copies: Vec<(u64, u32)>,
    pub approximate: bool,
}

impl Mesh {
    pub fn face(&self, id: u32) -> Option<&FaceInfo> {
        self.face_info.get(id as usize)
    }

    pub fn edge(&self, id: u32) -> Option<&EdgeInfo> {
        self.edge_info.get(id as usize)
    }

    pub fn flat_face_normal(&self, part: MeshPart) -> Option<P3> {
        let MeshPart::Face(face) = part else { return None };
        self.face(face)?.normal
    }

    pub fn has_named_topology(&self) -> bool {
        self.named_root.is_some()
    }

    pub fn has_topology_for(&self, body: u64) -> bool {
        self.named_root == Some(body)
    }

    pub fn needs_named_topology_for(&self, body: u64) -> bool {
        self.exact && !self.has_topology_for(body)
    }

    pub fn has_face_description(&self, face: u32) -> bool {
        self.face_description(face as usize).is_some()
    }

    pub fn named_flat_end_face(&self, part: MeshPart) -> Option<PickName> {
        let MeshPart::Face(face) = part else { return None };
        // Names on an approximate Rib can serve sketch and hole references.
        if !self.exact || self.flat_face_normal(part).is_none() { return None; }
        self.face_name(face as usize).cloned()
    }

    pub fn captured_picks(&self) -> &[Option<PickName>] {
        &self.captured
    }

    /// Capture a unique pick identity. Some approximate bodies can carry names.
    pub fn pick_name(&self, hit: MeshHit) -> Option<PickName> {
        match hit.part {
            MeshPart::Face(i) => self.face_name(i as usize).cloned(),
            MeshPart::Edge(i) => self.edge_name_at(i as usize, hit.point),
        }
    }

    pub fn picked_part(&self, hit: MeshHit) -> Result<PartDetails<'_>, &'static str> {
        let (geometry, description, makers, copies) = match hit.part {
            MeshPart::Face(i) => (
                PartGeometry::Face(self.face(i).ok_or("Pick the face again")?),
                self.face_description(i as usize),
                self.face_owner(i as usize).map(|id| [id, id]),
                self.face_copies(i as usize),
            ),
            MeshPart::Edge(i) => (
                PartGeometry::Edge(self.edge(i).ok_or("Pick the edge again")?),
                self.edge_description(i as usize),
                self.edge_owners_at(i as usize, hit.point),
                self.edge_copies_at(i as usize, hit.point),
            ),
        };
        Ok(PartDetails { geometry, description, makers, copies, approximate: !self.exact })
    }

    /// Faces made by any matching generator, in display order, including split pieces.
    pub fn faces_made_by<'a>(&'a self, mut matches: impl FnMut(u64) -> bool + 'a) -> impl Iterator<Item = u32> + 'a {
        self.face_names.iter().enumerate().filter_map(move |(i, name)| {
            name.as_ref()?.faces.iter().any(|f| matches(f.item)).then_some(i as u32)
        })
    }

    /// Keep a named pick on that same piece; fall back to its point when a name
    /// is unavailable or the replacement cannot resolve exact topology.
    pub fn rebind_pick(&self, previous: &Mesh, hit: MeshHit) -> Option<MeshHit> {
        if let Some(name) = self.exact.then(|| previous.pick_name(hit)).flatten() {
            return Some(match hit.part {
                MeshPart::Face(_) => {
                    let id = self.named_face_index(&name).ok()?;
                    MeshHit { part: MeshPart::Face(id as u32), point: self.point_on_face(id, hit.point)?,
                        normal: self.face(id as u32)?.normal.unwrap_or(hit.normal) }
                }
                MeshPart::Edge(_) => {
                    let id = self.named_edge_index(&name).ok()?;
                    MeshHit { part: MeshPart::Edge(id as u32), point: self.point_on_edge(id, hit.point)?, ..hit }
                }
            });
        }
        let part = match hit.part {
            MeshPart::Face(_) => MeshPart::Face(self.face_at(hit.point, hit.normal)?),
            MeshPart::Edge(_) => MeshPart::Edge(self.edge_at(hit.point)?),
        };
        Some(MeshHit { part, ..hit })
    }
}
