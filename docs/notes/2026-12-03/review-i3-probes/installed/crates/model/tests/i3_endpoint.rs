#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document,ShapeKind,Shape,CombineMode};
use solid_engine::{Engine,MeshEngine};
#[test] fn edge_of_two_stock_faces_with_cutter_at_one_end(){
 let mut d=Document::new();let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:60.,height:10.,depth:40.});d.set_position(b,[0.;3]);
 let t=d.add(ShapeKind::Box);d.set_shape(t,Shape::Box{width:10.,height:20.,depth:8.});d.set_position(t,[30.,0.,0.]);let cut=d.combine(CombineMode::Cut,&[b,t]).unwrap();
 let mut e=MeshEngine::new();let m=e.build(&d.tagged_solid_of(cut).unwrap()).unwrap();let pt=[30.,5.,12.];let old=m.edge_at(pt).unwrap();let name=m.edge_name(old as usize).unwrap();
 println!("END reference faces={:?} ends={:?} span={} name={}",name.faces,name.ends,m.edge_info[old as usize].length,name.description);
 let c=d.chamfer(cut,1.,vec![pt]).unwrap();d.set_pick_names(c,vec![Some(name)]);
 let hand=24000.-5.*10.*8.-16.*0.5;let before=e.build(&d.tagged_solid_of(c).unwrap()).unwrap();assert!((before.volume-hand).abs()<1e-6);
 let place=temp_place::TempPlace::new("end-of-named-edge");let path=place.join("part.solid");d.save(&path).unwrap();let bytes=std::fs::read(&path).unwrap();let q=d.delete_plan(&[cut],&Default::default()).unwrap();
 println!("END delete asks={} plan={} rows={:?}",q.asks(),q.question(),q.rows);if q.asks(){d.delete_planned(&q).unwrap();}else{d.delete_rows(&[cut],&Default::default()).unwrap();}
 let row=d.item(c);println!("END survived={} before={} hand={} after={:?} whole-edge target={}",row.is_some(),before.volume,hand,row.map(|_|e.build(&d.tagged_solid_of(c).unwrap()).map(|m|(m.volume,m.exact))),24000.-40.*0.5);
 assert!(d.undo());d.save(&path).unwrap();assert_eq!(std::fs::read(path).unwrap(),bytes);
}

