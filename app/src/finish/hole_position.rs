//! Face-relative dimensions are derived from the connected input face, before drilling.
use super::*;
use solid_viewport::math::{apply, normalize, to_local_dir};

pub(crate) struct HoleFace {
    frame: SketchPlane,
    centre: P2,
    named_grid: Option<(P3, P3, P3)>,
    entry: Option<FacePick>,
    triangles: Vec<[P2; 3]>,
}

// Projected outward-facing triangles wind counterclockwise in the sketch frame.
fn contains(triangle: [P2; 3], p: P2) -> bool {
    let side = |a: P2, b: P2| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        dx * (p[1] - a[1]) - dy * (p[0] - a[0]) >= -1e-8 * dx.hypot(dy)
    };
    let [a, b, c] = triangle;
    side(a, b) && side(b, c) && side(c, a)
}

#[cfg(test)]
thread_local! { pub(super) static FACE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

impl HoleFace {
    pub(crate) fn from_input(mesh: &Mesh, m: solid_viewport::math::M34, at: FacePick, name: Option<&solid_engine::PickName>) -> Option<Self> {
        #[cfg(test)]
        FACE_BUILDS.with(|n| n.set(n.get() + 1));
        let mesh_only = std::env::var_os("SOLID_ENGINE").is_some_and(|v| v == "mesh");
        let named = match name.filter(|_| !mesh_only) {
            Some(name) => Some(mesh.named_face_index(name).ok()?),
            None => None,
        };
        let grid = named.and_then(|i| mesh.face_grid(i)).map(|(c,u,v)| {
            let turn = |p| m.map(|row| dot([row[0], row[1], row[2]], p));
            (apply(&m,c), turn(u), turn(v))
        });
        let normal = named.and_then(|i| mesh.face_info[i].normal);
        let entry = grid.zip(name.and_then(|n| n.offset())).zip(normal).map(|(((c,u,v), [x,y]), n)| FacePick {
            point: add(c, add(scale(u,x), scale(v,y))),
            normal: m.map(|r| dot([r[0],r[1],r[2]],n)),
        });
        let at = entry.unwrap_or(at);
        let frame = face_frame(at);
        let point = face_coordinates(&frame, at.point);
        let normal = normalize(at.normal);
        let local_normal = to_local_dir(&m, normal);
        let project = |indices: &[u32]| [0, 1, 2].map(|k| {
            face_coordinates(&frame, apply(&m, mesh.positions[indices[k] as usize].map(f64::from)))
        });
        let face = if let Some(i)=named { i as u32 } else {mesh.indices.chunks_exact(3).zip(&mesh.face_of).filter_map(|(tri, &face)| {
            let info = &mesh.face_info[face as usize];
            if dot(info.normal?, local_normal) < 1. - 1e-7 || !contains(project(tri), point) { return None; }
            let distance = dot(sub(apply(&m, info.middle), at.point), normal).abs();
            Some((face, distance))
        }).min_by(|a, b| a.1.total_cmp(&b.1))?.0};
        let triangles: Vec<_> = mesh.indices.chunks_exact(3).zip(&mesh.face_of)
            .filter(|(_, &id)| id == face).map(|(tri, _)| project(tri)).collect();
        let centre = [0, 1].map(|k| {
            let values = triangles.iter().flatten().map(|p| p[k]);
            (values.clone().fold(f64::INFINITY, f64::min) + values.fold(f64::NEG_INFINITY, f64::max)) / 2.
        });
        // If editing the input moved its surface, write new picks onto today's supporting plane.
        let surface = apply(&m, mesh.face_info[face as usize].middle);
        let frame = SketchPlane { origin: add(frame.origin, scale(normal, dot(sub(surface, frame.origin), normal))), ..frame };
        Some(Self { frame, centre, triangles, named_grid: grid, entry })
    }

    pub(crate) fn coordinates(&self, at: FacePick) -> P2 {
        let at = self.entry.unwrap_or(at);
        let uv = face_coordinates(&self.frame, at.point);
        [uv[0] - self.centre[0], uv[1] - self.centre[1]]
    }

    pub(crate) fn place(&self, doc: &mut Document, id: ItemId, edit: Option<(usize, &str)>) -> String {
        let Some(solid_model::Kind::Hole { at, .. }) = doc.item(id).map(|i| &i.kind) else {
            return "Select a hole".into();
        };
        let (offset, message) = if let Some((axis, text)) = edit {
            let Some(value) = read_number(text) else { return format!("\"{text}\" is not a number") };
            let mut offset = self.coordinates(*at);
            offset[axis] = value;
            (offset, format!("{} {value} mm", ["X", "Y"][axis]))
        } else { ([0.; 2], "Hole centred on its face".into()) };
        let uv = [self.centre[0] + offset[0], self.centre[1] + offset[1]];
        if !self.triangles.iter().any(|&t| contains(t, uv)) {
            return "The hole centre must lie on its picked face".into();
        }
        let point = add(self.frame.origin, add(scale(self.frame.u, uv[0]), scale(self.frame.v, uv[1])));
        let mut names = doc.item(id).unwrap().pick_names.clone();
        let pick=FacePick {point,normal:cross(self.frame.u,self.frame.v)};
        doc.begin_group();
        doc.set_hole_pick(id,pick);
        if let Some(Some(name))=names.first_mut() {
            let offset = self.named_grid.map_or(offset, |(c,u,v)| {
                let d = sub(point,c); [dot(d,u), dot(d,v)]
            });
            name.set_offset(offset);
            doc.set_pick_names(id,names);
        }
        doc.end_group();
        message
    }
}

impl State {
    pub(crate) fn hole_face(&self, id: ItemId) -> Option<HoleFace> {
        let solid_model::Kind::Hole { at, source, .. } = self.doc.item(id)?.kind else { return None };
        let item = self.doc.item(source)?;
        HoleFace::from_input(self.hole_inputs.get(&source)?, placement_matrix(item.position, item.rotation), at, self.doc.item(id)?.pick_names.first().and_then(Option::as_ref))
    }
}
