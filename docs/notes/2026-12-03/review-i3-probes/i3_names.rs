#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document,ShapeKind};
#[test]fn headings_created_after_a_rename(){for variant in 0..3{
 let mut d=Document::new();let a=d.add(ShapeKind::Box);d.rename_part_row(a,"Part 2").unwrap();
 let b=match variant{0=>d.add(ShapeKind::Cylinder),1=>d.duplicate(&[a])[0],_=>{let b=d.add(ShapeKind::Cylinder);d.undo();d.redo();b}};
 let place=temp_place::TempPlace::new("headings");let path=place.join("tworows.solid");d.save(&path).unwrap();
 println!("NAMES {variant} a={a} b={b} names={:?} repeated={:?} reopen={:?}",d.part_headings(),d.repeated_names(),Document::open(&path).unwrap().part_headings());
 }}
#[test]fn hole_and_referenced_boss_together(){
 let mut d=Document::open(std::path::Path::new("../../docs/notes/2026-12-03/by-hand-7/tray-v1.solid")).unwrap();let before=d.to_json();
 let q=d.delete_plan(&[6,8],&Default::default()).unwrap();println!("TRAY asks={} {}",q.asks(),q.question());println!("DELETE {:?}",d.delete_unasked(&[6,8],&Default::default()));
 let place=temp_place::TempPlace::new("tray");let path=place.join("tray.solid");d.save(&path).unwrap();let after=Document::open(&path).unwrap();
 for i in after.items(){println!("LEFT {} {} support={:?} refs={:?}",i.id,i.name,after.support_ids(i.id),after.references_of(i.id));}
 assert!(d.undo());assert_eq!(d.to_json(),before);
}
#[test]fn names_exposed_by_a_boolean_and_import(){
 use solid_model::CombineMode;use solid_engine::{StepFile,Solid};
 let mut d=Document::new();let a=d.add(ShapeKind::Box);let b=d.add(ShapeKind::Cylinder);assert!(d.rename_part_row(b,"Peg").is_ok());let i=d.combine(CombineMode::Intersect,&[a,b]).unwrap();let moved=d.rename_part_row(i,"Peg");println!("RENAME VISIBLE {moved:?} {:?}",d.part_headings());
 let q=d.delete_plan(&[i],&Default::default()).unwrap();if q.asks(){d.delete_planned(&q).unwrap();}else{d.delete_unasked(&[i],&Default::default()).unwrap();}
 println!("RELEASED HEADINGS {:?} collisions={:?}",d.part_headings(),d.repeated_names());assert!(d.undo());println!("UNDO HEADINGS {:?}",d.part_headings());
 for labels in [["Shaft","Collar"],["Shaft","Shaft"]]{
 let mut s=StepFile::default();for (index,label) in labels.iter().enumerate(){s.add(label,&Solid::Box{size:[5.,5.,5.]},[10.*index as f64,0.,0.],[0.;3]).unwrap();}
 let text=String::from_utf8(s.finish().unwrap()).unwrap();let (mut doc,_)=Document::from_step(&text).unwrap();println!("IMPORT {labels:?} names={:?} repeated={:?}",doc.part_headings(),doc.repeated_names());
 let orig=doc.to_json();let id=doc.items()[0].id;let copies=doc.duplicate(&[id]);let after=doc.to_json();let bad=doc.rename_row(copies[0],"Shaft");println!("IMPORT COPY names={:?} refused={bad:?} unchanged={}",doc.part_headings(),after==doc.to_json());assert!(doc.undo());println!("IMPORT UNDO {} roots",doc.roots().len());assert_eq!(doc.items(),Document::from_json(&orig).unwrap().items());}
}
#[test]fn satellite_on_a_face(){use solid_engine::{MeshEngine,Engine,Outline};
 let home=std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());let mut d=Document::open(&home.join("failure-last.solid")).unwrap();let a=2;let m=MeshEngine::new().build(&d.tagged_solid_of(a).unwrap()).unwrap();
 let f=m.face_at([0.,10.,0.],[0.,1.,0.]).unwrap() as usize;let(n,g,p)=m.sketch_support(f).unwrap();let frame=m.resolve_sketch_plane(&n,&g,p).unwrap();let s=d.add_sketch(p);d.attach_sketch(s,a,n,g,p,(frame.position,frame.rotation)).unwrap();
 d.set_separate_body(s,true);d.try_sketch_add(s,Outline::Circle{center:[0.;2],radius:3.}).unwrap();let boss=d.extrude(s,6.).unwrap();d.rename_row(s,"Satellite Sketch").unwrap();d.rename_row(boss,"Satellite Boss").unwrap();
 let place=temp_place::TempPlace::new("cross-support");let file=place.join("dependent.solid");d.save(&file).unwrap();std::fs::copy(file,home.join("satellite-source.solid")).unwrap();
}
