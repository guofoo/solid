//! Face-relative dimensions are derived from the connected input face, before drilling.
use super::*;
use solid_viewport::math::{apply, to_local_dir, to_local_point, M34};

pub(crate) struct HoleFace {
    mesh: Arc<Mesh>,
    placement: M34,
    face: u32,
    frame: SketchPlane,
    centre: P2,
}

fn local_pick(m: &M34, at: FacePick) -> FacePick {
    FacePick { point: to_local_point(m, at.point), normal: to_local_dir(m, at.normal) }
}

#[cfg(test)]
thread_local! { pub(super) static FACE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

impl HoleFace {
    pub(crate) fn from_input(mesh: &Arc<Mesh>, m: M34, at: FacePick) -> Option<Self> {
        #[cfg(test)]
        FACE_BUILDS.with(|n| n.set(n.get() + 1));
        let (face, entry) = mesh.hole_entry(local_pick(&m, at))?;
        let local = mesh.face_info[face as usize].normal?;
        let normal = m.map(|row| row[0] * local[0] + row[1] * local[1] + row[2] * local[2]);
        let frame = face_frame(FacePick { point: apply(&m, entry.point), normal });
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for (_, tri) in mesh.face_triangles().filter(|(id, _)| *id == face) {
            for p in tri {
                let uv = face_coordinates(&frame, apply(&m, p));
                for k in 0..2 {
                    min[k] = min[k].min(uv[k]);
                    max[k] = max[k].max(uv[k]);
                }
            }
        }
        let centre = [0, 1].map(|k| (min[k] + max[k]) / 2.);
        Some(Self { mesh: mesh.clone(), placement: m, face, frame, centre })
    }

    pub(crate) fn coordinates(&self, at: FacePick) -> P2 {
        let n = cross(self.frame.u, self.frame.v);
        let shift = dot(sub(self.frame.origin, at.point), n) / dot(at.normal, n);
        let uv = face_coordinates(&self.frame, add(at.point, scale(at.normal, shift)));
        [uv[0] - self.centre[0], uv[1] - self.centre[1]]
    }

    pub(crate) fn place(&self, doc: &mut Document, id: ItemId, edit: Option<(usize, &str)>) -> String {
        let Some(solid_model::Kind::Hole { at, .. }) = doc.item(id).map(|i| &i.kind) else {
            return "Select a hole".into();
        };
        let (offset, message) = if let Some((axis, text)) = edit {
            let text = text.trim();
            let Some(value) = read_number(text) else { return format!("\"{text}\" is not a number") };
            let mut offset = self.coordinates(*at);
            offset[axis] = value;
            (offset, format!("{} {} mm", ["X", "Y"][axis], show_number(value)))
        } else { ([0.; 2], "Hole centred on its face".into()) };
        let uv = [self.centre[0] + offset[0], self.centre[1] + offset[1]];
        let point = add(self.frame.origin, add(scale(self.frame.u, uv[0]), scale(self.frame.v, uv[1])));
        let pick = FacePick { point, ..*at };
        if !self.mesh.hole_entry(local_pick(&self.placement, pick)).is_some_and(|(face, _)| face == self.face) {
            return "The hole centre must lie on its picked face".into();
        }
        doc.set_hole_pick(id, pick);
        message
    }
}

impl State {
    pub(crate) fn hole_face(&self, id: ItemId) -> Option<HoleFace> {
        let solid_model::Kind::Hole { at, source, .. } = self.doc.item(id)?.kind else { return None };
        let item = self.doc.item(source)?;
        HoleFace::from_input(self.hole_inputs.get(&source)?, placement_matrix(item.position, item.rotation), at)
    }
}
