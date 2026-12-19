use solid_engine::{Engine,FacePick,Mesh,MeshEngine,Plane3,ProjectedCurve,ProjectedEdge,RoundDistanceFrom,RoundMeasure,HolePlacement,Outline,Plane};
use solid_model::{Document,ItemId,Shape,ShapeKind,PatternKind,Axis,PlaneSupport,PlaneFace,ReferencePlane,CombineMode};
use std::{sync::Arc,fs,path::PathBuf};
fn base() -> PathBuf { std::env::var_os("REVIEW").unwrap().into() }
fn load(p:&str) -> Document { Document::from_json(&fs::read_to_string(base().join(p)).unwrap()).unwrap() }
fn audit(d:&mut Document,name:&str,prior:&str) {
 let out=d.to_json();
 assert_eq!(Document::from_json(&out).unwrap().to_json(),out);
 assert!(d.undo());
 if name=="duplicate"{assert_eq!(prior.replace(r#""next_id": 6,"#,r#""next_id": 11,"#),d.to_json());}
 else {assert_eq!(prior,d.to_json(),"{name} undo");}
 assert!(d.redo());assert_eq!(out,d.to_json(),"{name} redo");
 println!("EDIT {name} ok");
}
fn describe(d:&Document,id:ItemId){
 for (j,p) in d.item(id).unwrap().pick_names.iter().enumerate(){ if let Some(p)=p{
  println!("SLOT {id} {j} {} => {}",p.description,d.pick_description(p));
 }}
}
#[test]
fn review_group() {
 for order in ["RDX","RXD","XRD","XDR","DRX","DXR"]{
  let mut d=load("rename/before.solid");
  let prior=d.to_json();
  d.begin_group();
  for step in order.chars(){match step{
   'R'=>println!("RENAME {order} {:?}",d.rename_row(4,"Middle")),
   'D'=>assert!(d.release(4)),
   _=>{d.rename_row(3,"Ports").unwrap();}
  }}
  d.end_group();
  describe(&d,5);
  audit(&mut d,order,&prior);
 }
}
#[test]
fn review_hole() {
 let mut d=load("legacy/before.solid");
 assert!(d.release(5));let row=4;
 let mesh=MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
 let pos=FacePick{point:[30.,24.,20.],normal:[0.,0.,1.]};
 let f=mesh.face_at(pos.point,pos.normal).unwrap();
 let pl=HolePlacement::new(&mesh,solid_engine::placement_matrix([0.;3],[0.;3]),pos,mesh.face_name(f as usize)).unwrap();
 let locate=|at|pl.edge_at(mesh.edge_at(at).unwrap() as usize,at).unwrap();
 let (_,names)=pl.from_edges(&[locate([35.,24.,20.]),locate([30.,29.,20.])]).unwrap();
 let (at,names)=pl.at_edge_distances(&names,[4.,5.]).unwrap();
 let id=d.hole(row,2.,None,at).unwrap();
 d.set_pick_names(id,names);d.rename_row(row,"Stops").unwrap();
 println!("DIST {:?} {:?}",d.hole_edge_distances(id),MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).map(|m| (m.exact,m.volume)));
 describe(&d,id);let prior=d.to_json();assert!(d.release(row));describe(&d,id);audit(&mut d,"hole",&prior);
}
fn mide(d:&mut Document,row:ItemId)->ItemId{
 let mesh=MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
 let at=|p,n|{let idx=mesh.face_at(p,n).unwrap();let(name,grid,plane)=mesh.sketch_support(idx as usize).unwrap();(name,PlaneFace{target:row,grid,plane})};
 let (a,bottom)=at([0.,0.,0.],[0.,0.,-1.]);
 let (b,top)=at([30.,24.,20.],[0.,0.,1.]);
 d.add_reference_plane(ReferencePlane{support:PlaneSupport::Midway([bottom,top]),offset:0.},vec![a,b]).unwrap()
}
#[test]
fn review_plane(){
 let mut d=load("legacy/before.solid"); assert!(d.release(5));
 let id=mide(&mut d,4); d.rename_row(4,"Rails").unwrap();
 let mut engine=MeshEngine::new();println!("PLANE {:?}",engine.build(&d.reference_plane_query(id).unwrap()).map(|m|m.sketch_error.clone()));
 describe(&d,id);let prior=d.to_json(); assert!(d.release(4));describe(&d,id);audit(&mut d,"plane",&prior);
}
#[test]
fn review_rims(){
 for mirror in [false,true]{
  let (mut d,first,second)=two_holes();assert!(d.release(second));
  let row=if mirror {d.mirror_with_mode(first,Plane3::Yz,0.,true,false)} else {d.pattern(first,PatternKind::Circular{axis:Axis::Y,center:[0.;3],count:2,angle:360.})}.unwrap();
  let mut eng=MeshEngine::new();let body=eng.build(&d.tagged_solid_of(row).unwrap()).unwrap();assert!(body.exact);
  let top=d.item(first).unwrap().position[1]+5.;
  let sk=attach(&mut d,row,&body,FacePick{point:[0.,top,12.],normal:[0.,1.,0.]});
  let mesh=query(&d,sk,&mut eng);
  let edge=mesh.sketch_edges.iter().find(|e|e.boundary&&matches!(e.curve,Some(ProjectedCurve::Circle{..})) && e.name.faces.iter().any(|f|f.slots().contains(&(row,1)))).unwrap();
  let c=edge.curve.unwrap().center().unwrap();
  let pt=d.sketch_add_point(sk,[c[0],c[1]+9.],&[]).unwrap();
  let id=dimension(&mut d,sk,RoundDistanceFrom::Point(pt),edge);
  let tag=if mirror {"mirror"}else{"circular"};
  d.rename_row(row,"Locators").unwrap();
  let prior=d.to_json();
  for stage in ["before","gone","back"]{
   if stage=="gone"{assert!(d.release(row));audit(&mut d,tag,&prior);}
   if stage=="back"{d=Document::from_json(&d.to_json()).unwrap();}
   let b=eng.build(&d.tagged_solid_of(if stage=="before"{row}else{first}).unwrap()).unwrap();
   println!("RIM {tag} {stage} {} {:.7} {} {:?}",b.exact,b.volume,d.sketch_constraint_name(sk,id).unwrap(),query(&d,sk,&mut eng).sketch_error.as_ref().map(|e|e.message.clone()));
   describe(&d,sk);
   fs::write(base().join(format!("{}-{tag}-{stage}.solid",std::env::var("DRAW").unwrap())),d.to_json()).unwrap();
  }
 }
}
#[test]
fn review_tools(){
 for mode in [CombineMode::Cut,CombineMode::Union,CombineMode::Intersect] {
  let mut d=load("legacy/before.solid");assert!(d.release(5));
  let stock=d.add(ShapeKind::Box);d.set_shape(stock,Shape::Box{width:40.,height:14.,depth:22.});d.set_position(stock,[15.,12.,10.]);
  let holder=mide(&mut d,4);
  let combined=d.combine(mode,&[stock,4]).unwrap();
  d.rename_row(4,"Array").unwrap();let prior=d.to_json();
  println!("TOOL {mode:?} {:?}",d.delete_features(&[combined]));
  println!("SURVIVE {:?} {:?}",d.item(4).is_some(),d.item(holder).is_some());
  describe(&d,holder);audit(&mut d,&format!("{mode:?}"),&prior);
 }
}
#[test]
fn review_calls(){
 for step in ["duplicate","remove_parts","remove","delete_features","delete_plan","unasked","seed","rollback","whole"]{
  let mut d=load("rename/before.solid");d.rename_row(4,"Rails").unwrap();
  if step=="unasked" {assert!(d.release(5));}
  let prior=d.to_json();
  match step{
   "duplicate"=>{let cp=d.duplicate(&[5]);println!("DUP {:?}",cp);assert!(!cp.is_empty());},
   "remove_parts"=>{println!("PART {:?}",d.remove_parts(&[5]));},
   "remove"=>assert_eq!(d.remove(&[5]),[5]),
   "delete_features"=>{d.delete_features(&[4]).unwrap();describe(&d,5);},
   "delete_plan"=>{let plan=d.delete_plan(&[4],&Default::default()).unwrap();assert!(plan.asks());d.delete_planned(&plan).unwrap();assert!(d.item(5).is_none());},
   "unasked"=>{let plan=d.delete_plan(&[4],&Default::default()).unwrap();println!("ASKS {}",plan.asks());d.delete_unasked(&[4],&Default::default()).unwrap();},
   "seed"=>{assert!(!d.release(3));println!("SEED {:?} {:?}",d.delete_features(&[3]),d.seed_insertion_refusal(3));assert_eq!(prior,d.to_json());continue;},
   "rollback"=>{println!("ROLL {:?}",d.rolled_back_rows(3));assert_eq!(prior,d.to_json());continue;},
   _=>{assert!(d.set_whole_body(4,true));let before=d.to_json();println!("WHOLE {}",d.release(3));assert!(d.item(4).is_some());describe(&d,5);audit(&mut d,step,&before);continue;}
  }
  audit(&mut d,step,&prior);
 }
}
#[test]
fn review_volumes(){
 for p in fs::read_to_string(base().join("batch2")).unwrap().lines(){
  let d=load(p);
  let mut results=vec![];
  for root in d.items().iter().filter(|i|i.is_body()&&d.parent_of(i.id).is_none()){
   let h=d.build_history(root.id,&mut MeshEngine::new(),&||false).unwrap();
   let mut rows:Vec<_>=h.rows.iter().map(|(i,v)|(*i,v.failure.is_some(),v.mesh.as_ref().map(|m|(m.exact,format!("{:.7}",m.volume))))).collect();
   rows.sort();results.push((root.id,rows));
  }
  println!("VOLUME {p} {:?}",results);
 }
}
#[test]
fn review_group_nested(){
 let mut d=load("inner/before.solid");let prior=d.to_json();
 d.begin_group();assert!(d.release(5));d.rename_row(4,"Inner").unwrap();assert!(d.release(4));d.end_group();
 describe(&d,6);audit(&mut d,"nested",&prior);
}
#[test]
fn review_unasked_fallback(){
 let mut d=load("legacy/before.solid");
 let prior=d.to_json();let selected=[1,3,4,5];
 let plan=d.delete_plan(&selected,&Default::default()).unwrap();println!("FALLBACK {} {}",plan.asks(),plan.question());
 assert!(d.delete_rows(&selected,&Default::default()).is_err());
 assert!(!plan.asks());
 println!("DONE {:?}",d.delete_unasked(&selected,&Default::default()).unwrap());audit(&mut d,"fallback",&prior);
}
#[test]
fn review_multitool(){
 let mut d=load("legacy/before.solid");assert!(d.release(5));
 let base=d.add(ShapeKind::Box); let third=d.add(ShapeKind::Box);
 let holder=mide(&mut d,4);
 let combined=d.combine(CombineMode::Union,&[base,4,third]).unwrap(); d.rename_row(4,"Array").unwrap();
 let prior=d.to_json();
 assert_eq!(d.remove(&[4]),[4]);assert!(d.item(combined).is_some());describe(&d,holder);
 audit(&mut d,"multitool",&prior);
}

fn query(doc: &Document, sketch: ItemId, engine: &mut MeshEngine) -> Arc<Mesh> {
    engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap()
}

fn attach(doc: &mut Document, body: ItemId, mesh: &Mesh, pick: FacePick) -> ItemId {
    let face = mesh.face_at(pick.point, pick.normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let id = doc.add_sketch(plane);
    doc.attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    id
}

fn dimension(
    doc: &mut Document, sketch: ItemId, from: RoundDistanceFrom, edge: &ProjectedEdge,
) -> u32 {
    doc.edit_on_part(sketch, None, |doc| {
        let rim = doc.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        let c = doc.sketch_geometry(sketch).unwrap().dimension_to_round(from, rim, RoundMeasure::Centre)
            .expect("analytic centre distance");
        doc.sketch_constrain_dimension(sketch, c, None)
    }).unwrap()
}

fn two_holes() -> (Document, ItemId, ItemId) {
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Box);
    d.set_shape(stock, Shape::Box { width: 80., height: 10., depth: 60. });
    let first = d.hole(stock, 10., None, FacePick { point: [6., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    let second = d.hole(first, 12., None, FacePick { point: [22., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    (d, first, second)
}

