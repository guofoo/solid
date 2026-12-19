//! Translate content-dependent kernel origins while the graph for this recipe is alive.
use crate::{NodeTag, PickName, SurfaceName};
use makepad_csg_graph::{self as g, BrepEntity, Graph};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct Origins {
    pub(super) drill_stock_query: bool,
    pub current_item: Option<u64>,
    /// The Fillets and Chamfers lowered, with the edges each finishes (`Mesh::finish_runs`).
    pub finish_runs: Vec<crate::FinishRun>,
    /// Combine each copy of a feature repeat with the part on its own (see `recipe::feature_copies`).
    pub separate_copies: bool,
    nodes: HashMap<usize, NodeTag>,
    pub combination_steps: Vec<g::NodeId>,
    pub holes: HashSet<u64>,
    pub recesses: HashMap<g::Key, crate::HoleShape>,
    pub copy_counts: HashMap<u64,(u32, Option<crate::PatternStep>)>,
    rib_sides: HashMap<g::Key, std::sync::Arc<Vec<RibSide>>>,
    pub imported: HashSet<u64>,
    pub hole_instances: HashMap<u64, Vec<Vec<(u64,u32)>>>,
    pub hole_row: Option<crate::BuiltHoleRow>,
    /// The entry of the first circle of a later group of drills cut in one extrusion.
    pub drill_offsets: HashMap<g::Key, usize>,
    pub drill_walls: HashMap<g::Key, Vec<usize>>,
    /// Face order of an isolated numerical copy, with its original generator names.
    pub source_names: HashMap<g::Key, Vec<Vec<g::edges::FaceName>>>,
    pub drafts: HashSet<u64>,
    pub lofts: HashSet<u64>,
    /// For a Loft whose sections the recipe rebuilt as rectangles, which curve of its first
    /// section's own outline each curve handed to the facade stands for (`recipe::loft_rectangle`,
    /// N-334). A Loft not here was handed its first section's own outline.
    pub loft_sides: HashMap<u64, Vec<Option<usize>>>,
    pub whole_profiles: HashSet<usize>,
    pub contours: HashMap<usize, usize>,
    owners: HashMap<g::Key, Option<NodeTag>>,
    pub tags: Vec<NodeTag>,
    instances: HashMap<g::Key,(u64,u32)>,
    /// `(base_surface, repeat_id)` pairs where every instance of `repeat_id` merged into
    /// `base_surface` and lost its `instance` mark (`common_surface` or single-loop `parallel::cut`, N-472 R(b)).
    pub merged_originals: HashSet<(SurfaceName, u64)>,
}

struct RibSide {
    sketch: Vec<usize>,
    supports: Vec<SurfaceName>,
}

impl Origins {
    pub fn instance(&mut self, graph: &mut Graph, id: g::NodeId, item: u64, slot: u32,
        worker: &makepad_csg_brep_model::engine::Engine) {
        let key = &mut graph.nodes[id.0 as usize].key;
        let mut hash = makepad_core_util::sha256::Sha256::new();
        hash.update(b"Solid/instance/1");
        hash.update(key);
        hash.update(&item.to_le_bytes());
        hash.update(&slot.to_le_bytes());
        *key = hash.finish();
        self.instances.insert(*key,(item,slot));
        worker.register_instance(*key);
    }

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
    ) -> Option<(SurfaceName, Option<String>)> {
        use g::edges::Role;
        if let Some(&(item,slot)) = self.instances.get(&name.origin) {
            let (parent,slot) = match &name.role {
                Role::Inner(Some(parent)) => (&**parent, slot),
                Role::Corner(seed) if seed.len() == 1 => (&seed[0], 0),
                _ => return None,
            };
            let (mut face,label) = self.translate(parent)?;
            face.add_instance(item,slot);
            return Some((face,label));
        }
        if let Some(previous) = self.source_face(name) {
            let mut names = previous.iter().filter_map(|old| self.translate(old));
            let first = names.next()?;
            return names.all(|n| n == first).then_some(first);
        }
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
            // A Loft's side, which the facade gives a curve of the first section only where an
            // edge of the side lies on it (loftnames1, N-315): "side" along that curve, as an
            // Extrude's. The facade's index is into the curves the recipe handed it, translated
            // into the first section's own outline by the recipe's own answer (N-334); the
            // Loft's tag holds that outline's curves, and the side names its section.
            Role::Side(i) if self.lofts.contains(&tag.item) => {
                let k = match self.loft_sides.get(&tag.item) {
                    Some(sides) => (*sides.get(*i as usize)?)?,
                    None => *i as usize,
                };
                let (id, label) = tag.curves.get(k)?;
                curve = Some(*id);
                side = Some(label);
                parents.push(SurfaceName { item: *tag.loft_sections.first()?, role: "section".into(), curve: None, parents: vec![] });
                "side"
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
            Role::Named(g::edges::Face::Wall) | Role::Side(_) if self.recesses.contains_key(&name.origin) => match self.recesses[&name.origin] {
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
            // The platform's tag of a boolean's operand (2026-12-10): the facade makes none,
            // so a face that carries one has no name here.
            Role::Operand(_) => return None,
        };
        parents.sort();
        let mut face = SurfaceName {
                item: tag.item,
                role: role.into(),
                curve,
                parents,
            };
        if let [id] = tag.outline_ids.as_slice() {
            if matches!(role, "top" | "bottom") { face.set_cap_outline(*id); }
        }
        if let Role::Side(i) = name.role {
            let i = i as usize;
            let i = match self.drill_walls.get(&name.origin) {
                Some(sides) => *sides.get(i)?,
                None => i + self.drill_offsets.get(&name.origin).copied().unwrap_or(0),
            };
            if let Some(path) = tag.hole_instances.get(i) {
                for &(item,slot) in path { face.add_instance(item,slot); }
            }
        }
        Some((face, side.cloned()))
    }

    // Where *every* instance contributes the same source surface to a single
    // physical face, that face still carries its original reference. A cut
    // leaving one survivor, or only a subset, cannot take this path.
    fn common_surface(&self, names: &mut Vec<PickName>, mut merged: Option<&mut HashSet<(SurfaceName, u64)>>) {
        while let Some(first) = names.first().filter(|_| names.len() > 1) {
            let common = first.faces[0].parents.iter().find_map(|marker| {
                let (count, step) = *self.copy_counts.get(&marker.item)?;
                marker.role.strip_prefix("instance ")?;
                let source = |face: &SurfaceName| {
                    let mut source = face.clone();
                    let at = source.parents.iter().position(|p| p.item == marker.item && p.role.starts_with("instance "))?;
                    let slot = source.parents.remove(at).role.strip_prefix("instance ")?.parse::<u32>().ok()?;
                    Some((source,slot))
                };
                let (base,_) = source(&first.faces[0])?;
                let slots: HashSet<_> = names.iter().filter_map(|n| source(&n.faces[0]))
                    .filter(|(s,_)| s == &base).map(|(_,slot)| slot).collect();
                (slots.len() == count as usize && (0..count).all(|i| slots.contains(&step.map_or(i, |step| step.slot(i)))))
                    .then_some((base,marker.item))
            });
            let Some((base,owner)) = common else { break };
            if let Some(record) = merged.as_deref_mut() {
                record.insert((base.clone(), owner));
            }
            for name in names.iter_mut() {
                let f = &mut name.faces[0];
                if f.parents.iter().any(|p| p.item == owner && p.role.starts_with("instance ")) {
                    let mut unmarked = f.clone();
                    unmarked.parents.retain(|p| p.item != owner || !p.role.starts_with("instance "));
                    if unmarked == base { *f = unmarked; }
                }
            }
            names.sort_by(|a,b| a.faces.cmp(&b.faces));
            names.dedup_by(|a,b| a.faces == b.faces);
        }
    }

    fn source_face(&self, name: &g::edges::FaceName) -> Option<&[g::edges::FaceName]> {
        let g::edges::Role::Side(i) = name.role else { return None };
        self.source_names.get(&name.origin)?.get(i as usize).map(Vec::as_slice)
    }

    /// Keep all contributors to a merged face. Only an unambiguous face has a
    /// pick name of its own. At an edge, its other face can identify the contributor.
    pub fn face_origins(&self, entities: &[BrepEntity]) -> HashMap<u32, Vec<PickName>> {
        self.collect_face_origins(entities, None)
    }

    /// Like [`Self::face_origins`], also recording every `(base, repeat)` merged by
    /// `common_surface` for N-472 R(b).
    pub fn record_face_origins(&mut self, entities: &[BrepEntity]) -> HashMap<u32, Vec<PickName>> {
        let mut merged = std::mem::take(&mut self.merged_originals);
        let out = self.collect_face_origins(entities, Some(&mut merged));
        self.merged_originals = merged;
        out
    }

    fn collect_face_origins(
        &self,
        entities: &[BrepEntity],
        mut merged: Option<&mut HashSet<(SurfaceName, u64)>>,
    ) -> HashMap<u32, Vec<PickName>> {
        entities.iter().map(|f| {
            let mut names: Vec<_> = f.names.iter().flat_map(|n| self.source_face(n).unwrap_or(std::slice::from_ref(n))).filter_map(|n| self.translate(n))
                .map(|(face, curve)| {
                    let mut name = PickName::new(vec![face], String::new());
                    name.curve_labels.push(curve);
                    name
                }).collect();
            names.sort_by(|a, b| a.faces.cmp(&b.faces));
            names.dedup_by(|a, b| a.faces == b.faces);
            self.common_surface(&mut names, merged.as_deref_mut());
            (f.id, names)
        }).collect()
    }

    /// Boolean lowering visits the stock before the tools, and a feature's input before
    /// the feature. An absorbed coplanar tool changes the boundary of the stock face.
    /// Never choose between two different faces (including copies) of that same stock.
    pub fn lasting_faces(&self, faces: &[BrepEntity], origins: &HashMap<u32, Vec<PickName>>) -> HashMap<u32, PickName> {
        let mut order = HashMap::new();
        for (i, tag) in self.tags.iter().enumerate() {
            order.entry(tag.item).or_insert(i);
        }
        faces.iter().filter_map(|f| {
            let candidates = origins.get(&f.id)?;
            let name = match candidates.as_slice() {
                [name] => name,
                _ if f.normal.is_some() => {
                    let oldest = candidates.iter().map(|n| order[&n.faces[0].item]).min()?;
                    let mut stock = candidates.iter().filter(|n| order[&n.faces[0].item] == oldest);
                    let name = stock.next()?;
                    if stock.next().is_some() { return None; }
                    name
                }
                _ => return None,
            };
            Some((f.id, name.clone()))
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
            String::new(),
        );
        name.curve_labels
            .extend(a.curve_labels.iter().chain(&b.curve_labels).cloned());
        name
    }
}

/// The old edge rule could identify a trim where the adjacent merged plane itself
/// had no single name. Prefer that existing identity (including its end orientation)
/// and use the inherited plane for edges that previously had no identity.
pub(super) struct EdgeOrigins<'a> {
    faces: &'a HashMap<u32, PickName>,
    ends: EndFaces,
    contributors: &'a HashMap<u32, Vec<PickName>>,
    unmerged: Option<(HashMap<u32, PickName>, EndFaces)>,
}

impl<'a> EdgeOrigins<'a> {
    pub fn new(edges: &[BrepEntity], faces: &'a HashMap<u32, PickName>, contributors: &'a HashMap<u32, Vec<PickName>>) -> Self {
        let merged = |id: &u32| contributors.get(id).is_some_and(|n| n.len() > 1);
        let unmerged = faces.keys().any(merged).then(|| {
            let single = faces.iter().filter(|(id, _)| !merged(id)).map(|(&id, n)| (id, n.clone())).collect();
            let ends = EndFaces::new(edges, &single);
            (single, ends)
        });
        Self { faces, ends: EndFaces::new(edges, faces), contributors, unmerged }
    }

    pub fn edge(&self, sides: [u32; 2], points: &[crate::P3], closed: bool) -> Option<(PickName, &EndFaces, bool)> {
        let shared = Origins::adjacent_origins(sides, self.contributors);
        let identify = |faces: &HashMap<u32, PickName>, ends: &EndFaces| {
            let name = ends.name(&[sides], points, closed, faces)
                .or_else(|| shared.map(Origins::edge_between))?;
            let first = faces.get(&sides[0]).or_else(|| shared.map(|p| p[0]))?;
            let forward = first.faces.first() == name.faces.first();
            Some((name, forward))
        };
        if let Some((faces, ends)) = &self.unmerged {
            if let Some((name, forward)) = identify(faces, ends) {
                return Some((name, ends, forward));
            }
        }
        let (name, forward) = identify(self.faces, &self.ends)?;
        Some((name, &self.ends, forward))
    }
}

/// A split face is identified by the generating surfaces along its border. Earlier
/// files saw only the borders that already had names. Keep such a border when it
/// still distinguishes exactly one piece, including among newly identifiable pieces.
pub(super) fn piece_borders(
    edges: &[BrepEntity],
    faces: &HashMap<u32, PickName>,
    contributors: &HashMap<u32, Vec<PickName>>,
) -> HashMap<u32, Vec<SurfaceName>> {
    use std::collections::BTreeSet;
    let mut counts = HashMap::new();
    for face in faces.values() {
        *counts.entry(&face.faces).or_insert(0) += 1;
    }
    if counts.values().all(|n| *n == 1) { return HashMap::new(); }

    let was_named = |id: &u32| !contributors.get(id).is_some_and(|n| n.len() > 1);
    let mut borders = HashMap::<u32, (BTreeSet<SurfaceName>, BTreeSet<SurfaceName>)>::new();
    for edge in edges {
        let [a, b] = edge.faces.as_slice() else { continue };
        for (id, other) in [(a, b), (b, a)] {
            let (Some(face), Some(adjacent)) = (faces.get(id), faces.get(other)) else { continue };
            if counts[&face.faces] < 2 { continue; }
            let (all, old) = borders.entry(*id).or_default();
            all.extend(adjacent.faces.iter().cloned());
            if was_named(other) { old.extend(adjacent.faces.iter().cloned()); }
        }
    }
    let mut former_counts = HashMap::new();
    for (id, (_, old)) in &borders {
        *former_counts.entry((&faces[id].faces, old)).or_insert(0) += 1;
    }
    borders.iter().map(|(id, (all, old))| {
        let preserve = was_named(id) && !old.is_empty() && former_counts[&(&faces[id].faces, old)] == 1;
        (*id, if preserve { old } else { all }.iter().cloned().collect())
    }).collect()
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

    /// The faces met at `point`. Two ends of one vertex can differ in the last bits and fall
    /// on either side of a cell's border (an exact sketch puts a corner at a round number such
    /// as 1.49651125, half a cell): within 1e-11 mm of a border, both cells are read.
    fn faces_at(&self, point: crate::P3) -> Option<Vec<SurfaceName>> {
        let cells = point.map(|x| {
            let v = x * 1e7;
            let near = v.round();
            let other = if (v - v.floor() - 0.5).abs() < 1e-4 { if near > v { v.floor() } else { v.ceil() } } else { near };
            [near as i64, other as i64]
        });
        let mut faces: Option<Vec<SurfaceName>> = None;
        for x in cells[0].iter().collect::<HashSet<_>>() {
            for y in cells[1].iter().collect::<HashSet<_>>() {
                for z in cells[2].iter().collect::<HashSet<_>>() {
                    if let Some(found) = self.0.get(&[*x, *y, *z]) {
                        faces.get_or_insert_with(Vec::new).extend_from_slice(found);
                    }
                }
            }
        }
        if let Some(f) = &mut faces {
            f.sort();
            f.dedup();
        }
        faces
    }

    pub fn other_surfaces(&self, point: crate::P3, edge: &PickName) -> Vec<SurfaceName> {
        self.faces_at(point).into_iter().flatten()
            .filter(|f| !edge.faces.contains(f)).collect()
    }

    pub fn reverse_endpoints(&self, points: &[crate::P3]) -> bool {
        self.faces_at(points[0]) > self.faces_at(points[points.len()-1])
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

/// The two faces of a flush wall can share a generator. That identifies the
/// junction, but a seam may divide it into members. The extra face at each end
/// distinguishes them. Use vertex incidence: the evaluated endpoints of a
/// trimmed curve and its tangent neighbour can round to different coordinates.
pub(super) fn qualify_shared_edges(
    worker: &makepad_csg_brep_model::engine::Engine,
    steps: &[g::BrepStep], stop: &dyn Fn() -> bool,
    mesh: &mut crate::Mesh, members: &HashMap<usize, usize>,
    edges: &[BrepEntity], multiplicity: &HashMap<Vec<SurfaceName>, usize>,
) -> Result<(), crate::BuildError> {
    let pending: Vec<_> = members.iter().filter_map(|(&member, &index)| {
        let part = &mesh.part_edges[index];
        let e = &edges[member];
        (multiplicity[&part.name.faces] > 1 && part.name.ends.is_empty() && e.points.first() != e.points.last())
            .then_some((member, index, e.at))
    }).collect();
    if pending.is_empty() { return Ok(()); }

    // query::edges lists the copy in the same order as display_properties. The
    // indices only join these two reads of this one body. Persist only face names.
    let qualified = worker.read_body_cancellable(steps.to_vec(), Some(stop), move |k, b| {
        use makepad_csg_brep::topology::{brep, vertex};
        let face_indices: HashMap<_, _> = brep::p1::faces(b, None)?.into_iter().zip(0..).collect();
        let listed = makepad_csg_brep_model::query::edges(k, b)?;
        let mut result = Vec::new();
        for &(member, index, at) in &pending {
            let Some(edge) = listed.get(member).filter(|e| e.mid == at) else { continue };
            let [a, z] = b.edge(edge.id)?.vertices;
            if a == z { continue; }
            let faces = |v| -> Result<Vec<usize>, makepad_csg_brep_model::BrepError> {
                Ok(vertex::faces(b, v)?.iter().map(|f| face_indices[f]).collect())
            };
            result.push((index, [faces(a)?, faces(z)?]));
        }
        Ok(result)
    })?;
    for (index, corners) in qualified {
        let name = &mut mesh.part_edges[index].name;
        for faces in corners {
            let mut other: Vec<_> = faces.iter().filter_map(|&i| mesh.face_names[i].as_ref())
                .flat_map(|n| &n.faces).filter(|f| !name.faces.contains(f)).cloned().collect();
            other.sort();
            other.dedup();
            name.ends.push(other);
        }
        name.ends.sort();
        name.split_junction = name.ends.iter().any(|end| !end.is_empty());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review BE's second read (`none.rs`, N-341 4): a side the recipe could not put on one line
    /// of the first section has no name; it is never given a guessed one.
    #[test]
    fn be_unknown_side_is_never_guessed() {
        let mut origins = Origins::default();
        let mut tag = NodeTag::new(3, "Loft 1");
        tag.loft_sections = vec![1, 2];
        tag.curves = vec![(7, "Line 7".into()), (8, "Line 8".into())];
        origins.lofts.insert(3);
        origins.loft_sides.insert(3, vec![None, Some(0)]);
        origins.owners.insert([1; 32], Some(tag));
        let side = |i| origins.translate(&g::edges::FaceName { origin: [1; 32], role: g::edges::Role::Side(i) });
        assert_eq!(side(1).unwrap().0.curve, Some(7));
        assert_eq!(side(0), None, "unproved side guessed");
    }
}
