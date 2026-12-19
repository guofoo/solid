#[test]
fn cd_cost(){
 use crate::panel_text::CD;
 fn stamp(s:&str) {eprintln!("CD costs {s} {:?}",CD.with(|c|c.replace([0;6])));}
 fn measure(mut v:Visit,label:&str){
  let win=v.app.ui.window(&v.cx,ids!(main_window)).window_id().unwrap();
  v.send(key(KeyCode::KeyA,primary(false)));
  stamp("reset");
  for _ in 0..1000{
   v.send(key(KeyCode::KeyA,Default::default()));v.send(text("a"));
   let Event::KeyDown(k)=key(KeyCode::KeyA,Default::default()) else{unreachable!()};
   v.send(Event::KeyUp(k));
  }
  stamp(label);
  let abs=v.input.area().rect(&v.cx).center();
  let button=MouseButton::PRIMARY;
  v.send(Event::MouseDown(MouseDownEvent{abs,button,window_id:win,modifiers:Default::default(),handled:Default::default(),time:1.}));
  stamp("press");
  for i in 0..1000{v.send(Event::MouseMove(MouseMoveEvent{abs:abs+dvec2((i%70) as f64,0.),lock_delta:dvec2(0.,0.),window_id:win,modifiers:Default::default(),time:2.,handled:Default::default()}));}
  stamp("drag");
  v.send(Event::MouseUp(MouseUpEvent{abs,button,window_id:win,modifiers:Default::default(),time:3.}));
 }
 let mut v=Visit::new(&two_boxes(),Select::Row(1),Some(Field::Name));v.start();measure(v,"name");
 measure(Form::RowSecondSpacing.open(),"grid");
}
