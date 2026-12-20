fn main(){
 for round in [false,true]{
 let mut d=Document::new();
 let s=d.add_sketch(Plane::Xy);
 let outline=if round{Outline::Circle{center:[0.,0.],radius:5.}}else{Outline::Rect{center:[0.;2],size:[10.;2]}};
 d.try_sketch_add(s,outline).unwrap();
 d.try_sketch_add(s,Outline::Circle{center:if round{[0.;2]}else{[-3.,-3.]},radius:1.}).unwrap();
 let seed=d.extrude(s,10.).unwrap();
 let pat=|spacing|PatternKind::Linear{axis:if round{Axis::Z}else{Axis::X},spacing,count:2};
 let body=d.pattern(seed,pat(20.)).unwrap();
 let h=if round{radial(&mut d,body,25.,false,4.)}else{landing(&mut d,body,[20.,0.,10.],"centre")};
 println!("made\t{round}\t{}",measure_doc(&d,Some(body),h));
 assert!(d.set_pattern(body,pat(10.)));
 println!("joined\t{round}\t{}",measure_doc(&d,Some(body),h));
 }
}
fn landing(d:&mut Document,r:u64,at:P3,kind:&str)->u64{
 let m=mesh_ok(d,r);
 let i=m.face_at(at,UP).unwrap() as usize;
 let (hit,mut n)=m.anchored_hole_entry(m.face_name(i).unwrap(),FacePick{point:at,normal:UP}).unwrap();
 let id=d.hole(r,2.,Some(2.),hit).unwrap();
 if kind=="centre"{let hp=HolePlacement::new(&m,solid_engine::placement_matrix([0.;3],[0.;3]),hit,Some(&n)).unwrap();
 let (p,q)=hp.centred().unwrap();d.set_hole_pick(id,p);n=q;}
 if kind=="offset"{n.set_offset([1.,0.]);}
 d.set_pick_names(id,vec![Some(n)]);id
}
fn radial(d:&mut Document,r:u64,z:f64,upper:bool,dist:f64)->u64{
 let m=mesh_ok(d,r);let point=[5.,0.,z];let normal=[1.,0.,0.];
 let fi=m.face_at(point,normal).unwrap();
 let mut pick=m.cylinder_hole_pick(MeshHit{part:MeshPart::Face(fi),point,normal}).unwrap().unwrap();
 pick.location.upper=upper;pick.location.from_end=dist;
 d.hole_on_cylinder(r,pick,2.).unwrap()
}
fn cyl()->(Document,u64){
 let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
 d.try_sketch_add(s,Outline::Circle{center:[0.,0.],radius:5.}).unwrap();
 let c=d.extrude(s,10.).unwrap();(d,c)
}
