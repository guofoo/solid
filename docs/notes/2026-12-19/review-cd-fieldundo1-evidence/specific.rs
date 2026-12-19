#[test]
fn cd_specific(){
 for k in [live_id!(param6),live_id!(param7)]{
  let mut v=Visit::new(&two_boxes(),Select::Row(1),Some(Field::Size(0)));v.start();
  v.app.show_field(&mut v.cx,&[k],Field::Size(0),"60".into());
  v.key=k;v.input=v.app.ui.text_input(&v.cx,&[k]);v.widget=v.app.ui.widget(&v.cx,&[k]);
  cd_check(&mut v,"extra slot",true);
 }
 for f in [0,4]{
  let mut v=Visit::new(&seed(Angle).json,Select::Row(2),Some(Field::Size(f)));v.start();let original=v.input.text();
  v.send(key(KeyCode::KeyA,primary(false)));v.send(text(if f==0{"X"}else{"12"}));
  let id=v.app.ui.window(&v.cx,ids!(main_window)).window_id().unwrap();
  v.send(Event::WindowLostFocus(id));v.send(Event::WindowGotFocus(id));
  let after=v.input.text();let focus=v.cx.has_key_focus(v.input.area());
  v.undo();let z=v.input.text();v.redo();let r=v.input.text();
  eprintln!("CD specific {original} after {after} focus {focus} z={z} r={r} undo={}",v.app.s.doc.can_undo());
 }
}
