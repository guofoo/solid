//! Translate content-dependent kernel origins while the graph for this recipe is alive.
use crate::{NodeTag, PickName, SurfaceName};
use makepad_csg_graph::{self as g, BrepEntity, Graph};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct Origins {
    pub current_item: Option<u64>,
    nodes: HashMap<usize, NodeTag>,
    pub combination_steps: Vec<g::NodeId>,
    pub holes: HashSet<u64>,
    pub recesses: HashMap<g::Key, crate::HoleShape>,
    rib_sides: HashMap<g::Key, std::sync::Arc<Vec<RibSide>>>,
    pub imported: HashSet<u64>,
    pub hole_row: Option<crate::BuiltHoleRow>,
    pub drafts: HashSet<u64>,
    pub lofts: HashSet<u64>,
    pub whole_profiles: HashSet<usize>,
    pub contours: HashMap<usize, usize>,
    owners: HashMap<g::Key, Option<NodeTag>>,
    pub tags: Vec<NodeTag>,
}

struct RibSide {
    sketch: Vec<usize>,
    supports: Vec<SurfaceName>,
}

impl Origins {
    pub fn claim(&mut self, graph: &Graph, first: usize, tag: &NodeTag) {
        self.tags.push(tag.clone());
        for i in first..graph.len() {
            if !self.nodes.contains_key(&i) {
                // The facade also names moved generator faces at their placement step.
                // Its alias belongs to the moved input, including when its geometry key
                // is shared with another document item in this combination.
                let mut tag = match &graph.nodes[i].op {
                    g::Op::Brep {
                        op: g::BrepOp::Place { .. } | g::BrepOp::Mirror { keep: false, .. },
                        inputs,
                    } => inputs
                        .first()
                        .and_then(|id| self.nodes.get(&(id.0 as usize)))
                        .unwrap_or(tag),
                    _ => tag,
                }
                .clone();
                if let Some(curves) = self.contours.get(&i).and_then(|&j| tag.loops.get(j)) {
                    tag.curves.clone_from(curves);
                }
                if self.whole_profiles.contains(&i) {
                    tag.curves = tag.loops.iter().flatten().cloned().collect();
                }
                let loop_index = self.contours.get(&i).copied()
                    .or_else(|| self.whole_profiles.contains(&i).then_some(0));
                if let Some(index) = loop_index {
                    tag.outline_ids = tag.outline_ids.get(index).copied().into_iter().collect();
                }
                self.nodes.insert(i, tag.clone());
                let owner = self
                    .owners
                    .entry(graph.nodes[i].key)
                    .or_insert_with(|| Some(tag.clone()));
                if owner
                    .as_ref()
                    .is_some_and(|old| old.item != tag.item || old.curves != tag.curves || old.outline_ids != tag.outline_ids)
                {
                    *owner = None;
                }
            }
        }
    }

    pub fn name_rib_sides(
        &mut self,
        graph: &Graph,
        first: usize,
        sides: Vec<crate::rib::RibSide>,
        faces: &[BrepEntity],
    ) {
        let stock = self.face_origins(faces);
        let sides: Vec<_> = sides
            .into_iter()
            .map(|side| {
                let mut supports: Vec<_> = side
                    .stock
                    .iter()
                    .filter_map(|id| stock.get(id))
                    .flatten()
                    .flat_map(|n| n.faces.iter().cloned())
                    .collect();
                supports.sort();
                supports.dedup();
                RibSide {
                    sketch: side.sketch,
                    supports,
                }
            })
            .collect();
        let sides = std::sync::Arc::new(sides);
        for node in &graph.nodes[first..] {
            self.rib_sides.insert(node.key, sides.clone());
        }
    }

    fn translate(
        &self,
        name: &g::edges::FaceName,
    ) -> Option<(SurfaceName, String, Option<String>)> {
        use g::edges::Role;
        let tag = self.owners.get(&name.origin)?.as_ref()?;
        let mut curve = None;
        let mut parents = Vec::new();
        let mut side = None;
        let imported_role;
        let role = match &name.role {
            Role::Side(i) if self.imported.contains(&tag.item) => {
                imported_role = format!("imported face {}", i + 1);
                &imported_role
            }
            role if self.lofts.contains(&tag.item) => {
                use g::edges::Face;
                let start = match role {
                    Role::Named(Face::Start | Face::Bottom) => true,
                    Role::Named(Face::End | Face::Top) => false,
                    _ => return None,
                };
                if let Some(&item) = if start { tag.loft_sections.first() } else { tag.loft_sections.last() } {
                    parents.push(SurfaceName { item, role: "section".into(), curve: None, parents: vec![] });
                    "section cap"
                } else if start { "start cap" } else { "end cap" }
            }
            Role::Named(g::edges::Face::Wall) if self.recesses.contains_key(&name.origin) => match self.recesses[&name.origin] {
                crate::HoleShape::Countersink { .. } => "countersink cone",
                _ => "counterbore wall",
            },
            Role::Named(g::edges::Face::Bottom) if self.recesses.contains_key(&name.origin) => "counterbore floor",
            Role::Named(g::edges::Face::Bottom) if self.holes.contains(&tag.item) => "floor",
            Role::Named(g::edges::Face::Wall) if self.drafts.contains(&tag.item) => {
                let [(id, label)] = tag.curves.as_slice() else {
                    return None;
                };
                curve = Some(*id);
                side = Some(label);
                "side"
            }
            Role::Named(face) => face.name(),
            Role::Side(_) if self.holes.contains(&tag.item) => "wall",
            Role::Side(i) if self.rib_sides.contains_key(&name.origin) => {
                let source = self.rib_sides.get(&name.origin)?.get(*i as usize)?;
                parents.clone_from(&source.supports);
                match source.sketch.as_slice() {
                    [] if parents.is_empty() => return None,
                    [] => "supported side",
                    [i] => {
                        let (id, label) = tag.curves.get(*i)?;
                        curve = Some(*id);
                        side = Some(label);
                        "side"
                    }
                    indices => {
                        for &i in indices {
                            parents.push(SurfaceName {
                                item: tag.item, role: "side".into(), curve: Some(tag.curves.get(i)?.0), parents: vec![],
                            });
                        }
                        "side"
                    }
                }
            }
            Role::Side(i) => {
                let (id, label) = tag.curves.get(*i as usize)?;
                curve = Some(*id);
                side = Some(label);
                "side"
            }
            Role::Inner(Some(f)) => {
                parents.push(self.translate(f)?.0);
                "inner face"
            }
            Role::Inner(None) => return None,
            Role::Blend(a, b) => {
                parents.extend([self.translate(a)?.0, self.translate(b)?.0]);
                "blend"
            }
            Role::Corner(faces) => {
                for f in faces {
                    parents.push(self.translate(f)?.0);
                }
                "corner"
            }
        };
        parents.sort();
        let mut words = format!("the {role} of {}", tag.label);
        if let Some(label) = side {
            words.push_str(&format!(" along {label}"));
        }
        let mut face = SurfaceName {
                item: tag.item,
                role: role.into(),
                curve,
                parents,
            };
        if let [id] = tag.outline_ids.as_slice() {
            if matches!(role, "top" | "bottom") { face.set_cap_outline(*id); }
        }
        Some((face, words, side.cloned()))
    }

    /// Keep all contributors to a merged face. Only an unambiguous face has a
    /// pick name of its own. At an edge, its other face can identify the contributor.
    pub fn face_origins(&self, entities: &[BrepEntity]) -> HashMap<u32, Vec<PickName>> {
        entities.iter().map(|f| {
            let mut names: Vec<_> = f.names.iter().filter_map(|n| self.translate(n))
                .map(|(face, words, curve)| {
                    let mut name = PickName::new(vec![face], words);
                    name.curve_labels.push(curve);
                    name
                }).collect();
            names.sort_by(|a, b| a.faces.cmp(&b.faces));
            names.dedup_by(|a, b| a.faces == b.faces);
            (f.id, names)
        }).collect()
    }

    pub fn adjacent_origins(ids: [u32; 2], origins: &HashMap<u32, Vec<PickName>>) -> Option<[&PickName; 2]> {
        let [a, b] = [origins.get(&ids[0])?, origins.get(&ids[1])?];
        let mut pairs = a.iter().flat_map(|p| b.iter()
            .filter(move |q| p.faces[0].item == q.faces[0].item).map(move |q| [p,q]));
        match (pairs.next(), pairs.next()) {
            (Some(pair), None) => Some(pair),
            _ => None,
        }
    }

    pub fn edge(incident: &[[u32;2]], faces: &HashMap<u32, PickName>) -> Option<PickName> {
        let mut pair = None;
        for ids in incident {
            let mut incident = [faces.get(&ids[0])?, faces.get(&ids[1])?];
            incident.sort_by(|a, b| a.faces.cmp(&b.faces));
            if pair.is_some_and(|p| p != incident) {
                return None;
            }
            pair = Some(incident);
        }
        Some(Self::edge_between(pair?))
    }

    pub fn edge_between(mut pair: [&PickName; 2]) -> PickName {
        pair.sort_by(|a, b| a.faces.cmp(&b.faces));
        let [a,b] = pair;
        let mut name = PickName::new(
            vec![a.faces[0].clone(), b.faces[0].clone()],
            format!("the edge between {} and {}", a.description, b.description),
        );
        name.curve_labels
            .extend(a.curve_labels.iter().chain(&b.curve_labels).cloned());
        name
    }
}

/// Match sampled endpoints only within this build. The persisted discriminator contains the
/// other faces at the two ends; neither their coordinates nor their enumeration order escape.
pub(super) struct EndFaces(HashMap<[i64; 3], Vec<SurfaceName>>);

impl EndFaces {
    fn vertex(p: crate::P3) -> [i64; 3] {
        p.map(|x| (x * 1e7).round() as i64)
    }
    pub fn new(edges: &[BrepEntity], names: &HashMap<u32, PickName>) -> Self {
        let mut vertices = HashMap::<_, Vec<_>>::new();
        if !names.is_empty() {
            for edge in edges {
                if let (Some(a), Some(b)) = (edge.points.first(), edge.points.last()) {
                    for &p in [a, b] {
                        let faces = vertices.entry(Self::vertex(p)).or_default();
                        for id in &edge.faces {
                            if let Some(face) = names.get(id) {
                                faces.extend_from_slice(&face.faces);
                            }
                        }
                    }
                }
            }
        }
        for v in vertices.values_mut() {
            v.sort();
            v.dedup();
        }
        Self(vertices)
    }

    pub fn other_surfaces(&self, point: crate::P3, edge: &PickName) -> Vec<SurfaceName> {
        self.0.get(&Self::vertex(point)).into_iter().flatten()
            .filter(|f| !edge.faces.contains(f)).cloned().collect()
    }

    pub fn reverse_endpoints(&self, points: &[crate::P3]) -> bool {
        self.0.get(&Self::vertex(points[0])) > self.0.get(&Self::vertex(points[points.len()-1]))
    }

    pub fn name(&self, incident: &[[u32;2]], points: &[crate::P3], closed: bool, faces: &HashMap<u32, PickName>) -> Option<PickName> {
        let mut name = Origins::edge(incident, faces)?;
        if !closed {
            for p in [points.first()?, points.last()?] {
                name.ends.push(self.other_surfaces(*p, &name));
            }
            name.ends.sort();
        }
        Some(name)
    }
}
