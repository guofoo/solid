include!("replay_edges_helpers.inc");
fn opened()->Document{Document::open(&out().join("oblique-point-related.solid")).unwrap()}
fn metrics(d:&Document,k:u64,label:&str){
 let g=d.sketch_geometry(k).unwrap();let pts=|p|pt(d,k,p);let geom=|id|cv(d,k,id);
 let (a,b)=geom(2).ends().unwrap();let(a,b,c)=(pts(a),pts(b),pts(geom(1).center().unwrap()));
 let radius=d.sketch_state(k).unwrap().radii.iter().find(|r|r.0==1).unwrap().1;
 let off=((b[0]-a[0])*(a[1]-c[1])-(b[1]-a[1])*(a[0]-c[0])).abs()/(b[0]-a[0]).hypot(b[1]-a[1])-radius;
 eprintln!("METRIC {label} gap={off:e} dof={} redundant={:?} constraints={:?} contact={a:?} tip={b:?}",d.sketch_state(k).unwrap().freedom,d.sketch_state(k).unwrap().redundant,g.constraints);
}
#[test]fn persistence_and_feature(){
 let mut d=opened();let k=1;let body=d.extrude(k,7.5).unwrap();eprintln!("body {body}");let before=d.to_json();
 let gone=d.sketch_unconstrain(k,4);let converted=d.to_json();eprintln!("removed={gone} note={:?}",d.take_name_notes());metrics(&d,k,"after built");
 save(&mut d,"f-extruded-converted");eprintln!("undo {} bytes={}",d.undo(),d.to_json()==before);metrics(&d,k,"undo");
 eprintln!("redo {} bytes={}",d.redo(),d.to_json()==converted);metrics(&d,k,"redo");
 let mut re=Document::open(&out().join("f-extruded-converted.solid")).unwrap();eprintln!("reopen bytes={} resize={:?} body={}",re.to_json()==converted,re.sketch_set_dimension(k,3,12.),re.solid_of(body).is_some());metrics(&re,k,"reopen after resize");save(&mut re,"f-extrude-resized");
}
#[test]fn drag_and_zero(){
 let mut d=opened();let s=1;for xy in [[6.,4.],[17.,-5.]]{let ans=d.sketch_move_point(s,3,xy);eprintln!("DRAG requested {xy:?} {ans:?}");metrics(&d,s,"drag");}
 let mut d=opened();let q=d.sketch_add_point(s,[8.,6.],&[]).unwrap();
 let add=d.sketch_constrain(s,PointOn(q,1));let dim=d.sketch_constrain(s,Distance(3,q,8f64.sqrt()));eprintln!("zero setup {q} {add:?} {dim:?}");
 if let Ok(id)=dim{let ans=d.sketch_set_dimension(s,id,0.);eprintln!("set zero {ans:?}");metrics(&d,s,"typed zero");save(&mut d,"f-zero-before");eprintln!("remove Point on {} {:?}",d.sketch_unconstrain(s,4),d.take_name_notes());metrics(&d,s,"zero after");save(&mut d,"f-zero-after");}
}
#[test]fn merge_with_coincident(){
 let mut d=opened();let q=d.sketch_add_point(1,[6.,8.],&[]).unwrap();let eq=d.sketch_constrain(1,Coincident(q,3));eprintln!("COINCIDENT {eq:?}");
 let added=d.sketch_constrain(1,PointOn(q,1));eprintln!("OTHER HOLD {added:?}");let removed=d.sketch_unconstrain(1,4);eprintln!("REMOVED {removed} {:?}",d.take_name_notes());metrics(&d,1,"coincident");save(&mut d,"f-coincident");
}
#[test]fn copies(){use solid_model::{SketchRowDirection,SketchDatum};for mirror in [false,true]{
 let mut d=opened();let copied=if mirror{let axis=d.sketch_datum(1,SketchDatum::VerticalAxis).unwrap();d.sketch_mirror(1,&[1,2],axis)}else{d.sketch_row(1,&[1,2],2,42.,SketchRowDirection::X)};
 eprintln!("COPY mirror={mirror} created={copied:?}");metrics(&d,1,"copies initial");
 eprintln!("RESIZE {:?}",d.sketch_set_dimension(1,3,12.));metrics(&d,1,"copies resized");
 save(&mut d,&format!("f-copy-{mirror}"));}}
