#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document,Shape,ShapeKind,CombineMode};
use solid_engine::{MeshEngine,MeshPart,MeshHit};
use std::f64::consts::PI;
use std::collections::HashSet;
fn crossed(r:f64)->f64{let k=1./r;let(mut a,mut b,mut sum,mut p)=(1.,(1.-k*k).sqrt(),k*k/2.,1.);
 for _ in 0..40{let c=(a-b)/2.;sum+=p*c*c;p*=2.;let new=(a+b)/2.;b=(a*b).sqrt();a=new;}
 let kk=PI/(2.*a);let ee=kk*(1.-sum);8.*r/3.*((r*r+1.)*ee-(r*r-1.)*kk)}
#[test]fn versions_ends_and_the_opposite_end(){
 for (version,upper,remove_maker) in [38,42].into_iter().flat_map(|v|[false,true].into_iter().flat_map(move|u|[false,true].map(|m|(v,u,m)))){
 let mut doc=Document::new();let c=doc.add(ShapeKind::Cylinder);let r=if version==42{10.}else{12.};let height=if version==42{60.}else{40.};
 doc.set_shape(c,Shape::Cylinder{radius:r,height});doc.set_position(c,[0.;3]);let trim=doc.add(ShapeKind::Box);
 if version==42 {let turn=[11.,0.,23.];let n=solid_engine::placement_matrix([0.;3],turn).map(|row|row[1]);
 doc.set_shape(trim,Shape::Box{width:20.*r,height:10.*r,depth:20.*r});doc.set_rotation(trim,turn);doc.set_position(trim,[-5.*r*n[0],-2.*r-5.*r*n[1],-5.*r*n[2]]);
 }else{doc.set_shape(trim,Shape::Box{width:40.,height:10.,depth:40.});doc.set_position(trim,[0.,-19.,0.]);}
 let cut=doc.combine(CombineMode::Cut,&[c,trim]).unwrap();let mut engine=MeshEngine::new();let budget=std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));let stock=engine.build_within(&doc.tagged_solid_of(cut).unwrap(),budget).unwrap();
 let(point,normal)=if version==42{([0.,0.,r],[0.,0.,1.])}else{([r,-5.,0.],[1.,0.,0.])};let face=stock.face_at(point,normal).unwrap();
 let picked=stock.cylinder_hole_pick(MeshHit{part:MeshPart::Face(face),point,normal}).unwrap().unwrap();let guide=picked.guide.clone();let h=doc.hole_on_cylinder(cut,picked,2.).unwrap();if upper{doc.use_other_cylinder_end(h,&guide);}
 let json=doc.to_json();println!("authored file version={version} upper={upper} {}",json.lines().nth(2).unwrap());assert!(json.contains(&format!(r#""version": {version}"#)));assert_eq!(json.contains(r#""exact_end": true"#),version==42);let mut d=Document::from_json(&json).unwrap();
 let dir=temp_place::TempPlace::new("versions-end");let path=dir.join("hub.solid");d.save(&path).unwrap();let original=std::fs::read(&path).unwrap();let id=if remove_maker{c}else{cut};
 let predicted=PI*r*r*(if version==42{50.}else{34.})-crossed(r);let bb=engine.build_within(&d.tagged_solid_of(h).unwrap(),budget).unwrap();let v=bb.volume;println!("RAD stock={} volume={v} predicted={predicted} exact={} stockexact={}",stock.volume,bb.exact,stock.exact);assert!(bb.exact&&(v-predicted).abs()<if version==42{0.0005}else{1e-5});
 let q=d.delete_plan(&[id],&HashSet::new()).unwrap();println!("RAD version={version} upper={upper} maker={remove_maker} before_y={} before_v={v} hand={predicted} asks={} {}",d.cylinder_hole_guide(h,&stock).unwrap().rays[1][1][1],q.asks(),q.question());
 if q.asks(){d.delete_planned(&q).unwrap();}else{d.delete_rows(&[id],&HashSet::new()).unwrap();}
 if !remove_maker{let m=engine.build_within(&d.tagged_solid_of(c).unwrap(),budget).unwrap();let v=engine.build_within(&d.tagged_solid_of(h).unwrap(),budget).unwrap();let y=d.cylinder_hole_guide(h,&m).unwrap().rays[1][1][1];let hand=PI*r*r*height-crossed(r);println!("RAD survivor y={y} volume={} hand={hand} exact={}",v.volume,v.exact);assert!(v.exact&&(v.volume-hand).abs()<if version==42{0.0005}else{1e-5});}
 else{assert!(d.items().is_empty());}
 assert!(d.undo());d.save(&path).unwrap();assert_eq!(std::fs::read(path).unwrap(),original);
 }
}

