#![allow(unused)]
use solid_engine::{Solid,P3,Outline,Segment};
use makepad_csg_math::dvec3;
struct BuildError;
impl BuildError {fn new(_: &str)->Self{Self}}
#[path="../src/topology.rs"] mod topology;
unsafe extern "C"{fn clock()->i64;}
#[test]fn bench(){
for bend in [false,true]{
let mut m=makepad_csg_mesh::TriMesh::new();
for i in 0..=500{for j in 0..=200{
let z=if bend && i>250{(i-250) as f64*0.1}else{0.};
m.vertices.push(dvec3(i as f64,j as f64,z));
if i<500&&j<200{let a=i*201+j;m.triangles.extend([[a,a+201,a+202],[a,a+202,a+1]]);}
}}
m.tags=vec![topology::PLANAR;m.triangles.len()];
let start=unsafe{clock()};let mut count=0;
for _ in 0..20{count+=std::hint::black_box(topology::sharp_chains(&m,false)).len();}
println!("ROW\t{bend}\t{count}\t{} us",unsafe{clock()}-start);
}}
mod display {
type V=[f64;3];
pub(crate) const CREASE_DEG:f64=30.;

pub(crate) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `v` at unit length; none for a zero or non-finite vector. Scaled first, so that neither a very
/// small nor a very large vector is lost to rounding.
pub(crate) fn unit(v: V) -> Option<V> {
    let largest = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if !(largest > 0.0 && v.iter().all(|c| c.is_finite())) {
        return None;
    }
    let v = [v[0] / largest, v[1] / largest, v[2] / largest];
    let length = dot(v, v).sqrt();
    Some([v[0] / length, v[1] / length, v[2] / length])
}
}
