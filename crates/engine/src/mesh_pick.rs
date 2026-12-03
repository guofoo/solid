use crate::{Mesh, P3};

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

impl Mesh {
    pub fn flat_face_normal(&self, part: MeshPart) -> Option<P3> {
        let MeshPart::Face(face) = part else { return None };
        self.face_info.get(face as usize)?.normal
    }
}
