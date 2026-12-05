//! Resolve on the unmodified input, including when the finishing operation itself needs the
//! mesh evaluator. A preview may reuse a resolution only for exactly the same input recipe.
mod sketch;
use crate::display::{dot, sub};
use crate::{BuildError, FacePick, Mesh, NodeTag, PickName, Solid};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) struct Hint {
    plane: Option<(crate::FaceGrid,crate::SketchFrame,Option<[crate::P2;2]>)>,
    item: u64,
    source: Arc<Solid>,
    names: Vec<Option<PickName>>,
    clicks: Vec<FacePick>,
    resolved: Vec<FacePick>,
}

#[derive(Clone, Copy)]
pub(crate) enum ResolveInput {
    Exact,
    ExtrusionNext,
    SketchPlane,
    HoleReferences,
    RadialHole,
    Bounds,
}

#[derive(Default)]
pub(crate) struct Bindings {
    pub hints: Vec<Hint>,
    // A support appears both in the stock and in each sketch attached farther up the tree.
    // Keep the input Arc alive for the duration of the batch so its address cannot be reused.
    sources: std::collections::HashMap<usize,(Arc<Solid>, Arc<Solid>)>,
    pub sketch_frame: Option<crate::SketchFrame>,
    pub placed_sketch: bool,
    pub sketch_face_fill: Arc<Vec<crate::ProjectedFaceTriangle>>,
    pub sketch_error: Option<BuildError>,
    pub sketch_edges: Arc<Vec<crate::ProjectedEdge>>,
    pub sketch_geometry: Option<Arc<crate::SketchGeometry>>,
    pub edge_pattern_axes: Vec<(u64, bool)>,
    pub referenced_revolves: Vec<(u64, bool)>,
    pub captured: Vec<Option<PickName>>,
    pub repaired_hole_entry: Option<(FacePick, bool)>,
    pub hole_command_input: Option<Arc<Mesh>>,
    // Point ids of the sketch holes resolved last, for their feature's tag.
    sketch_hole_points: Option<Vec<u32>>,
    /// Entries of Hole rows left out because they have nothing to cut (`hole_copies`).
    pub left_out: Vec<crate::LeftOutCopy>,
    // The Hole row tagged next is Up to Next: its entries land with their depths.
    to_next: bool,
}

// A round or bevel trims the boundary and inherits its two supporting faces.
// Compare those supports only when the literal boundary no longer identifies a piece.
fn supporting_boundary(name: &PickName) -> Vec<Vec<&crate::SurfaceName>> {
    let mut ends = Vec::new();
    for end in &name.ends {
        let mut pending: Vec<_> = end.iter().collect();
        let mut supports = Vec::new();
        while let Some(face) = pending.pop() {
            if matches!(face.role.as_str(), "blend" | "corner") && !face.parents.is_empty() {
                pending.extend(&face.parents);
            } else if !name.faces.contains(face) {
                supports.push(face);
            }
        }
        supports.sort_unstable();
        supports.dedup();
        ends.push(supports);
    }
    ends.sort_unstable();
    ends
}

/// An edge of `mesh` by its stored name: the lookup behind [`Mesh::named_edge`] alone.
pub(crate) fn index_of_edge(mesh: &Mesh, name: &PickName, label: &str, help: &str) -> Result<usize, BuildError> {
    index(mesh.edge_candidates(), name, label, help)
}

fn index<'a>(names: impl Iterator<Item=(usize,&'a PickName)> + Clone, name: &PickName, label: &str, split_help: &str) -> Result<usize, BuildError> {
    let candidates = || names.clone().filter(|(_,p)| p.faces == name.faces);
    let mut literal = candidates().filter(|(_,p)| name.ends.is_empty() || name.ends == p.ends);
    let hits = (literal.next(),literal.next());
    // A piece told from the rest of its face only by a border of the face's own name (the blend
    // of a finish, which takes the name of the face it rounds) is the whole face once that
    // blend is gone: the face reunites, as Delete's table holds (a face's piece borders do not
    // count). Only a face that is whole again, the one face of that name, answers (delete6).
    if hits.0.is_none() && !name.ends.is_empty() && name.ends.iter().flatten().all(|f| name.faces.contains(f)) {
        let mut whole = candidates();
        if let (Some((i, p)), None) = (whole.next(), whole.next()) {
            if p.ends.is_empty() { return Ok(i); }
        }
    }
    match hits {
        (Some((i,_)),None) => return Ok(i),
        (None,_) if !name.ends.is_empty() => {
            let boundary = supporting_boundary(name);
            let mut matches = candidates().filter(|(_,p)| boundary.iter().any(|end| !end.is_empty()) && supporting_boundary(p) == boundary);
            if let (Some((i,_)),None) = (matches.next(),matches.next()) { return Ok(i); }
            // Older piece names listed the shared maker of the holes in their
            // border. Verify the independent border (the cut and outer sides)
            // before accepting one. Never erase an instance from a primary pick.
            if name.faces.len() == 1 && !name.ends.iter().flatten().any(|f| f.has_instance()) {
                let qualified: std::collections::BTreeSet<_> = candidates()
                    .flat_map(|(_,p)| supporting_boundary(p).into_iter().flatten())
                    .filter(|f| f.has_instance()).map(|f| f.without_instances()).collect();
                if !qualified.is_empty() {
                    let independent = |p: &PickName| supporting_boundary(p).into_iter().map(|end| {
                        end.into_iter().filter(|f| !f.has_instance() && !qualified.contains(*f))
                            .cloned().collect::<Vec<_>>()
                    }).collect::<Vec<_>>();
                    let old = independent(name);
                    if old.iter().any(|end| !end.is_empty()) {
                        let mut same = candidates().filter(|(_,p)| independent(p) == old);
                        if let (Some((i,piece)),None) = (same.next(),same.next()) {
                            let lineage = |p: &PickName| supporting_boundary(p).into_iter().map(|end|
                                end.into_iter().map(|f| f.without_instances()).collect::<std::collections::BTreeSet<_>>()
                            ).collect::<Vec<_>>();
                            if lineage(piece) == lineage(name) { return Ok(i); }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    // A face still in several pieces, none of them beside any of the borders that told this
    // piece from the others: the piece was removed whole. It is gone, not split (review J,
    // finding 7). Borders every piece has (the face's own outer sides) tell nothing.
    let border = |p: &PickName| p.ends.iter().flatten().map(|f| f.without_instances()).collect::<std::collections::BTreeSet<_>>();
    if hits.1.is_none() && name.faces.len() == 1 && candidates().take(2).count() > 1 {
        let common = candidates().map(|(_, p)| border(p)).reduce(|a, b| &a & &b).unwrap_or_default();
        let own: std::collections::BTreeSet<_> = border(name).difference(&common).cloned().collect();
        if !own.is_empty() && candidates().all(|(_, p)| border(p).is_disjoint(&own)) {
            return Err(BuildError::missing_pick(format!(
                "{} is gone: a cut or a change of size removed all of it. {split_help}", name.description,
            )).with_feature(label));
        }
    }
    let reason = if hits.1.is_some() || name.faces.len() == 1 && candidates().take(2).count() > 1 {
        BuildError::new(format!("{} has split. {split_help}", name.description))
    } else {
        BuildError::missing_pick(format!("{} is gone. {split_help}", name.description))
    };
    Err(reason.with_feature(label))
}

fn distance_squared(a: crate::P3, b: crate::P3) -> f64 {
    let d = sub(a, b);
    dot(d, d)
}

impl Mesh {
    /// Whether the solved profile of each Revolve driven by part references reaches its axis.
    pub fn referenced_revolves(&self) -> &[(u64, bool)] {
        &self.referenced_revolves
    }

    /// Last successfully resolved entry in the finishing feature's own frame.
    pub fn resolved_hole_entries(&self) -> impl Iterator<Item = (u64, FacePick, FacePick)> + '_ {
        self.resolved.iter().filter_map(|hint| {
            let [Some(name), ..] = hint.names.as_slice() else { return None };
            if !name.is_centred() && name.anchor().is_none() && name.offset().is_none() { return None; }
            Some((hint.item, *hint.clicks.first()?, *hint.resolved.first()?))
        })
    }

    /// A Hole command validates its input at identity before wrapping the old root.
    /// Reuse that named surface for the fields only while its source recipe matches.
    pub fn captured_hole_input(&self, input: impl FnOnce() -> Option<Solid>) -> Option<&Arc<Mesh>> {
        let mesh = self.hole_command_input.as_ref()?;
        let Solid::Placed { solid, position, rotation } = self.resolved.last()?.source.as_ref() else { return None };
        (*position == [0.; 3] && *rotation == [0.; 3] && input().as_ref() == Some(solid.as_ref())).then_some(mesh)
    }

    pub(crate) fn flat_face_at(&self, point: crate::P3, normal: crate::P3) -> Option<u32> {
        self.face_at(point, normal).filter(|&i| {
            self.face_info[i as usize].normal.is_some_and(|n| dot(n, normal) > 0.99999)
        })
    }

    /// The document tag that generated this face, including a piece of a split face.
    /// An untagged or ambiguous origin has no owner.
    /// The repeat copies a face lies in (see [`SurfaceName::copies`]).
    pub fn face_copies(&self, face: usize) -> Vec<(u64, u32)> {
        match self.face_names.get(face).and_then(Option::as_ref).map(|n| n.faces.as_slice()) {
            Some([origin]) => origin.copies(),
            _ => vec![],
        }
    }

    /// The repeat copies either side of an edge lies in.
    pub fn edge_copies_at(&self, edge: usize, point: crate::P3) -> Vec<(u64, u32)> {
        let member;
        let name = match self.edge_names.get(edge).and_then(Option::as_ref) {
            Some(name) => name,
            None => match self.edge_name_at(edge, point) { Some(m) => { member = m; &member } None => return vec![] },
        };
        let mut copies: Vec<_> = name.faces.iter().flat_map(|f| f.copies()).collect();
        copies.sort();
        copies.dedup();
        copies
    }

    pub fn face_owner(&self, face: usize) -> Option<u64> {
        let [origin] = self.face_names.get(face)?.as_ref()?.faces.as_slice() else { return None };
        Some(origin.item)
    }

    /// The generators on either side of the picked edge. Different instances
    /// can share generators even when no unique persistent pick is possible.
    pub fn edge_owners_at(&self, edge: usize, point: crate::P3) -> Option<[u64; 2]> {
        let member;
        let name = if let Some(name) = self.edge_names.get(edge)?.as_ref() {
            name
        } else {
            member = self.edge_name_at(edge, point)?;
            &member
        };
        let [a,b] = name.faces.as_slice() else { return None };
        Some([a.item,b.item])
    }

    /// A fresh click can bind only an unambiguous origin. The full candidate
    /// tables also retain duplicates so a previously saved name reports a split.
    pub fn face_name(&self, face: usize) -> Option<&PickName> {
        let name = self.face_names.get(face)?.as_ref()?;
        (self.named_face_index(name).ok()? == face).then_some(name)
    }

    /// Display labels for already picked parts, including names shared by split pieces.
    pub fn face_description(&self, face: usize) -> Option<&str> {
        Some(&self.face_names.get(face)?.as_ref()?.description)
    }

    pub fn edge_description(&self, edge: usize) -> Option<&str> {
        Some(&self.edge_names.get(edge)?.as_ref()?.description)
    }

    pub fn edge_name(&self, edge: usize) -> Option<PickName> {
        self.unique_edge_name(edge,self.edge_names.get(edge)?.as_ref()?)
    }

    fn edge_candidates(&self) -> impl Iterator<Item=(usize,&PickName)> + Clone {
        self.edge_names.iter().enumerate().filter_map(|(i,p)| Some((i,p.as_ref()?)))

    }

    fn unique_edge_name(&self, edge:usize, name:&PickName) -> Option<PickName> {
        let mut name = name.clone();
        if self.edge_candidates().filter(|(_,p)| p.faces == name.faces).take(2).count() == 1 {
            name.ends.clear();
        }
        (self.named_edge_index(&name).ok()? == edge).then_some(name)
    }

    /// A display edge is a single topological member on the exact body.
    pub fn edge_name_at(&self, edge:usize, _point:crate::P3) -> Option<PickName> {
        self.edge_name(edge)
    }

    pub(crate) fn pick_index(&self,name:&PickName,edge:bool,label:&str) -> Result<usize,BuildError> {
        let help = "The saved pick needs a replacement.";
        if edge { index(self.edge_candidates(),name,label,help) }
        else { self.face_index(name, label, help) }
    }

    pub(crate) fn face_index(&self, name: &PickName, label: &str, help: &str) -> Result<usize, BuildError> {
        index(self.face_names.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))), name, label, help)
    }

    pub fn named_face_index(&self, name: &PickName) -> Result<usize, BuildError> {
        self.pick_index(name,false,"Face")
    }

    pub fn named_edge_index(&self, name: &PickName) -> Result<usize, BuildError> {
        self.pick_index(name,true,"Edge")
    }

    /// Keep the hit on the selected part when its supporting geometry moves.
    pub fn point_on_face(&self, face: usize, point: crate::P3) -> Option<crate::P3> {
        self.indices
            .chunks_exact(3)
            .zip(&self.face_of)
            .filter(|(_, id)| **id as usize == face)
            .map(|(tri, _)| {
                let [a, b, c] = [0, 1, 2].map(|k| self.source_positions[tri[k] as usize]);
                makepad_csg_brep_model::query::on_triangle(point, a, b, c)
            })
            .min_by(|a, b| distance_squared(*a, point).total_cmp(&distance_squared(*b, point)))
    }

    pub fn edge_pick_point(&self, edge:usize, cursor:crate::P3) -> Option<crate::P3> {
        self.point_on_edge(edge,cursor)
            .filter(|p| self.within_rebind_tolerance(distance_squared(*p,cursor)))
            .or_else(|| self.edge_info.get(edge).map(|e| e.middle))
    }

    pub fn point_on_edge(&self, edge: usize, point: crate::P3) -> Option<crate::P3> {
        self.edges
            .iter()
            .zip(&self.edge_of)
            .filter(|(_, id)| **id as usize == edge)
            .map(|(segment, _)| {
                let [a, b] = segment.map(|p| p.map(f64::from));
                makepad_csg_brep_model::query::on_segment(point, a, b)
            })
            .min_by(|a, b| distance_squared(*a, point).total_cmp(&distance_squared(*b, point)))
    }

    pub fn face_grid(&self, i: usize) -> Option<(crate::P3, crate::P3, crate::P3)> {
        let name = self.face_names.get(i).and_then(Option::as_ref);
        self.grid_for_name(i, name)
    }

    pub(crate) fn grid_for_name(&self, i: usize, name: Option<&PickName>) -> Option<(crate::P3, crate::P3, crate::P3)> {
        let face = self.face_info.get(i)?;
        let normal = face.normal?;
        let axes = name
            .and_then(|name| self.item_frames.get(&name.faces.first()?.item).map(|f| &f.0))
            .copied()
            .unwrap_or(crate::names::IDENTITY);
        let mut local_normal =
            std::array::from_fn(|j| (0..3).map(|k| axes[k][j] * normal[k]).sum::<f64>());
        // Drop rotation roundoff at the top-view pole before choosing grid axes.
        for v in &mut local_normal {
            if v.abs() < 1e-12 {
                *v = 0.;
            }
        }
        let (plane, _, rotation) = crate::sketch_placement_on_face(FacePick {
            point: [0.; 3],
            normal: local_normal,
        });
        let (u, v, _) = crate::SketchFrame {
            plane,
            position: [0.; 3],
            rotation,
        }
        .axes();
        let [u, v] = [u, v].map(|a| axes.map(|row| dot(row, a)));
        Some((self.grid_centre(i,u,v)?, u, v))
    }

    pub(crate) fn outer_rim_centre(&self,i:usize) -> Option<crate::P3> {
        // A circular outside boundary supplies an axis independent of the display
        // chords. An inner bore in a rectangular plate must not define its centre.
        let boundary = || self.part_edges.iter().filter(|e|e.faces.contains(&(i as u32)));
        let outer = boundary().filter_map(|e| {
            if !matches!(e.shape, crate::part_reference::SpatialCurve::Round {closed:true,..}) { return None; }
            let mut rim = self.round_edge(e.display_edge?)?;
            // Use the cylinder's analytic axis if the adjacent wall supplies one.
            // Fitting just the sampled circle can shift even a cardinal-axis centre.
            let other = e.faces.iter().find(|&&face| face as usize != i);
            if let Some(wall) = other.and_then(|&f|self.round_face(f as usize)) {
                let face = self.face_info.get(i)?;
                let normal = face.normal?;
                let cosine = dot(wall.axis,normal);
                if cosine.abs() > 1.-1e-9 {
                    let t = dot(sub(face.middle,wall.center),normal)/cosine;
                    rim.center = std::array::from_fn(|k|wall.center[k]+t*wall.axis[k]);
                }
            }
            Some(rim)
        }).max_by(|a,b| a.diameter.total_cmp(&b.diameter));
        if let Some(rim) = outer {
            let radius = rim.diameter*0.5;
            if boundary().flat_map(|e|e.points.iter()).all(|&p|
                distance_squared(p,rim.center) <= (radius + radius*1e-8 + 1e-8).powi(2)) {
                return Some(rim.center);
            }
        }
        None
    }

    pub(crate) fn grid_centre(&self,i:usize,u:crate::P3,v:crate::P3) -> Option<crate::P3> {
        let face = self.face_info.get(i)?;
        let n = face.normal?;
        let height = dot(face.middle,n);
        let position = n.map(|x| height*x);
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for (tri, _) in self
            .indices
            .chunks_exact(3)
            .zip(&self.face_of)
            .filter(|(_, id)| **id as usize == i)
        {
            for &id in tri {
                let p = sub(self.source_positions[id as usize], position);
                for (k, axis) in [u, v].iter().enumerate() {
                    let x = dot(p, *axis);
                    low[k] = low[k].min(x);
                    high[k] = high[k].max(x);
                }
            }
        }
        let centre = std::array::from_fn(|k| {
            position[k] + 0.5 * (low[0] + high[0]) * u[k] + 0.5 * (low[1] + high[1]) * v[k]
        });
        Some(centre)
    }

    pub(crate) fn project_named_entry(&self,i:usize,name:&PickName,at:FacePick) -> Option<FacePick> {
        let f=self.face_info.get(i)?;
        let normal=f.normal?;
        let base = if name.is_centred() {
            self.outer_rim_centre(i).or_else(||self.grid_for_name(i,Some(name)).map(|grid|grid.0))?
        } else if let Some(local) = name.anchor() {
            let (axes, origin) = self.item_frames.get(&name.faces.first()?.item)?;
            std::array::from_fn(|i| origin[i] + dot(axes[i], local))
        } else if let Some([x,y]) = name.offset() {
            let (centre,u,v) = self.grid_for_name(i,Some(name))?;
            crate::sections::along(centre,u,v,[x,y])
        } else { at.point };
        let height=dot(sub(f.middle,base),normal);
        Some(FacePick {point:std::array::from_fn(|j| base[j]+height*normal[j]), normal})
    }

    pub(crate) fn name_at_entry(&self,_i:usize,name:&PickName,point:crate::P3) -> Option<PickName> {
        let (axes, origin) = self.item_frames.get(&name.faces.first()?.item)?;
        let d = sub(point,*origin);
        let mut name=name.clone();
        name.set_anchor(std::array::from_fn(|j| (0..3).map(|i| axes[i][j]*d[i]).sum()));
        Some(name)
    }

    /// Convert a saved centre-relative Hole on its original input before any edit.
    pub fn anchored_hole_entry(&self, name: &PickName, at: FacePick) -> Option<(FacePick, PickName)> {
        let face = self.named_face_index(name).ok()?;
        let entry = self.project_named_entry(face,name,at)?;
        Some((entry,self.name_at_entry(face,name,entry.point)?))
    }

    pub(crate) fn replacement_entry(&self, i:usize, previous:Option<(crate::P3, Option<&PickName>)>, click:FacePick) -> (FacePick, bool) {
        let Some((stored, name)) = previous else { return (click, false) };
        let point = name.and_then(|n| {
                let local = n.anchor()?;
                let (axes,origin) = self.item_frames.get(&n.faces.first()?.item)?;
                Some(std::array::from_fn(|j| origin[j]+dot(axes[j],local)))
            }).unwrap_or(stored);
        let normal = self.face_info[i].normal.unwrap_or(click.normal);
        let height = dot(sub(self.face_info[i].middle, point), normal);
        let candidate = std::array::from_fn(|j| point[j] + height * normal[j]);
        if self.point_on_face(i,candidate).is_some_and(|p| distance_squared(p,candidate) <= 1e-10) {
            (FacePick { point:candidate, normal }, true)
        } else { (click, false) }
    }

    pub fn named_face_pick(
        &self,
        name: &PickName,
        at: FacePick,
        opening: bool,
    ) -> Result<FacePick, BuildError> {
        let i = self.named_face_index(name)?;
        let f = &self.face_info[i];
        let n = f
            .normal
            .ok_or_else(|| BuildError::new("The named face is no longer flat."))?;
        let p = self.project_named_entry(i, name, at).ok_or_else(|| BuildError::new("The named face is no longer flat."))?.point;
        let inside = self
            .indices
            .chunks_exact(3)
            .zip(&self.face_of)
            .filter(|(_, id)| **id as usize == i)
            .any(|(tri, _)| {
                let [a, b, c] = [0, 1, 2].map(|k| self.source_positions[tri[k] as usize]);
                let d = sub(makepad_csg_brep_model::query::on_triangle(p, a, b, c), p);
                dot(d, d) <= 1e-10
            });
        if opening && !inside {
            // A shell opens a whole face. If an edit removes the original hit,
            // use the interior of a large facet away from the trimmed rim.
            let tri = self.indices.chunks_exact(3).zip(&self.face_of)
                .filter(|(_, id)| **id as usize == i)
                .map(|(t, _)| {
                    let [a,b,c] = [0,1,2].map(|j| self.source_positions[t[j] as usize]);
                    let cross = crate::display::cross(sub(b,a), sub(c,a));
                    (dot(cross,cross), std::array::from_fn(|j| (a[j]+b[j]+c[j])/3.))
                }).max_by(|a,b| a.0.total_cmp(&b.0));
            return tri.map(|(_,point)| FacePick { point, normal:n })
                .ok_or_else(|| BuildError::new("Pick a flat outer face to open."));
        }
        if !inside {
            return Err(BuildError::new("The hole entry is outside its named face."));
        }
        Ok(FacePick {
            point: p,
            normal: n,
        })
    }
}

impl Bindings {
    fn resolve_face(
        &mut self, on: &crate::OnFace, hints: &[Hint], stop: &dyn Fn() -> bool,
        build: &mut impl FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError>,
    ) -> Result<sketch::ResolvedFace, BuildError> {
        let key = Arc::as_ptr(&on.source.recipe) as usize;
        let source = if let Some((_, prepared)) = self.sources.get(&key) {
            prepared.clone()
        } else {
            let mut input = (*on.source.recipe).clone();
            self.prepare(&mut input, hints, stop, build)?;
            let prepared = Arc::new(input);
            self.sources.insert(key, (on.source.recipe.clone(), prepared.clone()));
            prepared
        };
        let prior = hints.iter().chain(&self.hints).find(|h| {
            h.item == on.id
                && h.source == source
                && h.names.first().and_then(Option::as_ref) == Some(&on.name)
                && h.plane
                    .is_some_and(|(grid, frame, bounds)| grid == on.grid && frame.plane == on.plane && bounds == on.outline_bounds)
        });
        let mut input_mesh = None;
        let frame = if let Some((_, frame, _)) = prior.and_then(|h| h.plane) {
            frame
        } else {
            let mesh = build(&source, ResolveInput::SketchPlane)?.ok_or_else(|| {
                BuildError::about_feature(&on.sketch, format_args!("could not verify {}.", on.name.description))
            })?;
            let normal = if mesh.has_reference_geometry() {
                None
            } else {
                Some(source.preview_plane_normal(&on.name).ok_or_else(|| {
                    BuildError::about_feature(&on.sketch, format_args!("could not verify {}.", on.name.description))
                })?)
            };
            input_mesh = Some(mesh.clone());
            mesh.sketch_plane_with_normal(&on.name, &on.grid, on.plane, normal)
                .or_else(|reason| {
                    // A replacement slot may have entirely different borders.
                    // Accept only a common plane of the same generated surface
                    // with a piece beneath the sketch. Point-based features stay strict.
                    let Some(bounds) = on.outline_bounds.filter(|_| mesh.exact && !on.name.ends.is_empty()) else { return Err(reason) };
                    let mut whole = on.name.clone();
                    whole.ends.clear();
                    let frame = mesh.resolve_sketch_plane(&whole, &on.grid, on.plane)?;
                    let fill = mesh.project_face_fill(frame);
                    if mesh.outline_pieces(&on.name, &fill, bounds).is_empty() { Err(reason) } else { Ok(frame) }
                })
                .map_err(|e| e.with_feature(&on.sketch))?
        };
        if prior.is_none() || !self.hints.iter().any(|h| h.item == on.id && h.source == source) {
            self.hints.push(Hint {
                item: on.id,
                source: source.clone(),
                names: vec![Some(on.name.clone())],
                clicks: vec![],
                resolved: vec![],
                plane: Some((on.grid, frame, on.outline_bounds)),
            });
        }
        Ok(sketch::ResolvedFace { local: frame, placed: frame.in_frame(on.source_placement), source, input_mesh })
    }

    pub fn prepare(
        &mut self,
        s: &mut Solid,
        hints: &[Hint],
        stop: &dyn Fn() -> bool,
        build: &mut impl FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError>,
    ) -> Result<(), BuildError> {
        let mut land_row = false;
        match s {
            Solid::OnPlane(on) => *s = self.prepare_plane_projection(on, hints, stop, build)?,
            Solid::OnFace(on) => {
                use crate::SketchPlaneUse;
                let face = self.resolve_face(on, hints, stop, build)?;
                let mut frame = face.placed;
                let mut usage = std::mem::take(&mut on.usage);
                let reference_plane = matches!(usage, SketchPlaneUse::Reference { .. });
                if let SketchPlaneUse::Reference { offset, other, local, usage: next } = usage {
                    let other = other.map(|face| self.resolve_face(&face, hints, stop, build).map(|f| f.placed)).transpose()?;
                    frame = frame.reference(offset, other)?.in_frame(local);
                    usage = *next;
                }
                self.placed_sketch = true;
                match &mut usage {
                    SketchPlaneUse::Section { feature, .. } => self.prepare(feature, hints, stop, build)?,
                    SketchPlaneUse::Mirror { source, .. } => self.prepare(source, hints, stop, build)?,
                    _ => (),
                }
                if !reference_plane && (on.references.is_some() || matches!(usage, SketchPlaneUse::Draw)) {
                    let mesh = match face.input_mesh {
                        Some(mesh) => Some(mesh),
                        None if on.references.is_some() => build(&face.source, ResolveInput::SketchPlane)?,
                        None => build(&face.source, ResolveInput::SketchPlane).ok().flatten(),
                    };
                    self.project_sketch(on, face.local, mesh.as_deref(), &mut usage)?;
                }
                if matches!(usage, SketchPlaneUse::Draw) {
                    self.sketch_frame = Some(frame);
                    *s = face.source.as_ref().clone();
                    return Ok(());
                }
                *s = frame.place_feature(usage)?;
                if matches!(s, Solid::SketchHoles(_)) {
                    self.prepare(s, hints, stop, build)?;
                }
            }
            Solid::HoleToNext(hole) => {
                self.to_next = true;
                self.prepare(hole, hints, stop, build)?;
                self.to_next = false;
                let mut hole = std::mem::replace(hole.as_mut(), Solid::Invalid("Missing hole.".into()));
                self.left_out.extend(hole_to_next(&mut hole, "Hole", stop, build)?);
                *s = hole;
            }
            Solid::RadialHole(hole) => {
                self.prepare(&mut hole.stock, hints, stop, build)?;
                let stock = build(&hole.stock, ResolveInput::RadialHole)?.ok_or_else(|| {
                    BuildError::about_feature(&hole.label, format_args!("could not verify {} on the exact input.", hole.face.description))
                })?;
                let Solid::RadialHole(hole) = std::mem::replace(s, Solid::Invalid("Missing Hole.".into())) else { unreachable!() };
                *s = hole.resolve(&stock)?;
            }
            Solid::SketchHoles(holes) => {
                self.prepare(&mut holes.stock, hints, stop, build)?;
                let mesh = build(&holes.stock, ResolveInput::Bounds)?.ok_or_else(|| {
                    BuildError::about_feature(&holes.feature, "its body could not be built.")
                })?;
                let holes = std::mem::replace(holes.as_mut(), crate::SketchHoles {
                    stock: Box::new(Solid::Invalid("Missing hole input.".into())),
                    shape: Default::default(), diameter: 0., depth: None,
                    feature: String::new(), sketch: String::new(), points: vec![], frame: None, reversed: false, side: Default::default(),
                });
                let (solid, ids) = holes.resolved(&mesh, stop)?;
                self.sketch_hole_points = Some(ids);
                *s = solid;
            }
            Solid::Tagged { tag, solid } => {
                // Up to Next lands its entries when it finds their depths (`hole_to_next`).
                let to_next = std::mem::take(&mut self.to_next);
                let referenced_sketch = match solid.as_ref() {
                    Solid::OnFace(on) => on.references.is_some(),
                    Solid::OnPlane(on) => on.references.is_some(),
                    _ => false,
                };
                self.prepare(solid, hints, stop, build)?;
                if referenced_sketch {
                    let mut feature = solid.as_ref();
                    while let Solid::Placed { solid, .. } = feature { feature = solid; }
                    let touching = match feature {
                        Solid::Revolve { profile, plane, .. } =>
                            profile.touches_revolve_axis(*plane, [[0., 0.], [0., 1.]]),
                        Solid::RevolveAbout { profile, plane, axis, .. } =>
                            profile.touches_revolve_axis(*plane, *axis),
                        _ => None,
                    };
                    if let Some(touching) = touching { self.referenced_revolves.push((tag.item, touching)); }
                }
                // Each hole of a sketch is named by its point, so a reference to one hole
                // stays on it when another point is added or deleted.
                if let Some(ids) = self.sketch_hole_points.take() {
                    if matches!(**solid, Solid::Holes { .. }) && tag.hole_instances.is_empty() {
                        tag.hole_instances = ids.into_iter().map(|id| vec![(tag.item, id)]).collect();
                    }
                }
                if let Some(legacy) = tag.legacy.take() {
                    legacy.observe(solid, |source| build(source, ResolveInput::Exact).ok().flatten());
                }
                if tag.capture || tag.picks.iter().any(Option::is_some) {
                    let before = self.hints.len();
                    let input = if matches!(**solid, Solid::Hole {..} | Solid::Holes {..}) {
                        ResolveInput::HoleReferences
                    } else { ResolveInput::Exact };
                    self.finish(solid, tag, hints, &mut |s| build(s, input))?;
                    // An unsupported input still needs its original click checked by the mesh command.
                    if tag.capture && self.hints.len() == before { return Ok(()); }
                    tag.capture = false;
                    tag.set_face_hit(None);
                    tag.picks.clear();
                }
                land_row = !to_next && matches!(**solid, Solid::Holes { .. });
            }
            Solid::ExtrudeUntil { stock, tool, mode, end } => {
                self.prepare(stock, hints, stop, build)?;
                self.prepare(tool, hints, stop, build)?;
                let target = match end {
                    crate::ExtrusionLimit::ThroughAll => ResolveInput::Bounds,
                    crate::ExtrusionLimit::Next => ResolveInput::ExtrusionNext,
                    _ => ResolveInput::Exact,
                };
                let mesh = build(stock, target)?.ok_or_else(|| {
                    match end {
                        crate::ExtrusionLimit::Face(name) if name.faces.iter().any(|face| !stock.has_origin(face)) =>
                            BuildError::missing_pick(format!("{} is gone. Pick a flat face and set End to Up to Face again.", name.description)),
                        crate::ExtrusionLimit::Face(name) => BuildError::new(format!("Could not verify {} on the input.", name.description)),
                        crate::ExtrusionLimit::Next => BuildError::new("Up to Next needs an exact input."),
                        _ => BuildError::new("Could not find the stock's bounds for Through All."),
                    }
                })?;
                let empty = || Box::new(Solid::Invalid("Missing extrusion input.".into()));
                *s = crate::extrusion_end::resolve(
                    std::mem::replace(stock, empty()),
                    *std::mem::replace(tool, empty()),
                    *mode,
                    end,
                    &mesh,
                    stop,
                    |result| build(result, ResolveInput::Exact),
                )?;
            }
            Solid::DeferredRepeat { solid, repeat, owner } => {
                let to_next = !repeat.whole_body && is_next(solid);
                self.prepare(solid, hints, stop, build)?;
                use crate::RepeatOperation::*;
                let matrix = crate::placement_matrix(repeat.position, repeat.rotation);
                let turn = |v| matrix.map(|[x,y,z,_]| dot([x,y,z],v));
                let place = |v| -> [f64; 3] { std::array::from_fn(|i| turn(v)[i] + repeat.position[i]) };
                let mut lookup = |name: &PickName, feature: &str| -> Result<_, BuildError> {
                    build(solid, ResolveInput::Exact)?.ok_or_else(|| {
                        if name.faces.iter().any(|face| !solid.has_origin(face)) {
                            BuildError::missing_pick(format!("{} is gone. Recreate the {feature} with another pick.", name.description))
                        } else { BuildError::new(format!("Could not verify {} on the {feature} input.", name.description)) }
                    })
                };
                let axis_help = "Choose X, Y or Z in Axis, or recreate the pattern with another pick.";
                let mut edge_direction = |name: &PickName| {
                    let mesh = lookup(name, "pattern")?;
                    let i = mesh.build_edge_index(name, "Pattern",
                        "Choose X, Y or Z in Direction, or recreate the pattern with another edge.")?;
                    mesh.straight_edges.get(i).copied().flatten().map(turn)
                        .ok_or_else(|| BuildError::new(format!("{} is not a straight edge.", name.description)))
                };
                // An attached axis and its seed move together. Check and build the copies in
                // the seed frame, then place the result. Rotating the stock and every drill
                // separately can make an exact subtraction miss an oblique flange.
                let local_pose = matches!(repeat.operation, AboutPick { .. })
                    .then_some((repeat.position, repeat.rotation))
                    .filter(|&(p,r)| p != [0.; 3] || r != [0.; 3]);
                repeat.operation = match &repeat.operation {
                    AlongEdge { name, spacing, count } => {
                        let delta = edge_direction(name)?.map(|x| x * *spacing);
                        Pattern { step: crate::PatternStep::Linear(delta), count: *count }
                    }
                    AlongCylinder { name, spacing, count } => {
                        let mesh = lookup(name, "pattern")?;
                        let i = mesh.face_index(name, "Pattern", "Choose X, Y or Z in Direction.")?;
                        let axis = mesh.cylinder_axis(i).ok_or_else(|| BuildError::new(
                            format!("{} no longer has a cylindrical axis.", name.description)))?;
                        Pattern { step: crate::PatternStep::Linear(turn(axis).map(|v| v * *spacing)), count: *count }
                    }
                    GridAlongEdge { name, spacing, columns, second, rows } => {
                        let direction = edge_direction(name)?;
                        let normal = crate::display::cross(direction, *second);
                        if dot(normal, normal) <= 1e-16 * dot(*second, *second) {
                            return Err(BuildError::new("Choose an Axis 2 that is not parallel to the picked edge."));
                        }
                        let first = direction.map(|x| x * *spacing);
                        let count = columns.checked_mul(*rows)
                            .ok_or_else(|| BuildError::new("A grid supports at most 4096 copies."))?;
                        let step = crate::PatternStep::Grid { first, second: *second, columns: *columns };
                        step.check_grid(count)?;
                        Pattern { step, count }
                    }
                    OnFace { name, offset, keep } => {
                        let mesh = lookup(name, "mirror")?;
                        let i = mesh.face_index(name, "Mirror",
                            "Choose Front, Top or Right in Plane, or recreate the mirror with another face.")?;
                        let face = &mesh.face_info[i];
                        let normal = turn(face.normal.ok_or_else(|| BuildError::new(format!("{} is no longer flat.", name.description)))?);
                        let point = place(face.middle);
                        let point = std::array::from_fn(|k| point[k] + normal[k] * *offset);
                        Across { face: FacePick { point, normal }, keep: *keep }
                    }
                    AboutPick { name, angle, count } => {
                        let mesh = lookup(name, "pattern")?;
                        let part = if name.faces.len() == 1 {
                            crate::MeshPart::Face(mesh.face_index(name, "Pattern", axis_help)? as u32)
                        } else {
                            crate::MeshPart::Edge(mesh.build_edge_index(name, "Pattern", axis_help)? as u32)
                        };
                        if let (Some(id), crate::MeshPart::Edge(edge)) = (*owner, part) {
                            self.edge_pattern_axes.push((id, mesh.round_edge(edge as usize).is_some()));
                        }
                        let (center, axis) = mesh.pattern_axis(part).ok_or_else(||
                            BuildError::new(format!("{} has no unique pattern axis. {axis_help}", name.description)))?;
                        let degrees = angle / f64::from(if *angle == 360. { *count } else { count - 1 });
                        Pattern { step: crate::PatternStep::About { center, axis, degrees }, count: *count }
                    }
                    operation => operation.clone(),
                };
                if local_pose.is_some() { repeat.position = [0.; 3]; repeat.rotation = [0.; 3]; }
                let seed = std::mem::replace(&mut **solid, Solid::Invalid("Missing repeat input.".into()));
                *s = repeat.clone().solid_for(seed, *owner).ok_or_else(|| BuildError::new("The input cannot be repeated as a feature."))?;
                // Every copied drill lands on the part by itself (`hole_copies`): a copy can
                // meet a different wall, the keyway or an existing hole instead of what its
                // seed met. Up to Next also finds and verifies each copy's own gap.
                if to_next {
                    self.left_out.extend(hole_to_next(s, "Hole", stop, build)?);
                } else {
                    self.left_out.extend(land(s, false, stop, build)?);
                }
                if let Some((position, rotation)) = local_pose {
                    let local = std::mem::replace(s, Solid::Invalid("Missing repeat result.".into()));
                    *s = Solid::Placed { solid: Box::new(local), position, rotation };
                }
            }
            Solid::Boolean { a, tools, .. } => {
                self.prepare(a, hints, stop, build)?;
                for b in tools {
                    self.prepare(b, hints, stop, build)?;
                }
            }
            Solid::Placed { solid, .. }
            | Solid::Rib { solid, .. }
            | Solid::Fillet { solid, .. }
            | Solid::Chamfer { solid, .. }
            | Solid::Hole { solid, .. }
            | Solid::Holes { solid, .. }
            | Solid::Shell { solid, .. }
            | Solid::Pattern { solid, .. }
            | Solid::Mirror { solid, .. } => self.prepare(solid, hints, stop, build)?,
            _ => {}
        }
        if land_row {
            self.left_out.extend(land(s, false, stop, build)?);
        }
        Ok(())
    }

    fn finish(
        &mut self,
        feature: &mut Solid,
        tag: &NodeTag,
        hints: &[Hint],
        build: &mut impl FnMut(&Solid) -> Result<Option<Arc<Mesh>>, BuildError>,
    ) -> Result<(), BuildError> {
        let (source, clicks, edge, opening) = match feature {
            Solid::Fillet { solid, edges, .. } | Solid::Chamfer { solid, edges, .. } => (
                solid,
                edges
                    .iter()
                    .map(|&point| FacePick {
                        point,
                        normal: [0.; 3],
                    })
                    .collect(),
                true,
                false,
            ),
            Solid::Hole { solid, at, .. }
            | Solid::Holes {
                solid, seed: Some(at), ..
            } => (solid, vec![*at], false, false),
            Solid::Shell {
                solid,
                open,
                ..
            } if !open.is_empty() => (solid, open.clone(), false, true),
            _ => return Ok(()),
        };
        let cached = hints.iter().filter(|_| !tag.capture).find(|h| {
            h.item == tag.item
                && h.names == tag.picks
                && h.clicks == clicks
                && h.source.as_ref() == source.as_ref()
        });
        let hint = if let Some(h) = cached {
            h.clone()
        } else {
            let Some(mesh) = build(source)? else {
                if let Some(name) = tag.picks.iter().flatten().next() {
                    if name.faces.iter().any(|f| !source.has_origin(f)) {
                        return Err(BuildError::missing_pick(format!("{} is gone. The saved pick needs a replacement.", name.description)).with_feature(&tag.label));
                    }
                    return Err(BuildError::about_feature(&tag.label, format_args!("could not verify {} on its input.", name.description)));
                }
                return Ok(());
            };

            let mut resolved = clicks.clone();
            let mut names = Vec::new();
            for (i, &click) in clicks.iter().enumerate() {
                let saved = tag.picks.get(i).and_then(Option::as_ref);
                let mut name = if tag.capture {
                    let hit = if edge {
                        mesh.edge_at(tag.edge_hit(i,click.point))
                    } else {
                        mesh.flat_face_at(tag.hit_point(click.point), click.normal)
                    };
                    if saved.is_none() && hit.is_none() {
                        let part = if edge { "edge" } else { "face" };
                        return Err(BuildError::new(format!("The {part} is no longer at the stored point. Pick it again.")));
                    }
                    saved.cloned().or_else(|| {
                        let id = hit? as usize;
                        if edge { mesh.edge_name_at(id,tag.edge_hit(i,click.point)) }
                        else { mesh.face_name(id).cloned() }
                    })
                } else {
                    saved.cloned()
                };
                let mut click = click;
                if tag.capture && tag.prior_hole().is_some() && !edge && !opening {
                    let id = match &name {
                        Some(n) => mesh.pick_index(n,edge,&tag.label)?,
                        None => mesh.flat_face_at(tag.hit_point(click.point),click.normal)
                            .ok_or_else(||BuildError::new("Pick the replacement face again."))? as usize,
                    };
                    let repair = mesh.replacement_entry(id, tag.prior_hole(), click);
                    click = repair.0;
                    self.repaired_hole_entry = Some(repair);
                    resolved[i] = click;
                }
                if let Some(n) = &mut name {
                    // An edge's name is resolved by the one answer Edges also shows (review I3).
                    let id = if edge { mesh.build_edge_index(n, &tag.label, "The saved pick needs a replacement.")? }
                        else { mesh.pick_index(n,edge,&tag.label)? };
                    if tag.capture && edge {
                        if let Some(edge_name) = mesh.edge_name(id) {
                            *n = edge_name;
                        }
                    }
                    if tag.capture && !edge && !opening {
                        if let Some(placed) = mesh.name_at_entry(id,n,click.point) { *n=placed; }
                    }
                    if edge {
                        resolved[i].point = mesh.edge_info[id].middle;
                    } else if let (false, [_, Some(a), Some(b)]) = (opening, tag.picks.as_slice()) {
                        resolved[i]=mesh.hole_between_edges(id,[a,b]).map_err(|err|BuildError::new(format!("{}: {}",tag.label,err.message)))?;
                    } else {
                        resolved[i] = mesh.named_face_pick(n, click, opening)?;
                    }
                }
                names.push(name);
            }
            if !edge && !opening && tag.picks.len()==3 {names.extend_from_slice(&tag.picks[1..]);}
            if tag.capture {
                self.captured.clone_from(&names);
                if !edge && !opening && names.iter().any(Option::is_some) {
                    self.hole_command_input = Some(mesh);
                }
            }
            Hint {
                plane: None,
                item: tag.item,
                source: Arc::new((**source).clone()),
                names,
                clicks,
                resolved,
            }
        };
        match feature {
            Solid::Fillet { edges, .. } | Solid::Chamfer { edges, .. } => {
                for (p, r) in edges.iter_mut().zip(&hint.resolved) {
                    *p = r.point;
                }
            }
            Solid::Hole { at, .. } => *at = hint.resolved[0],
            Solid::Shell { open, .. } => open.clone_from(&hint.resolved),
            Solid::Holes { seed: Some(seed), picks, .. } => {
                let delta = sub(hint.resolved[0].point, seed.point);
                for (i, at) in picks.iter_mut().enumerate() {
                    let move_by = tag.copy_vector(i, delta);
                    at.point = std::array::from_fn(|k| at.point[k] + move_by[k]);
                    at.normal = tag.copy_vector(i, hint.resolved[0].normal);
                }
                *seed = hint.resolved[0];
            }
            _ => {}
        }
        self.hints.push(hint);
        Ok(())
    }
}

/// The Hole row under `s`'s tags and placements, if `s` is one.
fn row(mut s: &Solid) -> Option<&Solid> {
    loop {
        match s {
            Solid::Tagged { solid, .. } | Solid::Placed { solid, .. } => s = solid,
            Solid::Holes { .. } => return Some(s),
            _ => return None,
        }
    }
}

/// Land each entry of the Hole row `s` on its exact stock (`crate::hole_copies`, the one
/// place that decides it): an entry that has nothing to cut is taken out of the row, with its
/// words, and the others are built. Up to Next also finds each entry's depth and checks the
/// exact result, as a cut's Up to Next is checked (N-082). A row of one entry that has nothing
/// to cut, or a row none of whose entries cuts, fails with the first entry's words.
fn land(
    s: &mut Solid,
    to_next: bool,
    stop: &dyn Fn() -> bool,
    build: &mut impl FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError>,
) -> Result<Vec<crate::LeftOutCopy>, BuildError> {
    let mut tag: Option<&mut NodeTag> = None;
    let mut node = &mut *s;
    loop {
        match node {
            Solid::Tagged { tag: t, solid } => { tag = Some(t); node = &mut **solid; }
            Solid::Placed { solid, .. } => node = &mut **solid,
            _ => break,
        }
    }
    let Solid::Holes { solid: stock, shape, diameter, depth, picks, seed, ends, .. } = node else { return Ok(Vec::new()) };
    let label = tag.as_ref().map_or_else(|| "Hole".to_owned(), |t| t.label.clone());
    let refuse = |e: BuildError| if matches!(e.kind, crate::BuildErrorKind::Cancelled) { e } else { BuildError::about_feature(&label, e.message) };
    let mesh = if to_next {
        build(stock, ResolveInput::ExtrusionNext)?
            .ok_or_else(|| BuildError::about_feature(&label, "Up to Next needs an exact body."))?
    } else {
        match build(stock, ResolveInput::Exact) {
            Ok(Some(mesh)) if mesh.exact => mesh,
            Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => return Err(e),
            // Without the exact stock the entries are built as they are.
            _ => return Ok(Vec::new()),
        }
    };
    let along = seed.is_none();
    let radius = *diameter / 2.;
    let window = crate::hole_copies::window(along);
    let count = picks.len();
    let mut keep = vec![true; count];
    let mut found: Vec<Option<f64>> = vec![None; count];
    let mut words: Vec<(usize, crate::LeftOutKind, String)> = Vec::new();
    // Each entry left out as lying in an earlier entry's cut, and that entry.
    let mut lands_on: Vec<(usize, usize)> = Vec::new();
    let mut check = crate::extrusion_end::DrillCheck::default();
    // The stock's exact volume, for measuring a copy's cut (Up to Next's stock is built for
    // its depths, and is measured again only when a copy needs it).
    let mut stock_volume = (!to_next).then_some(mesh.volume);
    // A Hole on a flat face: every entry begins where its seed begins, moved with the
    // pattern (the seed's own face found as a single Hole finds it, then the same offset for
    // each copy), and `hole_copies::begins` says what is there, as the build asks it.
    let (shift, seed_face) = match *seed {
        Some(s) => match mesh.hole_entry(s) {
            Some((_, entry)) => (dot(sub(entry.point, s.point), crate::finish::normal(s)?), Some(entry)),
            // The seed has no face: the build says so in its own words.
            None => return Ok(Vec::new()),
        },
        None => (0., None),
    };
    let seated = !matches!(shape, crate::HoleShape::Straight);
    let seat = match *shape {
        crate::HoleShape::Counterbore { diameter, .. } | crate::HoleShape::Countersink { diameter, .. } => diameter / 2.,
        crate::HoleShape::Straight => radius,
    };
    use crate::hole_copies::{words as said, Landing};
    // Where each kept entry's cut begins and how far it goes, for telling a later entry whose
    // cut lies inside an earlier one's (below).
    let mut extents: Vec<Option<crate::hole_copies::CutExtent>> = vec![None; count];
    // Up to Next: how far the first entry's drill reached, from where it begins: the seed's
    // hole, taken to a copy's place, is that drill moved there.
    let mut seed_reach: Option<f64> = None;
    for (i, &at) in picks.iter().enumerate() {
        crate::mesh_engine::check_cancelled(stop)?;
        let drill = crate::finish::normal(at)?.map(|v| -v);
        let normal = drill.map(|v| -v);
        let begin: crate::P3 = std::array::from_fn(|k| at.point[k] + shift * normal[k]);
        // Where the drill meets the part: along its axis from outside, or at its beginning.
        let (start, lift, on_face) = if along {
            let start = crate::sketch_holes::first_entry(&mesh, at.point, drill).map(|hit| hit.point);
            let lift = start.map(|s| dot(sub(at.point, s), normal));
            // On its face, or under material that the drill reaches from above (N-083): its
            // drill enters material at once and cuts. Otherwise it begins at its stored point.
            (start, lift, lift.is_some_and(|l| l <= window))
        } else {
            match crate::hole_copies::begins(crate::hole_copies::line_hits(&mesh, begin, normal), normal, seed_face) {
                crate::hole_copies::Begins::OnFace(face) => (Some(face.point), Some(0.), true),
                // In the air over a lower face, a pocket, a hole or off the part: it begins
                // there, and what it cuts is measured below.
                crate::hole_copies::Begins::InAir => (Some(begin), None, false),
                // A row of one says so in its own words when it is built.
                crate::hole_copies::Begins::InMaterial if count == 1 && !to_next => continue,
                // Left out, with the reason it has: a drill begun there that would remove
                // nothing (it lands in a hole that is already there) says so; one that would
                // cut begins inside the part.
                crate::hole_copies::Begins::InMaterial => {
                    keep[i] = false;
                    let length = if to_next { None } else { *depth };
                    let off = crate::hole_copies::off_part(&mesh, begin, drill, radius, length);
                    let removes = off || removes_on(stock, &mut stock_volume, crate::hole_copies::drill_solid(&mesh, begin, drill, radius, length), build)?
                        .unwrap_or(true);
                    let (kind, reason) = if removes {
                        said(Landing::Inside { under: crate::hole_copies::face_over(&mesh, begin, normal) })
                    } else {
                        said(Landing::InOpening { wall: crate::hole_copies::wall_around(&mesh, begin, drill, radius), measured: true })
                    };
                    words.push((i, kind, reason));
                    continue;
                }
            }
        };
        // Where its cut begins: on its face, or (in the air, or found along its axis farther
        // than its face) where it was put.
        let from = if on_face { start.unwrap_or(begin) } else { begin };
        let extent = |length: Option<f64>| Some(crate::hole_copies::CutExtent { from, drill, length });
        // A row of one is drilled as before, with its own words for a drill that misses.
        if !to_next && (count == 1 || on_face) {
            extents[i] = extent(*depth);
            continue;
        }
        // A seat needs the face it was put on: a counterbore or countersink in the air is left
        // out, said as off the part when it is.
        if seated && !on_face {
            let off = crate::hole_copies::off_part(&mesh, begin, drill, radius, if to_next { None } else { *depth });
            let (kind, reason) = if off { said(Landing::OffPart) } else {
                said(Landing::Seat(crate::hole_copies::seat_on_face(&mesh, begin, normal, radius, seat, seed_face)))
            };
            keep[i] = false;
            words.push((i, kind, reason));
            continue;
        }
        // Blind or Through All, or Up to Next in the air (a flat-face copy over a lower face,
        // a pocket or a hole): the cut it would make, measured on the stock with the drill
        // that cuts, from where it begins (Up to Next: as far as Through All goes).
        let length = if to_next { None } else { *depth };
        let off = crate::hole_copies::off_part(&mesh, begin, drill, radius, length);
        let removes = if off { Some(false) } else if to_next && (on_face || along && start.is_some()) { None } else {
            // Not measured: the copy is built, and the build says what it removed.
            removes_on(stock, &mut stock_volume, crate::hole_copies::drill_solid(&mesh, begin, drill, radius, length), build)?
        };
        if removes == Some(false) {
            let (kind, reason) = if off { said(Landing::OffPart) } else {
                said(Landing::InOpening { wall: crate::hole_copies::wall_around(&mesh, begin, drill, radius), measured: true })
            };
            keep[i] = false;
            words.push((i, kind, reason));
            continue;
        }
        if !to_next {
            extents[i] = extent(*depth);
            continue;
        }
        let Some(s) = start else {
            if count == 1 { return Err(BuildError::about_feature(&label, "The hole axis no longer meets the body.")); }
            // Measured above: it would cut, but its axis meets no face (it is over a hole
            // narrower than the drill), so Up to Next has nothing to start from (a known limit).
            keep[i] = false;
            let (kind, reason) = said(Landing::NoWall);
            words.push((i, kind, reason));
            continue;
        };
        match crate::extrusion_end::drill_next_depth(&mesh, s, drill, radius, stop, &mut check) {
            // `cutters_at` begins a drill found along its axis at its stored point when no
            // face is there: its end is measured from there. A flat-face entry's depth is
            // from its beginning, on its face or in the air.
            Ok(depth) => {
                let reach = if along && !on_face { depth + lift.unwrap_or(0.) } else { depth };
                found[i] = Some(reach);
                extents[i] = extent(Some(reach));
                if i == 0 { seed_reach = Some(reach + dot(sub(begin, from), normal)); }
            }
            // (d): this drill goes through the part.
            Err(e) if e.message == crate::extrusion_end::NO_VOID && count > 1 => {
                keep[i] = false;
                let off = crate::hole_copies::off_part(&mesh, begin, drill, radius, None);
                let (kind, reason) = if off { said(Landing::OffPart) } else if along && !on_face {
                    // Begun where it was put, over an opening: the seed's hole taken there is
                    // the seed's drill moved, as far as the seed's reached. Measured: if it
                    // removes nothing, the copy is in an opening already there; otherwise it
                    // drills material and finds no void.
                    let cutter = crate::hole_copies::drill_solid(&mesh, begin, drill, radius, seed_reach);
                    match removes_on(stock, &mut stock_volume, cutter, build)? {
                        Some(false) => said(Landing::InOpening { wall: crate::hole_copies::wall_around(&mesh, begin, drill, radius), measured: true }),
                        _ => said(Landing::NoGap),
                    }
                } else { said(Landing::NoGap) };
                words.push((i, kind, reason));
            }
            // It would cut, but where its Up to Next stops cannot be told (a profile that
            // meets a wall again before it clears the first): left out and said, so that
            // it does not fail the copies that cut.
            Err(e) if count > 1 && !matches!(e.kind, crate::BuildErrorKind::Cancelled) => {
                keep[i] = false;
                let (kind, reason) = said(Landing::Unresolved(&e.message));
                words.push((i, kind, reason));
            }
            Err(e) => return Err(refuse(e)),
        }
    }
    // The entries in their order, each cut from the body as it stands after the entries before
    // it: one whose cut removes nothing more is left out and not counted, so that it is the later
    // one (partly overlapping copies both cut). The same cut as an earlier entry's (`same_cut`)
    // is known without measuring; a cut whose box meets no earlier cut's removes what it removes
    // from the stock; any other is measured on the exact body, against the earlier cuts it
    // meets (the others cannot change what it removes).
    let recess = shape.recess(*diameter, None).ok().flatten();
    let widest = recess.map_or(radius, |r| r.mouth.max(r.bottom).max(radius));
    let mut cuts: Vec<(usize, crate::hole_copies::CutExtent, ([f64; 3], [f64; 3]))> = Vec::new();
    for later in 0..count {
        let Some(this) = extents[later].filter(|_| keep[later]) else { continue };
        let this_box = crate::hole_copies::cut_box(&mesh, this, widest);
        let (on, measured) = if let Some(&(j, _, _)) = cuts.iter().find(|(_, e, _)| crate::hole_copies::same_cut(*e, this)) {
            (Some(Some(j)), false)
        } else {
            let near: Vec<usize> = cuts.iter().filter(|(_, _, b)| crate::combination::boxes_meet(*b, this_box, 1e-9)).map(|(j, _, _)| *j).collect();
            if near.is_empty() { (None, false) } else {
                let solids = |set: &[usize]| set.iter().flat_map(|&j| crate::hole_copies::cut_solids(&mesh, extents[j].expect("a kept cut"), radius, recess)).collect::<Vec<_>>();
                let mut volume = |tools: Vec<Solid>| -> Result<Option<f64>, BuildError> {
                    let cut = Solid::Boolean { mode: crate::BoolMode::Difference, a: stock.clone(), tools };
                    match build(&cut, ResolveInput::Exact) {
                        Ok(Some(m)) if m.exact => Ok(Some(m.volume)),
                        Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => Err(e),
                        _ => Ok(None),
                    }
                };
                let nothing_more = |volume: &mut dyn FnMut(Vec<Solid>) -> Result<Option<f64>, BuildError>, set: &[usize]| -> Result<bool, BuildError> {
                    let before = volume(solids(set))?;
                    let mut with = solids(set);
                    with.extend(crate::hole_copies::cut_solids(&mesh, this, radius, recess));
                    let after = volume(with)?;
                    // Not measured: it is built, and the build says what it removed.
                    Ok(matches!((before, after), (Some(b), Some(a)) if crate::combination::same_volume(b, a, true)))
                };
                if nothing_more(&mut volume, &near)? {
                    // Which earlier cut it lies in: the one it meets, or the first that holds it alone.
                    let mut named = None;
                    if near.len() == 1 { named = Some(near[0]); } else {
                        for &j in &near { if nothing_more(&mut volume, &[j])? { named = Some(j); break; } }
                    }
                    (Some(named), true)
                } else { (None, true) }
            }
        };
        match on {
            None => cuts.push((later, this, this_box)),
            Some(earlier) => {
                keep[later] = false;
                let with = earlier.map(|e| if e == 0 { label.clone() } else { format!("Hole copy {}", e + 1) });
                let (kind, reason) = said(Landing::Coincides { with: with.as_deref(), measured });
                words.push((later, kind, reason));
                if let Some(e) = earlier { lands_on.push((later, e)); }
            }
        }
    }
    words.sort_by_key(|(i, _, _)| *i);
    if let Some((_, _, reason)) = words.first().filter(|_| keep.iter().all(|k| !k)) {
        let what = if count == 1 { format!("the drill {reason}") } else { format!("no entry cuts: the first {reason}") };
        return Err(BuildError::about_feature(&label, what));
    }
    let owners: Vec<_> = (0..count).map(|i| tag.as_ref().map_or((0, i as u32), |t| t.entry_owner(i))).collect();
    // A repeater that made nothing has failed (the coordinator's ruling on finding 6): when
    // none of the copies it adds (its slots other than 0) cuts, it fails with the true reason
    // and passes its body on, as a failed row does. Its seed does not count as its copy.
    let hole = tag.as_ref().map_or(0, |t| t.item);
    let repeaters: std::collections::BTreeSet<u64> = owners.iter().map(|(o, _)| *o).filter(|o| *o != hole).collect();
    for repeater in repeaters {
        let copies: Vec<usize> = (0..count).filter(|&i| owners[i].0 == repeater && owners[i].1 != 0).collect();
        if copies.is_empty() || copies.iter().any(|&i| keep[i]) { continue; }
        let (i, _, reason) = words.iter().find(|(i, _, _)| copies.contains(i)).expect("a copy left out has its words");
        let what = if copies.len() == 1 { "its copy".to_owned() } else { format!("none of its {} copies cuts: the first", copies.len()) };
        // The old words name the entry ("Hole copy N"), which the row's tests and demos read.
        return Err(BuildError::new(format!("makes nothing: {what}, Hole copy {}, {reason}", i + 1)));
    }
    let mut left = Vec::with_capacity(words.len());
    for (i, kind, reason) in words {
        let (owner, slot) = owners[i];
        let of = owners.iter().filter(|(o, _)| *o == owner).count() as u32;
        let on = lands_on.iter().find(|(l, _)| *l == i).map(|&(_, e)| owners[e]);
        let measured = reason.ends_with(crate::hole_copies::NOTHING);
        left.push(crate::LeftOutCopy { owner, slot, of, hole: tag.as_ref().map_or(0, |t| t.item), reason, kind, lands_on: on, measured });
    }
    let retain = |list: &mut Vec<FacePick>| { let mut k = keep.iter(); list.retain(|_| *k.next().unwrap()); };
    retain(picks);
    if ends.len() == count { let mut k = keep.iter(); ends.retain(|_| *k.next().unwrap()); }
    if to_next { *ends = found.iter().zip(&keep).filter(|(_, k)| **k).filter_map(|(f, _)| *f).collect(); }
    if let Some(t) = tag { t.retain_entries(&keep); }
    if to_next {
        let output = build(s, ResolveInput::Exact)?
            .ok_or_else(|| BuildError::about_feature(&label, "The exact build could not verify the Up to Next hole."))?;
        check.check(&mesh, &output, stop).map_err(refuse)?;
    }
    Ok(left)
}

/// Whether `cutter`, cut from `stock` on the exact kernel, removes anything (`None`: it could
/// not be measured). `stock_volume` is the stock's exact volume, found the first time it is
/// needed.
fn removes_on(
    stock: &Solid,
    stock_volume: &mut Option<f64>,
    cutter: Solid,
    build: &mut impl FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError>,
) -> Result<Option<bool>, BuildError> {
    if stock_volume.is_none() {
        *stock_volume = match build(stock, ResolveInput::Exact) {
            Ok(Some(m)) if m.exact => Some(m.volume),
            Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => return Err(e),
            _ => Some(f64::NAN),
        };
    }
    let cut = Solid::Boolean { mode: crate::BoolMode::Difference, a: Box::new(stock.clone()), tools: vec![cutter] };
    match build(&cut, ResolveInput::Exact) {
        Ok(Some(after)) if after.exact && stock_volume.is_some_and(f64::is_finite) =>
            Ok(Some(!crate::combination::same_volume(stock_volume.unwrap_or_default(), after.volume, true))),
        Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => Err(e),
        _ => Ok(None),
    }
}

// Walk the feature being repeated, without looking through a whole-body
// copy or into the stock of a different feature: whether it is a Hole Up to Next.
fn is_next(mut seed: &Solid) -> bool {
    loop {
        match seed {
            Solid::Tagged { solid, .. } | Solid::Placed { solid, .. } => seed = solid,
            Solid::DeferredRepeat { solid, repeat, .. } if !repeat.whole_body => seed = solid,
            Solid::HoleToNext(_) => return true,
            _ => return false,
        }
    }
}

/// Give a prepared Hole, or Hole at sketch points, the depth at which each drill leaves the
/// first wall it enters (N-082, N-083), worked out on its exact stock.
fn hole_to_next(
    s: &mut Solid,
    label: &str,
    stop: &dyn Fn() -> bool,
    build: &mut impl FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError>,
) -> Result<Vec<crate::LeftOutCopy>, BuildError> {
    let refuse = |e: BuildError| if matches!(e.kind, crate::BuildErrorKind::Cancelled) { e } else { BuildError::about_feature(label, e.message) };
    if row(s).is_some() { return land(s, true, stop, build); }
    match s {
        Solid::Tagged { tag, solid } => hole_to_next(solid, &tag.label.clone(), stop, build),
        Solid::Placed { solid, .. } => hole_to_next(solid, label, stop, build),
        Solid::Hole { solid, diameter, depth, at, .. } => {
            let mesh = build(solid, ResolveInput::ExtrusionNext)?
                .ok_or_else(|| BuildError::about_feature(label, "Up to Next needs an exact body."))?;
            let (_, start) = mesh.hole_entry(*at)
                .ok_or_else(|| BuildError::about_feature(label, "The face is no longer at the stored point. Pick it again."))?;
            let drill = crate::finish::normal(*at)?.map(|v| -v);
            let mut check = crate::extrusion_end::DrillCheck::default();
            *depth = Some(crate::extrusion_end::drill_next_depth(&mesh, start.point, drill, *diameter / 2., stop, &mut check).map_err(refuse)?);
            let output = build(s, ResolveInput::Exact)?
                .ok_or_else(|| BuildError::about_feature(label, "The exact build could not verify the Up to Next hole."))?;
            check.check(&mesh, &output, stop).map_err(refuse)?;
            Ok(Vec::new())
        }
        _ => Err(BuildError::about_feature(label, "Up to Next is for a Hole.")),
    }
}

#[cfg(test)]
mod replacement_tests {
    use super::*;
    use crate::{Engine, MeshEngine};

    #[test]
    fn a_legacy_face_offset_remembers_the_built_axis_when_its_old_face_is_removed() {
        let mut engine = MeshEngine::new();
        let stock = Solid::Box { size: [60., 10., 40.] }.tagged(NodeTag::new(1, "Plate"));
        let mesh = engine.build(&stock).unwrap();
        let at = FacePick { point: [-11., 5., 8.], normal: [0., 1., 0.] };
        let face = mesh.face_at(at.point, at.normal).unwrap() as usize;
        let mut centre = mesh.face_name(face).unwrap().clone();
        centre.set_offset([0.; 2]);
        let mut tag = NodeTag::new(2, "Bore");
        tag.picks = vec![Some(centre)];
        let hole = Solid::Hole { solid: Box::new(stock), shape: Default::default(), at, diameter: 4., depth: None }.tagged(tag);
        let built = engine.build(&hole).unwrap();
        let (_, stored, axis) = built.resolved_hole_entries().next().expect("remember a version 13 hole");
        assert_eq!(stored, at);
        assert_eq!(axis.point, [0., 5., 0.]);
        let picked = FacePick {point: [18., 5., 7.], ..at};
        assert_eq!(mesh.replacement_entry(face, Some((axis.point, None)), picked), (axis, true));
    }

    #[test]
    fn a_removed_hub_projects_its_axis_onto_the_disc_and_an_outside_entry_uses_the_click() {
        let mut engine = MeshEngine::new();
        let disc = Solid::Cylinder { radius: 40., top_radius: 40., height: 10. };
        let mesh = engine.build(&disc.tagged(NodeTag::new(1, "Disc"))).unwrap();
        let face = mesh.face_info.iter().position(|f| f.normal == Some([0.,1.,0.])).unwrap();
        let top = mesh.face_info[face].middle[1];
        let click = FacePick { point:[12.,top,1.], normal:[0.,1.,0.] };
        for (x, wanted) in [(0., [0.,top,0.]), (50.,click.point)] {
            let entry = mesh.replacement_entry(face,Some(([x,top+20.,0.],None)),click);
            assert_eq!(entry.0.point, wanted);
            assert_eq!(entry.1, x == 0.);
        }
    }
}
