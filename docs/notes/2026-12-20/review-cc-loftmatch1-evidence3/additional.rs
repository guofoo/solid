fn proof(){
 for line in fs::read_to_string(base().join("proof.txt")).unwrap().lines(){
 let fields:Vec<usize>=line.split('-').skip(1).map(|a|a.parse().unwrap()).collect();
 let (f,n,lean,j)=(fields[0],fields[1],fields[2] as f64,fields[3]);
 let name=format!("proof-{line}");
 begin(&name);
 let file=base().join(format!("{name}.solid.unchecked"));
 if mode()=="main"{
 let mut d=Document::new();let mut ids=vec![];
 let Solid::Loft{sections}=stock(f,n,lean,Plane::Xy,[0.;3],1.,0) else{unreachable!()};
 for a in sections{
 let id=d.add_sketch_placed(Plane::Xy,a.frame.position,[0.;3]).unwrap();
 d.try_sketch_add(id,a.profile.outlines[0].clone()).unwrap();ids.push(id);
 }
 let l=d.loft(&ids).unwrap();
 let r=d.shell(l,j as f64/10.,Some(FacePick{normal:[0.,0.,1.],point:[lean,0.,25.]})).unwrap();
 d.set_pick_names(r,vec![None]);fs::write(&file,d.to_json()).unwrap();
 }
 let text=fs::read_to_string(&file).unwrap();
 let d=Document::from_json(&text).unwrap();
 let l=last(&d);let s=d.tagged_solid_of(l).unwrap();
 let raw=rawbuild(&name,&s);
 println!("VERIFY\t{line}\t{}\t{}\t{:?}",raw==fs::read(base().join(format!("{}-E-{f}-{n}-{lean}.raw",mode()))).unwrap(),d.to_json()==text,d.open_notes());
 display(&name,s.clone());
 if mode()=="head"{
 begin(&format!("history-{name}"));
 if let Some(h)=d.build_history(l,&mut MeshEngine::new(),&||false){if let Some(r)=h.rows.get(&l){
 println!("HIST\t{name}\t{:?}\t{:?}",r.reason(),r.mesh.as_ref().map(|m|m.volume));}}
 }
 assert_eq!(text,fs::read_to_string(&file).unwrap());
 }}
fn large(){
 for (w,h,z,degrees) in [(1700.,1700.,1700.,44_f64),(1800.,1800.,1800.,44.),(3000.,3000.,3000.,44.),(30000.,30000.,30000.,44.),(1300.,130.,700.,76.),(1200.,120.,600.,75.)]{
 let name=format!("large-{w}");begin(&name);
 let file=base().join(format!("{name}.solid.unchecked"));
 if mode()=="main"{
 let mut d=Document::new();let mut ids=vec![];
 for (height,deg) in [(0.,0.),(z,degrees)]{
 let id=d.add_sketch_placed(Plane::Xy,[0.,0.,height],[0.;3]).unwrap();d.try_sketch_add(id,path(spin(box2(w,h),deg.to_radians()))).unwrap();ids.push(id);}
 d.loft(&ids).unwrap();fs::write(&file,d.to_json()).unwrap();
 }
 let d=Document::from_json(&fs::read_to_string(file).unwrap()).unwrap();
 let s=d.tagged_solid_of(last(&d)).unwrap();rawbuild(&name,&s);display(&name,s);
 }
}
