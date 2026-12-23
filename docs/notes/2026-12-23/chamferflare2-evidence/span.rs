//! Upper limit on the material a straight cut can remove from flat faces.
//! Project the two finite strips, including their end trims, onto the run.
//! A change in the face pair or an unknown trim keeps the old allowance.
use crate::P3;
use makepad_csg_graph::BrepEntity;
use makepad_csg_math::Vec3d;
use std::collections::HashMap;

fn v([x,y,z]:P3)->Vec3d {Vec3d{x,y,z}}

pub(super) fn allowance(
    ids:&[u32], edges:&[BrepEntity], planes:&HashMap<u32,P3>, size:f64, round:bool,
)->Option<f64>{
    let edge=edges.iter().find(|e|e.id==*ids.first().unwrap())?;
    let &[left,right]=edge.faces.as_slice()?;
    let a=v(*edge.points.first()?);
    let axis=(v(*edge.points.last()?)-a).normalize();
    let l=v(*planes.get(&left)?);
    let r=v(*planes.get(&right)?);
    if ids.iter().any(|id| !edges.iter().any(|e| e.id==*id && e.convex && e.kind=="line"
        && e.faces.contains(&left) && e.faces.contains(&right))) {return None}
    let bend=l.dot(r).clamp(-1.,1.).acos();
    if !(0.01..std::f64::consts::PI-0.01).contains(&bend){return None}
    let (width,area)=if round{
        let tangent=(bend*0.5).tan();
        (size*tangent,size*size*(tangent-bend*0.5))
    }else{(size,size*size*bend.sin()*0.5)};
    let (mut lo,mut hi)=(0f64,0f64);
    for (id,n,other) in [(left,l,r),(right,r,l)] {
        let inward=(n*n.dot(other)-other).normalize();
        for trim in edges.iter().filter(|e|e.faces.contains(&id)) {
            for seg in trim.points.windows(2){
                let p=v(seg[0])-a;
                let q=v(seg[1])-a;
                // Every point of a circular trim lies within one sagitta
                // of its sampled chord. Enlarge in both coordinates.
                let pad=match trim.kind {
                    "line"=>0.,
                    "circle"=>{
                        let radius=trim.radius?;
                        let h=p.distance(q)*0.5;
                        radius-(radius*radius-h*h).max(0.).sqrt()
                    },
                    _=>return None,
                };
                let (p,q)=if p.dot(inward)<=q.dot(inward){(p,q)}else{(q,p)};
                let (y,z)=(p.dot(inward),q.dot(inward));
                if z < -pad || y>width+pad{continue}
                let at=|d:f64|p+(q-p)*((d-y)/(z-y));
                let first=if y < -pad{at(-pad)}else{p};
                let last=if z>width+pad{at(width+pad)}else{q};
                for x in [first.dot(axis),last.dot(axis)]{
                    lo=lo.min(x-pad);
                    hi=hi.max(x+pad);
                }
            }
        }
    }
    Some(area*(hi-lo))
}
