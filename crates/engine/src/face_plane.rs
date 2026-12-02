//! A face sketch needs an oriented plane. A point pick for a hole additionally needs a particular piece.
use crate::display::{cross, dot, sub, unit};
use crate::{placement_from_matrix, plane_axes, sketch_placement_on_face, BuildError, FacePick, Mesh, PickName, Plane, SketchFrame, Solid, P3};
use std::sync::Arc;

/// Sketch origin, horizontal axis and outward normal, in the generating item's coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGrid {
    pub origin: P3,
    pub u: P3,
    pub normal: P3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OnFace {
    pub source: Arc<Solid>,
    pub name: PickName,
    pub grid: FaceGrid,
    pub plane: Plane,
    pub source_placement: (P3, P3),
    pub id: u64,
    pub sketch: String,
    /// None asks only for the plane used to draw/edit the sketch.
    pub feature: Option<Box<Solid>>,
}

impl Mesh {
    pub fn sketch_support(&self, face: usize) -> Option<(PickName, FaceGrid, Plane)> {
        let surface = self.face_info.get(face)?;
        let normal = surface.normal?;
        let mut name = self.face_names.get(face)?.clone()?;
        name.ends.clear();
        let (axes, origin) = self.item_frames.get(&self.face_owner(face)?)?;
        let local = |p:P3| std::array::from_fn(|j| (0..3).map(|i| axes[i][j]*p[i]).sum());
        let (plane, position, rotation) = sketch_placement_on_face(FacePick {point:surface.middle, normal});
        let (u,_,_) = SketchFrame {plane, position, rotation}.axes();
        let grid = FaceGrid { origin:local(sub(position,*origin)), u:local(u), normal:local(normal) };
        self.resolve_sketch_plane(&name,&grid,plane).ok()?;
        Some((name,grid,plane))
    }

    pub fn resolve_sketch_plane(&self, name:&PickName, grid:&FaceGrid, plane:Plane) -> Result<SketchFrame,BuildError> {
        let missing = || BuildError::new(format!("{} is gone.",name.description));
        let owner = name.faces.first().ok_or_else(missing)?.item;
        let &(axes,origin) = self.item_frames.get(&owner).ok_or_else(missing)?;
        let turn = |p| axes.map(|row| dot(row,p));
        let expected = turn(grid.normal);
        let mut support = None;
        for (i,face) in self.face_info.iter().enumerate() {
            if self.exact && !self.face_names.get(i).and_then(Option::as_ref).is_some_and(|n| n.faces == name.faces) { continue; }
            let Some(normal) = face.normal else { continue };
            if !self.exact && dot(normal,expected) < 1.-1e-8 { continue; }
            let h = dot(normal,face.middle);
            if let Some((n,height)) = support {
                if dot(n,normal)<1.-1e-8 || f64::abs(height-h)>1e-7+32.*f64::EPSILON*h.abs() {
                    return Err(BuildError::new(format!("{} has more than one plane. Pick a flat face.",name.description)));
                }
            }
            support = Some((normal,h));
        }
        let (n,h) = support.ok_or_else(missing)?;
        let anchor = std::array::from_fn(|i| origin[i]+dot(axes[i],grid.origin));
        let distance = h-dot(anchor,n);
        let p:P3 = std::array::from_fn(|i| anchor[i]+distance*n[i]);
        let old_u = turn(grid.u);
        let project = |a:P3| unit(std::array::from_fn(|i| a[i]-dot(a,n)*n[i]));
        let u = project(old_u).or_else(|| unit(cross(cross(expected,old_u),n))).ok_or_else(missing)?;
        let v = cross(n,u);
        let (bu,bv,bn) = plane_axes(plane);
        let m = std::array::from_fn(|i| [0,1,2,3].map(|j| if j==3 {p[i]} else {u[i]*bu[j]+v[i]*bv[j]+n[i]*bn[j]}));
        let (position,rotation)=placement_from_matrix(m);
        Ok(SketchFrame {plane,position,rotation})
    }
}
