use solid_engine::{Curve, Engine, FacePick, HolePlacement, Mesh, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::sync::Arc;

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }

fn rect(c: [f64; 2], w: f64, h: f64) -> Outline { Outline::Rect { center: c, size: [w, h] } }
fn circle(r: f64) -> Outline { Outline::Circle { center: [0.; 2], radius: r } }
fn triangle() -> Outline {
    Outline::Path { start: [-6., -5.], segments: vec![Segment::Line { to: [6., -5.] }, Segment::Line { to: [0., 6.] }] }
}

fn section(d: &mut Document, plane: Plane, at: [f64; 3], o: Outline) -> ItemId {
    let id = d.add_sketch_placed(plane, at, [0.; 3]).unwrap();
    d.try_sketch_add(id, o).unwrap();
    id
}

fn loft(d: &mut Document, outlines: &[Outline]) -> ItemId {
    let ids: Vec<ItemId> = outlines.iter().enumerate().map(|(i, o)| section(d, Plane::Xy, [0., 0., 20. * i as f64], o.clone())).collect();
    d.loft(&ids).unwrap()
}
#[path="support/temp_place.rs"] mod temp_place;
use solid_engine::{Constraint,ProjectedCurve,PickName};
use solid_model::{DrawRelation,ReferencePlane,PlaneSupport};
fn evidence(n:&str)->std::path::PathBuf{std::path::PathBuf::from(std::env::var("E").unwrap()).join(format!("{n}.solid"))}
fn dump(n:&str,d:&Document){std::fs::write(evidence(n),d.to_json()).unwrap()}
fn square(w:f64)->Outline{rect([0.;2],w,w)}
fn path(w:f64,h:f64,shift:usize,step:usize)->Outline{
 let (x,y)=(w/2.,h/2.);
 let pts=[[-x,-y],[x,-y],[x,y],[-x,y]];
 Outline::Path{start:pts[shift],segments:(1..4).map(|i|Segment::Line{to:pts[(shift+step*i)%4]}).collect()}
}
fn rounded()->Outline{
 let k=8.+2f64.sqrt();
 Outline::Path{start:[-8.,-10.],segments:vec![
 Segment::Line{to:[8.,-10.]},Segment::Arc{through:[k,-k],to:[10.,-8.]},
 Segment::Line{to:[10.,8.]},Segment::Arc{through:[k,k],to:[8.,10.]},
 Segment::Line{to:[-8.,10.]},Segment::Arc{through:[-k,k],to:[-10.,8.]},
 Segment::Line{to:[-10.,-8.]},Segment::Arc{through:[-k,-k],to:[-8.,-10.]}]}
}
fn describe(n:&str,d:&Document,s:ItemId,l:ItemId,root:ItemId,z:f64,top:f64){
 let g=d.sketch_geometry(s).unwrap();
 let pt=|id|g.points.iter().find(|p|p.0==id).unwrap().1;
 let mut lines=vec![];
 for &(id,c) in &g.curves{if let Curve::Line{a,b}=c{lines.push((id,pt(a),pt(b)))}}
 let m=build(d,root);
 println!("LINES {n} {lines:?}");
 let (mut yes,mut no,mut wrong)=(0,0,0);
 for (i,f) in m.face_info.iter().enumerate(){
   let pick=m.face_names.get(i).and_then(|x|x.as_ref());
   let mut vs:Vec<_>=m.face_triangles().filter(|t|t.0==i as u32).flat_map(|t|t.1).collect();
   if [z,top].iter().any(|h|vs.iter().all(|p|(p[2]-h).abs()<1e-6)){continue}
   if pick.is_some_and(|p|p.faces[0].item!=l){continue}
   vs.retain(|p|(p[2]-z).abs()<1e-6);
   vs.sort_by(|a,b|a.partial_cmp(b).unwrap()); vs.dedup();
   let mut ids=vec![];
   for &(id,a,b) in &lines{
     let (u,v)=(b[0]-a[0],b[1]-a[1]);
     let on=vs.iter().filter(|p|{let (x,y)=(p[0]-a[0],p[1]-a[1]);(x*v-y*u).abs()<1e-6 && x*u+y*v>=-1e-6 && x*u+y*v<=u*u+v*v+1e-6}).count();
     if on>=2{ids.push(id)}
   }
   if let Some(p)=pick{yes+=1; if ids.as_slice()!=[p.faces[0].curve.unwrap_or(0)]{wrong+=1}}else{no+=1}
   println!("FACE {n} {i} {:?} base={vs:?} actual={ids:?} name={pick:?} selectable={} normal={:?}",f.middle,m.face_name(i).is_some(),f.normal);
 }
 println!("COUNT {n} exact={} named={yes} unnamed={no} wrong={wrong} v={:.6}",m.exact,m.volume);
}
#[test]
fn review_shapes(){
 for (n,os,r) in [
 ("wide",vec![rect([0.;2],100.,4.),square(2.)],0.),
 ("narrow",vec![square(2.),rect([0.;2],100.,4.)],0.),
 ("round",vec![square(20.),circle(5.)],0.),
 ("triangle",vec![triangle(),square(10.)],0.),
 ("arcs",vec![rounded(),square(10.)],0.),
 ("turn45",vec![rect([0.;2],20.,14.),rect([0.;2],10.,8.)],45.),
 ("turn90",vec![rect([0.;2],20.,14.),rect([0.;2],10.,8.)],90.),
 ("three",vec![square(20.),square(14.),square(10.)],0.),
 ("large",vec![square(20.),square(10.)],0.),
 ("small",vec![square(10.),square(20.)],0.),
 ("reverse",vec![path(20.,14.,0,3),square(10.)],0.),
 ("startRight",vec![path(20.,14.,1,1),square(10.)],0.),
 ("offset",vec![square(20.),square(10.)],0.),
 ("split",vec![square(10.),square(10.)],0.)]{
 let mut d=Document::new();
 let z=if n=="offset"{7.}else{0.};
 let mut ss=vec![];
 for (i,o) in os.iter().enumerate(){
  let at=z+20.*i as f64;
  let sk=if n=="offset"{let p=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Base(Plane::Xy),offset:at},vec![]).unwrap();d.add_sketch_on_plane(p).unwrap()}else{d.add_sketch_placed(Plane::Xy,[0.,0.,at],[0.,0.,if i==1{r}else{0.}]).unwrap()};
  d.try_sketch_add(sk,o.clone()).unwrap(); ss.push(sk)
 }
 let Ok(l)=d.loft(&ss) else{println!("REFUSED {n} {:?}",d.loft(&ss));continue};
 let root=if n=="split"{
 let s=section(&mut d,Plane::Xy,[0.,0.,-1.],rect([0.,-5.],2.,6.));
 let tool=d.extrude(s,22.).unwrap();d.combine(CombineMode::Cut,&[l,tool]).unwrap()
 }else{l};
 dump(n,&d);describe(n,&d,ss[0],l,root,z,z+20.*(os.len()-1)as f64);
 }
}
fn finish(d:&mut Document,l:ItemId,m:&Mesh,at:[f64;3],kind:&str)->(ItemId,PickName){
 let p=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
 let f=if kind=="chamfer"{d.chamfer(l,1.,vec![at])}else{d.fillet(l,1.,vec![at])}.unwrap();
 d.set_pick_names(f,vec![Some(p.clone())]); (f,p)
}
fn attach(d:&mut Document,l:ItemId,m:&Mesh,i:usize)->(ItemId,PickName){
 let (name,grid,plane)=m.sketch_support(i).unwrap(); let fr=m.resolve_sketch_plane(&name,&grid,plane).unwrap();
 let sk=d.add_sketch(plane);d.attach_sketch(sk,l,name.clone(),grid,plane,(fr.position,fr.rotation)).unwrap();
 d.try_sketch_add(sk,square(4.)).unwrap();(d.extrude(sk,3.).unwrap(),name)
}
fn state(d:&Document,root:ItemId)->String{
 match d.build_history(root,&mut MeshEngine::new(),&||false){
 None=>format!("no history"),
 Some(h)=>{
 let reasons=h.rows.iter().filter_map(|(id,r)|r.reason().map(|s|(*id,s))).collect::<Vec<_>>();
 let Some(m)=h.rows[&root].mesh.as_ref() else{return format!("no mesh {reasons:?}")};
 let curved=m.face_info.iter().filter(|f|f.normal.is_none()).map(|f|f.middle).collect::<Vec<_>>();
 format!("v={:.6} exact={} box={:?}..{:?} curved={curved:?} issues={reasons:?} unheld={}",m.volume,m.exact,m.min,m.max,m.unheld_ends.len())
 }}
}
fn edit(d:&mut Document,how:&str){
 d.begin_group();
 match how{
 "move"=>{assert!(d.sketch_set(1,1,rect([1.,0.],22.,14.)))},
 "transition"=>{assert!(d.sketch_set(1,1,path(22.,14.,1,1)))},
 "order"=>{assert!(d.sketch_remove(1,1));d.try_sketch_add(1,path(20.,14.,1,1)).unwrap();},
 _=>{
 let g=d.sketch_geometry(1).unwrap();
 let k=if how=="redraw"{2}else{1};
 let Curve::Line{a,b}=g.curves.iter().find(|p|p.0==k).unwrap().1 else{panic!()};
 let pt=|id|g.points.iter().find(|p|p.0==id).unwrap().1;
 let mut seg=vec![];
 if how=="add"{seg.push(Segment::Line{to:[0.,-9.]})}
 seg.push(Segment::Line{to:pt(b)});
 d.sketch_remove_curve(1,k).unwrap();
 d.sketch_add_path(1,pt(a),&seg,&[DrawRelation::Shared(0,a),DrawRelation::Shared(seg.len(),b)]).unwrap();
 }}
 d.end_group();
}
#[test]
fn review_edits(){
 for how in ["move","redraw","add","order","other","transition"]{
 for kind in ["sketch","fillet"]{
 let mut d=Document::new();
 let os=if how=="transition"{vec![path(20.,14.,1,1);2]}else{vec![rect([0.;2],20.,14.),rect([0.;2],10.,8.)]};
 let l=loft(&mut d,&os);let m=build(&d,l);
 let face=m.face_info.iter().position(|f|f.normal.is_some_and(|n|n[0]>0.9)).unwrap();
 let (root,pick)=if kind=="sketch"{attach(&mut d,l,&m,face)}else{finish(&mut d,l,&m,if how=="transition"{[10.,0.,20.]}else{[5.,0.,20.]},kind)};
 let name=format!("edit-{how}-{kind}");
 let check=|phase:&str,d:&Document|{
 let m=build(d,l);
 let at=if kind=="sketch"{m.named_face_index(&pick).map(|i|m.face_info[i].middle)}else{m.named_edge_index(&pick).map(|i|m.edge_info[i].middle)};
 println!("EDIT {name} {phase} {} resolves={at:?} {}",pick.description,state(d,root));
 };
 check("before",&d);dump(&format!("{name}-before"),&d);
 edit(&mut d,how);dump(&name,&d);check("after",&d);
 if kind=="sketch"{describe(how,&d,1,l,l,0.,20.)}
 assert!(d.undo());check("undo",&d);assert!(d.redo());check("redo",&d);
 }}
}
fn disk(n:&str,d:&mut Document,l:ItemId,root:ItemId){
 let place=temp_place::TempPlace::inside(&std::path::PathBuf::from(std::env::var("E").unwrap()),"round");
 let file=place.join("probe.solid");
 println!("ROUND {n} start {} picks={:?}",state(d,root),d.item(root).unwrap().pick_names);
 d.save(&file).unwrap();std::fs::copy(&file,evidence(n)).unwrap();
 let mut x=Document::open(&file).unwrap();
 println!("ROUND {n} open {} same={} notes={:?} picks={:?}",state(&x,root),x.to_json()==d.to_json(),x.open_notes(),x.item(root).unwrap().pick_names);
 x.save(&place.join("again.solid")).unwrap();dump(&format!("{n}-again"),&x);
 for (phase,a) in [("live",d),("reopened",&mut x)]{
 a.set_position(l,[0.,2.,0.]);println!("ROUND {n} {phase} moved {}",state(a,root));
 assert!(a.undo());println!("ROUND {n} {phase} undo {}",state(a,root));
 assert!(a.redo());println!("ROUND {n} {phase} redo {}",state(a,root));
 }
}
#[test]
fn review_round(){
 for n in ["fillet","chamfer","cap","sketch","hole","linear","circular","faceLine","freeLine"]{
 let mut d=Document::new();let l=loft(&mut d,&[square(10.),square(10.)]);let m=build(&d,l);
 let drill=FacePick{point:[0.,0.,20.],normal:[0.,0.,1.]};
 let top=m.face_at(drill.point,drill.normal).unwrap() as usize;
 let fe=[0.,-5.,20.];let le=[-5.,0.,20.];
 let root=match n{
 "fillet"|"chamfer"=>finish(&mut d,l,&m,[5.,5.,10.],n).0,
 "sketch"=>attach(&mut d,l,&m,m.face_info.iter().position(|f|f.normal.is_some_and(|v|v[1]< -0.9)).unwrap()).0,
 "cap"=>{let h=d.hole(l,2.,None,drill).unwrap();d.set_pick_names(h,vec![m.face_name(top).cloned()]);h},
 "hole"=>{
 let p=HolePlacement::new(&m,solid_engine::placement_matrix([0.;3],[0.;3]),drill,m.face_name(top)).unwrap();
 let a=p.edge_at(m.edge_at(fe).unwrap() as usize,fe).unwrap();let b=p.edge_at(m.edge_at(le).unwrap() as usize,le).unwrap();
 let (_,names)=p.from_edges(&[a,b]).unwrap();let (at,names)=p.at_edge_distances(&names,[3.,2.]).unwrap();
 let h=d.hole(l,2.,None,at).unwrap();d.set_pick_names(h,names);h},
 "linear"|"circular"=>{
 let h=d.hole(l,1.,None,drill).unwrap();let body=build(&d,h);let i=body.edge_at(fe).unwrap() as usize;
 if n=="linear"{d.pattern_on_edge(h,2.,3,body.straight_edge_name(i).unwrap()).unwrap()}else{
 let p=d.pattern_about_pick(h,90.,2,body.edge_name(i).unwrap()).unwrap();assert!(d.set_whole_body(p,true));p}},
 _=>{
 let (sk,es)=if n=="faceLine"{
 let (name,grid,plane)=m.sketch_support(top).unwrap();let fr=m.resolve_sketch_plane(&name,&grid,plane).unwrap();let sk=d.add_sketch(plane);let es=m.project_edges(&name,fr).unwrap();
 d.attach_sketch(sk,l,name,grid,plane,(fr.position,fr.rotation)).unwrap();(sk,es.to_vec())
 }else{let sk=d.add_sketch_placed(Plane::Xy,[0.,0.,40.],[0.;3]).unwrap();
 let e=build_query(&d,sk,l);(sk,e.sketch_edges.to_vec())};
 d.try_sketch_add(sk,rect([0.;2],10.,3.)).unwrap();
 let e=es.into_iter().find(|e|e.unique && e.name.faces.iter().any(|f|f.curve==Some(1))&&e.name.faces.iter().any(|f|f.role=="section cap")&&matches!(e.curve,Some(ProjectedCurve::Line{..}))).unwrap();
 let c=d.edit_on_part(sk,None,|d|d.convert_edges(sk,&[e],true)).unwrap()[0];
 d.edit_on_part(sk,None,|d|d.sketch_constrain_many(sk,&[Constraint::Equal(1,c),Constraint::Length(2,3.)])).unwrap();
 d.extrude(sk,3.).unwrap()
 }};
 disk(n,&mut d,l,root)
 }
}
fn build_query(d:&Document,sk:ItemId,l:ItemId)->Arc<Mesh>{MeshEngine::new().build(&d.sketch_projection_query(sk,&[l],&Default::default(),&Default::default()).unwrap()).unwrap()}
#[test]
fn review_disk_more(){
 for n in ["sideHole","shell","sidePlane"]{
 let mut d=Document::new();let l=loft(&mut d,&[square(10.),square(10.)]);let m=build(&d,l);
 let at=FacePick{point:[0.,-5.,10.],normal:[0.,-1.,0.]};
 let i=m.face_at(at.point,at.normal).unwrap() as usize;
 let pick=m.face_name(i).unwrap().clone();
 let root=if n=="sidePlane"{
 let (name,grid,plane)=m.sketch_support(i).unwrap();
 let r=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Face(solid_model::PlaneFace{target:l,grid,plane}),offset:2.},vec![name]).unwrap();
 let sk=d.add_sketch_on_plane(r).unwrap();d.try_sketch_add(sk,square(2.)).unwrap();d.extrude(sk,2.).unwrap()
 }else{
 let r=if n=="shell"{d.shell(l,1.,Some(at))}else{d.hole(l,2.,None,at)}.unwrap();
 d.set_pick_names(r,vec![Some(pick)]);r};
 disk(n,&mut d,l,root)
 }
}
#[test]
fn review_swap(){
 for n in ["fillet","chamfer"]{
 let mut d=Document::new();let l=loft(&mut d,&[square(10.),square(10.)]);let m=build(&d,l);
 let (root,_)=finish(&mut d,l,&m,[5.,5.,10.],n);
 d.set_position(l,[0.,10.,0.]);
 let place=temp_place::TempPlace::inside(&std::path::PathBuf::from(std::env::var("E").unwrap()),"reopen");
 let file=place.join("probe.solid");d.save(&file).unwrap();std::fs::copy(&file,evidence(&format!("shifted{n}"))).unwrap();
 let x=Document::open(&file).unwrap();
 for (phase,a) in [("live",&d),("disk",&x)]{
 let m=build(a,root);
 let edges:Vec<_>=m.edge_info.iter().filter(|e|e.length>19.99).map(|e|e.middle).collect();
 println!("SHIFT {n} {phase} {} notes={:?} verticals={edges:?}",state(a,root),a.open_notes());
 }
 }
}
#[test]
fn review_again(){
 let mut d=Document::open(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-12/review-al-5-evidence/parts/loft-start.solid.unchecked")).unwrap();
 let get=|s:&str| d.items().iter().find(|i|i.name==s).unwrap().id;
 let (l,cut,r)=(get("Loft 1"),get("Cut 1"),get("Chamfer 1"));
 let m=build(&d,cut);
 let solid_model::Kind::Chamfer{edges,..}=&d.item(r).unwrap().kind else{panic!()};
 let names=edges.iter().map(|p|m.edge_name(m.edge_at(*p).unwrap() as usize)).collect();
 d.set_pick_names(r,names);dump("again",&d);
 let mut x=Document::open(&evidence("again")).unwrap();
 for (phase,a) in [("live",&mut d),("disk",&mut x)]{
 println!("AGAIN {phase} notes={:?} names={:?}",a.open_notes(),a.item(r).unwrap().pick_names);
 println!("AGAIN {phase} before {}",state(a,r));
 a.set_position(l,[0.,12.,0.]);println!("AGAIN {phase} after {}",state(a,r));
 }
}
#[test]
fn review_control(){
 for (n,at,os) in [
 ("edit",[5.,0.,20.],vec![rect([0.;2],20.,14.),rect([0.;2],10.,8.)]),
 ("shift",[5.,5.,10.],vec![square(10.),square(10.)])]{
 let mut d=Document::new();let l=loft(&mut d,&os);let m=build(&d,l);
 let r=d.fillet(l,1.,vec![at]).unwrap();
 let p=m.edge_name(m.edge_at(at).unwrap() as usize);
 println!("CONTROL {n} named={p:?}");
 d.set_pick_names(r,vec![p]);println!("CONTROL {n} before {}",state(&d,r));
 if n=="edit"{edit(&mut d,"other")}else{d.set_position(l,[0.,10.,0.])}
 println!("CONTROL {n} after {}",state(&d,r));
 let x=Document::from_json(&d.to_json()).unwrap();
 println!("CONTROL {n} reopened {} notes={:?}",state(&x,r),x.open_notes());
 }
}
#[test]
fn review_before_and_swap(){
 for kind in ["fillet","sketch"]{
 let mut d=Document::new();let l=loft(&mut d,&[rect([0.;2],20.,14.),rect([0.;2],10.,8.)]);let m=build(&d,l);
 let i=m.face_info.iter().position(|f|f.normal.is_some_and(|n|n[0]>0.9)).unwrap();
 let (root,pick)=if kind=="sketch"{attach(&mut d,l,&m,i)}else{finish(&mut d,l,&m,[5.,0.,20.],kind)};
 let show=|phase:&str,d:&Document|{
 let m=build(d,l);let at=if kind=="sketch"{m.named_face_index(&pick).map(|i|m.face_info[i].middle)}else{m.named_edge_index(&pick).map(|i|m.edge_info[i].middle)};
 println!("PROBE {kind} {phase} resolved={at:?} {}",state(d,root))};
 show("initial",&d);
 let swapped=d.to_json().replace("\"sections\": [1, 2]","\"sections\": [2, 1]");assert_ne!(swapped,d.to_json());
 let x=Document::from_json(&swapped).unwrap();show("swapped",&x);
 d.begin_group();
 let g=d.sketch_geometry(1).unwrap();
 let Curve::Line{a,b}=g.curves[0].1 else{panic!()};
 let p=|id|g.points.iter().find(|t|t.0==id).unwrap().1;
 d.sketch_remove_curve(1,1).unwrap();
 d.sketch_add_path(1,p(b),&[Segment::Line{to:[0.,-9.]},Segment::Line{to:p(a)}],&[DrawRelation::Shared(0,b),DrawRelation::Shared(2,a)]).unwrap();
 d.end_group();dump(&format!("before-{kind}"),&d);
 show("add",&d);assert!(d.undo());show("undo",&d);assert!(d.redo());show("redo",&d);
 }
}
fn bisect()->Outline{Outline::Path{start:[-10.,-7.],segments:[[0.,-7.],[10.,-7.],[10.,7.],[-10.,7.]].map(|to|Segment::Line{to}).to_vec()}}
fn closed()->Outline{
 let Outline::Path{start,mut segments}=path(20.,14.,2,3) else {panic!()};
 segments.push(Segment::Line{to:start}); Outline::Path{start,segments}
}
#[test]
fn review_variants(){
 let a=||rect([0.;2],20.,14.);let b=||rect([0.;2],10.,8.);
 for (n,os) in [
 ("explicit",vec![closed(),b()]),("implicit",vec![path(20.,14.,2,3),b()]),
 ("explicitBoth",vec![closed(),closed()]),("oneExplicit",vec![closed(),path(20.,14.,2,3)]),
 ("rect",vec![a(),b()]),("rectPath",vec![a(),path(10.,8.,1,3)]),
 ("varOrder",vec![path(20.,14.,2,1),path(10.,8.,3,3)]),("sameSize",vec![path(20.,14.,0,3),path(20.,14.,1,1)]),
 ("halves",vec![bisect(),b()]),("halvesEqual",vec![bisect(),bisect()]),
 ("halvesNext",vec![a(),bisect()]),("offCentre",vec![a(),rect([2.,1.],10.,8.)])
 ]{
 let mut d=Document::new();let mut ids=vec![];
 for (i,o) in os.into_iter().enumerate(){
 let sk=d.add_sketch_placed(Plane::Xy,[0.,0.,20.*i as f64],[0.;3]).unwrap();
 match d.try_sketch_add(sk,o){Ok(_)=>ids.push(sk),Err(e)=>println!("REFUSED {n} {e}")}
 }
 let Ok(l)=d.loft(&ids) else{println!("REFUSED {n} {:?}",d.loft(&ids));continue};
 dump(n,&d);println!("PROFILE {n} {:?}",d.profile_of(ids[0]));
 describe(n,&d,ids[0],l,l,0.,20.);
 }
}
#[test]
fn review_collinear_ref(){
 for kind in ["fillet","sketch"]{
 let mut d=Document::new();let l=loft(&mut d,&[rect([0.;2],20.,14.),rect([0.;2],10.,8.)]);let m=build(&d,l);
 let i=m.face_info.iter().position(|f|f.normal.is_some_and(|n|n[1]< -0.9)).unwrap();
 let (root,_)=if kind=="sketch"{attach(&mut d,l,&m,i)}else{finish(&mut d,l,&m,[0.,-4.,20.],kind)};
 let g=d.sketch_geometry(1).unwrap();let Curve::Line{a,b}=g.curves[0].1 else{panic!()};
 d.begin_group();d.sketch_remove_curve(1,1).unwrap();
 d.sketch_add_path(1,[-10.,-7.],&[Segment::Line{to:[0.,-7.]},Segment::Line{to:[10.,-7.]}],&[DrawRelation::Shared(0,a),DrawRelation::Shared(2,b)]).unwrap();
 d.end_group();println!("HALVES {kind} {}",state(&d,root));dump(&format!("halves{kind}"),&d);
 assert!(d.undo());println!("HALVES {kind} undo {}",state(&d,root));assert!(d.redo());println!("HALVES {kind} redo {}",state(&d,root));
 }
}
#[test]
fn review_on_face(){
 let mut d=Document::new();
 let s=section(&mut d,Plane::Xy,[0.;3],square(40.));let stock=d.extrude(s,7.).unwrap();let m=build(&d,stock);
 let i=m.face_at([0.,0.,7.],[0.,0.,1.]).unwrap() as usize;
 let (name,grid,plane)=m.sketch_support(i).unwrap();let fr=m.resolve_sketch_plane(&name,&grid,plane).unwrap();
 let sk=d.add_sketch(plane);d.attach_sketch(sk,stock,name,grid,plane,(fr.position,fr.rotation)).unwrap();
 d.try_sketch_add(sk,path(20.,14.,1,3)).unwrap();
 let p=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Base(Plane::Xy),offset:27.},vec![]).unwrap();
 let top=d.add_sketch_on_plane(p).unwrap();d.try_sketch_add(top,path(10.,8.,0,1)).unwrap();
 println!("SUPPORT {fr:?}");
 let l=d.loft(&[sk,top]).unwrap();dump("onFace",&d);
 describe("onFace",&d,sk,l,l,7.,27.);
}
#[test]
fn review_windows(){
 for (k,(corner,step,eq,redraw)) in [(1,1,false,0),(0,3,false,0),(2,3,true,0),(3,1,true,2),(0,1,false,1),(0,3,true,4),(1,3,false,3),(3,3,false,2),(2,1,false,4),(0,1,true,1)].into_iter().enumerate(){
 let mut d=Document::new();
 let a=section(&mut d,Plane::Xy,[0.;3],path(20.,14.,corner,step));
 let b=section(&mut d,Plane::Xy,[0.,0.,20.],if eq{path(20.,14.,corner,step)}else{path(10.,8.,corner,step)});
 if redraw>0{for s in [a,b]{let g=d.sketch_geometry(s).unwrap();let Curve::Line{a,b}=g.curves.iter().find(|c|c.0==redraw).unwrap().1 else{panic!()};
 let pt=|id|g.points.iter().find(|p|p.0==id).unwrap().1;
 d.sketch_remove_curve(s,redraw).unwrap();
 d.sketch_add_path(s,pt(a),&[Segment::Line{to:pt(b)}],&[DrawRelation::Shared(0,a),DrawRelation::Shared(1,b)]).unwrap();}}
 let l=d.loft(&[a,b]).unwrap();let n=format!("cell{k}");dump(&n,&d);println!("CELL {n} {corner} {step} {eq} {redraw}");
 describe(&n,&d,a,l,l,0.,20.);
 }
}
#[test]
fn review_repeat(){
 use solid_model::{Axis,PatternKind};
 for repeat in ["pattern","mirror","joined"]{
 for kind in ["fillet","chamfer"]{
 let mut d=Document::new();
 let l=loft(&mut d,&[square(10.),square(10.)]);
 let (r,x)=match repeat{
 "pattern"=>(d.pattern(l,PatternKind::Linear{axis:Axis::X,spacing:20.,count:2}).unwrap(),25.),
 "mirror"=>(d.mirror(l,solid_engine::Plane3::Yz,10.,true).unwrap(),25.),
 _=>(d.pattern(l,PatternKind::Linear{axis:Axis::X,spacing:10.,count:2}).unwrap(),15.)};
 let a=format!("{repeat}{kind}");dump(&format!("{a}seed"),&d);
 let Ok(m)=MeshEngine::new().build(&d.tagged_solid_of(r).unwrap()) else{println!("{a} no stock");continue};
 println!("STOCK {a} exact={} vol={} {:?} {:?}",m.exact,m.volume,m.min,m.max);
 let at=[x,5.,10.];let Some(i)=m.edge_at(at) else{println!("{a} no edge");continue};
 let Some(p)=m.edge_name(i as usize) else{println!("{a} no name");continue};
 println!("PICK {a} {p:?}");
 let root=if kind=="fillet"{d.fillet(r,1.,vec![at])}else{d.chamfer(r,1.,vec![at])}.unwrap();
 d.set_pick_names(root,vec![Some(p)]);
 println!("REPEAT {a} initial {}",state(&d,root));
 dump(&format!("{a}initial"),&d);
 d.set_position(r,[0.,10.,0.]);
 dump(&a,&d);
 let again=Document::open(&evidence(&a)).unwrap();
 println!("REOPEN {a} same={} notes={:?} picks={:?}",d.to_json()==again.to_json(),again.open_notes(),again.item(root).unwrap().pick_names);
 for (phase,doc) in [("live",&d),("disk",&again)]{
 let m=build(doc,root);
 let edges:Vec<_>=m.edge_info.iter().filter(|e|e.length>19.99&&e.middle[0]>x-1.1).map(|e|e.middle).collect();
 println!("REPEAT {a} {phase} {} centre={:?} verticals={edges:?}",state(doc,root),m.centre);
 }
 }}
}
#[test]
fn review_exchange(){
 for n in ["fillet","chamfer","sketch","shell","sideHole","hole","linear","circular","freeLine","faceLine","sidePlane"]{
 let text=std::fs::read_to_string(evidence(n)).unwrap();
 let changed=text.replace("\"sections\": [1, 2]","\"sections\": [2, 1]");assert_ne!(changed,text);
 let x=Document::from_json(&changed).unwrap();let r=x.items().last().unwrap().id;
 println!("EXCHANGE {n} {} notes={:?}",state(&x,r),x.open_notes());
 }
}
#[test]
fn copy_of_loft_keeps_the_finished_corner_on_reopen() {
    use solid_model::{Axis,PatternKind};
    let mut bad=Vec::new();
    for spacing in [20.,10.,0.] {
        for bevel in [false,true] {
            let mut d=Document::new();
            let l=loft(&mut d,&[square(10.),square(10.)]);
            let (r,x)=if spacing==0. {
                (d.mirror(l,solid_engine::Plane3::Yz,10.,true).unwrap(),25.)
            }else{
                (d.pattern(l,PatternKind::Linear{axis:Axis::X,spacing,count:2}).unwrap(),5.+spacing)
            };
            let m=build(&d,r);
            let at=[x,5.,10.];
            let p=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
            let f=if bevel{d.chamfer(r,1.,vec![at])}else{d.fillet(r,1.,vec![at])}.unwrap();
            d.set_pick_names(f,vec![Some(p)]);
            d.set_position(r,[0.,10.,0.]);
            let live=build(&d,f);
            assert!(live.exact && live.centre[1]<10.);
            let a=format!("roundtrip{spacing}_{bevel}");
            dump(&a,&d);
            let disk=Document::open(&evidence(&a)).unwrap();
            let after=build(&disk,f);
            if !after.exact || after.centre[1]>=10. || disk.to_json()!=d.to_json() || !disk.open_notes().is_empty(){
                bad.push((a,live.centre[1],after.centre[1]));
            }
        }
    }
    assert!(bad.is_empty(), "lost a finish on reopen {bad:?}");
}
