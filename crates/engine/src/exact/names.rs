//! Translate content-dependent kernel origins while the graph for this recipe is alive.
use super::chains::Chain;
use crate::{BuildError, NodeTag, PickName, SurfaceName};
use makepad_csg_graph::{self as g, BrepEntity, Graph};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct Origins {
    claimed: HashSet<usize>,
    owners: HashMap<g::Key, Option<NodeTag>>,
    pub tags: Vec<NodeTag>,
    pub captured: Vec<Option<PickName>>,
}

impl Origins {
    pub fn claim(&mut self, graph: &Graph, first: usize, tag: &NodeTag) {
        self.tags.push(tag.clone());
        for i in first..graph.len() {
            if self.claimed.insert(i) {
                let owner = self.owners.entry(graph.nodes[i].key).or_insert_with(|| Some(tag.clone()));
                if owner.as_ref().is_some_and(|old| old.item != tag.item) { *owner = None; }
            }
        }
    }

    fn translate(&self, name: &g::edges::FaceName) -> Option<(SurfaceName, String)> {
        use g::edges::Role;
        let tag = self.owners.get(&name.origin)?.as_ref()?;
        let mut curve = None;
        let mut parents = Vec::new();
        let mut side = None;
        let role = match &name.role {
            Role::Named(face) => face.name(),
            Role::Side(i) => {
                let (id, label) = tag.curves.get(*i as usize)?;
                curve = Some(*id);
                side = Some(label);
                "side"
            }
            Role::Inner(Some(f)) => { parents.push(self.translate(f)?.0); "inner face" }
            Role::Inner(None) => return None,
            Role::Blend(a,b) => {
                parents.extend([self.translate(a)?.0,self.translate(b)?.0]); "blend"
            }
            Role::Corner(faces) => {
                for f in faces { parents.push(self.translate(f)?.0); }
                "corner"
            }
        };
        parents.sort();
        let mut words = format!("the {role} of {}", tag.label);
        if let Some(label) = side { words.push_str(&format!(" along {label}")); }
        Some((SurfaceName { item: tag.item, role: role.into(), curve, parents }, words))
    }

    pub fn faces(&self, entities: &[BrepEntity]) -> HashMap<u32, PickName> {
        entities.iter().filter_map(|f| {
            // A merged face can carry several origins. Only an unambiguous lineage is offered.
            let mut candidates: Vec<_> = f.names.iter().filter_map(|n| self.translate(n)).collect();
            candidates.sort_by(|a,b| a.0.cmp(&b.0));
            candidates.dedup_by(|a,b| a.0 == b.0);
            let [(face, words)] = candidates.as_slice() else { return None };
            Some((f.id, PickName { faces: vec![face.clone()], description: words.clone() }))
        }).collect()
    }

    pub fn edge(chain: &Chain, faces: &HashMap<u32, PickName>) -> Option<PickName> {
        let mut pair = None;
        for ids in &chain.incident {
            let mut incident = [faces.get(&ids[0])?, faces.get(&ids[1])?];
            incident.sort_by(|a, b| a.faces.cmp(&b.faces));
            if pair.is_some_and(|p| p != incident) { return None; }
            pair = Some(incident);
        }
        let [a,b] = pair?;
        Some(PickName {
            faces: vec![a.faces[0].clone(), b.faces[0].clone()],
            description: format!("the edge between {} and {}", a.description, b.description),
        })
    }
}

pub(super) fn unique<'a, T: 'a>(name: &PickName, tag: &NodeTag,
    targets: impl Iterator<Item = (&'a T, Option<&'a PickName>)>) -> Result<&'a T, BuildError> {
    let mut matches = targets.filter(|(_, n)| n.is_some_and(|n| n.faces == name.faces));
    match (matches.next(), matches.next()) {
        (Some((target, _)), None) => Ok(target),
        (None, _) => Err(BuildError::new(format!("{}: {} is gone.", tag.label, name.description))),
        _ => Err(BuildError::new(format!("{}: {} has split. Pick the piece you want.", tag.label, name.description))),
    }
}

/// Use the supporting plane of the named face, and verify that the entry still lies inside
/// its trimmed boundary. In particular a parallel ledge must never receive this hole.
pub(super) fn supporting_face(
    origins: &mut Origins, faces: &[BrepEntity], mesh: &makepad_csg_mesh::TriMesh,
    pick: crate::FacePick, tag: &NodeTag, whole_face: bool,
) -> Result<crate::FacePick, BuildError> {
    use crate::display::{dot, sub};
    let names = origins.faces(faces);
    let saved = tag.picks.first().and_then(Option::as_ref);
    let target = saved.map(|name| unique(name, tag, faces.iter().map(|f| (f, names.get(&f.id))))).transpose()?;
    if whole_face {
        if let Some(face) = target {
            let n = face.normal.ok_or_else(|| BuildError::new("The named opening is no longer flat."))?;
            // The area centre can be outside a face. Use an interior point from its tessellation.
            if let Some((_, tri)) = mesh.triangles.iter().enumerate().find(|(i,_)| mesh.tag(*i)==face.id) {
                let p = tri.map(|i| mesh.vertices[i as usize]);
                return Ok(crate::FacePick {point: [0,1,2].map(|k| p.iter().map(|v| [v.x,v.y,v.z][k]).sum::<f64>() / 3.), normal:n});
            }
        }
    }
    let mut best = None;
    for (i, tri) in mesh.triangles.iter().enumerate() {
        let id = mesh.tag(i);
        if target.is_some_and(|f| f.id != id) { continue }
        let Some(face) = faces.iter().find(|f| f.id == id) else { continue };
        let Some(n) = face.normal else { continue };
        if target.is_none() && dot(n, pick.normal) < 0.99999 { continue }
        let h = dot(sub(face.at, pick.point), n);
        let p = std::array::from_fn(|i| pick.point[i]+n[i]*h);
        let [a,b,c] = tri.map(|i| {let v=mesh.vertices[i as usize]; [v.x,v.y,v.z]});
        let dist = sub(makepad_csg_brep_model::query::on_triangle(p,a,b,c),p);
        if dot(dist,dist) <= 1e-12 && best.as_ref().is_none_or(|(d,_,_)| h.abs() < *d) {
            best = Some((h.abs(),id,crate::FacePick {point:p, normal:n}));
        }
    }
    if tag.capture { origins.captured.push(best.as_ref().and_then(|(_,id,_)| names.get(id).cloned())); }
    if saved.is_none() { return Ok(pick); }
    best.map(|(_,_,p)|p).ok_or_else(|| BuildError::new(format!("{}: the hole entry is outside its named face.",tag.label)))
}
