fn main(){
 let (mut d,c)=cyl();
 let b=d.chamfer(c,0.5,vec![[5.,0.,10.]]).unwrap();
 let pat=|spacing|PatternKind::Linear{axis:Axis::Z,spacing,count:2};
 let body=d.pattern(b,pat(20.)).unwrap();d.set_whole_body(body,true);
 let h=radial(&mut d,body,25.,false,4.);
 assert!(d.set_pattern(body,pat(10.)));
 println!("chamfer\t{}",measure_doc(&d,Some(body),h));
 let(mut d,b)=cyl();
 let p=|spacing|PatternKind::Linear{axis:Axis::X,count:2,spacing};
 let body=d.pattern(b,p(20.)).unwrap();
 let at=[20.,0.,10.];
 let h=landing(&mut d,body,at,"centre");
 assert!(d.set_pattern(body,p(8.)));
 println!("round\t{}",measure_doc(&d,Some(body),h));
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
