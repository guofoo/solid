#[test]
fn cd_replay(){
 use a11y_tree::{ActionArg,ActionRequest,Actions,NodeId};
 let s=seed(Diameter);
 let Field::Dimension(dim)=s.field else {unreachable!()};
 let mut v=Visit::new(&s.json,Select::Dimension(s.id,dim),Some(s.field));v.start();
 v.send(key(KeyCode::KeyA,primary(false)));v.send(text("2.5"));
 v.send(key(KeyCode::ReturnKey,Default::default()));
 let held=v.app.input_is_held();
 v.send(Event::A11yAction(ActionRequest{req:0,node:NodeId::widget(v.input.widget_uid().0),action:Actions::REPLACE_TEXT,arg:ActionArg::Replace(0,3,"3.5".into())}));
 v.send(key(KeyCode::ArrowRight,Default::default()));v.send(text("1"));
 let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
 while v.app.input_is_held(){
    assert!(std::time::Instant::now()<until,"waiting for solve then replay");
    let actions=v.cx.capture_actions(|cx|v.app.handle_event(cx,&Event::Signal));
    v.flush();
    v.app.handle_actions(&mut v.cx,&actions);
    v.flush();
    std::thread::yield_now();
 }
 v.flush();
 let typed=v.input.text();
 v.undo();let z=v.input.text();v.redo();let r=v.input.text();
 eprintln!("CD replay held={held} typed={typed} Z={z} redo={r} focused={}",v.cx.has_key_focus(v.input.area()));
 v.leave(Door::Return);let saved=v.saved();
 eprintln!("CD replay saved={}",saved.contains("\"value\": 3.51"));
 for _ in 0..3{
   let took=v.app.s.doc.undo();let bytes=v.app.s.doc.save_snapshot().into_document().to_json();
   eprintln!("CD undo {took} 2.5={} start={}",bytes.contains("\"value\": 2.5"),bytes.contains("\"value\": 2.123456789"));
 }
}
