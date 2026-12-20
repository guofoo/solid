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
    /// A finishing row's edges found with an end they were picked at no longer at them
    /// (N-162), said again whenever the hint is reused.
    unheld: Vec<crate::UnheldEnd>,
}

pub(crate) type DrillHits = Vec<(f64, FacePick, bool)>;

#[derive(Clone, Copy)]
pub(crate) enum ResolveInput<'a> {
    Seat(crate::hole_copies::SeatRing, &'a std::cell::Cell<Option<crate::hole_copies::SeatOn>>),
    DrillLines(&'a [FacePick], &'a std::cell::RefCell<Vec<DrillHits>>),
    Exact,
    MaterialVolume(&'a std::cell::Cell<Option<f64>>),
    Facets,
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
    pub projected_miss: f64,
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
    pub hole_counts: Vec<crate::HoleCount>,
    pub unheld_ends: Vec<crate::UnheldEnd>,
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

/// What the one rule asks of a body about its edges (`edge_match::Context`), for `index`.
pub(crate) struct EdgeAsk<'a> {
    makers: Option<&'a crate::Makers>,
    at_end: &'a dyn Fn(usize, &crate::SurfaceName) -> bool,
    whole: &'a dyn Fn(usize) -> bool,
    end_faces: &'a dyn Fn(usize, usize) -> Vec<crate::SurfaceName>,
    others: &'a [&'a PickName],
    /// Filled when the one rule finds the edge: its stored ends no longer at it (N-162).
    unheld: &'a std::cell::RefCell<crate::edge_match::Unheld>,
}

/// An edge of `mesh` by its stored name: the lookup behind [`Mesh::named_edge`] alone.
pub(crate) fn index_of_edge(mesh: &Mesh, name: &PickName, label: &str, help: &str, others: &[&PickName]) -> Result<usize, BuildError> {
    index_of_edge_ends(mesh, name, label, help, others).map(|(i, _)| i)
}

/// [`index_of_edge`], and the faces of the stored ends that no longer stand at the edge found,
/// by kind (`edge_match::unheld`, N-162, N-180): empty unless the one rule found it so.
pub(crate) fn index_of_edge_ends(mesh: &Mesh, name: &PickName, label: &str, help: &str, others: &[&PickName])
    -> Result<(usize, crate::edge_match::Unheld), BuildError> {
    let resolved = mesh.resolve_saved_pick(name);
    let others_owned: Vec<_> = others.iter().map(|o| mesh.resolve_saved_pick(o)).collect();
    let others_refs: Vec<&PickName> = others_owned.iter().map(std::borrow::Cow::as_ref).collect();
    let part = |i: usize| mesh.part_edges.iter().find(|p| p.display_edge == Some(i));
    // The faces met at each end of a display edge, from the part edge it shows.
    let at_end = |i: usize, f: &crate::SurfaceName| part(i).is_some_and(|p| p.corner_faces.iter().flatten().any(|g| g == f));
    let whole = |i: usize| part(i).is_some_and(|p| mesh.whole_rim(p));
    let end_faces = |i: usize, k: usize| part(i).map(|p| p.corner_faces[k].clone()).unwrap_or_default();
    let unheld = std::cell::RefCell::new(crate::edge_match::Unheld::default());
    let ask = EdgeAsk { makers: mesh.makers.as_deref(), at_end: &at_end, whole: &whole, end_faces: &end_faces, others: &others_refs, unheld: &unheld };
    let i = index(mesh.edge_candidates(), &resolved, label, help, Some(ask))?;
    Ok((i, unheld.into_inner()))
}

/// A face (`edge` None) or an edge by its stored name. An edge that its literal name and the
/// older fallbacks do not find is asked of the one rule, N-135 (`edge_match`), with what the
/// body's recipe still makes and the row's other stored edges.
fn index<'a>(names: impl Iterator<Item=(usize,&'a PickName)> + Clone, name: &PickName, label: &str, split_help: &str,
    edge: Option<EdgeAsk>) -> Result<usize, BuildError> {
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
            )).with_feature(label).lost_as(crate::LostAs::Gone));
        }
    }
    if let Some(ask) = edge.filter(|_| name.faces.len() == 2 && name.corner_first().is_none()) {
        use crate::edge_match::{find_pieces, Context, EdgeMatch};
        let same = |a: &[crate::SurfaceName], b: &[crate::SurfaceName]| a == b;
        let cx = Context { same: &same, makers: ask.makers, at_end: ask.at_end,
            others: ask.others, near: None, whole: ask.whole, end_faces: ask.end_faces };
        // How it is lost is carried from here, where the match is decided, with a split's
        // pieces (N-238, N-259): no caller reads it back from the words.
        let (found, pieces) = find_pieces(names.clone(), name, &cx);
        let (words, lost) = match found {
            EdgeMatch::Found(i) => {
                *ask.unheld.borrow_mut() = crate::edge_match::unheld(name, i, &cx);
                return Ok(i);
            }
            EdgeMatch::Split => return Err(BuildError::split_pick(format!("{} {split_help}", found.words(&name.description).unwrap_or_default()))
                .with_feature(label).lost_as(crate::LostAs::Split(pieces.into_iter().map(|e| e as u32).collect()))),
            EdgeMatch::Changed => (found.words(&name.description).unwrap_or_default(), crate::LostAs::Changed),
            other => (other.words(&name.description).unwrap_or_default(), crate::LostAs::Gone),
        };
        return Err(BuildError::missing_pick(format!("{words} {split_help}")).with_feature(label).lost_as(lost));
    }
    let reason = if hits.1.is_some() || name.faces.len() == 1 && candidates().take(2).count() > 1 {
        BuildError::split_pick(format!("{} has split. {split_help}", name.description)).lost_as(crate::LostAs::Split(Vec::new()))
    } else {
        BuildError::missing_pick(format!("{} is gone. {split_help}", name.description)).lost_as(crate::LostAs::Gone)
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
    /// The repeat instances a face lies in (see [`SurfaceName::slots`]).
    pub fn face_copies(&self, face: usize) -> Vec<(u64, u32)> {
        match self.face_names.get(face).and_then(Option::as_ref).map(|n| n.faces.as_slice()) {
            Some([origin]) => origin.slots(),
            _ => vec![],
        }
    }

    /// The repeat instances either side of an edge lies in (see [`SurfaceName::slots`]).
    pub fn edge_copies_at(&self, edge: usize, point: crate::P3) -> Vec<(u64, u32)> {
        let member;
        let name = match self.edge_names.get(edge).and_then(Option::as_ref) {
            Some(name) => name,
            None => match self.edge_name_at(edge, point) { Some(m) => { member = m; &member } None => return vec![] },
        };
        let mut copies: Vec<_> = name.faces.iter().flat_map(|f| f.slots()).collect();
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

    /// The display edges a fillet or a chamfer picked on these edges covers: the edges and every
    /// edge tangent to them, run on to as the finish selector runs on (smalls2 B). Only the
    /// edges themselves for a body built from triangles.
    pub fn tangent_run(&self, edges: &[usize]) -> Vec<usize> {
        let runs: std::collections::BTreeSet<u32> = edges.iter().filter_map(|&e| self.tangent_runs.get(e).copied()).collect();
        let mut all: Vec<usize> = self.tangent_runs.iter().enumerate()
            .filter(|(_, r)| runs.contains(r)).map(|(e, _)| e).collect();
        all.extend(edges.iter().copied().filter(|e| self.tangent_runs.get(*e).is_none()));
        all.sort();
        all.dedup();
        all
    }

    pub fn edge_name(&self, edge: usize) -> Option<PickName> {
        self.unique_edge_name(edge,self.edge_names.get(edge)?.as_ref()?)
    }

    pub(crate) fn edge_candidates(&self) -> impl Iterator<Item=(usize,&PickName)> + Clone {
        self.edge_names.iter().enumerate().filter_map(|(i,p)| Some((i,p.as_ref()?)))

    }

    fn unique_edge_name(&self, edge:usize, name:&PickName) -> Option<PickName> {
        let mut name = name.clone();
        if self.edge_candidates().filter(|(_,p)| p.faces == name.faces).take(2).count() == 1 {
            name.ends.clear();
            name.split_junction = false;
        }
        (self.named_edge_index(&name).ok()? == edge).then_some(name)
    }

    /// A display edge is a single topological member on the exact body.
    pub fn edge_name_at(&self, edge:usize, _point:crate::P3) -> Option<PickName> {
        self.edge_name(edge)
    }

    pub(crate) fn pick_index(&self,name:&PickName,edge:bool,label:&str) -> Result<usize,BuildError> {
        let help = "The saved pick needs a replacement.";
        if edge { index_of_edge(self, name, label, help, &[]) }
        else { self.face_index(name, label, help) }
    }

    /// Normalize a saved pick against this body's `Makers` by the one absent-repeat rule (N-448).
    pub(crate) fn resolve_saved_pick<'a>(&self, name: &'a PickName) -> std::borrow::Cow<'a, PickName> {
        name.for_makers(self.makers.as_deref())
    }

    pub(crate) fn face_index(&self, name: &PickName, label: &str, help: &str) -> Result<usize, BuildError> {
        let name = self.resolve_saved_pick(name);
        index(self.face_names.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?))), &name, label, help, None)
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
            .and_then(|name| self.datum_frame(name).map(|f| f.0))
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
            let (axes, origin) = self.datum_frame(name)?;
            std::array::from_fn(|i| origin[i] + dot(axes[i], local))
        } else if let Some([x,y]) = name.offset() {
            let (centre,u,v) = self.grid_for_name(i,Some(name))?;
            crate::sections::along(centre,u,v,[x,y])
        } else { at.point };
        let height=dot(sub(f.middle,base),normal);
        Some(FacePick {point:std::array::from_fn(|j| base[j]+height*normal[j]), normal})
    }

    pub(crate) fn name_at_entry(&self,_i:usize,name:&PickName,point:crate::P3) -> Option<PickName> {
        let (axes, origin) = self.datum_frame(name)?;
        let d = sub(point,origin);
        let mut name=name.clone();
        name.set_anchor(std::array::from_fn(|j| (0..3).map(|i| axes[i][j]*d[i]).sum()));
        Some(name)
    }

    /// Anchor a new hit, or convert a saved centre-relative Hole on its
    /// original input. A conversion keeps the saved coordinate convention.
    pub fn anchored_hole_entry(&self, name: &PickName, at: FacePick) -> Option<(FacePick, PickName)> {
        let face = self.named_face_index(name).ok()?;
        let entry = self.project_named_entry(face,name,at)?;
        let picked;
        let name = if name.offset().is_some() || name.anchor().is_some() || name.is_centred() {
            name
        } else {
            picked = self.datum_name(name);
            &picked
        };
        Some((entry, self.name_at_entry(face, name, entry.point)?))
    }

    pub(crate) fn replacement_entry(&self, i:usize, previous:Option<(crate::P3, Option<&PickName>)>, click:FacePick) -> (FacePick, bool) {
        let Some((stored, name)) = previous else { return (click, false) };
        let point = name.and_then(|n| {
                let local = n.anchor()?;
                let (axes,origin) = self.datum_frame(n)?;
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
            .ok_or_else(|| BuildError::stale_pick("The named face is no longer flat."))?;
        let p = self.project_named_entry(i, name, at).ok_or_else(|| BuildError::stale_pick("The named face is no longer flat."))?.point;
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
    fn record_drills(&mut self, s: &Solid, omitted: Vec<crate::LeftOutCopy>) {
        if let Some(Solid::Holes { layout, .. }) = row(s) {
            if let Some(count) = layout.count {
                self.hole_counts.retain(|c| c.owner != count.owner);
                self.hole_counts.push(count);
                self.left_out.retain(|c| c.owner != count.owner);
            }
        }
        self.left_out.extend(omitted);
    }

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
                unheld: vec![],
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
        self.prepare_node(s, hints, stop, build)?;
        if !self.to_next && matches!(row(s), Some(Solid::Holes {layout,picks,seed,..}) if layout.needs_placement(*seed,picks)) {
            let omitted = land(s,false,stop,build)?;
            self.record_drills(s,omitted);
        }
        Ok(())
    }

    fn prepare_node(&mut self, s: &mut Solid, hints: &[Hint], stop: &dyn Fn() -> bool,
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
                    SketchPlaneUse::Mirror { source, .. } => self.prepare_node(source, hints, stop, build)?,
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
                let mirror = matches!(usage, SketchPlaneUse::Mirror { .. });
                *s = frame.place_feature(usage)?;
                if mirror || matches!(s, Solid::SketchHoles(_)) {
                    self.prepare_node(s, hints, stop, build)?;
                }
            }
            Solid::HoleToNext(hole) => {
                self.to_next = true;
                self.prepare_node(hole, hints, stop, build)?;
                self.to_next = false;
                let mut hole = std::mem::replace(hole.as_mut(), Solid::Invalid("Missing hole.".into()));
                let omitted = hole_to_next(&mut hole, "Hole", stop, build)?;
                self.record_drills(&hole, omitted);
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
                if let Solid::Holes { solid: stock, .. } = &mut **solid {
                    self.prepare(stock, hints, stop, build)?;
                } else {
                    self.prepare_node(solid, hints, stop, build)?;
                }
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
                        tag.instance_kinds = vec![(tag.item, crate::RepeatName { label: tag.label.clone(), kind: tag.repeat })];
                    }
                }
                if let Some(legacy) = tag.legacy.take() {
                    legacy.observe(solid, &tag.picks, |source| build(source, ResolveInput::Exact).ok().flatten());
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
                self.prepare_node(solid, hints, stop, build)?;
                if matches!(row(solid), Some(Solid::Holes {layout,..}) if layout.count.is_none()) {
                    let omitted = land(solid, to_next, stop, build)?;
                    self.record_drills(solid, omitted);
                }
                use crate::RepeatOperation::*;
                let local_pose = repeat.take_attached_pose(solid);
                let matrix = crate::placement_matrix(repeat.position, repeat.rotation);
                let turn = |v| matrix.map(|[x,y,z,_]| dot([x,y,z],v));
                let place = |v| std::array::from_fn::<_, 3, _>(|i| turn(v)[i] + repeat.position[i]);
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
                        let normal = turn(face.normal.ok_or_else(|| BuildError::stale_pick(format!("{} is no longer flat.", name.description)))?);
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
                let seed = std::mem::replace(&mut **solid, Solid::Invalid("Missing repeat input.".into()));
                let drilled = matches!(crate::Repeat::seed_feature(&seed), Solid::Hole { .. } | Solid::Holes { .. });
                let passed_body = (!repeat.whole_body && drilled).then(|| repeat.place(seed.clone()));
                *s = repeat.clone().resolved(seed, *owner).ok_or_else(|| BuildError::new("The input cannot be repeated as a feature."))?;
                // Every copied drill lands on the part by itself (`hole_copies`): a copy can
                // meet a different wall, the keyway or an existing hole instead of what its
                // seed met. Up to Next also finds and verifies each copy's own gap.
                let omitted = if to_next { hole_to_next(s, "Hole", stop, build)? } else { land(s, false, stop, build)? };
                if let Some(body) = passed_body {
                    let mut node = &mut *s;
                    while let Solid::Tagged { solid, .. } | Solid::Placed { solid, .. } = node { node = solid; }
                    if let Solid::Holes { layout, .. } = node {
                        if layout.cuts.iter().all(|(i, _)| layout.slots[*i] == 0) {
                            layout.passed_body = Some(Arc::new(body));
                        }
                    }
                }
                self.record_drills(s, omitted);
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
            Solid::Holes { solid, layout, seed, picks, .. } => {
                self.prepare(solid, hints, stop, build)?;
                land_row = layout.needs_placement(*seed,picks) && layout.count.is_none() && !self.to_next;
            }
            Solid::Placed { solid, .. } => self.prepare_node(solid,hints,stop,build)?,
            Solid::Rib { solid, .. }
            | Solid::Fillet { solid, .. }
            | Solid::Chamfer { solid, .. }
            | Solid::Hole { solid, .. }
            | Solid::Shell { solid, .. }
            | Solid::Pattern { solid, .. }
            | Solid::Mirror { solid, .. } => self.prepare(solid, hints, stop, build)?,
            _ => {}
        }
        if land_row {
            let omitted = land(s, false, stop, build)?;
            self.record_drills(s, omitted);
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
            let mut unheld = Vec::new();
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
                        return Err(BuildError::stale_pick(format!("The {part} is no longer at the stored point. Pick it again.")));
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
                            .ok_or_else(||BuildError::stale_pick("Pick the replacement face again."))? as usize,
                    };
                    let repair = mesh.replacement_entry(id, tag.prior_hole(), click);
                    click = repair.0;
                    self.repaired_hole_entry = Some(repair);
                    resolved[i] = click;
                }
                if let Some(n) = &mut name {
                    // An edge's name is resolved by the one answer Edges also shows (review I3).
                    let id = if edge {
                        let others: Vec<&PickName> = tag.picks.iter().flatten().collect();
                        let id = mesh.require_finish_edge(n, click.point, &tag.label, &others)?;
                        // Found with an end it was picked at no longer at it: the row says so (N-162).
                        if let Some(end) = mesh.unheld_end(n, &others) {
                            unheld.push(crate::UnheldEnd { owner: tag.item, ..end });
                        }
                        id
                    } else {
                        mesh.pick_index(n, edge, &tag.label)?
                    };
                    if tag.capture && edge {
                        if let Some(edge_name) = mesh.edge_name(id) {
                            *n = edge_name;
                        }
                    }
                    if tag.capture && !edge && !opening {
                        if let Some(placed) = mesh.name_at_entry(id,&mesh.datum_name(n),click.point) { *n=placed; }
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
                unheld,
            }
        };
        for end in &hint.unheld {
            if !self.unheld_ends.iter().any(|u| u.owner == end.owner && u.name == end.name) { self.unheld_ends.push(end.clone()); }
        }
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
pub(crate) fn row(mut s: &Solid) -> Option<&Solid> {
    loop {
        match s {
            Solid::Tagged { solid, .. } | Solid::Placed { solid, .. } => s = solid,
            Solid::Holes { .. } => return Some(s),
            _ => return None,
        }
    }
}

type Resolve<'a> = dyn FnMut(&Solid, ResolveInput) -> Result<Option<Arc<Mesh>>, BuildError> + 'a;

struct KeptDrill {
    location: String,
    tools: Vec<Solid>,
    index: usize,
    extent: crate::hole_copies::CutExtent,
    bounds: (crate::P3, crate::P3),
}

struct HoleRow<'a> {
    stock: &'a Solid,
    mesh: &'a Mesh,
    radius: f64,
    recess: Option<crate::hole_shape::Recess>,
    depth: Option<f64>,
    to_next: bool,
    check: crate::extrusion_end::DrillCheck,
    kept: Vec<KeptDrill>,
}

/// The moved axis and the seed surface it originally belonged to. Only points
/// authored on the Hole's sketch resolve their own entry surface (N-083).
struct Candidate<'a> {
    own_sketch_point: bool,
    location: String,
    round_seed: Option<FacePick>,
    index: usize,
    at: FacePick,
    hits: &'a DrillHits,
    support: Option<FacePick>,
    origin: DrillOrigin,
    seed_reach: Option<f64>,
}

#[derive(PartialEq)]
enum DrillOrigin {
    SketchPoint,
    Original,
    Moved,
}

struct Omission {
    kind: crate::LeftOutKind,
    reason: String,
    earlier: Option<usize>,
    proof: Option<crate::hole_copies::CutProof>,
    measured: bool,
}

impl Omission {
    fn for_landing(landing: crate::hole_copies::Landing<'_>, earlier: Option<usize>) -> Self {
        use crate::hole_copies::{self as holes, CutProof, Landing};
        let proof = match landing {
            Landing::Coincides { proof, .. } => Some(proof),
            _ => None,
        };
        let measured = matches!(
            landing,
            Landing::InOpening { measured: true, .. } | Landing::Coincides { proof: CutProof::Measured, .. }
        );
        let (kind, reason) = holes::words(landing);
        Self { kind, reason, earlier, proof, measured }
    }
}

impl HoleRow<'_> {
    /// Place one nominal drill. Every subsequent cutter, count and omission uses this answer.
    fn place_drill(
        &mut self,
        candidate: Candidate<'_>,
        labels: &[String],
        stop: &dyn Fn() -> bool,
        build: &mut Resolve<'_>,
    ) -> Result<Result<crate::hole_copies::Drill, Omission>, BuildError> {
        use crate::hole_copies::{self as holes, Begins, Landing, SeatOn};
        let Candidate {
            index,
            location,
            own_sketch_point,
            round_seed,
            at,
            hits,
            support,
            origin,
            seed_reach,
        } = candidate;
        let omit = |landing| Ok(Err(Omission::for_landing(landing, None)));
        let n = crate::finish::normal(at)?;
        let drill = n.map(|v| -v);
        let curved_seat = self.recess.is_some() && round_seed.is_some();
        let mut entry = holes::begins(
            hits.iter().map(|&(t, f, _)| (t, f)),
            at.point,
            n,
            if curved_seat { None } else { support },
        );
        if curved_seat {
            // An intersection on the curved surface is solved to ROUND_ENTRY_MM.
            // Another patch on the seed's tangent plane cannot move a round entry.
            if let Some((_, face, _)) = hits
                .iter()
                .filter(|(t, f, planar)| !planar && dot(f.normal, n) > 0. && t.abs() <= holes::ROUND_ENTRY_MM)
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
            {
                entry = Begins::OnFace(*face);
            }
        }
        // The Hole's own sketch points have already found their individual surfaces.
        // Refine the intentionally lifted point on a curved face before repeating it.
        if origin == DrillOrigin::SketchPoint && !matches!(entry, Begins::OnFace(_)) {
            if let Some((_, face, _)) = hits
                .iter()
                .filter(|(_, f, _)| dot(f.normal, n) > 0.)
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .filter(|(t, _, _)| t.abs() <= holes::along_window())
            {
                entry = Begins::OnFace(*face);
            }
        }
        let face = match entry {
            Begins::OnFace(face) => Some(face),
            _ => None,
        };
        let from = face.map_or(at.point, |f| f.point);
        let length = if self.to_next { None } else { self.depth };
        let widest = self.recess.map_or(self.radius, |s| s.mouth);
        if holes::off_part(self.mesh, from, drill, widest, length) {
            return omit(if own_sketch_point {
                Landing::PointOffPart
            } else {
                Landing::OffPart
            });
        }
        if matches!(entry, Begins::InMaterial) && !(curved_seat && origin == DrillOrigin::Moved) {
            if !removes_material(
                self.stock,
                &[holes::drill_solid(self.mesh, from, drill, self.radius, length)],
                build,
            )? {
                return omit(Landing::InOpening {
                    wall: holes::wall_around(self.mesh, from, drill, self.radius),
                    measured: true,
                });
            }
            return omit(Landing::Inside {
                under: holes::face_over(self.mesh, from, n),
            });
        }
        // A designer can place a seed directly on a face with its seat breaking
        // the edge. The whole-seat rule applies to moved copies and to entries in air.
        if let Some(seat) = self
            .recess
            .filter(|_| origin == DrillOrigin::Moved || face.is_none())
        {
            let ring = holes::SeatRing {
                round_seed,
                center: if round_seed.is_some() { at.point } else { from },
                axis: n,
                plane_normal: face.map(|f| f.normal),
                shaft: self.radius,
                mouth: seat.mouth,
            };
            let coverage = match if round_seed.is_some() {
                None
            } else {
                holes::seat_on_face(self.mesh, ring)
            } {
                Some(answer) => answer,
                None => {
                    let answer = std::cell::Cell::new(None);
                    build(self.stock, ResolveInput::Seat(ring, &answer))?;
                    let Some(answer) = answer.get() else {
                        return omit(Landing::Seat(SeatOn::Unverified));
                    };
                    answer
                }
            };
            if coverage != SeatOn::Whole || (round_seed.is_none() && face.is_none()) {
                return omit(match (entry, coverage) {
                    (Begins::InMaterial, SeatOn::RoundLevel(depth)) if depth > 0. => Landing::InsideRound(depth),
                    _ => Landing::Seat(coverage),
                });
            }
        }
        if face.is_none() {
            let tool = holes::drill_solid(self.mesh, from, drill, self.radius, length);
            if !removes_material(self.stock, &[tool], build)? {
                return omit(Landing::InOpening {
                    wall: holes::wall_around(self.mesh, from, drill, self.radius),
                    measured: true,
                });
            }
        }
        if self.to_next && origin == DrillOrigin::SketchPoint && hits.is_empty() {
            return omit(Landing::NoWall);
        }
        let mut next_check = crate::extrusion_end::DrillCheck::default();
        let reach = if self.to_next {
            // For a drill over air the depth includes the air ahead of its mouth.
            match crate::extrusion_end::drill_next_depth(
                self.mesh,
                from,
                drill,
                self.radius,
                stop,
                &mut next_check,
            ) {
                Ok(d) => Some(d),
                Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => return Err(e),
                Err(e) if e.message == crate::extrusion_end::NO_VOID => {
                    if face.is_none() {
                        let tool = holes::drill_solid(self.mesh, from, drill, self.radius, seed_reach);
                        if !removes_material(self.stock, &[tool], build)? {
                            return omit(Landing::InOpening {
                                wall: holes::wall_around(self.mesh, from, drill, self.radius),
                                measured: true,
                            });
                        }
                    }
                    return omit(Landing::NoGap);
                }
                Err(e) => return omit(Landing::Unresolved(&e.message)),
            }
        } else {
            self.depth
        };
        let clearance = face.map_or(0., |f| {
            let tangent = crate::display::cross(f.normal, n);
            let lean = dot(tangent, tangent).sqrt();
            if lean == 0. {
                0.
            } else {
                self.radius * lean / dot(f.normal, n) + holes::LEAN_CLEARANCE
            }
        });
        let extent = holes::CutExtent {
            from,
            drill,
            length: reach,
            clearance,
        };
        // Compare the moved drills over their full length. A crossing of distinct
        // axes at just one end is not a pair of indistinguishable bores.
        let reach_mm = reach.unwrap_or_else(|| holes::through_length(self.mesh, from, drill));
        for earlier in &self.kept {
            let before = earlier.extent;
            let delta = sub(from, before.from);
            let other_length = before.length.unwrap_or(reach_mm);
            let tip = std::array::from_fn(|i| {
                delta[i] + (reach_mm - other_length) * drill[i] + other_length * (drill[i] - before.drill[i])
            });
            let distance = dot(delta, delta).max(dot(tip, tip)).sqrt();
            let turn = sub(drill, before.drill);
            let rim_displacement = widest * dot(turn, turn).sqrt();
            // A measured face normal and its rotated or mirrored image accumulate
            // roundoff across the tool. Only a separation larger than that local
            // arithmetic error establishes two distinct drills. Below it the
            // usual containment/bound/measurement still decides the cut.
            let roundoff = 64. * f64::EPSILON * (widest + reach_mm).max(1.);
            if distance > roundoff && distance + rim_displacement < holes::BORE_SEPARATION_MM {
                return omit(Landing::Close {
                    distance,
                    previous: &earlier.location,
                });
            }
        }
        let parts = holes::cut_tools(self.mesh, extent, self.radius, self.recess)?;
        let bounds = holes::cut_box(&parts);
        let tools = parts.iter().map(|p| p.solid()).collect::<Vec<_>>();
        if let Some((earlier, proof)) = self.overlap(extent, bounds, &tools, stop, build)? {
            let landing = Landing::Coincides {
                with: earlier.map(|i| labels[i].as_str()),
                proof,
            };
            return Ok(Err(Omission::for_landing(landing, earlier)));
        }
        self.check.include(next_check);
        self.kept.push(KeptDrill {
            location,
            index,
            extent,
            bounds,
            tools,
        });
        Ok(Ok(holes::Drill {
            at: FacePick {
                point: from,
                normal: n,
            },
            clearance,
            length: reach.unwrap_or_else(|| holes::through_length(self.mesh, from, drill)),
        }))
    }

    fn overlap(
        &self,
        this: crate::hole_copies::CutExtent,
        bounds: (crate::P3, crate::P3),
        tools: &[Solid],
        stop: &dyn Fn() -> bool,
        build: &mut Resolve<'_>,
    ) -> Result<Option<(Option<usize>, crate::hole_copies::CutProof)>, BuildError> {
        use crate::hole_copies as holes;
        let near: Vec<_> =
            self.kept.iter().filter(|d| crate::combination::boxes_meet(d.bounds, bounds, 0.)).collect();
        if near.is_empty() {
            return Ok(None);
        }
        for d in &near {
            let bound = holes::additional_volume_bound(self.mesh, d.extent, this, self.radius, self.recess);
            if bound < crate::combination::COUNTED_MM3 {
                let proof = if bound == 0. { holes::CutProof::Contained } else { holes::CutProof::Bounded };
                return Ok(Some((Some(d.index), proof)));
            }
        }
        let mut unchanged = |near: &[&KeptDrill]| -> Result<bool, BuildError> {
            if let Some(cuts_material) = holes::parallel_removes_material(
                self.mesh,
                near.iter().map(|d| d.extent),
                this,
                self.radius,
                self.recess,
                stop,
            ) {
                return Ok(!cuts_material);
            }
            // The stock as it stands when this drill is drilled, every earlier drill near it
            // cut together, measured on its section. A Boolean of the stock less those drills
            // can leave the kernel without a body (a drill tangent to a pocket's wall), and the
            // triangles then answer "nothing" for a drill that cuts (review R's fourth read).
            let prior = near.iter().map(|d| d.extent).collect::<Vec<_>>();
            if let Some(volume) = holes::section::removed_volume(self.mesh, &prior, this, self.radius, self.recess, stop) {
                return Ok(volume < crate::combination::COUNTED_MM3);
            }
            let earlier = near.iter().flat_map(|d| d.tools.iter().cloned()).collect::<Vec<_>>();
            let prior = Solid::Boolean {
                mode: crate::BoolMode::Difference,
                a: Box::new(self.stock.clone()),
                tools: earlier,
            };
            Ok(!removes_material(&prior, tools, build)?)
        };
        if !unchanged(&near)? {
            return Ok(None);
        }
        let mut named = None;
        for d in &near {
            if near.len() == 1 || unchanged(std::slice::from_ref(d))? {
                named = Some(d.index);
                break;
            }
        }
        Ok(Some((named, holes::CutProof::Measured)))
    }
}

fn land(
    s: &mut Solid,
    to_next: bool,
    stop: &dyn Fn() -> bool,
    build: &mut Resolve<'_>,
) -> Result<Vec<crate::LeftOutCopy>, BuildError> {
    use crate::hole_copies as holes;
    let mut tag = None;
    let mut node = &mut *s;
    loop {
        match node {
            Solid::Tagged { tag: t, solid } => {
                tag = Some(&**t);
                node = solid;
            }
            Solid::Placed { solid, .. } => node = solid,
            _ => break,
        }
    }
    let Solid::Holes {
        layout,
        solid: stock,
        shape,
        diameter,
        depth,
        picks,
        seed,
        ends,
    } = node
    else {
        return Ok(Vec::new());
    };
    if layout.count.is_some() && !to_next {
        return Ok(layout.left_out.clone());
    }
    let label = tag.map_or("Hole", |t| &*t.label).to_owned();
    let label = label.as_str();
    let hole = tag.map_or(0, |t| t.item);
    let count = picks.len();
    if !(1..=4096).contains(&count) {
        return Err(BuildError::new("A Hole row needs 1 to 4096 entries."));
    }
    let mesh = build(
        stock,
        if to_next {
            ResolveInput::ExtrusionNext
        } else {
            ResolveInput::Bounds
        },
    )?
    .ok_or_else(|| BuildError::about_feature(label, "could not verify the stock for the hole row"))?;
    let supports = !layout.supports.is_empty();
    let mut axes = picks.clone();
    for pick in &mut axes {
        pick.normal = crate::finish::normal(*pick)?;
    }
    // Resolve a remembered seed and all its copy axes against the same trimmed
    // surfaces. A near-rim click can lie beyond the display cap's inscribed polygon.
    let anchor = seed.filter(|_| !supports);
    if let Some(mut anchor) = anchor {
        anchor.normal = crate::finish::normal(anchor)?;
        axes.push(anchor);
    }
    let has_round_face = mesh.face_info.iter().any(|f| f.normal.is_none());
    let round_seat = !mesh.exact
        && has_round_face
        && *shape != crate::HoleShape::Straight
        && axes.iter().any(|at| {
            mesh.face_at(at.point, at.normal)
                .is_some_and(|id| mesh.face_info[id as usize].normal.is_none())
        });
    let mut lines = if has_round_face && (mesh.exact || round_seat) {
        let lines = std::cell::RefCell::default();
        build(stock, ResolveInput::DrillLines(&axes, &lines))?;
        lines.into_inner()
    } else {
        axes.iter()
            .map(|at| {
                holes::line_hits(&mesh, at.point, at.normal)
                    .into_iter()
                    .map(|(t, f)| (t, f, true))
                    .collect()
            })
            .collect()
    };
    let mut common_round = None;
    let common = if anchor.is_some() {
        let at = axes.pop().unwrap();
        let crossings = lines.pop().unwrap();
        let front = crossings
            .iter()
            .filter(|(_, face, _)| dot(face.normal, at.normal) > 0.)
            .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
        let Some(&(shift, face, planar)) = front.filter(|(t, _, _)| {
            t.abs() <= crate::finish::DRILL_AXIAL_TOLERANCE
                || (*t > 0.
                    && *t <= crate::finish::DRILL_INSIDE_TOLERANCE
                    && !crossings
                        .iter()
                        .any(|(s, f, _)| *s >= 0. && s <= t && dot(f.normal, at.normal) < 0.))
        }) else {
            return Err(BuildError::stale_pick("The face is no longer at the stored point. Pick it again.").with_feature(label));
        };
        for (axis, hits) in axes.iter_mut().zip(&mut lines) {
            for (p, n) in axis.point.iter_mut().zip(axis.normal) {
                *p += shift * n;
            }
            for (t, _, _) in hits {
                *t -= shift;
            }
        }
        if !planar {
            common_round = Some(FacePick {
                point: face.point,
                normal: at.normal,
            });
        }
        Some(face)
    } else {
        None
    };
    let paths = tag.map_or(&[][..], |t| &t.hole_instances[..]);
    let owner = paths.first().and_then(|p| p.last()).map_or(hole, |(id, _)| *id);
    let repeated = !layout.slots.is_empty();
    // An explicitly specified engine cutter array has no feature to own an
    // omission. Report an invalid entry to its caller at the original ordinal.
    let explicit = !repeated && tag.is_none() && layout.points.is_empty() && seed.is_some();
    let slot = |i: usize| {
        layout
            .slots
            .get(i)
            .copied()
            .or_else(|| paths.get(i)?.last().map(|p| p.1))
            .unwrap_or(i as u32)
    };
    // Each entry as its notices name it (copysay1): from where it stands in each row it lies in,
    // by the same match as a pick's words. An explicit array, which no feature owns, is a row of
    // drills in the order given, counted as a pattern in one direction counts its copies; a
    // repeat the document did not tag has no kind, and its copies are said without a number.
    let kinds = tag.map_or(&[][..], |t| &t.instance_kinds[..]);
    let untagged = |kind| crate::RepeatName { label: String::new(), kind };
    let name_of = |item: u64| kinds.iter().find(|(id, _)| *id == item).map_or_else(|| untagged(crate::RepeatKind::Uncounted), |(_, n)| n.clone());
    let names: Vec<crate::EntryName> = (0..count)
        .map(|i| match paths.get(i) {
            Some(path) => crate::EntryName::new(label, path.iter().map(|&(item, slot)| (name_of(item), slot))),
            None if explicit => crate::EntryName::new(label, [(untagged(crate::RepeatKind::LinearRow), i as u32)]),
            None if repeated => crate::EntryName::new(label, [(untagged(crate::RepeatKind::Uncounted), slot(i))]),
            None => crate::EntryName::new(label, []),
        })
        .collect();
    let labels: Vec<String> = names.iter().map(crate::EntryName::inside).collect();
    let mut row = HoleRow {
        stock,
        mesh: &mesh,
        radius: *diameter / 2.,
        recess: shape.recess(*diameter, *depth)?,
        depth: *depth,
        to_next,
        check: Default::default(),
        kept: Vec::new(),
    };
    let mut left = Vec::new();
    let mut cuts = Vec::new();
    let mut round_seeds = Vec::new();
    let mut next_supports = Vec::new();
    let prior_ends = std::mem::take(ends);
    for (i, (&at, hits)) in axes.iter().zip(&lines).enumerate() {
        crate::mesh_engine::check_cancelled(stop)?;
        let support = layout.supports.get(i).copied().unwrap_or(common);
        let seed_reach = prior_ends
            .get(i)
            .copied()
            .or_else(|| cuts.first().map(|(_, d): &(_, holes::Drill)| d.length));
        picks[i] = at;
        let original = layout
            .originals
            .get(i)
            .copied()
            .unwrap_or(!repeated && (!explicit || i == 0));
        let origin = if !repeated && seed.is_none() {
            DrillOrigin::SketchPoint
        } else if original {
            DrillOrigin::Original
        } else {
            DrillOrigin::Moved
        };
        let mut round_seed = layout.round_seeds.get(i).copied().unwrap_or(common_round);
        if origin != DrillOrigin::Moved {
            let entry_window = if !layout.points.is_empty() {
                holes::along_window()
            } else {
                holes::ROUND_ENTRY_MM
            };
            if let Some((_, f, planar)) = hits
                .iter()
                .filter(|(t, f, _)| dot(f.normal, at.normal) > 0. && t.abs() <= entry_window)
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
            {
                round_seed = (!planar).then_some(FacePick {
                    point: f.point,
                    normal: at.normal,
                });
            }
        }
        round_seeds.push(round_seed);
        let location = labels[i].clone();
        let candidate = Candidate {
            index: i,
            own_sketch_point: layout.sketch_points && original,
            location,
            round_seed,
            at,
            hits,
            support,
            origin,
            seed_reach,
        };
        match row.place_drill(candidate, &labels, stop, build)? {
            Ok(drill) => {
                picks[i] = drill.at;
                cuts.push((i, drill));
                next_supports.push(
                    hits.iter()
                        .filter(|(_, f, planar)| *planar && dot(f.normal, at.normal) > 0.)
                        .find(|(_, f, _)| {
                            dot(sub(f.point, drill.at.point), at.normal).abs()
                                <= holes::plane_tolerance(f.point, drill.at.point, at.normal)
                        })
                        .map(|(_, f, _)| *f)
                        .or(support),
                );
                ends.push(drill.length);
            }
            Err(Omission {
                kind,
                reason,
                earlier,
                proof,
                measured,
            }) => {
                if explicit && kind == crate::LeftOutKind::OffPart {
                    return Err(crate::finish::copy_misses(&names[i]));
                }
                next_supports.push(support);
                ends.push(seed_reach.unwrap_or_default());
                left.push(crate::LeftOutCopy {
                    owner,
                    slot: slot(i),
                    of: count as u32,
                    point: if repeated {
                        layout.points.get(i).copied().flatten()
                    } else {
                        None
                    },
                    seed_positions: paths
                        .get(i)
                        .into_iter()
                        .flatten()
                        .copied()
                        .filter(|(id, _)| *id != hole && *id != owner)
                        .collect(),
                    name: names[i].clone(),
                    hole,
                    kind,
                    proof,
                    lands_on: earlier.map(|j| (owner, slot(j))),
                    measured,
                    reason,
                });
            }
        }
    }
    let report = crate::HoleCount {
        owner,
        cut: cuts.len() as u32,
        of: count as u32,
    };
    let failed = |mut e: BuildError, left| {
        e.hole_failure = Some(Box::new((report, left)));
        e
    };
    if cuts.is_empty() && !repeated && !(layout.sketch_points && count > 1) {
        let reason = &left[0].reason;
        if count == 1 && !repeated && left[0].kind == crate::LeftOutKind::NoGap {
            return Err(failed(
                BuildError::about_feature(label, crate::extrusion_end::NO_VOID),
                left,
            ));
        }
        return Err(failed(
            BuildError::about_feature(
                label,
                if count == 1 {
                    format!("the drill {reason}")
                } else {
                    format!("no entry cuts: the first {reason}")
                },
            ),
            left,
        ));
    }
    let check = row.check;
    layout.entries = crate::BuiltHoleRow {
        entries: if explicit { count } else { cuts.len() },
        all_coincide: explicit
            && count > 1
            && cuts.len() == 1
            && left.iter().all(|c| c.kind == crate::LeftOutKind::Coincides),
    };
    layout.count = Some(report);
    layout.left_out.clone_from(&left);
    layout.round_seeds = round_seeds;
    layout.supports = next_supports;
    layout.cuts = cuts;
    if let Some(s) = common {
        *seed = Some(s);
    }
    if !to_next {
        ends.clear();
    }
    if to_next && report.cut > 0 {
        let output = build(s, ResolveInput::Exact)?.ok_or_else(|| {
            BuildError::about_feature(label, "The exact build could not verify the Up to Next hole.")
        })?;
        check
            .check(&mesh, &output, stop)
            .map_err(|e| e.with_feature(label))?;
    }
    Ok(left)
}

/// Measure the material inside this cutter on the stock left by earlier drills.
fn removes_material(stock: &Solid, tools: &[Solid], build: &mut Resolve<'_>) -> Result<bool, BuildError> {
    let (first, rest) = tools.split_first().expect("a drill has a shaft");
    let cutter = if rest.is_empty() {
        first.clone()
    } else {
        Solid::Boolean { mode: crate::BoolMode::Union, a: Box::new(first.clone()), tools: rest.to_vec() }
    };
    let within =
        Solid::Boolean { mode: crate::BoolMode::Intersection, a: Box::new(stock.clone()), tools: vec![cutter] };
    let volume = std::cell::Cell::new(None);
    build(&within, ResolveInput::MaterialVolume(&volume))?;
    if let Some(v) = volume.get() {
        return Ok(v >= crate::combination::COUNTED_MM3);
    }
    // Some empty intersections cannot be evaluated as a body. Measure the
    // difference on matching representations. Never count an unavailable measure.
    let cut =
        Solid::Boolean { mode: crate::BoolMode::Difference, a: Box::new(stock.clone()), tools: tools.to_vec() };
    for representation in [ResolveInput::Exact, ResolveInput::Facets] {
        let mut volume = |s| match build(s, representation) {
            Ok(mesh) => Ok(mesh.map(|m| m.volume)),
            Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => Err(e),
            Err(_) => Ok(None),
        };
        if let (Some(before), Some(after)) = (volume(stock)?, volume(&cut)?) {
            let removed = before - after;
            if removed >= -crate::combination::COUNTED_MM3 {
                return Ok(removed >= crate::combination::COUNTED_MM3);
            }
        }
    }
    Err(BuildError::new("The material removed by this drill could not be measured."))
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
                .ok_or_else(|| BuildError::stale_pick("The face is no longer at the stored point. Pick it again.").with_feature(label))?;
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
