use solid_model::{Document,LooseCurve,SketchPoint::At};
use solid_engine::*;
use std::io::BufRead;
fn face(point:P3,i:usize,s:f64)->FacePick {let mut normal=[0.;3];normal[i]=s;FacePick{point,normal}}
fn recipe(k:&str,o:&str,t:f64,x:f64,y:f64)->Option<(Document,solid_model::ItemId,Vec<FacePick>)>{
 let mut d=Document::new();
 let sk=d.add_sketch(Plane::Xy);
 let (w,h,z)=match k{"small"=>(20.,24.,12.),"big"=>(96.,128.,64.),"L"=>(40.,40.,20.),"lip"=>(8.,6.,4.),"post"=>(24.,24.,20.),"turn"=>(20.,24.,20.),_=>(48.,56.,32.)};
 let outline=match k{
 "post"=>Outline::Circle{center:[x,y],radius:12.},
 "L"=>Outline::Path{start:[x-20.,y-20.],segments:[[x+20.,y-20.],[x+20.,y-17.],[x,y-17.],[x,y+20.],[x-20.,y+20.]].map(|to|Segment::Line{to}).to_vec()},
 "turn"=>Outline::Rect{center:[x+5.,y+12.],size:[10.,24.]},
 _=>Outline::Rect{center:[x,y],size:[w,h]}};
 d.sketch_add(sk,outline)?;
 let id=if k=="turn" {let a=d.sketch_add_curve(sk,LooseCurve::Line{a:At([x,y-2.]),b:At([x,y+26.])}).ok()?;d.revolve_about(sk,a,360.).ok()?}else{d.extrude(sk,z)?};
 let id=match k{
 "post"=>d.chamfer(id,1.5,vec![[x+12.,y,20.]])?,
 "small"=>d.fillet(id,2.,vec![[x-10.,y,12.]])?,
 "big"=>d.fillet(id,16.,vec![[x,y-64.,64.]])?,
 "lip"=>d.chamfer(id,1.2,vec![[x+4.,y-3.,2.],[x,y-3.,0.],[x-4.,y-3.,2.],[x,y-3.,4.]])?,
 "hole"=>d.hole(id,8.,None,face([x,y,z],2,1.))?,
 _=>id};
 let u=match k{"hole"=>x+14.,"L"=>x-10.,_=>x};
 let (a,b)=match k {
 "turn"=>(face([x+0.8,y,0.],1,-1.),face([x+0.8,y+24.,0.],1,1.)),
 "small"|"lip"=>(face([x,y-h/2.,z/2.],1,-1.),face([x,y+h/2.,z/2.],1,1.)),
 "big"=>(face([x-w/2.,y,z/2.],0,-1.),face([x+w/2.,y,z/2.],0,1.)),
 _=>(face([u,y,0.],2,-1.),face([u,y,z],2,1.))};
 let open=match o{"lo"=>vec![a],"hi"=>vec![b],"both"=>vec![a,b],"side"=>vec![face([x+w/2.,if k=="L"{y-18.5}else{y},z/2.],0,1.)],_=>panic!()};
 let root=d.shell_faces(id,t,open.clone())?;
 Some((Document::from_json(&d.to_json()).ok()?,root,open))
}
fn ray(m:&Mesh,f:FacePick,du:f64,dv:f64)->Vec<f64>{
 let i=f.normal.iter().position(|x|x.abs()>0.9).unwrap();
 let (j,k)=((i+1)%3,(i+2)%3);let x=f.point[j]+du;let y=f.point[k]+dv;
 let mut hits=vec![];
 for (_, [a,b,c]) in m.face_triangles(){
 let det=(b[j]-a[j])*(c[k]-a[k])-(b[k]-a[k])*(c[j]-a[j]);if det.abs()<1e-16{continue;}
 let u=((x-a[j])*(c[k]-a[k])-(y-a[k])*(c[j]-a[j]))/det;
 let v=((b[j]-a[j])*(y-a[k])-(b[k]-a[k])*(x-a[j]))/det;
 if u>=-1e-10&&v>=-1e-10&&u+v<=1.+1e-10{hits.push((f.point[i]-a[i]-u*(b[i]-a[i])-v*(c[i]-a[i]))*f.normal[i]);}}
 hits.sort_by(f64::total_cmp);hits.dedup_by(|a,b|(*a-*b).abs()<1e-6);hits
}
fn read(key:&str)->String{
 let q:Vec<_>=key.split_whitespace().collect();
 let (k,o,t,x,y)=(q[0],q[1],q[2].parse().unwrap(),q[3].parse().unwrap(),q[4].parse().unwrap());
 let Some((d,id,open))=recipe(k,o,t,x,y)else{return "doc".into()};
 let Some(s)=d.tagged_solid_of(id) else{return "recipe".into()};
 let miss=d.sketch_miss(id);
 let mut eng=MeshEngine::new();
 let m=match eng.build_within(&s,std::time::Duration::from_secs(120)){Ok(m)=>m,Err(e)=>return format!("refused\t{}",e.message)};
 let v=m.shown_volume(miss);let a=m.shown_area(miss);
 let mut counts=vec![];let mut hits=vec![];
 for f in open{
 let mut n=0;
 for du in [-0.18,0.137,0.29]{for dv in [-0.133,0.091,0.227]{
 let r=ray(&m,f,du,dv);
 if r.iter().any(|h| *h>=-1e-5 && *h<=1.1*t){n+=1;}
 if du==0.137 && dv== -0.133 {hits.push(r);}
 }}
 counts.push(n.to_string());}
 format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}\t{hits:?}\t{:?}",if m.exact{"exact"}else{"tri"},m.volume,m.area,v.value,v.error,a.value,a.error,v.readable(None),a.readable(None),counts.join(","),m.approximation_reason())
}
fn main(){
 for line in std::io::stdin().lock().lines(){
 let line=line.unwrap();
 let l:Vec<_>=line.split_whitespace().collect();
 let k=l[0]; let o=l[1];let t=l[2];let dx:i64=l[3].parse().unwrap();let dy:i64=l[4].parse().unwrap();
 let (mut a,mut b):(i64,i64)=(l[5].parse().unwrap(),l[6].parse().unwrap());
 let test=|p:i64|{
 let q=format!("{k}\t{o}\t{t}\t{}\t{}",p*dx,p*dy);
 let r=read(&q);
 println!("{q}\t{r}");
 let status=r.split('\t').nth(9).unwrap_or("-");
 match status {"9"=>"covered","0"=>"clear",_=>"refused"}};
 let (mut left,mut right)=(test(a),test(b));
 if left==right {println!("BRACKET {line} same {left}");continue;}
 let seek=if right=="covered"{"covered"}else{left};
 while b-a>1{
 let p=a+(b-a)/2;
 let r=test(p);if (r==seek)==(left==seek){a=p;left=r;}else{b=p;right=r;}
 }
 println!("BRACKET {line} | {a} {left} {b} {right}");
 }}
