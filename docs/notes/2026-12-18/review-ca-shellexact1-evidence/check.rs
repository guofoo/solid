use solid_engine::*;
use solid_model::{Document,CombineMode,ShapeKind,Shape};
fn section(d:&mut Document,size:[f64;2],y:f64)->u64{
 let id=d.add_sketch_placed(Plane::Xz,[0.,y,0.],[0.;3]).unwrap();
 d.try_sketch_add(id,Outline::Rect{center:[0.;2],size}).unwrap();id
}
fn show(label:&str,solid:&Solid)->std::sync::Arc<Mesh>{
 let m=MeshEngine::new().build(solid).unwrap();
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,e)=m.shown_centre(0.);
 println!("ROW {label} {} {:.9} {:.9} {:.9?} {:.3} {:.3} {:.3?} err {:.5e} {:.5e} {:.5e} {:?}",m.exact,v.value,a.value,c,v.shown(),a.shown(),c.map(|x|rounded_within(x,e)),v.error,a.error,e,m.approximation_reason());
 m
}
fn main(){
 let dir=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("parts");
 let save=std::env::args().nth(1).is_some();
 let mut cases=vec![("one",16.,8.,30.,15.,40.,2.),("double",32.,16.,60.,30.,80.,4.),("five",80.,40.,150.,75.,200.,20.),("thin",32.,16.,60.,30.,80.,1.),("closed",32.,16.,60.,30.,80.,4.),("steep",20.,10.,80.,20.,60.,3.),("square",32.,32.,60.,60.,80.,4.),("mine",26.,14.,70.,42.,95.,2.5)];
 for key in ["bare","cut","fillet","chamfer","hole","sketch","mirror","sweep"]{cases.push((key,32.,16.,60.,30.,80.,4.));}
 for (label,w,d,u,v,h,t) in cases{
 let path=dir.join(format!("{label}.solid"));
 if save{
 let mut doc=Document::new();
 let a=section(&mut doc,[w,d],0.);let b=section(&mut doc,[u,v],h);
 let l=doc.loft(&[a,b]).unwrap();
 let m=MeshEngine::new().build(&doc.tagged_solid_of(l).unwrap()).unwrap();
 let id=match label{
 "bare"=>l,
 "cut"=>{let tool=doc.add(ShapeKind::Box);doc.set_shape(tool,Shape::Box{width:20.,height:40.,depth:20.});doc.set_position(tool,[0.,40.,15.]);doc.combine(CombineMode::Cut,&[l,tool]).unwrap()},
 "fillet"|"chamfer"=>{let p=[23.,40.,11.5];let name=m.edge_name(m.edge_at(p).unwrap() as usize).unwrap();let id=if label=="fillet"{doc.fillet(l,2.,vec![p])}else{doc.chamfer(l,2.,vec![p])}.unwrap();doc.set_pick_names(id,vec![Some(name)]);id},
 "hole"|"sketch"=>{let i=m.face_info.iter().position(|f|f.normal.is_some_and(|n|n[0]>0.9)).unwrap();
 if label=="hole"{let id=doc.hole(l,4.,Some(5.),FacePick{point:[23.,40.,0.],normal:m.face_info[i].normal.unwrap()}).unwrap();doc.set_pick_names(id,vec![m.face_name(i).cloned()]);id}
 else {let (name,grid,plane)=m.sketch_support(i).unwrap();let fr=m.resolve_sketch_plane(&name,&grid,plane).unwrap();let s=doc.add_sketch(plane);doc.attach_sketch(s,l,name,grid,plane,(fr.position,fr.rotation)).unwrap();doc.try_sketch_add(s,Outline::Rect{center:[0.;2],size:[4.,4.]}).unwrap();doc.extrude(s,3.).unwrap()}},
 "mirror"=>doc.mirror(l,Plane3::Yz,55.,true).unwrap(),
 "sweep"=>{doc=Document::new();let s=section(&mut doc,[12.,6.],0.);let p=doc.add_sketch(Plane::Xy);doc.sketch_add_path(p,[0.;2],&[Segment::Line{to:[0.,30.]}],&[]).unwrap();doc.sweep(s,p).unwrap()},
 _=>{let top=FacePick{point:[0.,h,0.],normal:[0.,1.,0.]};let id=doc.shell(l,t,(label!="closed").then_some(top)).unwrap();if label!="closed"{doc.set_pick_names(id,vec![m.face_name(m.face_at(top.point,top.normal).unwrap() as usize).cloned()]);}id}
 };
 doc.save(&path).unwrap();std::fs::write(path.with_extension("id"),id.to_string()).unwrap();
 }
 let doc=Document::open(&path).unwrap();let id=std::fs::read_to_string(path.with_extension("id")).unwrap().parse().unwrap();
 let solid=doc.tagged_solid_of(id).unwrap();
 let m=show(label,&solid);
 if label=="bare"{
 for (i,f) in m.face_info.iter().enumerate(){println!("FACE {:.5?} {:?}",f.normal,m.face_name(i));}
 for (i,f) in m.edge_info.iter().enumerate(){println!("EDGE {:.5?} {:?}",f.middle,m.edge_name(i));}
 }
 if label=="bare"||label=="double"{
 let step=path.with_extension("step");
 if save{let mut file=StepFile::default();match file.add(label,&solid,[0.;3],[0.;3]){Ok(_)=>std::fs::write(&step,file.finish().unwrap()).unwrap(),Err(e)=>println!("step err {e:?}")}}
 if step.exists(){match import_step(&std::fs::read_to_string(step).unwrap()){Ok(r)=>{for (_,body) in r.bodies{show(&format!("step-{label}"),&Solid::Imported(body));}},Err(e)=>println!("import err {e:?}")}}
 }
 if label=="sketch"{println!("SKETCH {:?} {:?}",m.exact_bounds,doc.sketch_attachment(4));}
 }
 show("sphere",&Solid::Shell{solid:Box::new(Solid::Sphere{radius:20.}),thickness:2.,open:vec![]});
}
