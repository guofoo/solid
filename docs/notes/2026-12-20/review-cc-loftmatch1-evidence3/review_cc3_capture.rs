use std::cell::RefCell;
pub type Raw=(Vec<[f64;3]>,Vec<[u32;3]>,Vec<u64>);
thread_local!{static TMP:RefCell<(bool,bool,Raw)>=RefCell::new(Default::default());}
pub fn begin(early:bool){TMP.with(|x| *x.borrow_mut()=(true,early,Default::default()));}
pub fn get()->Raw{TMP.with(|x| x.take().2)}
pub fn save(m:&makepad_csg_graph::TriMesh)->bool{
 TMP.with(|x| {let mut x=x.borrow_mut(); if !x.0{return false}
 x.2=(m.vertices.iter().map(|a|[a.x,a.y,a.z]).collect(),m.triangles.clone(),m.tags.iter().map(|a|*a as u64).collect());
 x.1})
}
