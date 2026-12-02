//! Trace endpoints by identity. Outline ids label caps, including across a temporary gap.
mod rings;
use super::*;
use std::collections::HashSet;

impl Sketch {
    pub fn is_construction(&self, id: CurveId) -> bool {
        self.construction.contains(&id)
    }

    pub(crate) fn open_drawing_curves(&self) -> BTreeSet<CurveId> {
        let mut edges: BTreeSet<_> = self
            .curves
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| !self.is_construction(*id))
            .collect();
        for (_, ring) in &self.outlines {
            for edge in ring {
                edges.remove(edge);
            }
        }
        edges
    }

    pub fn outline_warning(&self) -> Option<String> {
        let (ends, branches) = self.outline_marks();
        let mut notes = Vec::new();
        if !branches.is_empty() {
            notes.push("Lines branch at a point".to_owned());
        }
        if !ends.is_empty() {
            notes.push(format!(
                "The outline is open at {} point{}",
                ends.len(),
                if ends.len() == 1 { "" } else { "s" }
            ));
        }
        (!notes.is_empty()).then(|| notes.join(". "))
    }

    /// Degree-one endpoints and junctions of the drawing. Arc centres aren't endpoints.
    pub fn outline_marks(&self) -> (Vec<PointId>, Vec<PointId>) {
        let mut degrees = BTreeMap::new();
        for &(id, curve) in &self.curves {
            if !self.is_construction(id) {
                if let Some((a, b)) = curve.ends() {
                    *degrees.entry(a).or_insert(0) += 1;
                    *degrees.entry(b).or_insert(0) += 1;
                }
            }
        }
        let mut ends = Vec::new();
        let mut branches = Vec::new();
        for (p, degree) in degrees {
            match degree {
                1 => ends.push(p),
                3.. => branches.push(p),
                _ => {}
            }
        }
        (ends, branches)
    }

    // Old files explicitly listed their profiles. Retain any exceptional legacy loops until
    // the user opens them by deleting a side. Ordinary rectangles, slots and circles need no exception.
    pub(crate) fn keep_legacy_outlines(&mut self) {
        let detected: BTreeSet<BTreeSet<_>> = rings::rings(self, &BTreeSet::new())
            .into_iter()
            .map(|ring| ring.into_iter().map(|(id, _)| id).collect())
            .collect();
        let mut counts = BTreeMap::new();
        for (_, ring) in &self.outlines {
            for edge in ring {
                *counts.entry(*edge).or_insert(0) += 1;
            }
        }
        for (id, ring) in &self.outlines {
            if ring.iter().any(|edge| counts[edge] > 1)
                || !detected.contains(&ring.iter().copied().collect())
            {
                self.legacy_outlines.insert(*id);
            }
        }
    }

    pub(crate) fn find_outlines(&mut self, next: &mut OutlineId) -> Result<(), String> {
        let live: BTreeSet<_> = self.curves.iter().map(|(id, _)| *id).collect();
        self.construction.retain(|id| live.contains(id));
        self.guides.retain(|id| live.contains(id));
        let old = std::mem::take(&mut self.outlines);
        let mut caps = std::mem::take(&mut self.open_caps);
        for (id, edges) in &old {
            *next = (*next).max(id.saturating_add(1));
            caps.extend(edges.iter().map(|&edge| (edge, *id)));
        }
        caps.retain(|edge, _| live.contains(edge));
        let mut excluded = BTreeSet::new();
        for (id, edges) in &old {
            if self.legacy_outlines.contains(id) && edges.iter().all(|edge| live.contains(edge)) {
                self.outlines.push((*id, edges.clone()));
                excluded.extend(edges);
                for edge in edges {
                    caps.remove(edge);
                }
            }
        }
        self.legacy_outlines = self.outlines.iter().map(|(id, _)| *id).collect();
        let rings = rings::rings(self, &excluded);
        // Inherit only unambiguous lineage. Splitting or joining two caps must never silently
        // attach a pick to the first cycle encountered.
        let candidates: Vec<BTreeSet<_>> = rings
            .iter()
            .map(|ring| {
                ring.iter()
                    .filter_map(|(edge, _)| caps.get(edge).copied())
                    .collect()
            })
            .collect();
        let mut uses = BTreeMap::new();
        for ids in &candidates {
            for id in ids {
                *uses.entry(*id).or_insert(0) += 1;
            }
        }
        // A closed ring and a still-open fragment can both descend from the
        // same cap. Count the open claim before assigning either successor.
        let closed_edges: HashSet<_> = rings.iter().flatten().map(|(edge, _)| *edge).collect();
        let open_claims: BTreeSet<_> = caps.iter()
            .filter(|(edge, _)| !closed_edges.contains(edge))
            .map(|(_, cap)| *cap).collect();
        let mut fresh = || -> Result<OutlineId, String> {
            if *next >= i64::MAX as u64 - 1 { return Err("No outline ids left.".into()); }
            let id = *next;
            *next += 1;
            Ok(id)
        };
        let mut replacements = BTreeMap::new();
        for cap in open_claims {
            if let Some(count) = uses.get_mut(&cap) {
                *count += 1;
                replacements.insert(cap, fresh()?);
            }
        }
        for (edge, cap) in &mut caps {
            if !closed_edges.contains(edge) {
                if let Some(new) = replacements.get(cap) { *cap = *new; }
            }
        }
        let mut reversed = HashSet::new();
        for (ring, candidates) in rings.into_iter().zip(candidates) {
            let id = match candidates.first() {
                Some(id) if candidates.len() == 1 && uses[id] == 1 => *id,
                _ => fresh()?,
            };
            let members: BTreeSet<_> = ring.iter().map(|(edge, _)| *edge).collect();
            for edge in &members {
                caps.remove(edge);
            }
            // Preserve the initial vertex, winding and typed rectangle of an intact tool loop.
            let intact = old.iter().find(|(prior, edges)| {
                *prior == id
                    && edges.len() == members.len()
                    && edges.iter().all(|edge| members.contains(edge))
            });
            let edges = if let Some((_, edges)) = intact {
                edges.clone()
            } else {
                self.rectangles.remove(&id);
                self.explicit_closures.remove(&id);
                reversed.extend(
                    ring.iter()
                        .filter(|(_, forward)| !forward)
                        .map(|(id, _)| *id),
                );
                ring.into_iter().map(|(id, _)| id).collect()
            };
            self.outlines.push((id, edges));
        }
        // Keep document order for the typed editor and for legacy multi-contour features.
        let order: BTreeMap<_, _> = old
            .iter()
            .enumerate()
            .map(|(i, (id, _))| (*id, i))
            .collect();
        self.outlines
            .sort_by_key(|(id, _)| order.get(id).copied().unwrap_or(usize::MAX));
        let closed: BTreeSet<_> = self.outlines.iter().map(|(id, _)| *id).collect();
        self.rectangles.retain(|id| closed.contains(id));
        self.explicit_closures.retain(|id| closed.contains(id));
        for (id, curve) in &mut self.curves {
            if reversed.contains(id) {
                match curve {
                    Curve::Line { a, b } => std::mem::swap(a, b),
                    Curve::Arc {
                        start,
                        end,
                        clockwise,
                        ..
                    } => {
                        std::mem::swap(start, end);
                        *clockwise = !*clockwise;
                    }
                    Curve::Circle { .. } => unreachable!(),
                }
            }
        }
        self.reverse_directed_angles(&reversed);
        caps.retain(|_, cap| !closed.contains(cap));
        self.open_caps = caps;
        Ok(())
    }
}
