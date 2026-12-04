#[test]fn i3_picks_after_exit(){for cmd in PRESSED_FIRST{for how in ["refused","escape","switch","undo"]{
 let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();let f=two_parts_and_a_point_sketch(&mut app);
 let sentinel=app.s.doc.add(ShapeKind::Sphere);app.s.doc.set_position(sentinel,[333.,0.,0.]);
 let original=app.s.doc.items().iter().map(|i|i.id).collect::<Vec<_>>();
 if how=="refused"{open_with_a_refused_pick(&mut cx,&mut app,&f,cmd)}else{open_with_one_pick(&mut cx,&mut app,&f,cmd)}
 match how{"escape"=>app.handle_event(&mut cx,&Event::KeyDown(KeyEvent{key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:0.})),
 "switch"=>{app.command(&mut cx,Command::Plane);},"undo"=>{app.command(&mut cx,Command::Undo);},_=>{}}
 let sel=app.s.selection.clone();app.command(&mut cx,Command::Delete);
 let removed:Vec<_>=original.iter().filter(|id|app.s.doc.item(**id).is_none()).collect();println!("MATRIX {cmd:?} {how} selection={sel:?} removed={removed:?} question={:?} status={}",app.s.delete_question.as_ref().map(|q|q.question()),app.ui.label(&cx,ids!(status)).text());
}}}
#[test]fn i3_settled_external_counts(){
 let dir=std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());for fixture in ["direct-satellite","failure-cross"]{for rep in 0..5{
 let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();app.s.doc=solid_model::Document::open(&dir.join(format!("{fixture}.solid"))).unwrap();app.s.worker=Some(crate::DisplayWorker::new(||{}));app.document_changed(&mut cx);app.command(&mut cx,Command::RebuildSelected);
 let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;let mut snaps=vec![];
 loop{app.take_built(&mut cx);let pending=app.s.doc.items().iter().filter(|i|app.s.part_round_running(i.id)).count();let msg=app.ui.label(&cx,ids!(status)).text();let waiting=app.s.doc.items().iter().filter(|i|app.s.failed_input(i.id).is_some()).count();
 if snaps.last()!=Some(&(pending,waiting,msg.clone())){snaps.push((pending,waiting,msg));}
 if pending==0 && app.s.root_builds.pending.is_empty() && app.s.nested_builds.pending.is_empty() && waiting>0{break;}
 assert!(std::time::Instant::now()<until,"all display jobs for {fixture}: {:?}",snaps.last());std::thread::yield_now();}
 println!("END_ROUND {fixture}/{rep} last={:?} sequence={snaps:?}",snaps.last());}}}
#[test]fn i3_each_select_first(){
 let dir=std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());
 for tag in ["Fillet","Chamfer","Shell","Hole","Plane","Mirror","Linear","Circular","Rib","Revolve","Revolve Cut","Edges","Use Pick","Delete","Plane on Plane"]{
 let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();let b=app.s.doc.add(ShapeKind::Box);app.s.doc.set_position(b,[0.;3]);
 let mesh=MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();let face=PickedPart{body:b,part:Part::Face(mesh.face_at([0.,10.,0.],[0.,1.,0.]).unwrap()),point:[0.,10.,0.],normal:[0.,1.,0.]};let p=[0.,10.,15.];let edge=PickedPart{body:b,part:Part::Edge(mesh.edge_at(p).unwrap()),point:p,normal:[0.,1.,0.]};app.s.accept_body(b,Ok(mesh));
 let cmd=match tag{
 "Fillet"|"Chamfer"=>{app.command(&mut cx,Command::Part(Some(edge),false));Command::Finish(if tag=="Fillet"{Finish::Fillet}else{Finish::Chamfer})},
 "Shell"|"Hole"|"Plane"=>{app.command(&mut cx,Command::Part(Some(face),false));match tag{"Hole"=>Command::Finish(Finish::Hole),"Shell"=>Command::Finish(Finish::Shell),_=>Command::Plane}},
 "Mirror"|"Linear"|"Circular"=>{app.command(&mut cx,Command::Pick(Some(b),false));Command::Pattern(match tag{"Mirror"=>PatternTool::Mirror,"Linear"=>PatternTool::Linear,_=>PatternTool::Circular})},
 "Rib"=>{app.s.doc=solid_model::Document::open(&dir.join("rib-for-selection.solid")).unwrap();app.s.doc.delete_unasked(&[6],&Default::default()).unwrap();app.command(&mut cx,Command::Pick(Some(5),false));app.command(&mut cx,Command::Pick(Some(4),true));Command::Sketch(SketchCommand::Sections(sections::Sections::Rib))},
 "Revolve"|"Revolve Cut"=>{app.s.doc=solid_model::Document::open(&dir.join("visit-Revolve-escape-fixture.solid")).unwrap();app.command(&mut cx,Command::Pick(Some(3),false));Command::Sketch(SketchCommand::Feature(if tag=="Revolve"{Feature::Revolve}else{Feature::RevolveCut}))},
 "Edges"=>{let f=app.s.doc.fillet(b,1.,vec![p]).unwrap();app.command(&mut cx,Command::Pick(Some(f),false));Command::EditEdges},
 "Use Pick"=>{app.s.doc=solid_model::Document::open(&dir.join("replace-exact-Plane-fixture.solid")).unwrap();app.command(&mut cx,Command::Pick(Some(3),false));app.command(&mut cx,Command::Part(Some(face),true));Command::UsePick},
 "Plane on Plane"=>{let plane=app.s.doc.add_reference_plane(solid_model::ReferencePlane{support:solid_model::PlaneSupport::Base(Plane::Xz),offset:4.},vec![]).unwrap();app.command(&mut cx,Command::Pick(Some(plane),false));Command::Plane},
 _=>{app.command(&mut cx,Command::Pick(Some(b),false));Command::Delete}};
 let selected=app.s.selection.clone();let picked=app.s.picks.len();app.command(&mut cx,cmd);
 println!("PREFIRST {tag}: before={selected:?} picks={picked} after={:?} rows={:?} generic={} pending={} receipt={}",app.s.selection,app.s.doc.items().iter().map(|i|&i.name).collect::<Vec<_>>(),app.s.feature_pick.is_some(),!nothing_staged(&app),app.ui.label(&cx,ids!(status)).text());
 }}
#[test]fn i3_special_delete_edges_transitions(){let dir=std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());
 for tool in ["Edges","Delete"]{for exit in ["refused","escape","switch","undo"]{
 let(mut cx,mut a)=crate::tests::widget_tree_without_a_window();a.s.doc=solid_model::Document::open(&dir.join("groove-chamfer.solid")).unwrap();let temp=a.s.doc.add(ShapeKind::Sphere);a.s.doc.set_position(temp,[100.,0.,0.]);
 let m=MeshEngine::new().build(&a.s.doc.tagged_solid_of(5).unwrap()).unwrap();let pos=[8.,12.,0.];let e=PickedPart{body:5,part:Part::Edge(m.edge_at(pos).unwrap()),point:pos,normal:[0.,1.,0.]};a.s.accept_body(5,Ok(m));
 let orig=if tool=="Edges"{6}else{5};a.command(&mut cx,Command::Pick(Some(orig),false));let ids:Vec<_>=a.s.doc.items().iter().map(|i|i.id).collect();
 a.command(&mut cx,if tool=="Edges"{Command::EditEdges}else{Command::Delete});let offered=a.s.delete_question.as_ref().map(|q|q.question().to_owned());let if_hit=if exit=="refused"{PickedPart{body:temp,part:Part::Edge(0),point:[100.,0.,0.],normal:[0.,1.,0.]}}else{e};
 if tool=="Edges"{a.command(&mut cx,Command::Part(Some(if_hit),false));}else if exit=="refused"{a.command(&mut cx,Command::Fit);}
 let initial=a.ui.label(&cx,ids!(status)).text();match exit{"escape"=>a.handle_event(&mut cx,&Event::KeyDown(KeyEvent{key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:0.})),"switch"=>{a.command(&mut cx,Command::Tool(Tool::Select));},"undo"=>{a.command(&mut cx,Command::Undo);},_=>{}}
 let selected=a.s.selection.clone();a.command(&mut cx,Command::Delete);println!("SPECIALVISIT {tool}/{exit} chosen={orig} offered={offered:?} initial={initial} retained={selected:?} removed={:?} question={:?} receipt={}",ids.iter().filter(|id|a.s.doc.item(**id).is_none()).collect::<Vec<_>>(),a.s.delete_question.as_ref().map(|q|q.question()),a.ui.label(&cx,ids!(status)).text());
 }}}
#[test]fn i3_turn_refuse_or_undo_then_delete(){
 let dir=std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());
 for cut in [false,true]{for outcome in ["refused","undo"]{let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();app.s.doc=solid_model::Document::open(&dir.join("visit-Revolve-escape-fixture.solid")).unwrap();
 let pick=if outcome=="refused"{let sk=app.s.doc.add_sketch(Plane::Xy);app.s.doc.sketch_add_point(sk,[1.,9.],&[]).unwrap();sk}else{app.s.doc.rename_row(1,"Was renamed").unwrap();3};
 let before:Vec<_>=app.s.doc.items().iter().map(|i|i.id).collect();app.command(&mut cx,Command::Pick(None,false));app.command(&mut cx,Command::Sketch(SketchCommand::Feature(if cut{Feature::RevolveCut}else{Feature::Revolve})));app.pick_row(&mut cx,pick,false,false);let initial=app.ui.label(&cx,ids!(status)).text();
 if outcome=="undo"{app.command(&mut cx,Command::Undo);}let held=app.s.selection.clone();app.command(&mut cx,Command::Delete);println!("TURNEXTRA cut={cut} {outcome} answer={initial} selected={held:?} gone={:?} status={}",before.iter().filter(|id|app.s.doc.item(**id).is_none()).collect::<Vec<_>>(),app.ui.label(&cx,ids!(status)).text());
 }}}
