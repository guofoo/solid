use solid_engine::{Engine,MeshEngine,Mesh,Plane,Outline,Segment,FacePick,P3,shown_step,rounded_within};
use solid_model::{Document,ItemId,PatternKind,Axis,Plane3,CombineMode,PlaneSupport,PlaneFace,ReferencePlane,ExtrusionEnd};
use std::{fs,env,time::Duration,fmt::Write};
fn folder()->String{env::var("REVIEW").unwrap()}
fn label()->String{env::var("LABEL").unwrap()}
fn rect(w:f64,h:f64)->Outline{Outline::Rect{center:[0.,0.],size:[w,h]}}
fn sketch(d:&mut Document,z:f64,o:Outline)->ItemId{
 let id=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap();d.try_sketch_add(id,o).unwrap();id
}
fn record(t:&str,s:&str,m:&Mesh){
 let v=m.shown_volume(0.);
 println!("ROW\t{t}\t{s}\t{}\t{:.10}\t{:.10}\t{:.10}\t{}\t{}\t{}\t{}\t{:?}",m.exact,m.volume,v.value,v.error,rounded_within(v.value,v.error),shown_step(v.error),m.indices.len()/3,m.unheld_ends.len(),m.approximation_reason());
 if s=="preview" && (t.starts_with("steep")||t.contains("45")||t.starts_with("poly")||t=="R30_0_20"||t=="R30_0_44"||t=="R30_0_46"){
 let mut buf=String::new();
 for p in &m.positions {writeln!(buf,"v {} {} {}",p[0],p[1],p[2]).unwrap();}
 for tr in m.indices.chunks(3){writeln!(buf,"f {} {} {}",tr[0],tr[1],tr[2]).unwrap();}
 fs::write(format!("{}/{}-{}.tri",folder(),label(),t),buf).unwrap();
 }
}
fn read(t:&str,doc:&Document,id:ItemId,extra:bool){
 let path=format!("{}/parts/{t}.solid",folder());
 if label()=="main" {fs::write(&path,doc.to_json()).unwrap();}
 let d=Document::from_json(&fs::read_to_string(&path).unwrap()).unwrap();
 if !d.open_notes().is_empty()|| d.to_json()!=fs::read_to_string(&path).unwrap(){println!("NOTES {t} {:?}",d.open_notes());}
 let Some(s)=d.tagged_solid_of(id).or_else(||d.reference_plane_query(id)) else {println!("NO RECIPE {t}");return};
 if !extra{
 let ap=MeshEngine::mesh_only().build(&doc.tagged_solid_of(id).unwrap()).unwrap();
 record(t,"preview",&ap);
 let again=MeshEngine::mesh_only().build(&s).unwrap();
 if ap.positions!=again.positions || ap.indices!=again.indices {println!("DIFF {t}");}
 }
 match MeshEngine::new().build_within(&s,Duration::from_secs(include!("../../../tools/gate/hang-seconds"))){
 Ok(m)=>{record(t,"final",&m);if extra{println!("PLACE {t} {:?} {:?}",m.sketch_frame,m.shown_centre(0.).0);}},
 Err(e)=>println!("ERROR {t} {}",e.message)}
 if extra && d.reference_plane_query(id).is_none(){
 if let Some(h)=d.build_history(id,&mut MeshEngine::new(),&||false){
 for (k,r) in &h.rows{if let Some(e)=r.reason(){println!("FAIL {t} {k} {e}");}}
 if let Some(m)=h.rows.get(&id).and_then(|r|r.mesh.as_ref()){record(t,"history",m);}
 }}
}
fn extras(t:&str,base:&Document,l:ItemId){
 let mesh=MeshEngine::new().build(&base.tagged_solid_of(l).unwrap()).unwrap();
 let m=&*mesh;
 let side=(0..m.face_info.len()).filter(|&i|m.face_info[i].normal.is_some_and(|v|v[0]>0.4)).max_by(|&i,&j|m.face_info[i].area.total_cmp(&m.face_info[j].area));
 let edge=m.edges.iter().filter(|e|e[0][2]!=e[1][2]).max_by(|a,b|{let key=|p:&[[f32;3];2]|p[0][0]+p[0][1]+p[1][0]+p[1][1];key(a).total_cmp(&key(b))}).map(|e|std::array::from_fn::<_,3,_>(|k|(e[0][k]+e[1][k]) as f64/2.));
 println!("SUPPORT {t} exact={} faces={} names={} sketch={} side={:?} edge={edge:?}",m.exact,m.face_info.len(),(0..m.face_info.len()).filter(|&i|m.face_name(i).is_some()).count(),(0..m.face_info.len()).filter(|&i|m.sketch_support(i).is_some()).count(),side.map(|i|&m.face_info[i]));
 let mut actions=vec!["union","cut","pattern","mirror","shell","fillet","chamfer","hole","sketch","plane","upto","rimfillet","rimchamfer"];
 if t=="P100x4_2x2_0"{actions=vec!["aux","mirror","pattern"];}
 for act in actions{
 let mut d=Document::from_json(&base.to_json()).unwrap();
 let tag=format!("{t}-{act}");
 let root=match act{
 "union"|"cut"=>{let id=sketch(&mut d,if act=="cut"{-2.}else{24.},rect(2.,2.)); let tool=d.extrude(id,if act=="cut"{30.}else{3.}).unwrap();d.combine(if act=="cut"{CombineMode::Cut}else{CombineMode::Union},&[l,tool])},
 "aux"=>{let ids=[30.,31.,32.].map(|z|sketch(&mut d,z,rect(1.,1.)));let other=d.loft(&ids).unwrap();d.combine(CombineMode::Union,&[l,other])},
 "pattern"=>d.pattern(l,PatternKind::Linear{axis:Axis::X,spacing:120.,count:2}),
 "mirror"=>d.mirror(l,Plane3::Yz,100.,false),
 "shell"=>{let p=FacePick{point:[0.,0.,25.],normal:[0.,0.,1.]};let id=d.shell(l,1.,Some(p)).unwrap();d.set_pick_names(id,vec![m.face_at(p.point,p.normal).and_then(|i|m.face_name(i as usize).cloned())]);Some(id)},
 "fillet"|"chamfer"|"rimfillet"|"rimchamfer"=>{
 let Some(p)=(if act.starts_with("rim"){Some([if t.starts_with("R30"){15.}else{20.},0.,0.])}else{edge}) else{println!("NO EDGE {tag}");continue};
 let Some(i)=m.edge_at(p) else {println!("NO PICK {tag}");continue};
 let id=if act.ends_with("fillet"){d.fillet(l,0.5,vec![p])}else{d.chamfer(l,0.5,vec![p])}.unwrap();
 d.set_pick_names(id,vec![m.edge_name(i as usize)]);Some(id)},
 _=>{let Some(i)=side else {println!("NO FLAT {tag}");continue};
 let f=&m.face_info[i];
 if act=="hole"{let p=FacePick{point:f.middle,normal:f.normal.unwrap()};let id=d.hole(l,1.,Some(2.),p).unwrap();d.set_pick_names(id,vec![m.face_name(i).cloned()]);Some(id)}
 else if let Some((name,grid,plane))=m.sketch_support(i){
 if act=="plane"{d.add_reference_plane(ReferencePlane{support:PlaneSupport::Face(PlaneFace{target:l,grid,plane}),offset:0.},vec![name]).ok()}
 else if act=="upto"{let s=d.add_sketch_placed(Plane::Yz,[0.,0.,12.5],[0.;3]).unwrap();d.try_sketch_add(s,rect(2.,2.)).unwrap();let b=d.extrude(s,20.).unwrap();let id=d.combine(CombineMode::Cut,&[l,b]).unwrap();d.set_extrusion_end(id,ExtrusionEnd::UpToFace,Some(name)).unwrap();Some(id)}
 else{let fr=m.resolve_sketch_plane(&name,&grid,plane).unwrap();let s=d.add_sketch(plane);d.attach_sketch(s,l,name,grid,plane,(fr.position,fr.rotation)).unwrap();d.try_sketch_add(s,rect(2.,2.)).unwrap();d.extrude(s,3.)}}
 else{println!("NO SUPPORT {tag}");continue}}
 };
 if let Some(r)=root{read(&tag,&d,r,true);}else{println!("NO ROW {tag}");}
 }
}
fn one(line:&str){
 let mut fields=line.split_whitespace();
 let t=fields.next().unwrap();let _=fields.next();let _=fields.next();let variant=fields.next().unwrap();
 let mut num=||fields.next().unwrap().parse::<f64>().unwrap();
 let h=num();let count=num() as usize;let mut d=Document::new();let mut ids=vec![];
 for j in 0..count{
 let mut pts:Vec<[f64;2]>=(0..num() as usize).map(|_|[num(),num()]).collect();
 let z=h*j as f64/(count-1) as f64;
 if variant=="cw"{pts.reverse();}
 let flip=variant=="flip"&&j==1;
 let id=d.add_sketch_placed(Plane::Xy,[0.,0.,z],if flip{[180.,0.,0.]}else{[0.;3]}).unwrap();
 let o=match variant{
 "circle"=>Outline::Circle{center:[0.;2],radius:pts[2][0]},
 "mixed" if j==1=>Outline::Circle{center:[0.;2],radius:14.},
 "rect"=>Outline::Rect{center:std::array::from_fn(|k|(pts[0][k]+pts[2][k])/2.),size:std::array::from_fn(|k|pts[2][k]-pts[0][k])},
 _=>Outline::Path{start:pts[0],segments:pts[1..].iter().map(|&to|Segment::Line{to}).collect()}};
 d.try_sketch_add(id,o).unwrap();ids.push(id);
 }
 let l=d.loft(&ids).unwrap();
 read(t,&d,l,false);
 if matches!(t,"R30_0_20"|"P40x20_20x20_0"|"turnedRect"|"P100x4_2x2_0"){extras(t,&d,l);}
}
fn main(){
 for line in fs::read_to_string(format!("{}/cases",folder())).unwrap().lines(){
 if std::panic::catch_unwind(||one(line)).is_err(){println!("PANIC {line}");}
 }
}
