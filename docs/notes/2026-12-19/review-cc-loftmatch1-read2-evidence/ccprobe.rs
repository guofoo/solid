use solid_engine::{Engine,MeshEngine,Mesh,Outline,Plane,FacePick,Segment,P3,shown_step,rounded_within};
use solid_model::{Document,Kind,ItemId,CombineMode};
use std::{fs,env,path::{Path,PathBuf},sync::Arc,fmt::Write,time::Duration};
fn base()->PathBuf{env::var("REVIEW").unwrap().into()}
fn mode()->String{env::var("LABEL").unwrap()}
fn read(n:&str)->Document{Document::from_json(&fs::read_to_string(base().join(format!("parts/{n}.solid"))).unwrap()).unwrap()}
fn save(n:&str,d:&Document){fs::write(base().join(format!("docs/{n}.solid.unchecked")),d.to_json()).unwrap();}
fn last(d:&Document)->ItemId{d.items().last().unwrap().id}
fn build(d:&Document,id:ItemId,mesh:bool)->Result<Arc<Mesh>,String>{
 let s=d.tagged_solid_of(id).or_else(||d.reference_plane_query(id)).ok_or("no recipe")?;
 if mesh {MeshEngine::mesh_only().build(&s)}else{MeshEngine::new().build_within(&s,Duration::from_secs(include!("../../../tools/gate/hang-seconds")))}.map_err(|e|e.message)
}
fn tri(n:&str,m:&Mesh){
 let mut out=String::new();
 for p in &m.positions {writeln!(out,"v {:.10} {:.10} {:.10}",p[0],p[1],p[2]).unwrap();}
 for a in m.indices.chunks(3){writeln!(out,"f {} {} {}",a[0],a[1],a[2]).unwrap();}
 fs::write(base().join(format!("{}-{n}.tri",mode())),out).unwrap()
}
fn record(n:&str,k:&str,m:&Mesh){
 let v=m.shown_volume(0.);
 println!("ROW\t{n}\t{k}\t{}\t{:.12}\t{:.12}\t{:.12}\t{:.6}\t{}\t{}\t{}\t{:?}",m.exact,m.volume,v.value,v.error,rounded_within(v.value,v.error),shown_step(v.error),m.indices.len()/3,m.face_info.len(),m.approximation_reason());
}
fn sketch(d:&mut Document,z:f64,o:Outline)->ItemId{
 let s=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap(); d.try_sketch_add(s,o).unwrap();s
}
fn rect(x:f64,w:f64)->Outline{Outline::Rect{center:[x,0.],size:[w,w]}}
fn cut(d:&mut Document,id:ItemId)->ItemId{
 let s=sketch(d,-1.,rect(0.,2.));let tool=d.extrude(s,27.).unwrap();d.combine(CombineMode::Cut,&[id,tool]).unwrap()
}
fn generate(){
 for tag in ["broken","slope","tilt"]{
 let orig=read(&format!("{tag}-chamfer"));
 let Kind::Chamfer{edges,..}=&orig.items().last().unwrap().kind else{panic!()};
 for middle in [false,true]{
 let mut d=read(tag);let l=last(&d);let id=if middle{cut(&mut d,l)}else{l};
 let [x,y,z]=edges[0];let p=[-x,-y,z];
 assert!(build(&d,id,false).unwrap().edge_at(p).is_some());
 d.chamfer(id,0.5,vec![p]).unwrap();save(&format!("A-{tag}-{}",if middle{"cut"}else{"bare"}),&d);
 }}
 let mut d=Document::new();let a=sketch(&mut d,0.,rect(0.,20.));let b=sketch(&mut d,25.,rect(-10.,20.));let l=d.loft(&[a,b]).unwrap();d.chamfer(l,0.5,vec![[5.,10.,12.5]]).unwrap();save("A-control",&d);
 let d=read("R30_0_60");let l=last(&d);let m=build(&d,l,false).unwrap();
 let mut count=0;
 for e in &m.edges{if (e[0][2]-e[1][2]).abs()<1e-6 {continue}
 let p:P3=std::array::from_fn(|k| (e[0][k] as f64+e[1][k] as f64)/2.);
 for f in [true,false]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();
 if f{doc.fillet(l,0.5,vec![p]).unwrap();}else{doc.chamfer(l,0.5,vec![p]).unwrap();}
 save(&format!("sixty-{count}-{}",if f{"fillet"}else{"chamfer"}),&doc);
 }count+=1;
 }
 println!("SIXTY {count}");
 let source=read("threeSq");let id=last(&source);
 for (k,z,t) in [("low",10.,0.15_f64),("high",30.,0.10)]{
 let at=FacePick{point:[if z==10.{8.5}else{6.},0.,z],normal:[1.,0.,t].map(|x|x/(1.+t*t).sqrt())};
 for act in ["shell","hole"]{
 let mut d=read("threeSq");
 let row=if act=="shell"{d.shell(id,1.,Some(at))}else{d.hole(id,1.,Some(2.),at)};
 if let Some(r)=row{d.set_pick_names(r,vec![None]);save(&format!("C-{k}-{act}"),&d);}
 }}
 let mut d=read("threeSq");d.chamfer(id,0.5,vec![[7.,0.,20.]]).unwrap();save("C-crease",&d);
 for (n,w,h,ang) in [("large",3000.,5000.,44_f64),("low",30.,0.05,44.),("band",30.,25.,45.0000005),("negative",30.,25.,-44.9999995),("near",100.,20.,0.00002)]{
 let mut d=Document::new();let a=sketch(&mut d,0.,rect(0.,w));let (s,c)=ang.to_radians().sin_cos();
 let p=[[-1.,-1.],[1.,-1.],[1.,1.],[-1.,1.]].map(|[x,y]|[w*(x*c-y*s)/2.,w*(y*c+x*s)/2.]);
 let b=sketch(&mut d,h,Outline::Path{start:p[0],segments:p[1..].iter().map(|&to|Segment::Line{to}).collect()});
 d.loft(&[a,b]).unwrap();save(&format!("X-{n}"),&d);
 }
}
fn compare(n:&str,p:&Path,group:&str){
 let raw=fs::read_to_string(p).unwrap();let d=Document::from_json(&raw).unwrap();let id=last(&d);
 let control=n=="A-control";
 let same=d.to_json()==raw && fs::read_to_string(p).unwrap()==raw;
 let src=match &d.item(id).unwrap().kind{Kind::Fillet{source,..}|Kind::Chamfer{source,..}=>Some(*source),_=>None};
 let dump=n.starts_with("A-")||["broken-chamfer","slope-chamfer","tilt-chamfer"].contains(&n);
 if n=="threeSq"{
 let m=build(&d,id,false).unwrap();
 println!("FACE {:?} crease={:?}",m.face_info,m.edge_at([7.,0.,20.]));
 for z in [10.,30.]{
 let f=m.face_at([if z==10.{8.5}else{6.},0.,z],[1.,0.,if z==10.{0.15}else{0.1}]);
 println!("OFFER z={z} face={f:?} name={:?} sketch={}",f.and_then(|i|m.face_name(i as usize)),f.and_then(|i|m.sketch_support(i as usize)).is_some());
 }}
 if group=="parts" && !n.contains("-fillet") && !n.contains("-chamfer"){
 if let Ok(m)=build(&d,id,true){record(n,"preview",&m);
 if n.starts_with("steep")||n.contains("45.")||n=="R30_0_45"{tri(n,&m);}
 }}
 let mut why=String::new();let mut hist=String::new();let mut equal=false;
 let mut center=[f64::NAN;3];
 match build(&d,id,control){
 Ok(m)=>{
 record(n,"final",&m);
 if dump||n.starts_with("X-")||n.starts_with("C-"){tri(n,&m);}
 if let Some(source)=src{
 let old=build(&d,source,control).unwrap();if dump{tri(&format!("{n}-base"),&old);}
 let key=|p:&[f32;3]|p.map(|x|(x*10000.).round() as i64);
 let keys:std::collections::HashSet<_>=old.positions.iter().map(key).collect();
 let added:Vec<_>=m.positions.iter().filter(|p|!keys.contains(&key(p))).collect();
 center=std::array::from_fn(|k|added.iter().map(|p|p[k] as f64).sum::<f64>()/added.len() as f64);
 }
 if n.starts_with("C-"){println!("CRESULT {n} {:?}",m.shown_centre(0.).0);}
 },
 Err(e)=>{why=e;
 if let Some(h)=d.build_history(id,&mut MeshEngine::new(),&||false){
 if let Some(r)=h.rows.get(&id){hist=format!("{:?}",r.reason());
 if let (Some(m),Some(source))=(&r.mesh,src){
 let old=build(&d,source,false).unwrap();
 equal=old.positions==m.positions && old.indices==m.indices && old.volume==m.volume;
 }}}
 }}
 println!("STATUS\t{group}\t{n}\t{same}\t{why}\t{hist}\t{equal}\t{}\t{}\t{}\t{:?}",center[0],center[1],center[2],d.open_notes());
}
fn main(){
 if mode()=="main"{generate();}
 for (group,folder) in [("docs",base().join("docs")),("parts",base().join("parts")),("generated",PathBuf::from(env::var("AUTHOR").unwrap()).join("gen"))]{
 let mut files:Vec<_>=fs::read_dir(folder).unwrap().map(|p|p.unwrap().path()).collect();files.sort();
 for file in files{let Some(n)=file.file_name().unwrap().to_str().unwrap().trim_end_matches(".unchecked").strip_suffix(".solid") else{continue};
 if std::panic::catch_unwind(||compare(n,&file,group)).is_err(){println!("PANIC {group} {n}");}
 }}
}
