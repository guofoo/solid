use solid_engine::*;
use solid_model::{Document,ItemId,LooseCurve,SketchPoint::At,Kind,Shape,ShapeKind,CombineMode};
use std::time::Duration;
use std::io::BufRead;
extern "C" {fn clock()->i64;}
fn cpu()->f64 {unsafe{clock() as f64/1e6}}
fn probe(key:String,solid:Solid,mesh:bool){
 eprintln!("CASE\t{key}");
 let mut e=if mesh {MeshEngine::mesh_only()}else{MeshEngine::new()};
 let start=cpu();
 match e.build_within(&solid,Duration::from_secs(120)){
 Ok(m)=>{
 let elapsed=cpu()-start;
 let (v,a,(c,b))=(m.shown_volume(0.),m.shown_area(0.),m.shown_centre(0.));
 eprintln!("OUT\t{}\t{elapsed}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{b}\t{}",if m.exact{"exact"}else{"tri"},m.indices.len()/3,m.volume,m.area,v.value,v.error,a.value,a.error,c[0],c[1],c[2],m.centre[1],m.approximation_reason().unwrap_or("-"));
 }
 Err(e)=>eprintln!("OUT\trefused\t{}\t{}",cpu()-start,e.message)
 }
}
fn cyl(at:P3,t:f64)->Solid{
 let ext=Solid::Extrude{profile:Profile{outlines:vec![Outline::Circle{center:[0.,0.],radius:14.}]},plane:Plane::Xy,height:24.,both:false};
 let ch=Solid::Chamfer{solid:Box::new(ext),size:2.,edges:vec![[14.,0.,24.]]};
 let placed=Solid::Placed{solid:Box::new(ch),position:at,rotation:[0.;3]};
 Solid::Shell{solid:Box::new(placed),thickness:t,open:vec![FacePick{point:at,normal:[0.,0.,-1.]}]}
}
fn loft(k:f64,x:f64,t:f64,n:usize,w:f64,h:f64)->Solid{
 let mut d=Document::new();let mut sections=vec![];
 for i in 0..n{let r=i as f64/(n-1) as f64;
 let id=d.add_sketch_placed(Plane::Xz,[x,r*40.*k,0.],[0.;3]).unwrap();
 d.sketch_add(id,Outline::Rect{center:[0.;2],size:[(16.+(w-16.)*r)*k,(8.+(h-8.)*r)*k]}).unwrap();
 sections.push(id);}
 let stock=d.loft(&sections).unwrap();
 let id=d.shell(stock,k*t,Some(FacePick{point:[x+3.*k,40.*k,2.*k],normal:[0.,1.,0.]})).unwrap();
 Document::from_json(&d.to_json()).unwrap().tagged_solid_of(id).unwrap()
}
fn main(){
 for row in std::io::stdin().lock().lines().take(2500){
 let row=row.unwrap();let mut it=row.split_whitespace();let name=it.next().unwrap();
 let mode=it.next().unwrap();let p:Vec<f64>=it.map(|s|s.parse().unwrap()).collect();
 let solid=match name{
 "cyl"=>cyl([p[0],p[1],p[2]],p[3]),
 "loft"=>loft(p[0],p[1],p[2],p[3] as usize,p[4],p[5]),
 _=>unreachable!()};
 probe(row.clone(),solid,mode=="M");
 }
}
