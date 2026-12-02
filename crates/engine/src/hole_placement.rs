//! The drawing grid uses the placed face. The persisted offset uses its generating item's axes.
use crate::display::{dot, sub};
use crate::{BuildError, FacePick, Mesh, PickName, SketchFrame, P2, P3};
use std::sync::Arc;

type Matrix = [[f64; 4]; 3];
fn turn(m: Matrix, p: P3) -> P3 {
    m.map(|r| dot([r[0], r[1], r[2]], p))
}
fn unturn(m: Matrix, p: P3) -> P3 {
    std::array::from_fn(|j| (0..3).map(|i| m[i][j] * p[i]).sum())
}
fn apply(m: Matrix, p: P3) -> P3 {
    let v = turn(m, p);
    std::array::from_fn(|j| v[j] + m[j][3])
}
fn local(m: Matrix, p: P3) -> P3 {
    unturn(m, sub(p, m.map(|r| r[3])))
}

pub struct HolePlacement {
    mesh: Arc<Mesh>,
    matrix: Matrix,
    face: u32,
    centre: P3,
    u: P3,
    v: P3,
    entry: FacePick,
    direction: P3,
    named_entry: bool,
    name: Option<PickName>,
}
impl HolePlacement {
    pub fn new(
        mesh: &Arc<Mesh>,
        matrix: Matrix,
        at: FacePick,
        name: Option<&PickName>,
    ) -> Option<Self> {
        let pick = FacePick {
            point: local(matrix, at.point),
            normal: unturn(matrix, at.normal),
        };
        let named_entry = name.is_some() && crate::exact::enabled();
        let (face, entry) = if let Some(name) = name.filter(|_| named_entry) {
            let i = mesh.named_face_index(name).ok()?;
            (i as u32, mesh.project_named_entry(i, name, pick)?)
        } else {
            mesh.hole_entry(pick)?
        };
        let normal = turn(matrix, mesh.face_info[face as usize].normal?);
        let entry = FacePick {
            point: apply(matrix, entry.point),
            normal,
        };
        let (plane, position, rotation) = crate::sketch_placement_on_face(entry);
        let (u, v, _) = SketchFrame {
            plane,
            position,
            rotation,
        }
        .axes();
        let centre = apply(
            matrix,
            mesh.grid_centre(face as usize, unturn(matrix, u), unturn(matrix, v))?,
        );
        Some(Self {
            mesh: mesh.clone(),
            matrix,
            face,
            centre,
            u,
            v,
            entry,
            direction: if named_entry { normal } else { at.normal },
            named_entry,
            name: name.cloned(),
        })
    }

    /// The input is displayed in its own frame while the stored entry belongs
    /// to the Hole. Reuse the same containment rule as the Use Pick command.
    pub fn on_piece(mesh: &Arc<Mesh>, matrix: Matrix, face: usize, click: P3,
        at: FacePick, old_name: Option<&PickName>) -> Option<Self> {
        let normal = mesh.face_info.get(face)?.normal?;
        let entry = mesh.replacement_entry(face,Some((local(matrix,at.point),old_name)),
            FacePick {point:click,normal});
        let name = mesh.face_name(face).and_then(|n|mesh.name_at_entry(face,n,entry.point));
        let placed = FacePick {point:apply(matrix,entry.point),normal:turn(matrix,normal)};
        let mut grid = Self::new(mesh,matrix,placed,name.as_ref())?;
        if grid.face as usize != face { return None; }
        grid.named_entry = true;
        Some(grid)
    }

    pub fn coordinates(&self, at: FacePick) -> P2 {
        let at = if self.named_entry { self.entry } else { at };
        let shift =
            dot(sub(self.centre, at.point), self.entry.normal) / dot(at.normal, self.entry.normal);
        let on_plane = std::array::from_fn(|i| at.point[i] + shift * at.normal[i]);
        let d = sub(on_plane, self.centre);
        [dot(d, self.u), dot(d, self.v)]
    }

    pub fn at_offset(&self, offset: P2) -> Result<(FacePick, Option<PickName>), BuildError> {
        let point = crate::sections::along(self.centre, self.u, self.v, offset);
        let p = local(self.matrix, point);
        let pick = FacePick {
            point: p,
            normal: unturn(self.matrix, self.direction),
        };
        if !self
            .mesh
            .hole_entry(pick)
            .is_some_and(|(face, _)| face == self.face)
        {
            return Err(BuildError::new(
                "The hole centre must lie on its picked face",
            ));
        }
        let name = self
            .name
            .as_ref()
            .and_then(|n| self.mesh.name_at_entry(self.face as usize, n, p));
        Ok((
            FacePick {
                point,
                normal: self.direction,
            },
            name,
        ))
    }
}
