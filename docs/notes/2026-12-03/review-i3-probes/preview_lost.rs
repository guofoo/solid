#[test]fn i3_named_edge_on_a_resized_preview(){
 let(mut cx,mut app)=widget_tree_without_a_window();let b=app.s.doc.add(ShapeKind::Box);
 let exact=exact_input(&mut app,b);
 let pts=vec![[20.,0.,15.],[0.,-10.,-15.]];let ns=pts.iter().map(|p|exact.edge_name(exact.edge_at(*p).unwrap() as usize)).collect::<Vec<_>>();let f=app.s.doc.fillet(b,1.,pts.clone()).unwrap();app.s.doc.set_pick_names(f,ns.clone());
 app.s.doc.set_shape(b,solid_model::Shape::Box{width:60.,height:20.,depth:30.});
 if let Some(dir)=std::env::var_os("I3_FIXTURES"){app.s.doc.save(&std::path::PathBuf::from(dir).join("widened-filleted.solid")).unwrap();}
 let tagged=app.s.doc.tagged_solid_of(b).unwrap();let good=MeshEngine::new().build(&tagged).unwrap();let preview=MeshEngine::mesh_only().build(&tagged).unwrap();
 let before=volume(&app.s.doc,f);println!("PERMANENT names={:?} preview_named={} exact_matches={:?} preview_matches={:?} before={before}",ns.iter().map(|n|&n.as_ref().unwrap().description).collect::<Vec<_>>(),preview.has_named_topology(),good.stored_edges(&pts,&ns,([0.;3],[0.;3])),preview.stored_edges(&pts,&ns,([0.;3],[0.;3])));
 app.s.accept_body(b,Ok(preview));app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);println!("ON PREVIEW {}",status(&app,&cx));app.command(&mut cx,Command::TakeAwayLostEdge);println!("TAKE {}",status(&app,&cx));
 app.s.accept_body(b,Ok(good));app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);
 println!("AFTER named count={} v={} status={}",app.s.doc.finish_edges(f).unwrap().points.len(),volume(&app.s.doc,f),status(&app,&cx));
}
#[test]fn i3_finish_twice_undo_and_edit(){
 let(mut cx,mut app)=widget_tree_without_a_window();let(b,f)=filleted(&mut app);exact_input(&mut app,b);let old=app.s.doc.to_json();app.command(&mut cx,Command::EditEdges);
 click(&mut app,&mut cx,b,TOP_BACK);app.command(&mut cx,Command::FinishEdges);app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);
 let stored=app.s.doc.finish_edges(f).unwrap();println!("DOUBLE slots={} status={}",stored.points.len(),status(&app,&cx));app.command(&mut cx,Command::Undo);
 println!("UNDONE same={}",old==app.s.doc.to_json());app.s.selection=vec![f];exact_input(&mut app,b);app.command(&mut cx,Command::EditEdges);println!("REOPEN {} lit={}",status(&app,&cx),app.s.picks.len());
}
#[test]fn i3_edges_exits_and_delete(){for how in ["refuse","escape","plane","undo"]{
 let(mut cx,mut app)=widget_tree_without_a_window();let(b,f)=filleted(&mut app);let unrelated=app.s.doc.add(ShapeKind::Sphere);app.s.doc.set_position(unrelated,[80.,0.,0.]);let m=exact_input(&mut app,b);app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);
 if how=="refuse"{let i=m.face_at([0.,10.,0.],[0.,1.,0.]).unwrap();app.command(&mut cx,Command::Part(Some(PickedPart{body:b,part:Part::Face(i),point:[0.,10.,0.],normal:[0.,1.,0.]}),false));}else{click(&mut app,&mut cx,b,TOP_BACK);}
 match how{"escape"=>app.handle_event(&mut cx,&Event::KeyDown(KeyEvent{key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:0.})),
 "plane"=>{app.command(&mut cx,Command::Plane);},"undo"=>{app.command(&mut cx,Command::Undo);},_=>{}}
 let selected=app.s.selection.clone();app.command(&mut cx,Command::Delete);println!("EDGES EXIT {how} initially={f} selected={selected:?} kept_box={} kept_fillet={} other={} q={:?}",app.s.doc.item(b).is_some(),app.s.doc.item(f).is_some(),app.s.doc.item(unrelated).is_some(),app.s.delete_question.as_ref().map(|q|q.question()));
}}
#[test]fn i3_six_clicks_at_every_worker_boundary(){
 for replace_at in 0..=6 {
 let(mut cx,mut app)=widget_tree_without_a_window();let b=app.s.doc.add(ShapeKind::Box);let tagged=app.s.doc.tagged_solid_of(b).unwrap();let named=MeshEngine::new().build(&tagged).unwrap();let prev=MeshEngine::mesh_only().build(&tagged).unwrap();let a=TOP_FRONT;let bck=TOP_BACK;let c=[0.,-10.,-15.];let initial=named.edge_name(named.edge_at(a).unwrap() as usize).unwrap();
 let f=app.s.doc.fillet(b,1.,vec![a]).unwrap();app.s.doc.set_pick_names(f,vec![Some(initial)]);app.s.accept_body(b,Ok(prev));app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);
 let mut seen=vec![];for(i,p)in[bck,c,bck,bck,c,c].into_iter().enumerate(){if i==replace_at{app.s.accept_body(b,Ok(named.clone()));}seen.push(click(&mut app,&mut cx,b,p));}
 if replace_at==6{app.s.accept_body(b,Ok(named.clone()));}
 app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);let spec=app.s.doc.finish_edges(f).unwrap();let stored=named.stored_edges(&spec.points,&spec.names,([0.;3],[0.;3]));let ids:std::collections::BTreeSet<_>=stored.iter().filter_map(|x|x.as_ref().map(|(i,_)|*i)).collect();let want:std::collections::BTreeSet<_>=[a,bck,c].into_iter().map(|p|named.edge_at(p).unwrap()).collect();let v=volume(&app.s.doc,f);println!("RAPID {replace_at} seats={ids:?} expected={want:?} count={} actual={v} hand={} last={:?}",spec.points.len(),24000.-120.*(1.-PI/4.),seen.last());assert_eq!(ids,want);assert!((v-(24000.-120.*(1.-PI/4.))).abs()<1e-5);
 }}
#[test]fn i3_unnamed_positive_reply_strips_an_untouched_name(){
 let(mut cx,mut app)=widget_tree_without_a_window();let body=app.s.doc.add(ShapeKind::Box);let e=exact_input(&mut app,body);let touched=TOP_FRONT;let kept=[0.,-10.,-15.];
 let points=vec![touched,kept];let names:Vec<_>=points.iter().map(|p|e.edge_name(e.edge_at(*p).unwrap() as usize)).collect();let feature=app.s.doc.fillet(body,1.,points).unwrap();app.s.doc.set_pick_names(feature,names.clone());let old=app.s.doc.to_json();let q=app.s.doc.tagged_solid_of(body).unwrap();app.s.modifier_worker=Some(crate::TaskWorker::new(Box::new(MeshEngine::mesh_only()),Box::new(||{})).unwrap());app.s.accept_body(body,Ok(MeshEngine::mesh_only().build(&q).unwrap()));app.s.selection=vec![feature];app.command(&mut cx,Command::EditEdges);let start=status(&app,&cx);
 let toggled=click(&mut app,&mut cx,body,touched);app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);let stored=app.s.doc.finish_edges(feature).unwrap();println!("STRIP start={start} picked={toggled} before={:?} after={:?} named count={} receipt={}",names.iter().map(|n|n.as_ref().map(|p|&p.description)).collect::<Vec<_>>(),stored.names.iter().map(|n|n.as_ref().map(|p|&p.description)).collect::<Vec<_>>(),stored.names.iter().flatten().count(),status(&app,&cx));let mut control=solid_model::Document::from_json(&app.s.doc.to_json()).unwrap();control.set_pick_names(feature,vec![names[1].clone()]);
 let mut restored=solid_model::Document::from_json(&app.s.doc.to_json()).unwrap();for (label,doc) in [("edited",&mut restored),("old named control",&mut control)]{doc.set_shape(body,solid_model::Shape::Box{width:40.,height:28.,depth:38.});let result=MeshEngine::new().build(&doc.tagged_solid_of(feature).unwrap());println!("STRIP RESIZE {label} {:?} single-hand={}",result.map(|r|(r.exact,r.volume)),40.*28.*38.-40.*(1.-PI/4.));}
}
