#[path="support/temp_place.rs"] mod temp_place;
use solid_engine::{Engine,MeshEngine,ProjectedCurve,Constraint,Plane,Mesh};use solid_model::{Document,ShapeKind,Shape,PlaneSupport,ReferencePlane};
use std::collections::HashSet;
#[test]fn ri2_unaffected_projected_edge(){
 for reference in [false,true]{
 let mut d=Document::new();let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:20.,height:10.,depth:10.});d.set_position(b,[0.;3]);
 let outer=d.add(ShapeKind::Box);d.set_shape(outer,Shape::Box{width:50.,height:50.,depth:50.});d.set_position(outer,[0.;3]);let f=d.combine(solid_model::CombineMode::Intersect,&[outer,b]).unwrap();let s=if reference{let p=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Base(Plane::Xy),offset:0.},vec![]).unwrap();d.add_sketch_on_plane(p).unwrap()}else{d.add_sketch(Plane::Xy)};
 let pt=d.sketch_add_point(s,[12.,0.],&[]).unwrap();let mut e=MeshEngine::new();let m=e.build(&d.sketch_plane_query(s).unwrap()).unwrap();
 let edge=m.sketch_edges.iter().find(|edge|edge.unique&&edge.source==Some(f)&&edge.name.faces.iter().all(|name|name.item==b)&&matches!(edge.curve,Some(ProjectedCurve::Line{a,b})if a[0]==10.&&b[0]==10.)).unwrap();
 d.edit_on_part(s,None,|d|{let c=d.convert_edges(s,std::slice::from_ref(edge),true)?[0];d.sketch_constrain(s,Constraint::DistanceToLine(pt,c,2.))}).unwrap();
 let p=temp_place::TempPlace::new("ref-after-deleting-finish");let path=p.join("part.solid");d.save(&path).unwrap();let before=std::fs::read(&path).unwrap();
 let q=d.delete_plan(&[f],&HashSet::new()).unwrap();println!("SOURCE ref={reference} initial name={} source={:?} ask={} bar={:?}",edge.name.description,edge.source,q.asks(),q.question());
 if q.asks(){d.delete_planned(&q).unwrap();}else{d.delete_rows(&[f],&Default::default()).unwrap();}
 println!("RETARGET sources={:?} true_owner={b} wrong_owner={outer}",d.support_ids(s));assert!(d.item(s).is_some());let m=e.build(&d.sketch_plane_query(s).unwrap()).unwrap();
 let same=m.sketch_edges.iter().filter(|other|other.name.faces==edge.name.faces).count();
 println!("SOURCE after ref={reference} truth error={:?} art present count={same} stock volume={} point={:?}",m.sketch_error,e.build(&d.tagged_solid_of(b).unwrap()).unwrap().volume,m.sketch_geometry.as_ref().and_then(|x|x.points.iter().find(|p|p.0==pt)));
 d.save(&path).unwrap();std::fs::copy(&path,std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap()).join(format!("project-released-{reference}.solid"))).unwrap();let reopened=Document::open(&path).unwrap();let m=e.build(&reopened.sketch_plane_query(s).unwrap()).unwrap();println!("SOURCE reopened error={:?}",m.sketch_error);
 assert!(d.undo());d.save(&path).unwrap();assert_eq!(before,std::fs::read(path).unwrap());
 }
}

