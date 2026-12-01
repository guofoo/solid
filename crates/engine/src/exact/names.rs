//! Translate content-dependent kernel origins while the graph for this recipe is alive.
use super::chains::Chain;
use crate::{NodeTag, PickName, SurfaceName};
use makepad_csg_graph::{self as g, BrepEntity, Graph};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct Origins {
    claimed: HashSet<usize>,
    pub contours: HashMap<usize,usize>,
    owners: HashMap<g::Key, Option<NodeTag>>,
    pub tags: Vec<NodeTag>,
}

impl Origins {
    pub fn claim(&mut self, graph: &Graph, first: usize, tag: &NodeTag) {
        self.tags.push(tag.clone());
        for i in first..graph.len() {
            if self.claimed.insert(i) {
                let mut tag = tag.clone();
                if let Some(curves) = self.contours.get(&i).and_then(|&j| tag.loops.get(j)) {
                    tag.curves.clone_from(curves);
                }
                let owner = self.owners.entry(graph.nodes[i].key).or_insert_with(|| Some(tag.clone()));
                if owner.as_ref().is_some_and(|old| old.item != tag.item || old.curves != tag.curves) { *owner = None; }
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
            Some((f.id, PickName::new(vec![face.clone()], words.clone())))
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
        Some(PickName::new(vec![a.faces[0].clone(), b.faces[0].clone()],
            format!("the edge between {} and {}", a.description, b.description)))
    }
}
