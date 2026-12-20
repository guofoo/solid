fn tag(d:&mut Document,h:u64,how:&str){
 let mut n=d.item(h).unwrap().pick_names.clone();
 let face=n[0].as_mut().unwrap();
 if how=="legacy"{face.fixed_to.clear();}
 if how=="bare"{face.faces[0].parents.retain(|f|f.role!="instance 0");}
 if how=="copy"{assert!(!face.fixed_to.is_empty());}
 d.set_pick_names(h,n);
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
fn emit(d:&Document,r:u64,h:u64,k:&str,how:&str,kind:&str,to:P3){
 let text=d.to_json(); let re=Document::from_json(&text).unwrap();assert_eq!(re.to_json(),text);
 let mark=text.contains("fixed_to");let zero=text.contains("instance 0");
 let a=measure_doc(&re,Some(r),h);
 println!("{k}\t{how}\t{kind}\t{to:?}\t{mark}\t{zero}\t{a}");
}
fn main(){
for how in ["original","copy","legacy","bare"]{
 let orig=how=="original"||how=="bare";
 for k in ["linear","mirror","circle"]{
 for kind in ["anchor","centre","offset"]{
 let (mut d,b,_)=plate_with_boss(k=="circle");
 let pat=|a|if k=="circle"{PatternKind::Circular{axis:Axis::Z,center:[0.;3],angle:a,count:4}}else{PatternKind::Linear{axis:Axis::X,spacing:a,count:3}};
 let r=if k=="mirror"{d.mirror_with_mode(b,Plane3::Yz,0.,true,false).unwrap()}else{d.pattern(b,pat(if k=="circle"{90.}else{20.})).unwrap()};
 if d.item(r).unwrap().kind.whole_body()==Some(true){assert!(d.set_whole_body(r,false));}
 let p=if orig{[-20.,-15.,20.]}else if k=="circle"{[15.,-20.,20.]}else{[20.,-15.,20.]};
 let h=landing(&mut d,r,p,kind);tag(&mut d,h,how);
 if k=="mirror"{assert!(d.set_mirror(r,Plane3::Yz,-15.,true));}else{assert!(d.set_pattern(r,pat(if k=="circle"{80.}else{10.})))}
 let mut to=if orig{[-20.,-15.,19.]}else if k=="circle"{[11.299152741,-22.300877726,19.]}else if k=="mirror"{[-10.,-15.,19.]}else{[0.,-15.,19.]};
 if kind=="offset"{to[0]+=1.;}
 emit(&d,r,h,k,how,kind,to);
 }
 }
 for k in ["axial","mirror-z"]{for upper in [false,true]{
 let (mut d,c)=cyl();
 let pat=|spacing|PatternKind::Linear{axis:Axis::Z,spacing,count:2};
 let r=if k=="axial"{d.pattern(c,pat(20.)).unwrap()}else{d.mirror_with_mode(c,Plane3::Xy,15.,true,true).unwrap()};
 let h=radial(&mut d,r,if orig{5.}else{25.},upper,3.);tag(&mut d,h,how);
 if k=="axial"{assert!(d.set_pattern(r,pat(10.)))}else{assert!(d.set_mirror(r,Plane3::Xy,10.,true))}
 let q=if upper{7.}else{3.};
 emit(&d,r,h,k,how,if upper{"upper"}else{"lower"},[0.,0.,if orig{q}else if k=="axial"{10.+q}else{20.-q}]);
 }}
}
}
