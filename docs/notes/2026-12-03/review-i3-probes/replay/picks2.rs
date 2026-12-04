#[test]
fn ri2_refused_hole_on_the_bore_then_another_command(){
 for cmd in [Command::Delete,Command::Plane,Command::Finish(Finish::Shell),Command::EditEdges]{
 let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
 let b=app.s.doc.add(ShapeKind::Box);
 let h=app.s.doc.hole(b,8.,None,solid_engine::FacePick{point:[0.,10.,0.],normal:[0.,1.,0.]}).unwrap();
 let m=MeshEngine::new().build(&app.s.doc.tagged_solid_of(h).unwrap()).unwrap();
 let point=[4.,0.,0.];let normal=[-1.,0.,0.];let face=m.face_at(point,normal).unwrap();
 app.s.accept_body(h,Ok(m));let before=app.s.doc.to_json();app.command(&mut cx,Command::Finish(Finish::Hole));
 app.command(&mut cx,Command::Part(Some(PickedPart{body:h,part:Part::Face(face),point,normal}),false));
 if app.s.pending_modifier.is_some(){let r=next_reply(app.s.modifier_worker.as_ref().unwrap(),"bore Hole");println!("bore reply {:?}",app.s.modifier_reply(r));}
 println!("BORE pre {cmd:?} ui={} active={} sel={:?} picks={} doc_same={}",app.ui.label(&cx,ids!(status)).text(),app.s.feature_pick.is_some(),app.s.selection,app.s.picks.len(),app.s.doc.to_json()==before);
 app.command(&mut cx,cmd);
 println!("BORE after {cmd:?} ui={} active={} sel={:?} picks={} old_hole={} doc_same={}",app.ui.label(&cx,ids!(status)).text(),app.s.feature_pick.is_some(),app.s.selection,app.s.picks.len(),app.s.doc.item(h).is_some(),app.s.doc.to_json()==before);
 }
}
#[test]
fn ri2_new_command_pairs(){
 for from in PRESSED_FIRST{
 for to in [Command::Delete,Command::EditEdges,Command::Sketch(SketchCommand::Feature(Feature::Extrude))]{
 let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();let f=two_parts_and_a_point_sketch(&mut app);
 open_with_one_pick(&mut cx,&mut app,&f,from);let before=app.s.doc.to_json();app.command(&mut cx,to);
 println!("PAIR {from:?} -> {to:?} same={} staged={} picks={} selection={:?}",app.s.doc.to_json()==before,!nothing_staged(&app),app.s.picks.len(),app.s.selection);
 }
 }
}
#[test]
fn ri2_sketch_with_pick_to_feature(){
 use solid_engine::Outline;use solid_viewport::SolidViewportWidgetRefExt;
 for what in [Feature::Extrude,Feature::Revolve]{
 for edit in [false,true]{
 let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
 let id=app.s.doc.add_sketch(Plane::Xy);app.s.doc.sketch_add(id,Outline::Rect{center:[0.,7.],size:[6.,4.]}).unwrap();
 app.s.selection=vec![id];if edit{
 app.command(&mut cx,Command::Sketch(SketchCommand::Edit));app.command(&mut cx,Command::Sketch(SketchCommand::Tool(crate::SketchTool::Pick)));
 let vp=app.ui.solid_viewport(&cx,ids!(viewport));
 let actions=cx.capture_actions(|cx|cx.widget_action(vp.widget_uid(),solid_viewport::ViewportAction::SketchClick{point:[-3.,5.],raw:[-3.,5.],reach:0.5,snap:solid_viewport::Snap::Grid,additive:false,double:false}));
 app.handle_actions(&mut cx,&actions);
 }
 app.command(&mut cx,Command::Sketch(SketchCommand::Feature(what)));
 println!("SKETCH {what:?} open={edit} status={} editor={} picks={} sel={:?} roots={:?}",app.ui.label(&cx,ids!(status)).text(),app.s.editor.is_some(),app.s.picks.len(),app.s.selection,app.s.doc.roots().iter().map(|i|&i.name).collect::<Vec<_>>());
 }
 }
}


include!(concat!(env!("I2_PROBES"),"/extra_picks.rs"));
