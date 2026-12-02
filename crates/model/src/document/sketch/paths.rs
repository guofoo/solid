use super::*;
use solid_engine::{arc_center, Segment, SweepPath};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Chain {
    pub(super) edges: Vec<(CurveId, bool)>, // true when traversed in the stored direction
    pub(super) closed: bool,
}

impl Sketch {
    pub(super) fn chains_where(&self, include: impl Fn(CurveId) -> bool) -> (Vec<Chain>, bool) {
        let edges: BTreeMap<_, _> = self.curves.iter()
            .filter(|(id, _)| include(*id))
            .filter_map(|(id, c)| Some((*id, c.ends()?)))
            .collect();
        let mut incident: BTreeMap<PointId, Vec<CurveId>> = BTreeMap::new();
        for (&id, &(a, b)) in &edges {
            incident.entry(a).or_default().push(id);
            incident.entry(b).or_default().push(id);
        }
        let mut remaining: BTreeSet<_> = edges.keys().copied().collect();
        let mut paths = Vec::new();
        let mut branched = false;
        while let Some(&seed) = remaining.first() {
            let mut stack = vec![edges[&seed].0];
            let mut vertices = BTreeSet::new();
            while let Some(p) = stack.pop() {
                if !vertices.insert(p) {
                    continue;
                }
                for id in &incident[&p] {
                    if remaining.remove(id) {
                        let (a, b) = edges[id];
                        stack.push(if a == p { b } else { a });
                    }
                }
            }
            if vertices.iter().any(|p| incident[p].len() > 2) {
                branched = true;
                continue;
            }
            let free = vertices.iter().copied().find(|p| incident[p].len() == 1);
            let start = free.unwrap_or(edges[&seed].0);
            let mut at = start;
            let mut previous = None;
            let mut chain = Vec::new();
            while let Some(&edge) = incident[&at].iter().find(|&&id| Some(id) != previous) {
                let (a, b) = edges[&edge];
                chain.push((edge, a == at));
                at = if a == at { b } else { a };
                previous = Some(edge);
                if at == start {
                    break;
                }
            }
            paths.push(Chain {
                edges: chain,
                closed: free.is_none(),
            });
        }
        (paths, branched)
    }
    /// The pre-Outlines Line and Path tools shared successive endpoints. The Centreline
    /// tool made an isolated line (snapping it added a relation). Recover identifiable
    /// open rails without introducing a cycle or a junction in a stored profile.
    pub(crate) fn identifiable_legacy_paths(&self, loose: &BTreeSet<CurveId>) -> BTreeSet<CurveId> {
        let mut identified = BTreeSet::new();
        if loose.is_empty() { return identified; }
        let owned: BTreeSet<_> = self.outlines.iter().flat_map(|(_, edges)| edges).copied().collect();
        let profile_vertices: BTreeSet<_> = self.curves.iter().filter(|(id, _)| owned.contains(id))
            .filter_map(|(_, curve)| curve.ends()).flat_map(|(a, b)| [a, b]).collect();
        for path in self.chains_where(|id| loose.contains(&id)).0 {
            if path.closed { continue; }
            if let [(id, _)] = path.edges.as_slice() {
                if matches!(self.curve(*id), Some(Curve::Line { .. })) { continue; }
            }
            if path.edges.iter().any(|(id, _)| self.curve(*id).and_then(|c| c.ends())
                .is_some_and(|(a, b)| profile_vertices.contains(&a) || profile_vertices.contains(&b))) {
                continue;
            }
            identified.extend(path.edges.into_iter().map(|(id, _)| id));
        }
        identified
    }

    pub(crate) fn needs_drawing_flags(&self) -> bool {
        let drawing = self.open_drawing_curves();
        !self.open_caps.is_empty() || self.identifiable_legacy_paths(&drawing) != drawing
    }

    fn loose_chains(&self) -> (Vec<Chain>, bool) {
        let owned: BTreeSet<_> = self.outlines.iter().flat_map(|(_, edges)| edges).copied().collect();
        let (mut paths, mut branched) = self.chains_where(|id|
            !owned.contains(&id) && !self.guides.contains(&id) && !(self.is_part_curve(id) && self.is_construction(id)));
        // A spur meeting a filled ring is still a junction for Sweep.
        let joints: BTreeSet<_> = self.outline_marks().1.into_iter().collect();
        if !joints.is_empty() {
            let attached: BTreeSet<_> = self.curves.iter().filter(|(id, c)| !self.is_construction(*id) &&
                c.ends().is_some_and(|(a, b)| joints.contains(&a) || joints.contains(&b))).map(|(id, _)| *id).collect();
            paths.retain(|p| {
                let touches = p.edges.iter().any(|(id, _)| attached.contains(id));
                branched |= touches;
                !touches
            });
        }
        (paths, branched)
    }

    fn single_chain(&self, name: Option<&str>) -> Result<Chain, String> {
        let (mut paths, mut branched) = self.loose_chains();
        if paths.is_empty() && !branched {
            // A closed line/arc chain can also serve as a closed sweep rail.
            (paths, branched) = self.chains_where(|id| !self.is_construction(id));
        }
        if branched {
            return Err("A sweep path cannot branch at a shared point.".into());
        }
        if paths.len() != 1 {
            let message = match name {
                Some(name) if paths.is_empty() => format!("{name} has no path"),
                Some(name) => format!("{name} has more than one path"),
                None => "The path sketch needs exactly one connected path of loose lines or arcs.".into(),
            };
            return Err(message);
        }
        Ok(paths.pop().unwrap())
    }

    pub(crate) fn check_section_input(&self, id: ItemId, feature: &Kind) -> Result<(), String> {
        match feature {
            Kind::Sweep { path, .. } if id == *path => self.single_chain(None).map(|_| ()),
            Kind::Sweep { .. } if !self.has_closed_profile() => Err("The sweep profile needs a closed outline.".into()),
            Kind::Loft { .. } if !self.has_closed_profile() || self.outlines.len() != 1 => {
                Err("Each loft section needs exactly one closed outline.".into())
            }
            _ => Ok(()),
        }
    }

    pub(super) fn path_curve_order(&self) -> Option<Vec<(CurveId,bool)>> {
        Some(self.single_chain(None).ok()?.edges)
    }

    pub(super) fn single_path(&self, name: &str, frame: solid_engine::SketchFrame) -> Result<SweepPath, String> {
        self.path_from_chain(self.single_chain(Some(name))?, frame)
    }

    pub(in crate::document) fn rib_lines(&self, frame: solid_engine::SketchFrame) -> Result<SweepPath, String> {
        self.path_from_chain(self.rib_chain()?, frame)
    }

    pub(in crate::document) fn rib_curve_order(&self) -> Option<Vec<(CurveId, bool)>> {
        Some(self.rib_chain().ok()?.edges)
    }

    fn rib_chain(&self) -> Result<Chain, String> {
        let (mut chains, branched) = self.chains_where(|id| !self.is_construction(id));
        if branched || chains.len() != 1 {
            return Err("Rib needs one open, unbranched chain of sketch lines.".into());
        }
        Ok(chains.pop().unwrap())
    }

    fn path_from_chain(&self, chain: Chain, frame: solid_engine::SketchFrame) -> Result<SweepPath, String> {
        let geometry = self.geometry();
        let mut segments = Vec::with_capacity(chain.edges.len());
        let mut start = None;
        for (id, forward) in chain.edges {
            let (from, segment) = geometry.path_segment(id, forward).map_err(|e| e.message)?;
            start.get_or_insert(from);
            segments.push(segment);
        }
        Ok(SweepPath {
            frame,
            start: start.expect("a chain contains at least one curve"),
            segments,
            closed: chain.closed,
        })
    }
}

impl Document {
    /// Unbranched chains in lowest-curve-ID order. Start at the lowest-ID free
    /// endpoint; for a cycle take its lowest-ID curve in the stored direction.
    pub fn sketch_paths(&self, sketch: ItemId) -> Vec<Vec<CurveId>> {
        self.sketch(sketch)
            .map(|s| {
                s.loose_chains()
                    .0
                    .into_iter()
                    .map(|p| p.edges.into_iter().map(|(id, _)| id).collect())
                    .collect()
            })
            .unwrap_or_default()
    }
    /// Add a continuous chain in one solve and undo step. Corner zero is the
    /// start; corner i+1 ends segment i. Returning to the start shares that point.
    pub fn sketch_add_path(
        &mut self,
        sketch: ItemId,
        start: P2,
        segments: &[Segment],
        relations: &[DrawRelation],
    ) -> Result<Vec<CurveId>, String> {
        if segments.is_empty() {
            return Err("Draw at least one line or arc for the path.".into());
        }
        let (edges, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            let first = ids[0];
            let mut coordinates = vec![start];
            coordinates.extend(segments.iter().map(|seg| match seg {
                Segment::Line { to } | Segment::Arc { to, .. } => *to,
            }));
            let last = segments.len();
            let closes = coordinates[last] == start;
            let mut shared = vec![None; last + 1];
            for &rel in relations {
                if let DrawRelation::Shared(i, id) = rel {
                    s.point(id)?;
                    let index = if closes && i == last { 0 } else { i };
                    let slot = shared.get_mut(index).ok_or("No path endpoint at that index.")?;
                    if slot.replace(id).is_some_and(|p| p != id) {
                        return Err("A path joint cannot share two different points.".into());
                    }
                }
            }
            let mut corners = Vec::with_capacity(last + 1);
            for (i, &p) in coordinates.iter().enumerate() {
                let id = if closes && i == last {
                    corners[0]
                } else if let Some(id) = shared[i] {
                    id
                } else {
                    solid_engine::check_coordinate(p)?;
                    s.add_point(p, ids)?
                };
                corners.push(id);
            }
            let mut edges = Vec::new();
            for (i, seg) in segments.iter().enumerate() {
                let (a, b) = (corners[i], corners[i + 1]);
                let (from, to) = (s.point(a)?, s.point(b)?);
                if from == to {
                    return Err("A path segment needs two different endpoints.".into());
                }
                let curve = match *seg {
                    Segment::Line { .. } => Curve::Line { a, b },
                    Segment::Arc { through, .. } => {
                        solid_engine::check_coordinate(through)?;
                        let (center, clockwise) = arc_center(from, through, to).map_err(|e| e.message)?;
                        Curve::Arc {
                            center: s.add_point(center, ids)?,
                            start: a,
                            end: b,
                            clockwise,
                        }
                    }
                };
                edges.push(s.add_curve(curve, ids)?);
            }
            if corners.first() != corners.last()
                && relations
                    .iter()
                    .any(|rel| matches!(rel,DrawRelation::Tangent(i,j) if i.abs_diff(*j)!=1))
            {
                return Err("Tangency needs two neighbouring path segments.".into());
            }
            s.draw_relations(&edges, &corners, relations, first, ids)?;
            Ok(edges)
        })?;
        if relations.iter().any(|r| matches!(r, DrawRelation::Length(..))) { self.name_last_edit("Line"); }
        Ok(edges)
    }
}
