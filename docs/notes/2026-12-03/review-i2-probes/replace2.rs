fn ri2_do_use(app:&mut App,cx:&mut Cx,id:u64,body:u64,point:[f64;3],normal:[f64;3])->String{
    app.command(cx,Command::Pick(Some(id),false));app.command(cx,Command::UsePick);
    let visible=app.s.displayed_items().iter().map(|i|i.id).collect::<Vec<_>>();
    println!("USE targets {visible:?} requested={body}, repair={:?}",app.s.repair_view);
    let requested=body;let (body,point)=if !visible.contains(&body){
        let root=app.s.doc.part_of(body).unwrap();if !visible.contains(&root){return "no displayed face of requested body".into();}
        println!("USE actual visible root={root} clicked its original box face");(root,[-12.,10.,0.])
    }else{(body,point)};
    let m=MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    let i=if body==requested{m.face_at(point,normal).unwrap()}else{(0..m.face_info.len()).find(|&k|m.face_owner(k)==Some(requested)&&m.face_info[k].normal==Some(normal)).expect("original top on final body") as u32};let point=if body==requested{point}else{m.face_info[i as usize].middle};app.s.accept_body(body,Ok(m));
    app.command(cx,Command::Part(Some(PickedPart{body,part:Part::Face(i),point,normal}),false));
    println!("clicked, selection={:?}, sketch expected {id}",app.s.selection);
    app.command(cx,Command::UsePick);let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    while app.pending_face_sketch.is_some(){assert!(std::time::Instant::now()<until,"waiting for Use Pick's face");app.take_face_sketch(cx);std::thread::yield_now();}
    app.ui.label(cx,ids!(status)).text()
}
#[test] fn ri2_replace_on_surviving_and_disappeared_faces(){
    for case in ["held-good","held-fixed","gone-stock","gone-face","empty","fixed-cross","held-cross","separate"]{
        let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();
        let isfixed=case.contains("fixed");let held=case.starts_with("held")||case=="fixed-cross";
        let(stock,other,sk)=two_parts(&mut app,isfixed,held);
        if case=="held-good"||case=="held-fixed"{
 let folder=std::path::PathBuf::from(std::env::var_os("I2_PROBES").unwrap()).parent().unwrap().join("i2window");
 std::fs::write(folder.join(format!("{case}-fixture.solid")),app.s.doc.to_json()).unwrap();
 }
 let old=app.s.doc.sketch_stock(sk);
        if case=="gone-stock"{app.s.doc.remove(&[stock]);}
        if case=="gone-face"{app.s.doc.set_shape(stock,solid_model::Shape::Sphere{radius:10.});}
        if case=="separate"{app.s.doc.set_separate_body(sk,true);app.s.doc.extrude(sk,2.).unwrap();}
        let tgt=if case=="held-good"||case=="held-fixed"{stock}else{other};
        let before=app.s.doc.to_json();
        let msg=ri2_do_use(&mut app,&mut cx,sk,tgt,[0.,10.,0.],[0.,1.,0.]);
        let after=app.s.doc.to_json();let same=before==after;
        println!("REPLACE {case} old={old:?} target={tgt} msg={msg:?} changed={} new={:?}",!same,app.s.doc.sketch_stock(sk));
        if !same {assert!(app.s.doc.undo()&&app.s.doc.to_json()==before);assert!(app.s.doc.redo()&&app.s.doc.to_json()==after);}
    }
}


#[test]
fn ri2_cut_inside_later_union_using_a_visible_branch(){
 let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();
 let (stock,other,sk)=two_parts(&mut app,false,false);let (cut,_)=app.s.doc.extrude_on_body(solid_model::CombineMode::Cut,stock,sk,-4.).unwrap();
 let g=app.s.doc.fillet(other,1.,vec![[0.,10.,15.]]).unwrap();
 let combined=app.s.doc.combine(solid_model::CombineMode::Union,&[g,cut]).unwrap();
 let before=app.s.doc.to_json();
 let folder=std::path::PathBuf::from(std::env::var_os("I2_PROBES").unwrap()).parent().unwrap().join("i2window");std::fs::write(folder.join("later-branch-fixture.solid"),&before).unwrap();
 let mut e=MeshEngine::new();let v=e.build(&app.s.doc.tagged_solid_of(combined).unwrap()).unwrap().volume;
 app.command(&mut cx,Command::Pick(Some(combined),false));app.command(&mut cx,Command::RollBack);
 println!("BRANCH UI roll={} rollback={:?} visible={:?} other={other}",app.ui.label(&cx,ids!(status)).text(),app.s.rollback,app.s.displayed_items().iter().map(|i|i.id).collect::<Vec<_>>());
 let res=ri2_do_use(&mut app,&mut cx,sk,g,[0.,10.,0.],[0.,1.,0.]);
 app.command(&mut cx,Command::RollForward);
 let after=e.build(&app.s.doc.tagged_solid_of(combined).unwrap()).unwrap().volume;
 println!("BRANCH UI result={res} same={} stock={:?} before={v} after={after}",before==app.s.doc.to_json(),app.s.doc.sketch_stock(sk));
}
