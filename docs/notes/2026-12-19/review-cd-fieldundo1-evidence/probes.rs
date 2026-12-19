
fn cd_check(v:&mut Visit, label:&str, files:bool) {
    let current=|v:&Visit| (v.app.s.doc.revision(),v.app.s.doc.is_modified(),v.app.s.doc.can_undo(),v.app.s.doc.save_snapshot().into_document().to_json());
    let file=|v:&Visit| v.app.s.path.as_ref().and_then(|p|std::fs::read(p).ok());
    let before=if files{Some(v.saved())}else{None};
    let original=current(v);
    let disk=file(v);
    let old=v.input.text();
    let mut quiet=true;
    for way in WAYS {
        v.cx.set_key_focus_from_user(Area::Empty);v.flush();v.draw();
        v.give_focus(&v.widget.clone(),way);
        assert!(v.cx.has_key_focus(v.input.area()),"{label} {way:?}");
        v.cx.set_key_focus_from_user(Area::Empty);v.flush();
        quiet &= original==current(v) && old==v.input.text() && disk==file(v);
    }
    if files {
        let after=v.saved();quiet &= before.as_ref()==Some(&after);
    }
    v.draw();v.give_focus(&v.widget.clone(),Way::Click);
    let mut all=true;
    for (i,s) in ["71","82","93","","é"].iter().enumerate(){
        let prev=v.input.text();
        v.send(key(KeyCode::KeyA,primary(false)));
        match i{
            2=>v.send(Event::TextInput(TextInputEvent{input:s.to_string(),was_paste:true,..Default::default()})),
            3=>v.send(Event::TextCut(Default::default())),
            4=>{v.send(Event::TextInput(TextInputEvent{input:"e".into(),replace_last:true,..Default::default()})); v.send(text(s));},
            _=>v.send(text(s)),
        }
        let now=v.input.text();
        if i==0 {
            let id=v.app.ui.window(&v.cx,ids!(main_window)).window_id().unwrap();
            v.send(Event::WindowLostFocus(id));v.send(Event::WindowGotFocus(id));
        }
        v.undo();let undo=v.input.text();
        v.redo();let redo=v.input.text();
        let ok=now==*s && redo==now && (undo==prev || (i==4 && undo=="e"));
        if !ok {eprintln!("CD mismatch {label} {i} old {prev:?} now {now:?} Z {undo:?} R {redo:?}");}
        all &= ok;
    }
    eprintln!("CD check {label} {:?} quiet={quiet} keys={all} dirty={} canundo={} file={files}",v.key,original.1,original.2);
}
#[test]
fn cd_matrix(){
    for (label,json,sel,f) in every_field(){
        let mut v=Visit::new(&json,sel,Some(f));v.start();cd_check(&mut v,&label,true);
    }
    for i in 0..2{let mut v=Visit::new(&two_boxes(),Select::Section(i),None);v.start();cd_check(&mut v,"Section",true);}
    let row=sketch_row();
    for k in [live_id!(copy_count),live_id!(copy_spacing)]{
        let mut v=Visit::pattern(&row,k);v.start();cd_check(&mut v,"Row edit",true);
    }
    let mut v=Visit::new(&two_boxes(),Select::Row(1),Some(Field::Size(0)));v.start();
    v.app.inspect_feature(&mut v.cx,1);assert!(v.app.pick_driving_dimension(&mut v.cx,1<<60));
    v.key=live_id!(driving_value);v.widget=v.app.ui.widget(&v.cx,&[v.key]);v.input=v.app.ui.text_input(&v.cx,&[v.key]);
    v.draw();v.give_focus(&v.widget.clone(),Way::Code);cd_check(&mut v,"Driving",true);
}
#[test]
fn cd_prompt(){
 let mut v=Visit::new(&two_boxes(),Select::Row(1),Some(Field::Position(0)));v.start();
 v.send(key(KeyCode::KeyA,primary(false)));v.send(text("47"));
 assert!(!v.app.request_window_close(&mut v.cx));v.flush();
 assert!(v.app.close_prompt.is_some());
 v.send(key(KeyCode::Escape,Default::default()));v.come_back(Way::Code);v.undo();
 let x=v.input.text();let bytes=v.saved();let d=Document::from_json(&bytes).unwrap();
 eprintln!("CD prompt {x} saved {}",d.item(1).unwrap().position[0]);
 assert!(v.app.s.doc.undo());assert!(!v.app.s.doc.can_undo());
 eprintln!("CD prompt after 1 undo {}",v.app.s.doc.item(1).unwrap().position[0]);
}
#[test]
fn cd_placement(){
 let mut doc=Document::new();let stock=doc.add(solid_model::ShapeKind::Box);
 let mesh=MeshEngine::new().build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
 let top=mesh.face_at([0.,10.,0.],[0.,1.,0.]).unwrap();
 let (name,grid,plane)=mesh.sketch_support(top as usize).unwrap();
 let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
 let sk=doc.add_sketch(plane);doc.attach_sketch(sk,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
 let json=doc.save_snapshot().into_document().to_json();
 for f in (0..3).map(Field::Position).chain((0..3).map(Field::Rotation)){
    let mut v=Visit::new(&json,Select::Row(stock),Some(f));v.start();
    v.send(key(KeyCode::KeyA,primary(false)));v.send(text("19"));
    v.app.command(&mut v.cx,Command::Pick(Some(sk),false));v.flush();v.settle();
    let shown=v.input.text();let focus=v.cx.has_key_focus(v.input.area());
    v.app.command(&mut v.cx,Command::Pick(Some(stock),false));v.flush();v.settle();
    v.come_back(Way::Code);let before=v.input.text();v.undo();let z=v.input.text();
    eprintln!("CD attach shown={shown} focus={focus} back={before} undo={z} pos={:?} rot={:?}",v.app.s.doc.item(stock).unwrap().position,v.app.s.doc.item(stock).unwrap().rotation);
 }
}
