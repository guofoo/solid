//! Observe old point picks on their original exact input. These observations never
//! change the operation being evaluated; the document may adopt them on an edit.
use crate::{FacePick, Mesh, PickName, Solid};
use crate::display::{dot, sub};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Default, Debug)]
pub struct LegacyPicks(Arc<OnceLock<Vec<Option<PickName>>>>);

// Worker recipes identify an observation by its file snapshot, independent of
// whether the worker has answered yet.
impl PartialEq for LegacyPicks {
    fn eq(&self, other: &Self) -> bool { Arc::ptr_eq(&self.0, &other.0) }
}
impl Eq for LegacyPicks {}
impl Hash for LegacyPicks {
    fn hash<H: Hasher>(&self, h: &mut H) { Arc::as_ptr(&self.0).hash(h); }
}

impl LegacyPicks {
    pub fn names(&self) -> Option<&[Option<PickName>]> { self.0.get().map(Vec::as_slice) }

    pub(crate) fn observe(&self, feature: &Solid, saved: &[Option<PickName>], mut exact: impl FnMut(&Solid) -> Option<Arc<Mesh>>) {
        if self.names().is_some() { return; }
        let names = match feature {
            Solid::Fillet { solid, edges, .. } | Solid::Chamfer { solid, edges, .. } => {
                let Some(mesh) = exact(solid).filter(|m| m.exact) else { return };
                edges.iter().enumerate().map(|(slot, &p)| {
                    match saved.get(slot).and_then(Option::as_ref) {
                        None => mesh.unique_legacy_edge(p),
                        Some(name) if name.may_need_split_marker() => {
                            let resolved = mesh.resolve_saved_pick(name);
                            let edge = mesh.named_edge_index(&resolved).ok()?;
                            mesh.edge_name(edge).filter(|n| n.split_junction && n.ends == resolved.ends && n.faces == resolved.faces)
                        }
                        Some(_) => None,
                    }
                }).collect()
            }
            Solid::Shell { solid, open, .. } => {
                let Some(mesh) = exact(solid).filter(|m| m.exact) else { return };
                open.iter().map(|&p| mesh.unique_legacy_face(p, false)).collect()
            }
            Solid::Hole { solid, at, .. } | Solid::Holes { solid, seed:Some(at), .. } => {
                let Some(mesh) = exact(solid).filter(|m| m.exact) else { return };
                vec![mesh.unique_legacy_face(*at, true)]
            }
            _ => return,
        };
        let _ = self.0.set(names);
    }
}

impl Mesh {
    fn unique_legacy_edge(&self, point: crate::P3) -> Option<PickName> {
        let mut found = None;
        for (segment, &edge) in self.edges.iter().zip(&self.edge_of) {
            let [a,b] = segment.map(|p| p.map(f64::from));
            let d = sub(makepad_csg_brep_model::query::on_segment(point,a,b),point);
            if self.within_rebind_tolerance(dot(d,d)) {
                if found.is_some_and(|other| other != edge) { return None; }
                found = Some(edge);
            }
        }
        self.edge_name(found? as usize)
    }

    fn unique_legacy_face(&self, at: FacePick, anchor: bool) -> Option<PickName> {
        let mut found = None;
        for (face, [a,b,c]) in self.face_triangles() {
            let normal = self.face_info[face as usize].normal;
            if !normal.is_some_and(|n| dot(n,at.normal)>1.-1e-7) { continue; }
            let d = sub(makepad_csg_brep_model::query::on_triangle(at.point,a,b,c), at.point);
            if self.within_rebind_tolerance(dot(d,d)) {
                if found.is_some_and(|other| other != face) { return None; }
                found = Some(face);
            }
        }
        let face = found? as usize;
        let name = self.face_name(face)?;
        if anchor { self.name_at_entry(face,name,at.point) } else { Some(name.clone()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, MeshEngine, NodeTag};

    #[test]
    fn an_old_point_in_an_edge_interior_can_gain_a_name_but_a_shared_vertex_cannot() {
        let solid = Solid::Box { size:[20.,10.,30.] }.tagged(NodeTag::new(7,"Stock"));
        let mesh = MeshEngine::new().build(&solid).unwrap();
        assert!(mesh.unique_legacy_edge([10.,5.,0.]).is_some());
        assert!(mesh.unique_legacy_edge([10.,5.,15.]).is_none());
        assert!(mesh.unique_legacy_edge([40.,5.,0.]).is_none());
        let top = FacePick {point:[3.,5.,4.], normal:[0.,1.,0.]};
        assert!(mesh.unique_legacy_face(top,true).unwrap().anchor().is_some());
        assert!(mesh.unique_legacy_face(FacePick {normal:[0.,-1.,0.],..top}, false).is_none());
    }
}
