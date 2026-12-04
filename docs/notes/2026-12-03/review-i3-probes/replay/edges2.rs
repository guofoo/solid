fn ri2_reply(app:&mut App)->Option<String>{
    let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    loop{if app.s.pending_modifier.is_none(){return None;}if let Some(r)=app.s.modifier_worker.as_ref().unwrap().poll(){return app.s.modifier_reply(r);}
        assert!(std::time::Instant::now()<until,"waiting for the Edges reply");std::thread::yield_now();}
}
fn ri2_hit(app:&mut App,cx:&mut Cx,b:u64,pt:[f64;3]){
    let hit=edge(app,b,pt);app.command(cx,Command::Part(Some(hit),false));
}
#[test]
fn ri2_edges_commands_and_late_reply(){
 for action in ["click","cancel","plane","delete","fillet","again","noop","suppressed","row","invalid","other"]{
    let (mut cx,mut app)=widget_tree_without_a_window();let (b,f)=filleted(&mut app);
    if action=="suppressed"{app.s.doc.set_suppressed(f,true);}
    if action=="other"{let other=app.s.doc.add(ShapeKind::Box);built_input(&mut app,other);
        app.command(&mut cx,Command::EditEdges);ri2_hit(&mut app,&mut cx,other,TOP_RIGHT);println!("OTHER {} picks={}",status(&app,&cx),app.s.picks.len());continue;}
    if action=="invalid"{app.s.doc.set_fillet(f,100.);}
    let before=app.s.doc.to_json();let u=app.s.doc.undo_description();
    app.command(&mut cx,Command::EditEdges);
    if action=="noop"{app.command(&mut cx,Command::FinishEdges);assert_eq!(before,app.s.doc.to_json());assert_eq!(u,app.s.doc.undo_description());continue;}
    ri2_hit(&mut app,&mut cx,b,TOP_RIGHT);
    if action=="row"{app.command(&mut cx,Command::Pick(Some(b),false));println!("ROW {} editing={} picks={}",status(&app,&cx),app.s.edge_edit.is_some(),app.s.picks.len());continue;}
    if action=="again"{app.command(&mut cx,Command::EditEdges);println!("AGAIN {} picks={:?}",status(&app,&cx),app.s.picks.len());continue;}
    app.command(&mut cx,Command::FinishEdges);if !app.s.edge_edit.as_ref().is_some_and(|e|e.submitted){println!("EDGE {action} not submitted {} {:?}",status(&app,&cx),app.s.repair_input());continue;}
    match action{
        "click"=>ri2_hit(&mut app,&mut cx,b,TOP_FRONT),
        "cancel"=>{app.command(&mut cx,Command::CancelEdges);},
        "plane"=>{app.command(&mut cx,Command::Plane);},
        "delete"=>{app.command(&mut cx,Command::Delete);},
        "fillet"=>{app.command(&mut cx,Command::Finish(Finish::Fillet));},
        _=>{}
    }
    println!("pending {action} {:?} {} submitted={:?}",app.s.pending_modifier.as_ref().map(|m|m.current(&app.s)),status(&app,&cx),app.s.edge_edit.as_ref().map(|e|e.submitted));let status1=status(&app,&cx);let reply=ri2_reply(&mut app);
    println!("EDGE {action} intervening={status1:?} reply={reply:?} editing={:?} count={:?} suppressed={:?} picks={} items={:?}",
        app.s.edge_edit.as_ref().map(|e|e.submitted),app.s.doc.finish_edges(f).map(|e|e.points.len()),
        app.s.doc.item(f).map(|i|i.suppressed),app.s.picks.len(),app.s.doc.items().iter().map(|i|&i.name).collect::<Vec<_>>());
    if action=="click"{app.command(&mut cx,Command::Plane);println!("AFTER stale edges Plane editing={:?} status={}",app.s.edge_edit.as_ref().map(|e|e.submitted),status(&app,&cx));ri2_hit(&mut app,&mut cx,b,TOP_FRONT);println!("AFTER Plane edge click {}",status(&app,&cx));}
 }
}
#[test]
fn ri2_missing_name_is_not_the_edge_at_the_same_place(){
    let (mut cx,mut app)=widget_tree_without_a_window();
    let orig=app.s.doc.add(ShapeKind::Box);let duplicate=app.s.doc.duplicate(&[orig])[0];
    app.s.doc.set_position(duplicate,[0.;3]);
    let tagged=MeshEngine::new().build(&app.s.doc.tagged_solid_of(orig).unwrap()).unwrap();
    let old=tagged.edge_name(tagged.edge_at(TOP_FRONT).unwrap() as usize).unwrap();
    let f=app.s.doc.fillet(duplicate,2.,vec![TOP_FRONT]).unwrap();app.s.doc.set_pick_names(f,vec![Some(old.clone())]);
    let other=MeshEngine::new().build(&app.s.doc.tagged_solid_of(duplicate).unwrap()).unwrap();
    println!("MISSING name lookup={:?}, fall back={:?}",other.named_edge_index(&old),other.stored_edges(&[TOP_FRONT],&[Some(old)],([0.;3],[0.;3])));
    app.s.accept_body(duplicate,Ok(other));app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);
    let before=app.s.doc.item(f).unwrap().pick_names.clone();
    ri2_hit(&mut app,&mut cx,duplicate,TOP_RIGHT);app.command(&mut cx,Command::FinishEdges);let r=ri2_reply(&mut app);
    println!("MISSING after {r:?} old={:?} new={:?}",before,app.s.doc.item(f).unwrap().pick_names);
}


include!(concat!(env!("I2_PROBES"),"/edge_geoms2.rs"));

include!(concat!(env!("I2_PROBES"),"/extra_edges.rs"));

include!(concat!(env!("I2_PROBES"),"/invalid_edge.rs"));
