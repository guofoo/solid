#[path="support/temp_place.rs"] mod temp_place;
use solid_engine::{MeshEngine,MeshHit,MeshPart};
use solid_model::{Document,Shape,ShapeKind,CombineMode};
use std::{path::PathBuf,f64::consts::PI};
fn block(d:&mut Document,w:f64,h:f64,z:f64,y:f64)->u64{let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:w,height:h,depth:z});d.set_position(b,[0.,y,0.]);b}
fn main_build(d:&Document,id:u64)->std::sync::Arc<solid_engine::Mesh>{MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"))).unwrap()}
#[test]fn a_radial_end_on_a_tool_branch(){for upper in [false,true]{
 let mut d=Document::new();let shaft=d.add(ShapeKind::Cylinder);d.set_shape(shaft,Shape::Cylinder{radius:12.,height:40.});d.set_position(shaft,[0.;3]);
 let slab=block(&mut d,60.,12.,60.,-16.);let cutter=block(&mut d,70.,8.,70.,-10.);
 let nested=d.combine(CombineMode::Cut,&[slab,cutter]).unwrap();let slabmesh=main_build(&d,nested);
 let ep=slabmesh.edge_info.iter().map(|e|e.middle).min_by(|a,b|a[1].total_cmp(&b[1])).unwrap();
 let name=slabmesh.edge_name(slabmesh.edge_at(ep).unwrap() as usize);
 let fillet=d.fillet(nested,0.5,vec![ep]).unwrap();d.set_pick_names(fillet,vec![name]);
 let cut=d.combine(CombineMode::Cut,&[shaft,fillet]).unwrap();let m=main_build(&d,cut);
 let pt=[12.,-5.,0.];let face=m.face_at(pt,[1.,0.,0.]).unwrap();let pick=m.cylinder_hole_pick(MeshHit{part:MeshPart::Face(face),point:pt,normal:[1.,0.,0.]}).unwrap().unwrap();
 let guide=pick.guide.clone();let h=d.hole_on_cylinder(cut,pick,2.).unwrap();if upper{d.use_other_cylinder_end(h,&guide);}
 let y=d.cylinder_hole_guide(h,&m).unwrap().rays[1][1][1];let before=main_build(&d,h);let p=temp_place::TempPlace::new("nested-end");let file=p.join("body.solid");d.save(&file).unwrap();let bytes=std::fs::read(&file).unwrap();
 let path=PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());std::fs::copy(&file,path.join(format!("nested-end-{upper}.solid"))).unwrap();
 let q=d.delete_plan(&[nested],&Default::default()).unwrap();println!("NESTED {upper} cutter={nested} outer={cut} hole={h} refs={:?} asked={} bar={} rows={:?}",d.references_of(h),q.asks(),q.question(),q.rows);
 let message=if q.asks(){d.delete_planned(&q).map(|r|r.1)}else{d.delete_unasked(&[nested],&Default::default()).map(|r|r.1)};println!("RESULT {message:?}");
 if d.item(h).is_some(){let m2=main_build(&d,cut);let after=main_build(&d,h);let y2=d.cylinder_hole_guide(h,&m2).unwrap().rays[1][1][1];
 println!("SHIFT {upper} y={y} -> {y2} v={} -> {} delta={} expected={} exact={}/{} fresh stock={} -> {}",before.volume,after.volume,after.volume-before.volume,-4.*PI*144.,before.exact,after.exact,m.volume,m2.volume);
 d.save(&file).unwrap();let again=Document::open(&file).unwrap();let e=main_build(&again,cut);println!("REOPEN {upper} y={} hole_present={}",again.cylinder_hole_guide(h,&e).unwrap().rays[1][1][1],again.item(h).is_some());}
 assert!(d.undo());d.save(&file).unwrap();assert_eq!(bytes,std::fs::read(file).unwrap());
}}
