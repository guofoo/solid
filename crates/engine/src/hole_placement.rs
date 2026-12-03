//! A Hole is edited in its anchor frame. The face centre is a placement command in that grid.
use crate::display::{dot, sub};
use crate::{BuildError, FacePick, Mesh, PickName, SketchFrame, P2, P3};
use std::sync::Arc;

type Matrix = [[f64; 4]; 3];
fn turn(m: Matrix, p: P3) -> P3 {
    m.map(|r| dot([r[0], r[1], r[2]], p))
}
fn unturn(m: Matrix, p: P3) -> P3 {
    std::array::from_fn(|j| (0..3).map(|i| m[i][j] * p[i]).sum())
}
fn apply(m: Matrix, p: P3) -> P3 {
    let v = turn(m, p);
    std::array::from_fn(|j| v[j] + m[j][3])
}
fn local(m: Matrix, p: P3) -> P3 {
    unturn(m, sub(p, m.map(|r| r[3])))
}

pub struct HolePlacement {
    mesh: Arc<Mesh>,
    matrix: Matrix,
    face: u32,
    centre: P3,
    origin: P3,
    u: P3,
    v: P3,
    entry: FacePick,
    direction: P3,
    named_entry: bool,
    name: Option<PickName>,
}
impl HolePlacement {
    pub fn new(
        mesh: &Arc<Mesh>,
        matrix: Matrix,
        at: FacePick,
        name: Option<&PickName>,
    ) -> Option<Self> {
        let pick = FacePick {
            point: local(matrix, at.point),
            normal: unturn(matrix, at.normal),
        };
        let named_entry = name.is_some() && crate::exact::enabled();
        let (face, entry) = if let Some(name) = name.filter(|_| named_entry) {
            let i = mesh.named_face_index(name).ok()?;
            (i as u32, mesh.project_named_entry(i, name, pick)?)
        } else {
            mesh.hole_entry(pick)?
        };
        let normal = turn(matrix, mesh.face_info[face as usize].normal?);
        let entry = FacePick {
            point: apply(matrix, entry.point),
            normal,
        };
        let index = face as usize;
        let frame = name.and_then(|n| mesh.item_frames.get(&n.faces.first()?.item));
        let (origin, centre, u, v) = if let Some((_, origin)) = frame {
            let (centre,u,v) = mesh.grid_for_name(index, name)?;
            (apply(matrix,*origin),apply(matrix,centre),turn(matrix,u),turn(matrix,v))
        } else {
            // A point-only hole stores its point in the enclosing feature's frame.
            let (plane, position, rotation) = crate::sketch_placement_on_face(entry);
            let (u,v,_) = SketchFrame {plane,position,rotation}.axes();
            let centre=apply(matrix,mesh.grid_centre(index,unturn(matrix,u),unturn(matrix,v))?);
            ([0.;3],centre,u,v)
        };
        let centre = mesh.outer_rim_centre(index).map_or(centre, |p| apply(matrix,p));
        let height = dot(sub(entry.point,origin), normal);
        let origin = std::array::from_fn(|i| origin[i]+height*normal[i]);
        Some(Self {
            mesh: mesh.clone(),
            matrix,
            face,
            centre,
            origin,
            u,
            v,
            entry,
            direction: if named_entry { normal } else { at.normal },
            named_entry,
            name: name.cloned(),
        })
    }

    /// The input is displayed in its own frame while the stored entry belongs
    /// to the Hole. Reuse the same containment rule as the Use Pick command.
    pub fn on_piece(mesh: &Arc<Mesh>, matrix: Matrix, face: usize, click: P3,
        at: FacePick, old_name: Option<&PickName>) -> Option<Self> {
        let normal = mesh.face_info.get(face)?.normal?;
        let (entry, _) = mesh.replacement_entry(face,Some((local(matrix,at.point),old_name)),
            FacePick {point:click,normal});
        let name = mesh.face_name(face).and_then(|n|mesh.name_at_entry(face,n,entry.point));
        let placed = FacePick {point:apply(matrix,entry.point),normal:turn(matrix,normal)};
        let mut grid = Self::new(mesh,matrix,placed,name.as_ref())?;
        if grid.face as usize != face { return None; }
        grid.named_entry = true;
        Some(grid)
    }

    /// Promote only the offset of the face this placement actually resolved.
    /// A preview or a proposed repair on another piece cannot supply that anchor.
    pub fn anchored_offset(&self, saved: &PickName) -> Option<(FacePick, PickName)> {
        if !self.named_entry || saved.offset().is_none() || self.name.as_ref() != Some(saved) {
            return None;
        }
        self.mesh.name_at_entry(self.face as usize, saved, local(self.matrix, self.entry.point))
            .map(|anchor| (self.entry, anchor))
    }

    /// The input face this placement resolved, as an index of its mesh.
    pub fn face(&self) -> usize {
        self.face as usize
    }

    pub fn coordinates(&self, at: FacePick) -> P2 {
        let at = if self.named_entry { self.entry } else { at };
        let shift =
            dot(sub(self.centre, at.point), self.entry.normal) / dot(at.normal, self.entry.normal);
        let on_plane = std::array::from_fn(|i| at.point[i] + shift * at.normal[i]);
        let d = sub(on_plane, self.origin);
        [dot(d, self.u), dot(d, self.v)]
    }

    pub fn centre_coordinates(&self) -> P2 {
        let d = sub(self.centre,self.origin);
        [dot(d,self.u),dot(d,self.v)]
    }

    /// Choose a world-axis row on this connected face. Test every proposed entry
    /// against the same surface as the seed, including for concave and trimmed faces.
    pub fn linear_row(&self, rotation: P3, diameter: f64, count: u32) -> Option<(usize, f64)> {
        if count < 2 { return None; }
        let world = crate::placement_matrix([0.;3], rotation);
        let mut candidates = Vec::new();
        for axis in 0..3 {
            let direction = [0,1,2].map(|i| world[axis][i]);
            let n = self.entry.normal;
            let shift = dot(direction,n) / dot(self.direction,n);
            let tangent = [0,1,2].map(|i| direction[i]-shift*self.direction[i]);
            let speed2 = dot(tangent,tangent);
            if speed2 < 0.25 { continue; }
            let mut lo = 0f64;
            let mut hi = 0f64;
            for (_,tri) in self.mesh.face_triangles().filter(|(id,_)| *id==self.face) {
                for point in tri {
                    let t = dot(sub(apply(self.matrix,point),self.entry.point),tangent)/speed2;
                    lo=lo.min(t); hi=hi.max(t);
                }
            }
            for (sign,reach) in [(1.,hi),(-1.,-lo)] {
                let room = (reach-diameter*0.5/speed2.sqrt())/f64::from(count-1);
                if room <= 0. { continue; }
                let ideal = ((hi-lo)/6.).round().max(diameter*1.25).min(room);
                candidates.push((reach*speed2.sqrt(),axis,sign*ideal,tangent));
            }
        }
        candidates.sort_by(|a,b|b.0.total_cmp(&a.0));
        let offset = self.coordinates(self.entry);
        for scale in [1.,0.75,0.5,0.25] {
            for &(_,axis,spacing,tangent) in &candidates {
                let spacing = spacing*scale;
                if (1..count).all(|i| {
                    let step = spacing*f64::from(i);
                    self.at_offset([offset[0]+step*dot(tangent,self.u),offset[1]+step*dot(tangent,self.v)]).is_ok()
                }) { return Some((axis,spacing)); }
            }
        }
        None
    }

    pub fn centred(&self) -> Result<(FacePick, PickName), BuildError> {
        let (pick, _) = self.at_offset(self.centre_coordinates())?;
        let mut name = self.mesh.exact.then(|| self.name.as_ref().or_else(|| self.mesh.face_name(self.face as usize)))
            .flatten().cloned().ok_or_else(||BuildError::new("Keeping a hole centred requires an exact, named face."))?;
        name.set_centred();
        Ok((pick,name))
    }

    pub fn at_offset(&self, offset: P2) -> Result<(FacePick, Option<PickName>), BuildError> {
        let point = crate::sections::along(self.origin, self.u, self.v, offset);
        let p = local(self.matrix, point);
        let pick = FacePick {
            point: p,
            normal: unturn(self.matrix, self.direction),
        };
        if !self
            .mesh
            .hole_entry(pick)
            .is_some_and(|(face, _)| face == self.face)
        {
            return Err(BuildError::new(
                "The hole centre must lie on its picked face",
            ));
        }
        let name = self
            .name
            .as_ref()
            .and_then(|n| self.mesh.name_at_entry(self.face as usize, n, p));
        Ok((
            FacePick {
                point,
                normal: self.direction,
            },
            name,
        ))
    }
}

impl HolePlacement {
    /// Give up two edge distances at the resolved centre, or at the last valid
    /// centre projected onto this face when one of the two edges has disappeared.
    pub fn without_edge_distances(
        &self,
        picks: &[Option<PickName>],
        last: FacePick,
    ) -> Result<(FacePick, Vec<Option<PickName>>), BuildError> {
        let values = picks.get(1..3).and_then(|p| {
            Some([
                p[0].as_ref()?.edge_distance()?.abs(),
                p[1].as_ref()?.edge_distance()?.abs(),
            ])
        });
        if let Some((at, mut names)) = values.and_then(|v| self.at_edge_distances(picks, v).ok()) {
            names.truncate(1);
            return Ok((at, names));
        }
        let d = sub(last.point, self.origin);
        let (at, name) = self.at_offset([dot(d, self.u), dot(d, self.v)])?;
        Ok((at, vec![name]))
    }

    /// The edge of the hole's input picked at `point` of its display edge `index`: any
    /// straight edge of the part parallel to the hole's face (N-083).
    pub fn edge_at(&self, index: usize, point: P3) -> Result<PickName, BuildError> {
        self.mesh.hole_edge_at(self.face, index, point)
    }

    /// The same, for an edge picked on another build of the part (the Hole's own body, drawn
    /// while its edges are picked) and known there by its name.
    pub fn edge_named(&self, name: &PickName) -> Result<PickName, BuildError> {
        let index = self.mesh.part_edges.iter().position(|e| e.unique && e.name.faces == name.faces
            && (name.ends.is_empty() || name.ends == e.name.ends))
            .ok_or_else(|| BuildError::new(format!("{} is not on the hole's input. Pick an edge of the part.", name.description)))?;
        let edge = &self.mesh.part_edges[index];
        let point = edge.points[edge.points.len() / 2];
        let display = edge.display_edge.ok_or_else(|| BuildError::new("Pick a named straight edge of the part."))?;
        self.mesh.hole_edge_at(self.face, display, point)
    }

    pub fn from_edges(&self, edges: &[PickName; 2]) -> Result<(FacePick, Vec<Option<PickName>>), BuildError> {
        let names =
            self.mesh
                .distances_to_edges(self.face as usize, edges, local(self.matrix, self.entry.point))?;
        self.edge_placement(names)
    }
    pub fn at_edge_distances(
        &self,
        picks: &[Option<PickName>],
        values: P2,
    ) -> Result<(FacePick, Vec<Option<PickName>>), BuildError> {
        let [_, Some(a), Some(b)] = picks else {
            return Err(BuildError::new("Pick two edges of the hole face."));
        };
        let mut names = [a.clone(), b.clone()];
        for (n, val) in names.iter_mut().zip(values) {
            if !val.is_finite() || val < 0. {
                return Err(BuildError::new("An edge distance must be zero or greater."));
            }
            n.set_edge_distance(
                val.copysign(
                    n.edge_distance()
                        .ok_or_else(|| BuildError::new("Pick both edges again."))?,
                ),
            );
        }
        self.edge_placement(names)
    }
    fn edge_placement(&self, names: [PickName; 2]) -> Result<(FacePick, Vec<Option<PickName>>), BuildError> {
        let at = self
            .mesh
            .hole_between_edges(self.face as usize, [&names[0], &names[1]])?;
        let face = self
            .name
            .as_ref()
            .or_else(|| self.mesh.face_name(self.face as usize))
            .and_then(|n| self.mesh.name_at_entry(self.face as usize, n, at.point))
            .ok_or_else(|| BuildError::new("Pick a named face of an exact body."))?;
        let [a, b] = names;
        Ok((
            FacePick {
                point: apply(self.matrix, at.point),
                normal: turn(self.matrix, at.normal),
            },
            vec![Some(face), Some(a), Some(b)],
        ))
    }
}
