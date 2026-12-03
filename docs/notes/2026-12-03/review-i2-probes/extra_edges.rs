#[test] fn ri2_silent_loss_on_rebind(){
 let(mut cx,mut app)=widget_tree_without_a_window();let b=app.s.doc.add(ShapeKind::Box);
 let solid=app.s.doc.tagged_solid_of(b).unwrap();let preview=MeshEngine::mesh_only().build(&solid).unwrap();let exact=MeshEngine::new().build(&solid).unwrap();
 let (i,old,new)=preview.edge_info.iter().enumerate().find_map(|(i,e)|{
    let j=exact.edge_at(e.middle)? as usize;let other=exact.edge_info.get(i)?;
    (j!=i && (e.length-other.length).abs()>1.).then_some((i,e.middle,other.middle))
 }).unwrap();
 let f=app.s.doc.fillet(b,1.,vec![old]).unwrap();app.s.selection=vec![f];app.s.accept_body(b,Ok(preview));app.command(&mut cx,Command::EditEdges);
 app.s.accept_body(b,Ok(exact));ri2_hit(&mut app,&mut cx,b,new);println!("REBOUND add {new:?} {}",status(&app,&cx));ri2_hit(&mut app,&mut cx,b,old);println!("REBOUND remove {old:?} {}",status(&app,&cx));
 let before=app.s.doc.to_json();app.command(&mut cx,Command::FinishEdges);println!("REBOUND FINISH {i} {} stored={:?} json_same={}",status(&app,&cx),app.s.doc.finish_edges(f).unwrap().points,before==app.s.doc.to_json());
}
#[test] fn ri2_two_coincident_generators(){
 use solid_model::{Shape,CombineMode};
 let(mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;
 let a=d.add(ShapeKind::Box);d.set_shape(a,Shape::Box{width:20.,height:20.,depth:20.});d.set_position(a,[0.;3]);
 let b=d.duplicate(&[a])[0];d.set_position(b,[50.,0.,0.]);let both=d.combine(CombineMode::Union,&[a,b]).unwrap();
 let t=d.add(ShapeKind::Box);d.set_shape(t,Shape::Box{width:24.,height:24.,depth:24.});d.set_position(t,[50.,0.,0.]);
 let c=d.combine(CombineMode::Cut,&[both,t]).unwrap();let m=MeshEngine::new().build(&d.tagged_solid_of(c).unwrap()).unwrap();
 let pt=[0.,10.,10.];let n=m.edge_name(m.edge_at(pt).unwrap() as usize).unwrap();
 let f=d.fillet(c,1.,vec![pt]).unwrap();d.set_pick_names(f,vec![Some(n.clone())]);
 let mut e=MeshEngine::new();println!("SWAP initial {:?}",e.build(&d.tagged_solid_of(f).unwrap()).map(|m|m.volume));
 d.set_position(a,[50.,0.,0.]);d.set_position(b,[0.,0.,0.]);println!("SWAP gone {:?}",e.build(&d.tagged_solid_of(f).unwrap()).map(|m|m.volume));
 let m=e.build(&d.tagged_solid_of(c).unwrap()).unwrap();app.s.accept_body(c,Ok(m));app.s.selection=vec![f];
 app.command(&mut cx,Command::EditEdges);println!("SWAP lit {:?}",app.s.picks.iter().map(|p|(p.part,p.point)).collect::<Vec<_>>());
 ri2_hit(&mut app,&mut cx,c,[0.,10.,-10.]);app.command(&mut cx,Command::FinishEdges);
 let r=ri2_reply(&mut app);let after=e.build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
 println!("SWAP edit {r:?} before owners={:?} after owners={:?} volume={} hand={}",n.faces.iter().map(|f|f.item).collect::<Vec<_>>(),app.s.doc.item(f).unwrap().pick_names.iter().flatten().map(|n|n.faces.iter().map(|f|f.item).collect::<Vec<_>>()).collect::<Vec<_>>(),after.volume,8000.-40.*(1.-std::f64::consts::PI/4.));
}

#[test]
fn ri2_remove_only_hole_and_add_an_unrelated_edge(){
 let(mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;let b=d.add(ShapeKind::Box);
 let h=d.hole(b,8.,None,solid_engine::FacePick{point:[0.,10.,0.],normal:[0.,1.,0.]}).unwrap();
 let e=&mut MeshEngine::new();let m=e.build(&d.tagged_solid_of(h).unwrap()).unwrap();let pts=[[4.,10.,0.],[0.,10.,-15.]];
 let f=d.fillet(h,1.,pts.to_vec()).unwrap();d.set_pick_names(f,pts.map(|p|m.edge_name(m.edge_at(p).unwrap() as usize)).to_vec());
 let prior=e.build(&d.tagged_solid_of(f).unwrap()).unwrap();let plan=d.delete_plan(&[h],&Default::default()).unwrap();assert!(plan.alone_label().is_some());
 d.delete_rows(&[h],&Default::default()).unwrap();let gone=e.build(&d.tagged_solid_of(f).unwrap()).unwrap_err();
 let m=e.build(&d.tagged_solid_of(b).unwrap()).unwrap();app.s.accept_body(b,Ok(m));app.command(&mut cx,Command::Pick(Some(f),false));app.command(&mut cx,Command::EditEdges);
 println!("ABSENT before={} failed={gone} status={} savedslots={} lit={}",prior.volume,status(&app,&cx),app.s.doc.finish_edges(f).unwrap().points.len(),app.s.picks.len());
 ri2_hit(&mut app,&mut cx,b,[0.,10.,15.]);app.command(&mut cx,Command::FinishEdges);let r=ri2_reply(&mut app);let finalmesh=e.build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
 println!("ABSENT after {r:?} savedslots={:?} final={} hand={}",app.s.doc.finish_edges(f).unwrap().points,finalmesh.volume,24000.-80.*(1.-std::f64::consts::PI/4.));
}
