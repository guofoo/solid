#[test]
fn ri2_select_first_all_inputs(){
 use solid_engine::{Outline,Segment};
 for cmd in PRESSED_FIRST.into_iter().chain([Command::Sketch(SketchCommand::Feature(Feature::Extrude)),Command::Sketch(SketchCommand::Sections(sections::Sections::Loft))]){
 let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();
 let b=app.s.doc.add(ShapeKind::Box);
 let m=MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();app.s.accept_body(b,Ok(m.clone()));
 let sketch=app.s.doc.add_sketch(Plane::Xz);app.s.doc.sketch_add(sketch,Outline::Circle{center:[10.,0.],radius:2.}).unwrap();
 let another=app.s.doc.add_sketch_placed(Plane::Xz,[0.,5.,0.],[0.;3]).unwrap();app.s.doc.sketch_add(another,Outline::Circle{center:[10.,0.],radius:3.}).unwrap();
 let path=app.s.doc.add_sketch(Plane::Xy);app.s.doc.sketch_add_path(path,[10.,0.],&[Segment::Line{to:[10.,5.]}],&[]).unwrap();
 let row=|cx:&mut Cx,app:&mut App,id:u64,add:bool| { app.command(cx,Command::Pick(Some(id),add));};
 let face=|pt:[f64;3],n:[f64;3]|PickedPart{body:b,part:Part::Face(m.face_at(pt,n).unwrap()),point:pt,normal:n};
 match cmd{
 Command::Finish(Finish::Fillet|Finish::Chamfer)=>{app.command(&mut cx,Command::Part(Some(PickedPart{body:b,part:Part::Edge(m.edge_at([0.,10.,15.]).unwrap()),point:[0.,10.,15.],normal:[0.;3]}),false));}
 Command::Finish(Finish::Shell|Finish::Hole)|Command::Plane=>{app.command(&mut cx,Command::Part(Some(face([0.,10.,0.],[0.,1.,0.])),false));}
 Command::Pattern(PatternTool::Mirror)=>{app.command(&mut cx,Command::Part(Some(face([20.,0.,0.],[1.,0.,0.])),false));}
 Command::Pattern(_)=>row(&mut cx,&mut app,b,false),
 Command::Sketch(SketchCommand::Sections(sections::Sections::Rib))=>{row(&mut cx,&mut app,path,false);row(&mut cx,&mut app,b,true);}
 Command::Sketch(SketchCommand::Sections(sections::Sections::Loft))=>{row(&mut cx,&mut app,sketch,false);row(&mut cx,&mut app,another,true);}
 Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep))=>{row(&mut cx,&mut app,sketch,false);row(&mut cx,&mut app,path,true);}
 Command::Sketch(SketchCommand::Feature(Feature::Cut))=>{row(&mut cx,&mut app,sketch,false);row(&mut cx,&mut app,b,true);}
 _=>row(&mut cx,&mut app,sketch,false)
 }
 let before=app.s.selection.clone();app.command(&mut cx,cmd);println!("SELECTFIRST {cmd:?} input={before:?} now={:?} staged={} form={} status={}",app.s.selection,!nothing_staged(&app),app.s.feature_pick.is_some(),app.ui.label(&cx,ids!(status)).text());
 }
}


#[test]
fn ri2_valid_round_and_revolve_after_sketch_pick() {
 use solid_model::{LooseCurve,SketchPoint::At};
 let(mut cx,mut a)=crate::tests::widget_tree_without_a_window();let c=a.s.doc.add(ShapeKind::Cylinder);
 let m=MeshEngine::new().build(&a.s.doc.tagged_solid_of(c).unwrap()).unwrap();let point=[15.,0.,0.];let normal=[1.,0.,0.];let i=m.face_at(point,normal).unwrap();
 a.s.accept_body(c,Ok(m));a.command(&mut cx,Command::Finish(Finish::Hole));a.command(&mut cx,Command::Part(Some(PickedPart{body:c,part:Part::Face(i),point,normal}),false));let h=a.s.selection[0];
 println!("VALID CYL {} picked={} selected={h} cylinder={c}",a.ui.label(&cx,ids!(status)).text(),a.s.picks.len());assert_ne!(c,h);a.command(&mut cx,Command::Plane);
 println!("VALID CYL switch {} picks={} selection={:?}",a.ui.label(&cx,ids!(status)).text(),a.s.picks.len(),a.s.selection);assert_eq!(a.s.selection,[h]);assert!(a.s.picks.is_empty());
 for opened in [false,true] {
 let(mut cx,mut a)=crate::tests::widget_tree_without_a_window();let id=a.s.doc.add_sketch(Plane::Xy);
 a.s.doc.sketch_add(id,solid_engine::Outline::Rect{center:[8.,0.],size:[4.,6.]}).unwrap();
 a.s.doc.sketch_add_curve(id,LooseCurve::Line{a:At([0.,-8.]),b:At([0.,8.])}).unwrap();
 a.command(&mut cx,Command::Pick(Some(id),false));if opened{
 a.command(&mut cx,Command::Sketch(SketchCommand::Edit));a.command(&mut cx,Command::Sketch(SketchCommand::Tool(crate::SketchTool::Pick)));
 use solid_viewport::SolidViewportWidgetRefExt;
 let vp=a.ui.solid_viewport(&cx,ids!(viewport));let actions=cx.capture_actions(|cx|cx.widget_action(vp.widget_uid(),solid_viewport::ViewportAction::SketchClick{point:[10.,3.],raw:[10.,3.],reach:0.5,snap:solid_viewport::Snap::Grid,additive:false,double:false}));a.handle_actions(&mut cx,&actions);
 }
 a.command(&mut cx,Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
 let deadline=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
 while a.s.pending_revolve.is_some(){assert!(std::time::Instant::now()<deadline,"waiting for revolve");a.take_built(&mut cx);std::thread::yield_now();}
 let rev=a.s.doc.roots()[0].id;let v=MeshEngine::new().build(&a.s.doc.tagged_solid_of(rev).unwrap()).unwrap().volume;
 let hand=std::f64::consts::PI*(100.-36.)*6.;println!("VALID REVOLVE open={opened} selected={:?} picks={} v={v} hand={hand}",a.s.selection,a.s.picks.len());assert!((v-hand).abs()<1e-5);
 }
}
