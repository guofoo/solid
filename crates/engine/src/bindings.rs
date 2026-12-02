//! Resolve on the unmodified input, including when the finishing operation itself needs the
//! mesh evaluator. A preview may reuse a resolution only for exactly the same input recipe.
use crate::display::{dot, sub};
use crate::{BuildError, FacePick, Mesh, NodeTag, PickName, Solid};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) struct Hint {
    plane: Option<(crate::FaceGrid,crate::SketchFrame)>,
    item: u64,
    source: Arc<Solid>,
    names: Vec<Option<PickName>>,
    clicks: Vec<FacePick>,
    resolved: Vec<FacePick>,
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
    pub captured: Vec<Option<PickName>>,
    pub repaired_hole_entry: Option<(FacePick, bool)>,
    pub hole_command_input: Option<Arc<Mesh>>,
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

fn index<'a>(names: impl Iterator<Item=(usize,&'a PickName)> + Clone, name: &PickName, label: &str, split_help: &str) -> Result<usize, BuildError> {
    let candidates = || names.clone().filter(|(_,p)| p.faces == name.faces);
    let mut literal = candidates().filter(|(_,p)| name.ends.is_empty() || name.ends == p.ends);
    let hits = (literal.next(),literal.next());
    match hits {
        (Some((i,_)),None) => return Ok(i),
        (None,_) if !name.ends.is_empty() => {
            let boundary = supporting_boundary(name);
            let mut matches = candidates().filter(|(_,p)| boundary.iter().any(|end| !end.is_empty()) && supporting_boundary(p) == boundary);
            if let (Some((i,_)),None) = (matches.next(),matches.next()) { return Ok(i); }
        }
        _ => {}
    }
    let reason = if hits.1.is_some() || name.faces.len() == 1 && candidates().take(2).count() > 1 {
        format!("has split. {split_help}")
    } else { "is gone.".into() };
    Err(BuildError::new(format!("{label}: {} {reason}",name.description)))
}

fn distance_squared(a: crate::P3, b: crate::P3) -> f64 {
    let d = sub(a, b);
    dot(d, d)
}

impl Mesh {
    /// Last successfully resolved entry in the finishing feature's own frame.
    pub fn resolved_hole_entries(&self) -> impl Iterator<Item = (u64, FacePick, FacePick)> + '_ {
        self.resolved.iter().filter_map(|hint| {
            let [Some(name), ..] = hint.names.as_slice() else { return None };
            name.anchor()?;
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
    pub fn face_owner(&self, face: usize) -> Option<u64> {
        let [origin] = self.face_names.get(face)?.as_ref()?.faces.as_slice() else { return None };
        Some(origin.item)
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
            .chain(self.edge_members.iter().map(|(i,p,_)| (*i,p)))
    }

    fn unique_edge_name(&self, edge:usize, name:&PickName) -> Option<PickName> {
        let mut name = name.clone();
        if self.edge_candidates().filter(|(_,p)| p.faces == name.faces).take(2).count() == 1 {
            name.ends.clear();
        }
        (self.named_edge_index(&name).ok()? == edge).then_some(name)
    }

    /// Preserve the clicked member when a corner round joins several edges into a tangent chain.
    pub fn edge_name_at(&self, edge:usize, point:crate::P3) -> Option<PickName> {
        if let Some(name) = self.edge_name(edge) { return Some(name); }
        let (distance,name) = self.edge_members.iter().filter(|(id,_,_)| *id == edge)
            .flat_map(|(_,name,points)| points.windows(2).map(move |p| {
                (distance_squared(point,makepad_csg_brep_model::query::on_segment(point,p[0],p[1])),name)
            })).min_by(|a,b| a.0.total_cmp(&b.0))?;
        if !self.within_rebind_tolerance(distance) { return None; }
        self.unique_edge_name(edge,name)
    }

    fn pick_index(&self,name:&PickName,edge:bool,label:&str) -> Result<usize,BuildError> {
        let help = "Pick the piece you want on the input, then press Use Pick.";
        if edge { index(self.edge_candidates(),name,label,help) }
        else { self.face_index(name, label, help) }
    }

    fn face_index(&self, name: &PickName, label: &str, help: &str) -> Result<usize, BuildError> {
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
        let base = if let Some(local) = name.anchor() {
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
    pub fn prepare(
        &mut self,
        s: &mut Solid,
        hints: &[Hint],
        build: &mut impl FnMut(&Solid, bool) -> Result<Option<Arc<Mesh>>, BuildError>,
    ) -> Result<(), BuildError> {
        match s {
            Solid::OnFace(on) => {
                let key = Arc::as_ptr(&on.source.recipe) as usize;
                let source = if let Some((_, prepared)) = self.sources.get(&key) {
                    prepared.clone()
                } else {
                    let mut input = (*on.source.recipe).clone();
                    self.prepare(&mut input, hints, build)?;
                    let prepared = Arc::new(input);
                    self.sources.insert(key, (on.source.recipe.clone(), prepared.clone()));
                    prepared
                };
                let prior = hints.iter().chain(&self.hints).find(|h| {
                    h.item == on.id
                        && h.source == source
                        && h.names.first().and_then(Option::as_ref) == Some(&on.name)
                        && h.plane
                            .is_some_and(|(grid, frame)| grid == on.grid && frame.plane == on.plane)
                });
                let mut support_mesh = None;
                let frame = if let Some((_, frame)) = prior.and_then(|h| h.plane) {
                    frame
                } else {
                    let mesh = build(&source, true)?.ok_or_else(|| {
                        BuildError::new(format!("{}: could not verify {}.", on.sketch, on.name.description))
                    })?;
                    let normal = if mesh.exact {
                        None
                    } else {
                        Some(source.preview_plane_normal(&on.name).ok_or_else(|| {
                            BuildError::new(format!("{}: could not verify {}.", on.sketch, on.name.description))
                        })?)
                    };
                    support_mesh = Some(mesh.clone());
                    mesh.sketch_plane_with_normal(&on.name, &on.grid, on.plane, normal)
                        .map_err(|e| BuildError::new(format!("{}: {}", on.sketch, e.message)))?
                };
                if prior.is_none() || !self.hints.iter().any(|h| h.item == on.id && h.source == source) {
                    self.hints.push(Hint {
                        item: on.id,
                        source: source.clone(),
                        names: vec![Some(on.name.clone())],
                        clicks: vec![],
                        resolved: vec![],
                        plane: Some((on.grid, frame)),
                    });
                }
                // Resolve driving geometry against the same exact input as the sketch plane.
                let mut profile = None;
                let mut axis_line = None;
                let mut rail = None;
                if on.references.is_some() || matches!(on.usage, crate::SketchPlaneUse::Draw) {
                    let labels = match support_mesh {
                        Some(mesh)=>Some(mesh),
                        None if on.references.is_some()=>build(&source,true)?,
                        None=>build(&source,true).ok().flatten(),
                    };
                    if let Some(mesh) = labels.filter(|m| m.exact) {
                        let edges = mesh.project_edges(&on.name, frame)?;
                        let drawing=matches!(on.usage,crate::SketchPlaneUse::Draw);
                        if drawing {
                            self.sketch_face_fill=Arc::new(mesh.project_face_fill(frame));
                        }
                        if let Some(refs) = &on.references {
                            let solve = || {
                                let g = refs.evaluate(&edges)?;
                                let p = refs.profile(&g)?;
                                Ok((g,p))
                            };
                            let solved = solve().map_err(|e:BuildError| BuildError::new(format!("{}: {}", on.sketch, e.message)));
                            if drawing {
                                match solved {
                                    Ok((g,_)) => self.sketch_geometry = Some(Arc::new(g)),
                                    Err(error) => self.sketch_error = Some(error),
                                }
                            } else {
                                let (g,p) = solved?;
                                profile = Some(p);
                                if matches!(on.usage,crate::SketchPlaneUse::Section{index:1, ref feature} if matches!(feature.as_ref(),Solid::Sweep{..})) {
                                    rail = Some(refs.path_segments(&g)?);
                                }
                                if let Some(id) = refs.axis {
                                    axis_line = g.curves.iter().find(|r| r.0 == id).and_then(|r| r.1.ends())
                                        .and_then(|(a,b)| {
                                            let [a,b] = [a,b].map(|id| g.points.iter().find(|r| r.0 == id).map(|r| r.1));
                                            Some([a?,b?])
                                        });
                                }
                            }
                        }
                        if matches!(on.usage,crate::SketchPlaneUse::Draw) {self.sketch_edges=Arc::new(edges);}
                    } else if on.references.is_some() {
                        return Err(BuildError::new(format!("{}: part references need an exact support body.",on.sketch)));
                    }
                }
                let (position, rotation) =
                    crate::compose_placements(on.source_placement, (frame.position, frame.rotation));
                let frame = crate::SketchFrame {
                    plane: on.plane,
                    position,
                    rotation,
                };
                self.placed_sketch = true;
                *s = match std::mem::take(&mut on.usage) {
                    crate::SketchPlaneUse::Place(mut feature) => {
                        if let Some(profile)=profile {
                            match feature.as_mut() {
                                Solid::Extrude{profile:p,..}|Solid::DraftedExtrude{profile:p,..}|Solid::Revolve{profile:p,..}=>*p=profile,
                                Solid::RevolveAbout{profile:p,axis,..}=>{*p=profile; if let Some(line)=axis_line {*axis=line} }
                                _=>return Err(BuildError::new("This feature cannot use the referenced sketch."))
                            }
                        }
                        Solid::Placed {
                        solid: feature,
                        position,
                        rotation,
                    }},
                    crate::SketchPlaneUse::Draw => {
                        self.sketch_frame = Some(frame);
                        source.as_ref().clone()
                    }
                    crate::SketchPlaneUse::Section { index, mut feature } => {
                        self.prepare(&mut feature, hints, build)?;
                        if let Some(profile)=profile {
                            match feature.as_mut() {
                                Solid::Loft{sections}=>if let Some(s)=sections.get_mut(index){s.profile=profile},
                                Solid::Sweep{profile:p,..} if index==0=>p.profile=profile,
                                Solid::Sweep{path,..} if index == 1 => {
                                    let rail = rail.as_deref().filter(|r| !r.is_empty()).ok_or_else(|| BuildError::new("The sweep path is empty."))?;
                                    path.start = rail[0].0;
                                    path.segments = rail.iter().map(|r| r.1.clone()).collect();
                                }
                                _=>return Err(BuildError::new("This feature has no such sketch section."))
                            }
                        }
                        let slot = match feature.as_mut() {
                            Solid::Loft { sections } => sections.get_mut(index).map(|s| &mut s.frame),
                            Solid::Sweep { profile, .. } if index == 0 => Some(&mut profile.frame),
                            Solid::Sweep { path, .. } if index == 1 => Some(&mut path.frame),
                            _ => None,
                        }
                        .ok_or_else(|| BuildError::new("This feature has no such sketch section."))?;
                        *slot = frame;
                        *feature
                    }
                };
            }
            Solid::Tagged { tag, solid } => {
                self.prepare(solid, hints, build)?;
                if tag.capture || tag.picks.iter().any(Option::is_some) {
                    let before = self.hints.len();
                    self.finish(solid, tag, hints, &mut |s| build(s,false))?;
                    // An unsupported input still needs its original click checked by the mesh command.
                    if tag.capture && self.hints.len() == before { return Ok(()); }
                    tag.capture = false;
                    tag.set_face_hit(None);
                    tag.picks.clear();
                }
            }
            Solid::DeferredRepeat { solid, repeat } => {
                self.prepare(solid, hints, build)?;
                use crate::RepeatOperation::*;
                let matrix = crate::placement_matrix(repeat.position, repeat.rotation);
                let turn = |v| matrix.map(|[x,y,z,_]| dot([x,y,z],v));
                let place = |v| std::array::from_fn(|i| turn(v)[i] + repeat.position[i]);
                let mut lookup = |name: &PickName, feature: &str| -> Result<_, BuildError> {
                    build(solid, false)?.ok_or_else(|| {
                        let reason = if name.faces.iter().any(|face| !solid.has_origin(face)) {
                            format!("{} is gone.", name.description)
                        } else { format!("Could not verify {} on the {feature} input.", name.description) };
                        BuildError::new(reason)
                    })
                };
                let axis_help = "Choose X, Y or Z in Axis, or recreate the pattern with another pick.";
                repeat.operation = match &repeat.operation {
                    AlongEdge { name, spacing, count } => {
                        let mesh = lookup(name, "pattern")?;
                        let i = index(mesh.edge_candidates(), name, "Pattern",
                            "Choose X, Y or Z in Direction, or recreate the pattern with another edge.")?;
                        let direction = mesh.straight_edges.get(i).copied().flatten()
                            .ok_or_else(|| BuildError::new(format!("{} is not a straight edge.", name.description)))?;
                        let delta = turn(direction).map(|x| x * *spacing);
                        Pattern { step: crate::PatternStep::Linear(delta), count: *count }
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
                        let (center, axis) = if name.faces.len() == 1 {
                            let i = mesh.face_index(name, "Pattern", axis_help)?;
                            let round = mesh.round_face(i).ok_or_else(|| BuildError::new(format!("{} has no cylindrical axis.", name.description)))?;
                            (round.center, round.axis)
                        } else {
                            let i = index(mesh.edge_candidates(), name, "Pattern", axis_help)?;
                            let direction = mesh.straight_edges.get(i).copied().flatten()
                                .ok_or_else(|| BuildError::new(format!("{} is not a straight edge.", name.description)))?;
                            (mesh.edge_info[i].middle, direction)
                        };
                        let degrees = angle / f64::from(if *angle == 360. { *count } else { count - 1 });
                        Pattern { step: crate::PatternStep::About { center: place(center), axis: turn(axis), degrees }, count: *count }
                    }
                    operation => operation.clone(),
                };
                let seed = std::mem::replace(&mut **solid, Solid::Invalid("Missing repeat input.".into()));
                *s = repeat.clone().solid(seed).ok_or_else(|| BuildError::new("The input cannot be repeated as a feature."))?;
            }
            Solid::Boolean { a, tools, .. } => {
                self.prepare(a, hints, build)?;
                for b in tools {
                    self.prepare(b, hints, build)?;
                }
            }
            Solid::Placed { solid, .. }
            | Solid::Fillet { solid, .. }
            | Solid::Chamfer { solid, .. }
            | Solid::Hole { solid, .. }
            | Solid::Holes { solid, .. }
            | Solid::Shell { solid, .. }
            | Solid::Pattern { solid, .. }
            | Solid::Mirror { solid, .. } => self.prepare(solid, hints, build)?,
            _ => {}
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
                solid, seed: at, ..
            } => (solid, vec![*at], false, false),
            Solid::Shell {
                solid,
                open: Some(at),
                ..
            } => (solid, vec![*at], false, true),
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
                        return Err(BuildError::new(format!(
                            "{}: {} is gone.",
                            tag.label, name.description
                        )));
                    }
                    return Err(BuildError::new(format!(
                        "{}: could not verify {} on its input.",
                        tag.label, name.description
                    )));
                }
                return Ok(());
            };

            let mut resolved = clicks.clone();
            let mut names = Vec::new();
            for (i, &click) in clicks.iter().enumerate() {
                let saved = tag.picks.get(i).and_then(Option::as_ref);
                let mut name = if tag.capture {
                    let hit = if edge {
                        mesh.edge_at(click.point)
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
                    let id = mesh.pick_index(n,edge,&tag.label)?;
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
                    } else if let [_,Some(a),Some(b)]=tag.picks.as_slice() {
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
            Solid::Hole { at, .. } | Solid::Shell { open: Some(at), .. } => *at = hint.resolved[0],
            Solid::Holes { seed, picks, .. } => {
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

#[cfg(test)]
mod replacement_tests {
    use super::*;
    use crate::{Engine, MeshEngine};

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
