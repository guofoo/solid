//! Face-relative dimensions are derived from the connected input face, before drilling.
use super::*;
use solid_viewport::math::{apply, to_local_dir, to_local_point, M34};

pub(crate) struct HoleFace {
    mesh: Arc<Mesh>,
    placement: M34,
    face: u32,
    frame: SketchPlane,
    centre: P2,
    entry: Option<FacePick>,
    named_grid: Option<(P3,P3,P3)>,
}

fn local_pick(m: &M34, at: FacePick) -> FacePick {
    FacePick { point: to_local_point(m, at.point), normal: to_local_dir(m, at.normal) }
}

#[cfg(test)]
thread_local! { pub(super) static FACE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

impl HoleFace {
    pub(crate) fn from_input(mesh: &Arc<Mesh>, m: M34, at: FacePick, name: Option<&solid_engine::PickName>) -> Option<Self> {
        #[cfg(test)]
        FACE_BUILDS.with(|n| n.set(n.get() + 1));
        let local = local_pick(&m, at);
        let mesh_only = std::env::var_os("SOLID_ENGINE").is_some_and(|v| v == "mesh");
        let named = name.filter(|_| !mesh_only);
        let (face, entry) = if let Some(name) = named {
            let face = mesh.named_face_index(name).ok()? as u32;
            let at = mesh.named_face_pick(name, local, false).ok()?;
            let (hit, entry) = mesh.hole_entry(at)?;
            if hit != face { return None; }
            (face, entry)
        } else { mesh.hole_entry(local)? };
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
        let named_grid = named.and_then(|_| mesh.face_grid(face as usize)).map(|(c,u,v)| {
            let turn = |p| m.map(|row| dot([row[0],row[1],row[2]],p));
            (apply(&m,c), turn(u), turn(v))
        });
        let entry = named.map(|_| FacePick { point: apply(&m,entry.point), normal });
        Some(Self { mesh: mesh.clone(), placement: m, face, frame, centre, named_grid, entry })
    }

    pub(crate) fn coordinates(&self, at: FacePick) -> P2 {
        let at = self.entry.unwrap_or(at);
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
        let pick = FacePick { point, ..self.entry.unwrap_or(*at) };
        if !self.mesh.hole_entry(local_pick(&self.placement, pick)).is_some_and(|(face, _)| face == self.face) {
            return "The hole centre must lie on its picked face".into();
        }
        doc.begin_group();
        doc.set_hole_pick(id, pick);
        let mut names = doc.item(id).unwrap().pick_names.clone();
        if let Some(Some(name)) = names.first_mut() {
            let offset = self.named_grid.map_or(offset, |(c,u,v)| { let d = sub(point,c); [dot(d,u),dot(d,v)] });
            name.set_offset(offset);
            doc.set_pick_names(id,names);
        }
        doc.end_group();
        message
    }
}

impl State {
    // Older measurement jobs can return an exact body without provenance. The Hole
    // command already verified this same input; a changed recipe cannot reuse it.
    pub(crate) fn named_hole_input(&self, source: ItemId, mesh: &Arc<Mesh>, hole: &Mesh) -> Arc<Mesh> {
        if mesh.exact && mesh.named_root != Some(source) {
            if let Some(input) = hole.captured_hole_input(|| self.doc.tagged_solid_of(source)) {
                return input.clone();
            }
        }
        mesh.clone()
    }

    #[cfg(test)]
    pub(crate) fn hole_face(&self, id: ItemId) -> Option<HoleFace> {
        let solid_model::Kind::Hole { at, source, .. } = self.doc.item(id)?.kind else { return None };
        let item = self.doc.item(source)?;
        HoleFace::from_input(self.hole_inputs.get(&source)?, placement_matrix(item.position, item.rotation), at, self.doc.item(id)?.pick_names.first().and_then(Option::as_ref))
    }
}
