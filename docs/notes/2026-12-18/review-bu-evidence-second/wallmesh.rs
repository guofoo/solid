use solid_engine::{Engine,MeshEngine};
use solid_model::Document;
use std::io::BufRead;
fn main(){
for l in std::io::stdin().lock().lines(){
 let f=l.unwrap();let path=f.split_once('\t').unwrap().0;
 let d=Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
 let Ok(m)=MeshEngine::mesh_only().build(&d.tagged_solid_of(2).unwrap()) else{continue};
 let mut flux=[0.;3];let mut pos=[0.;3];let mut neg=[0.;3];let mut top=0.;let mut large=0.;
 for (_,tri) in m.face_triangles(){
 let [a,b,c]=tri;
 let diff=|b:[f64;3],a:[f64;3]|[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let u=diff(b,a);let v=diff(c,a);
 for i in 0..3{let j=(i+1)%3;let k=(i+2)%3;
 let area=0.5*(u[j]*v[k]-v[j]*u[k]);flux[i]+=area;
 if area>0.{pos[i]+=area}else{neg[i]-=area}
 if i==1 && a[1].abs()>=11.9999999 && b[1].abs()>=11.9999999 && c[1].abs()>=11.9999999 && a[1]*b[1]>0. && a[1]*c[1]>0.{top+=area.abs();if area.abs()>large{large=area.abs()}}
 }
 }
 println!("{}\t{:?}\t{:?}\t{:?}\t{}\t{}",path.split('/').last().unwrap(),flux,pos,neg,top,large);
}}
