//! Measurement only. For a single straight, convex, square edge try to
//! support the stock on the two incident planes and an end plane at each
//! end. Coordinates in the section are measured inward from the two faces.
//! The planes are read from the stock triangles. This is a trial, not a
//! certificate for the analytic surfaces behind them.
use makepad_csg_cad::{EdgeChain,EdgeShape};
use makepad_csg_math::Vec3d;
use makepad_csg_mesh::TriMesh;
use crate::P3;

pub(crate) fn trial(name:&str)->bool{
    let mode=std::env::var("FLARE_TRIAL");
    mode.as_deref()==Ok(name) || (mode.as_deref()==Ok("shared") && matches!(name,"E"|"T"|"D"))
}

pub(crate) struct Ends {
    pub reach: [f64;2],
    pub volume: f64,
    pub area: f64,
}
pub(crate) fn ends(mesh:&TriMesh,c:&EdgeChain,size:f64,round:bool)->Option<Ends>{
    if c.concave || !matches!(c.shape, EdgeShape::Line{..}) || c.n1.dot(c.n2).abs()>1e-8 {return None}
    let a=c.points[0];
    let b=*c.points.last()?;
    let axis=(b-a).normalize();
    let tol=1e-7;
    let supports=|p:Vec3d,n:Vec3d|mesh.triangles.iter().flatten().all(|&i|(mesh.vertices[i as usize]-p).dot(n)<=tol);
    if !supports(a,c.n1)||!supports(a,c.n2){return None}
    let mut reach=[0.;2];
    let mut slope=0.;
    let mut area=0.;
    for (index,(end,out)) in [(a,-axis),(b,axis)].into_iter().enumerate(){
        let mut best=None;
        for i in 0..mesh.triangle_count(){
            let (p,q,r)=mesh.triangle_vertices(i);
            if p.distance(end).min(q.distance(end)).min(r.distance(end))>tol{continue}
            let n=(q-p).cross(r-p).normalize();
            let w=n.dot(out);
            if w>1e-6 && supports(end,n){
                let u=(n.dot(c.n1)/w).max(0.);
                let v=(n.dot(c.n2)/w).max(0.);
                if best.is_none_or(|(x,y):(f64,f64)|u+v<x+y){best=Some((u,v));}
            }
        }
        let (u,v)=best?;
        if u+v>1e-8{
            reach[index]=size*u.max(v);
            slope+=u+v;
            // Two incident strips, the new bevel or round and both caps.
            area+=size*size*(4.*(u+v)+1.+(1.+u*u+v*v).sqrt());
        }
    }
    let moment=if round {5./6.-std::f64::consts::FRAC_PI_4}else{1./6.};
    Some(Ends{reach,volume:slope*moment*size.powi(3),area})
}

pub(crate) fn length(mesh:&TriMesh,runs:&[Vec<P3>],size:f64,round:bool,length:f64,before:f64,after:f64)->f64{
    if after>=before || before-after<=size*size*length{return length}
    if trial("wide"){return before/(size*size)}
    if !trial("E") || runs.len()!=1 {return length}
    let point=|p:P3|Vec3d{x:p[0],y:p[1],z:p[2]};
    let run=&runs[0];
    if run.len()<2{return length}
    let a=point(run[0]);
    let b=point(*run.last().unwrap());
    if (a.distance(b)-length).abs()>1e-7{return length}
    for c in crate::topology::sharp_chains(mesh,false){
        let x=c.points[0];
        let y=*c.points.last().unwrap();
        if (a.distance(x)+b.distance(y)).min(a.distance(y)+b.distance(x))>1e-7{continue}
        if let Some(e)=ends(mesh,&c,size,round){
            let section=if round {1.-std::f64::consts::FRAC_PI_4}else{0.5};
            let new_length = length.max(section*length+e.volume/(size*size));
            if new_length!=length && trial("shared"){ eprintln!("DIFF E"); }
            return new_length;
        }
    }
    length
}
