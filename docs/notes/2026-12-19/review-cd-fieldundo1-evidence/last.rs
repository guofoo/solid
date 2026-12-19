#[test]
fn cd_transitions(){
 use crate::panel_text::CD;
 let bind=Some(Binding::SketchPattern(1,solid_model::SketchPatternMember::Curve(1)));
 let mut total=0;
 let mut visit=|mut v:Visit,owner:Option<Binding>,held:bool|{
    let first=v.input.text();
    for binding in if held{[None,owner]}else{[owner,None]}{
        assert!(v.cx.has_key_focus(v.input.area()));
        v.send(key(KeyCode::KeyA,primary(false)));v.send(text("47"));assert_eq!(v.input.text(),"47");
        CD.with(|c|c.set([0;2]));
        v.app.publish_panel_text(&mut v.cx,&[v.key],binding,"47");
        v.undo();assert_eq!(v.input.text(),"47");
        let counts=CD.with(|c|c.get());assert_eq!(counts,[1,0]);
        v.send(key(KeyCode::ArrowRight,Default::default()));v.send(text("2"));v.undo();assert_eq!(v.input.text(),"47");v.redo();assert_eq!(v.input.text(),"472");
        v.send(key(KeyCode::KeyA,primary(false)));v.send(text(&first));
        eprintln!("CD transfer {:?} to held={} counts={counts:?}",v.key,binding.is_some());
        total+=1;
    }
 };
 for f in [Form::RowCount,Form::RowSpacing,Form::RowDirection,Form::RowSecondCount,Form::RowSecondSpacing]{
    visit(f.open(),bind,false);
 }
 for f in (0..3).map(Field::Position).chain((0..3).map(Field::Rotation)){
    let mut v=Visit::new(&two_boxes(),Select::Row(1),Some(f));v.start();let owner=v.app.s.panel_text.property(1,v.key,f);
    visit(v,Some(owner),true);
 }
 assert_eq!(total,22);
}
#[test]
fn cd_driving(){
 let mut v=Visit::new(&two_boxes(),Select::Row(1),Some(Field::Size(0)));v.start();
 v.send(key(KeyCode::KeyA,primary(false)));v.send(text("47"));
 v.app.inspect_feature(&mut v.cx,1);assert!(v.app.pick_driving_dimension(&mut v.cx,1<<60));
 v.key=live_id!(driving_value);v.widget=v.app.ui.widget(&v.cx,&[v.key]);v.input=v.app.ui.text_input(&v.cx,&[v.key]);
 v.draw();v.give_focus(&v.widget.clone(),Way::Code);
 let first=v.input.text();v.undo();let z=v.input.text();
 let val=v.app.ui.text_input(&v.cx,ids!(param0)).text();
 eprintln!("CD driving first={first} Z={z} width={val} undo={}",v.app.s.doc.can_undo());
 v.send(key(KeyCode::KeyA,primary(false)));v.send(text("51"));v.undo();let undo=v.input.text();v.redo();let redo=v.input.text();v.leave(Door::Return);
 let doc=Document::from_json(&v.saved()).unwrap();
 eprintln!("CD driving typed Z={undo} redo={redo} saved={:?}",doc.item(1).unwrap().shape());
}
