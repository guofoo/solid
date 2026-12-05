include!("replay_edges_helpers.inc");
use solid_engine::{Engine,MeshEngine,ProjectedCurve};
use solid_model::{Shape,ShapeKind};
#[test]fn replace_selected_point_on(){
 for w in [2.,8.,80.]{
 let mut d=Document::new();let stock=d.add(ShapeKind::Box);d.set_shape(stock,Shape::Box{width:w,height:10.,depth:60.});
 let mut engine=MeshEngine::new();let mesh=engine.build(&d.tagged_solid_of(stock).unwrap()).unwrap();
 let face=mesh.face_at([0.,5.,0.],[0.,1.,0.]).unwrap() as usize;
 let(name,grid,plane)=mesh.sketch_support(face).unwrap();let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
 let edges=mesh.project_edges(&name,frame).unwrap();let s=d.add_sketch(plane);d.attach_sketch(s,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
 let edge_at=|x:f64|edges.iter().find(|e|e.boundary && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if (a[0]-x).abs()<1e-7 && (b[0]-x).abs()<1e-7)).unwrap();
 let source=d.convert_edges(s,std::slice::from_ref(edge_at(w/2.)),true).unwrap()[0];let c=circ(&mut d,s,[w/2.-3.,0.],3.);
 let p=d.sketch_add_point(s,[w/2.,0.],&[]).unwrap();
 let added=d.sketch_constrain_many(s,&[PointOn(p,source),PointOn(p,c),TangentAt(source,c,p),Diameter(c,6.)]);eprintln!("START w={w} {added:?}");let Ok(ids)=added else{continue};
 save(&mut d,&format!("replace-{w}-before"));let path=out().join(format!("replace-{w}-save-existing.solid"));d.save(&path).unwrap();let initial=fs::read(&path).unwrap();let edit=d.replace_part_edge(s,source,&ids[..1],edge_at(-w/2.),None,&edges);
 eprintln!("RESULT w={w} {edit:?} notes={:?} {}",d.take_name_notes(),state(&d,s));let save_result=d.save(&path);eprintln!("SAVE w={w} {save_result:?} existing_unchanged={}",fs::read(&path).unwrap()==initial);if save_result.is_ok(){fs::copy(&path,out().join(format!("replace-{w}-after.solid"))).unwrap();}
 if edit.is_ok(){let g=d.sketch_geometry(s).unwrap();let center=pt(&d,s,cv(&d,s,c).center().unwrap());let radius=d.sketch_state(s).unwrap().radii.iter().find(|r|r.0==c).unwrap().1;let named=pt(&d,s,p);
 eprintln!("GAP w={w} p={named:?} p_to_original={} centre={center:?} radius={radius} support_gap={} saved={:?}",(named[0]-w/2.).abs(),((center[0]-w/2.).abs()-radius).abs(),g.constraints);
 let reread=if save_result.is_ok(){Document::open(&path)}else{Document::from_json(&d.to_json())};match reread{Ok(v)=>eprintln!("REOPEN w={w} {:?} {}",v.open_notes(),state(&v,s)),Err(e)=>eprintln!("REOPEN ERROR {w} {e}")};}
 }}
