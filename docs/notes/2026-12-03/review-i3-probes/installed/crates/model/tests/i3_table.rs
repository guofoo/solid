#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document,ShapeKind,Shape,CombineMode};
use solid_engine::{Engine,MeshEngine,Outline,Plane,Segment,FacePick};
use std::{path::{Path,PathBuf},collections::BTreeSet,fs};
fn run(d:&Document, selected:&[u64],key:&str){
 let place=temp_place::TempPlace::new("delete-table");let path=place.join("body.solid");let mut d=Document::from_json(&d.to_json()).unwrap();d.save(&path).unwrap();let before=fs::read(&path).unwrap();
 let q=d.delete_plan(selected,&Default::default()).unwrap();let ids:BTreeSet<_>=d.items().iter().map(|i|i.id).collect();
 let said=if q.asks(){d.delete_planned(&q).map(|s|s.1)}else{d.delete_unasked(selected,&Default::default()).map(|s|s.1)};let gone:Vec<_>=ids.into_iter().filter(|&id|d.item(id).is_none()).collect();assert!(said.is_ok());
 println!("CASE {key} selected={selected:?} asked={} bar={} listed={:?} gone={gone:?} receipt={said:?} survivors={:?}",q.asks(),q.question(),q.rows,d.items().iter().map(|i|(i.id,&i.name)).collect::<Vec<_>>());
 d.save(&path).unwrap();let reopened=Document::open(&path).unwrap();if key=="tray-hole-and-its-support"{fs::copy(&path,PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap()).join("tray-deleted.solid")).unwrap();let m=MeshEngine::new().build(&reopened.sketch_plane_query(7).unwrap());println!("LOOSE QUERY {:?}",m.map(|m|m.sketch_error.clone()));}for root in reopened.roots(){
 if root.is_body(){match reopened.build_history(root.id,&mut MeshEngine::new(),&||false){Some(h)=>println!("STATE {key} {} failures={:?} waiting={:?}",root.name,h.failed_items(&reopened).map(|i|&i.name).collect::<Vec<_>>(),h.rows.iter().filter_map(|(i,r)|r.waiting_for.map(|w|(i,w))).collect::<Vec<_>>()),None=>println!("STATE {key} no history")}}}
 assert!(d.undo());d.save(&path).unwrap();let same=fs::read(&path).unwrap()==before;println!("UNDO {key} {selected:?} bytes_same={same}");
}
#[test]fn own_sketches(){for kind in ["Loft","Sweep"]{
 let mut d=Document::new();let p=d.add_sketch(Plane::Yz);d.try_sketch_add(p,Outline::Circle{center:[0.;2],radius:2.}).unwrap();
 let (second,top)=if kind=="Loft"{let s=d.add_sketch_placed(Plane::Yz,[15.,0.,0.],[0.;3]).unwrap();d.try_sketch_add(s,Outline::Circle{center:[0.;2],radius:3.}).unwrap();(s,d.loft(&[p,s]).unwrap())}
 else{let s=d.add_sketch(Plane::Xy);d.sketch_add_path(s,[0.;2],&[Segment::Line{to:[15.,0.]}],&[]).unwrap();(s,d.sweep(p,s).unwrap())};
 d.save(&PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap()).join(format!("owner-{kind}.solid"))).unwrap();for sel in [[p],[second],[top]]{run(&d,&sel,kind);}
 }}
#[test]fn references(){
 let mut d=Document::new();let a=d.add(ShapeKind::Cylinder);d.set_position(a,[0.;3]);let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:20.,height:40.,depth:20.});d.set_position(b,[12.,0.,0.]);let u=d.combine(CombineMode::Union,&[b,a]).unwrap();
 let mut e=MeshEngine::new();let m=e.build(&d.tagged_solid_of(u).unwrap()).unwrap();
 let edge=(0..m.edge_info.len()).find_map(|i|m.straight_edge_name(i).ok()).unwrap();
 let flat=(0..m.face_info.len()).find_map(|i|m.flat_face_normal(solid_engine::MeshPart::Face(i as u32)).and_then(|_|m.face_name(i).cloned())).unwrap();
 let round=(0..m.face_info.len()).find_map(|i|m.round_face(i).and_then(|_|m.face_name(i).cloned())).unwrap();
 for mode in ["line-edge","line-axis","ring-axis","mirror-face","shell"]{let mut t=Document::from_json(&d.to_json()).unwrap();let next=match mode{
 "line-edge"=>t.pattern_on_edge(u,4.,2,edge.clone()),"line-axis"=>t.pattern_along_cylinder(u,3.,2,round.clone()),"ring-axis"=>t.pattern_about_pick(u,60.,2,round.clone()),
 "mirror-face"=>t.mirror_on_face(u,flat.clone()),_=>{let idx=m.face_at([12.,20.,0.],[0.,1.,0.]).unwrap();let h=t.shell(u,1.,Some(FacePick{point:[12.,20.,0.],normal:[0.,1.,0.]})).unwrap();t.set_pick_names(h,vec![m.face_name(idx as usize).cloned()]);Some(h)}}.unwrap();
 println!("DEPS {mode} {:?}",t.references_of(next));for id in [u,a,b]{run(&t,&[id],mode);}}
 let cp=d.duplicate(&[u]);let clone=cp[0];run(&d,&[u],"duplicate-independent");run(&d,&[clone],"duplicate-reverse");
}
#[test]fn turn_refs(){let dir=PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());
 for key in ["shaft","shift"]{let d=Document::open(&dir.join(format!("turn-{key}.solid"))).unwrap();for id in [3,4,5]{run(&d,&[id],key);}}
 let doc=Document::open(Path::new("../../docs/notes/2026-12-03/by-hand-7/tray-v1.solid")).unwrap();
 run(&doc,&[6,8],"tray-hole-and-its-support");
}
fn ribbed(d: &mut Document, e: &mut MeshEngine) -> (u64, u64, u64) {
    use solid_engine::Segment;
    let line = |to| Segment::Line { to };
    let path = d.add_sketch(Plane::Xy);
    d.sketch_add_path(path, [0., 0.], &[[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.], [0., 0.]].map(line), &[]).unwrap();
    let stock = d.extrude(path, 80.).unwrap();
    d.set_extrude(stock, 80., true);
    let tab = d.add(ShapeKind::Box);
    d.set_shape(tab, Shape::Box { width: 4., height: 2., depth: 12. });
    d.set_position(tab, [-2., 20., 6.]);
    let part = d.combine(CombineMode::Union, &[stock, tab]).unwrap();
    let m = e.build(&d.tagged_solid_of(part).unwrap()).unwrap();
    let face = m.face_at([-2., 20., 12.], [0., 0., 1.]).unwrap() as usize;
    let (n, g, p) = m.sketch_support(face).unwrap();
    let f = m.resolve_sketch_plane(&n, &g, p).unwrap();
    let sk = d.add_sketch(p);
    d.attach_sketch(sk, part, n, g, p, (f.position, f.rotation)).unwrap();
    let uv = |pt: [f64; 3]| { let (a, b, _) = f.axes(); [a, b].map(|u| (0..3).map(|k| u[k] * (pt[k] - f.position[k])).sum()) };
    d.sketch_add_path(sk, uv([6., 36., 12.]), &[line(uv([36., 6., 12.]))], &[]).unwrap();
    let rib = d.commit_built_section(d.revision(), &solid_model::Kind::Rib { source: part, sketch: sk, thickness: 6., flipped: false }).unwrap();
    (rib, sk, part)
}


#[test]fn rib_deletes(){let mut d=Document::new();let(top,sk,stock)=ribbed(&mut d,&mut MeshEngine::new());d.save(&PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap()).join("rib-for-selection.solid")).unwrap();for id in [sk,stock,top]{run(&d,&[id],"Rib");}}
#[test]fn groove_chamfer(){let dir=PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());let mut d=Document::open(&dir.join("turn-shaft.solid")).unwrap();let mut e=MeshEngine::new();let m=e.build(&d.tagged_solid_of(5).unwrap()).unwrap();let spot=[4.,12.,0.];let i=m.edge_at(spot).unwrap();let n=m.edge_name(i as usize).unwrap();let cham=d.chamfer(5,0.5,vec![spot]).unwrap();d.set_pick_names(cham,vec![Some(n)]);let after=e.build(&d.tagged_solid_of(cham).unwrap()).unwrap();println!("GROOVE CHAMFER base={} new={} exact={}",m.volume,after.volume,after.exact);d.save(&dir.join("groove-chamfer.solid")).unwrap();run(&d,&[5],"chamfer-on-groove");}
