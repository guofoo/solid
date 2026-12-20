
#[test]
fn bn8_numbers(){
 use product::SendBy::*;
 use solid_engine::Segment;
 for &path in Path::ALL {
  for (kind,v,shown) in [("Length",10.12345678_f64,"10.123457"),("Angle",36.869897645,"36.869898"),("Negative",-36.869897645,"-36.869898"),("Radius",10.000000268,"10"),("Diameter",20.55555555,"20.555556")] {
   let (mut doc,s,ids)=plain(&["l1","l2","circle"],FREE_PLACES);
   let other=20.00000037;
   doc.sketch_constrain_dimension(s,Constraint::Length(ids.l2,20.),None).unwrap();
   let neighbor=dims(&doc,s)[0].0;
   doc.sketch_set_dimension(s,neighbor,other).unwrap();
   let (target,c)=match kind {
    "Length"=>(ids.l1,Constraint::Length(ids.l1,10.)),
    "Diameter"=>(ids.circle,Constraint::Diameter(ids.circle,20.)),
    "Radius"=>{
      let arc=doc.sketch_add_path(s,[20.,-40.],&[Segment::Arc{through:[30.,-30.],to:[40.,-40.]}],&[]).unwrap()[0];
      (arc,Constraint::Radius(arc,10.))
    }
    _=>{
      let angle=v.to_radians();
      let line=doc.sketch_add_path(s,[-30.,15.],&[Segment::Line{to:[-30.+16.*angle.cos(),15.+16.*angle.sin()]}],&[]).unwrap()[0];
      (line,Constraint::Angle(ids.l1,line,v))
    }
   };
   doc.sketch_constrain_dimension(s,c,None).unwrap();
   let id=dims(&doc,s)[1].0;
   doc.sketch_set_dimension(s,id,v).unwrap();
   if path==Path::Worker{fill_to_worker(&mut doc,s);}
   let m=Made{json:doc.to_json(),sketch:s,ids,part:false};
   for route in [Some(Return),Some(Tab),Some(Click),Some(Save),Some(Shortcut),Some(Command),None]{
    let mut w=Win::open(&m);
    let at=w.on(target);w.click(at,Some(id),false,false);w.click(at,Some(id),false,true);w.draw();
    let open=w.bar();
    assert!(w.app.ask().is_some(),"{kind} {open}");
    assert_eq!(w.value_text().as_deref(),Some(shown),"{kind} {open}");
    assert!(open.contains(shown));
    w.worker_seen=0;
    if let Some(send)=route{send.send(&mut w);}else{w.key(KeyCode::Escape,false);}
    let answer=w.bar();
    if !matches!(route,Some(Save|Shortcut)){w.save();}
    let disk=saved(&w);
    eprintln!("BN8-DISK {path:?} {kind} {route:?} {disk:?} {open} / {answer}");
    assert_eq!(disk,[(neighbor,other),(id,v)]);
    assert_eq!(w.worker_seen,0);
   }
   for paste in [false,true]{
    let mut w=Win::open(&m);
    let at=w.on(target);w.click(at,Some(id),false,false);w.click(at,Some(id),false,true);w.draw();
    w.event(Event::TextInput(TextInputEvent{input:shown.into(),was_paste:paste,..Default::default()}));
    assert_eq!(w.value_text().as_deref(),Some(shown));
    w.key(KeyCode::ReturnKey,false);let answer=w.bar();w.save();
    eprintln!("BN8-TYPE {path:?} {kind} paste={paste} {:?} {answer}",saved(&w));
    assert_eq!(saved(&w),[(neighbor,other),(id,shown.parse().unwrap())]);
   }
  }
 }
}
