#[test]fn i3_use_copy_under_joined_boss(){
 use solid_engine::Outline;
 use solid_model::{Axis,PatternKind};
 let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();let d=&mut app.s.doc;let a=d.add(ShapeKind::Box);d.set_position(a,[0.;3]);let pattern=d.pattern(a,PatternKind::Linear{axis:Axis::X,spacing:40.,count:2}).unwrap();
 let m=MeshEngine::new().build(&d.tagged_solid_of(pattern).unwrap()).unwrap();
 let top=m.face_at([-20.,0.,0.],[-1.,0.,0.]).unwrap() as usize;let(n,g,p)=m.sketch_support(top).unwrap();let frame=m.resolve_sketch_plane(&n,&g,p).unwrap();let sk=d.add_sketch(p);d.attach_sketch(sk,pattern,n,g,p,(frame.position,frame.rotation)).unwrap();
 d.try_sketch_add(sk,Outline::Circle{center:[0.,0.],radius:2.}).unwrap();let(boss,_)=d.extrude_on_body(CombineMode::Union,pattern,sk,3.).unwrap();
 let end=m.face_at([60.,0.,0.],[1.,0.,0.]).unwrap() as usize;let copy=m.face_name(end).unwrap();println!("PATTERN FACE {} lineage={:?}",copy.description,copy.faces.iter().map(|f|f.copies()).collect::<Vec<_>>());
 let original=d.to_json();let before=MeshEngine::new().build(&d.tagged_solid_of(boss).unwrap()).unwrap().volume;let msg=ri2_do_use(&mut app,&mut cx,sk,pattern,[60.,0.,0.],[1.,0.,0.]);let changed=original!=app.s.doc.to_json();let mesh=MeshEngine::new().build(&app.s.doc.tagged_solid_of(boss).unwrap());println!("USE COPY {msg} changed={changed} before={before} after={:?} stock={:?}",mesh.map(|m|m.volume),app.s.doc.sketch_stock(sk));
 if changed{let after=app.s.doc.to_json();assert!(app.s.doc.undo());assert_eq!(app.s.doc.to_json(),original);assert!(app.s.doc.redo());assert_eq!(app.s.doc.to_json(),after);}
}
#[test]fn i3_special_replace_exits(){for how in ["refuse-edge","escape","delete","hole","plane","undo"]{
 let(mut cx,mut a)=crate::tests::widget_tree_without_a_window();let(stock,other,sk)=two_parts(&mut a,false,true);
 a.s.doc.set_position(other,[112.,0.,0.]);let original:Vec<_>=a.s.doc.items().iter().map(|i|i.id).collect();
 let m=MeshEngine::new().build(&a.s.doc.tagged_solid_of(stock).unwrap()).unwrap();let face=m.face_at([0.,10.,0.],[0.,1.,0.]).unwrap();let hit=if how=="refuse-edge" {let i=m.edge_at([0.,10.,15.]).unwrap();PickedPart{body:stock,part:Part::Edge(i),point:[0.,10.,15.],normal:[0.;3]}}
 else{PickedPart{body:stock,part:Part::Face(face),point:[0.,10.,0.],normal:[0.,1.,0.]}};
 a.s.selection=vec![sk];a.command(&mut cx,Command::UsePick);a.s.accept_body(stock,Ok(m));a.command(&mut cx,Command::Part(Some(hit),false));let picked=a.s.selection.clone();
 match how{"escape"=>a.handle_event(&mut cx,&Event::KeyDown(KeyEvent{key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:0.})),
 "hole"=>{a.command(&mut cx,Command::Finish(Finish::Hole));},"plane"=>{a.command(&mut cx,Command::Plane);},"undo"=>{a.command(&mut cx,Command::Undo);},_=>{}}
 let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;while a.s.pending_modifier.is_some()||a.pending_plane.is_some(){assert!(std::time::Instant::now()<until,"accepted feature reply");a.take_built(&mut cx);std::thread::yield_now();}
 let created:Vec<_>=a.s.doc.items().iter().filter(|i|!original.contains(&i.id)).map(|i|i.name.clone()).collect();let sel=a.s.selection.clone();let status=a.ui.label(&cx,ids!(status)).text();a.command(&mut cx,Command::Delete);
 println!("REPLACE EXIT {how} preselected={sk} after_pick={picked:?} after_exit={sel:?} new={created:?} receipt={status} removed={:?} question={:?}",original.iter().filter(|id|a.s.doc.item(**id).is_none()).collect::<Vec<_>>(),a.s.delete_question.as_ref().map(|p|p.question()));
}}
