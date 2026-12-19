
#[test]
fn bn_seven_each_input() {
    for field in [Typed::Value,Typed::Size,Typed::Canvas] {
        for sent in ["12","44"] {
            let mut w=distance(&fixed(64));
            send(&mut w,field,sent,true,false);
            let mut before=observe(&w);
            let selection=carets(&w);
            let count=w.app.deferred_input.bn_count();
            let mut n=0;
            let mut check=|w:&Win|{
                n+=1;
                assert!(w.app.waiting_for_ask());
                assert_eq!(w.app.deferred_input.bn_count(),count);
                let after=observe(&w);
                assert!(after.bar.contains("not taken"));
                before.bar=after.bar.clone();
                assert_eq!(after,before);
                assert_eq!(carets(&w),selection);
            };
            for event in [Input::Paste,Input::Range,Input::Ime,Input::Cut,Input::Copy,Input::Clipboard,Input::Menu,Input::LongPress,Input::Selection,Input::Drop,Input::Pinch,Input::Drag,Input::Mouse,Input::Touch] {
                event.send(&mut w);
                check(&w);
            }
            let p=bn_field(&w,Typed::Value);
            for phase in [SelectionHandlePhase::Move,SelectionHandlePhase::End] {
                w.event(Event::SelectionHandleDrag(SelectionHandleDragEvent{phase,handle:SelectionHandleKind::End,abs:p,time:101.}));
                check(&w);
            }
            for (text,preview) in [("3",true),("34",true),("345",false)]{
                w.event(Event::TextInput(TextInputEvent{input:text.into(),replace_last:preview,..Default::default()}));
                check(&w);
            }
            w.event(Event::TextRangeReplace(TextRangeReplaceEvent{start:0,end:2,text:"345".into(),replaced_text:Some(sent.into()),fallback_to_insert:true}));
            check(&w);
            let trial=finish(&mut w,false);
            eprintln!("BN7-INPUT field={field:?} sent={sent} n={n} queue={count} {:?}",trial.0);
            assert_eq!(trial.0.disk,kept(sent));
        }
    }
}

#[test]
fn bn_seven_result(){
    use makepad_widgets::makepad_platform::CxOsOp;
    use crate::tests::BN_HOST;
    use a11y_tree::{Node,Role,ActionResult};
    let mut w=distance(&fixed(64));
    send(&mut w,Typed::Size,"12",true,false);
    let id=w.app.ui.window(&w.cx,ids!(main_window)).window_id().unwrap();
    let uid=w.app.ui.widget(&w.cx,ids!(view_fit)).widget_uid().0;
    w.cx.a11y.set_consumers(a11y_tree::consumer::HOST);
    w.cx.a11y.begin_frame();
    let root=w.cx.a11y.begin_node(uid,None);
    w.cx.a11y.begin_window(id);
    w.cx.a11y.end_window();
    w.cx.a11y.end_node(root,Node{role:Role::Button,actions:Act::PRESS,..Default::default()},Area::Empty);
    w.cx.a11y.finish_frame(Area::Empty, |_|None, |_|None, |_|None, |_,_|{});
    assert!(w.cx.a11y.node_area(id,NodeId::widget(uid)).is_some());
    let before=carets(&w);
    BN_HOST.with(|c|c.replace(Some(w.app)));
    for (i,&(act,name)) in ACCESS.iter().enumerate(){
        let req=33+i as u64;
        let arg=match act {
            Act::SET_VALUE=>ActionArg::Text("34".into()),
            Act::SET_TEXT_SELECTION=>ActionArg::Range(0,1),
            Act::REPLACE_TEXT=>ActionArg::Replace(0,2,"34".into()),
            _=>ActionArg::None
        };
        w.cx.dispatch_a11y_action(id,ActionRequest{req,node:NodeId::widget(uid),action:act,arg});
        let result=w.cx.take_platform_ops().into_iter().find_map(|o|match o{CxOsOp::A11yActionDone{req:r,result,..} if r==req=>Some(result),_=>None});
        eprintln!("BN7-RESULT {name} {result:?} disabled={}",ActionResult::Disabled as u8);
        assert_eq!(result,Some(ActionResult::Disabled as u8));
    }
    w.app=BN_HOST.with(|c|c.take().unwrap());
    assert_eq!(carets(&w),before);
    assert_eq!(w.app.deferred_input.bn_count(),0);
    assert_eq!(finish(&mut w,false).0.disk,kept("12"));
}

#[test]
fn bn_seven_down(){
    for other in ["held","twice","digit","printable","shortcut"]{
        let mut w=distance(&fixed(64));
        edit(&mut w,Typed::Value,"12");
        assert_eq!(w.value_text().as_deref(),Some("12"));
        w.withhold=true;
        let key=KeyEvent{key_code:KeyCode::ReturnKey,..Default::default()};
        w.event(Event::KeyDown(key.clone()));
        assert!(w.app.waiting_for_ask());
        for _ in 0..3 {w.event(Event::KeyDown(KeyEvent{is_repeat:true,..key.clone()}));}
        assert_eq!(w.bar(),"Solving sketch");
        match other {
          "twice"=>{w.event(Event::KeyUp(key.clone()));w.event(Event::KeyDown(key.clone()));}
          "digit"=>w.type_text("5"),
          "printable"=>{w.event(Event::KeyDown(KeyEvent{key_code:KeyCode::Key1,is_repeat:true,..Default::default()}));w.event(Event::TextInput(TextInputEvent{input:"1".into(),..Default::default()}));}
          "shortcut"=>w.key(KeyCode::KeyS,true),
          _=>()
        }
        w.event(Event::KeyUp(key));
        assert_eq!(w.app.deferred_input.bn_count(),0);
        assert_eq!(w.bar(),if other=="held"{"Solving sketch"}else{WAIT_TYPE});
        let a=finish(&mut w,false).0;
        eprintln!("BN7-KEY {other} {a:?}");
        assert_eq!(a.disk,kept("12"));
    }
}

#[test]
fn bn_seven_adjacent(){
    for source in [Typed::Size,Typed::Value] {
        let mut w=distance(&fixed(64));
        send(&mut w,source,"12",true,false);
        w.framed=false;
        let deadline=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        let mut count=0;
        while w.app.waiting_for_ask(){
            assert!(std::time::Instant::now()<deadline,"delivery between inputs");
            w.type_text("9");
            assert_eq!(w.app.deferred_input.bn_count(),0);
            w.event(Event::Signal);count+=1;
            std::thread::yield_now();
        }
        assert_eq!(w.size_text(),"12");
        assert!(w.bar().starts_with(TYPING));
        w.type_text("40");
        w.framed=true;
        let a=finish(&mut w,false).0;
        eprintln!("BN7-ADJ {source:?} signals={count} {a:?}");
        assert_eq!(a.disk,[(4,40.)]);
    }
}

#[test]
fn bn_seven_backlog(){
    let mut misses=vec![];
    for mode in ["ordinary","line"]{
        let mut w=distance(&fixed(64));
        w.key(KeyCode::Escape,false);
        hit(&mut w,ids!(sketch_pick));
        let (open,hold)=std::sync::mpsc::channel();
        w.app.dimension_gate=Some(hold);
        if mode=="line" {
            hit(&mut w,ids!(sketch_line));
            point(&mut w,[25.,-21.]);
            edit(&mut w,Typed::Size,"12");
            assert_eq!(w.size_text(),"12");
        } else {
            w.press_label(4,false);
            edit(&mut w,Typed::Value,"12");
            assert_eq!(w.value_text().as_deref(),Some("12"));
        }
        w.withhold=true;
        w.key(KeyCode::ReturnKey,false);
        let ordinary=w.app.dimension_edit.is_some()&&!w.app.waiting_for_ask();
        eprintln!("BN7-ORD {mode} ordinary={ordinary} {:?}",observe(&w));
        if !ordinary {let _=open.send(());misses.push(mode);continue}
        hit(&mut w,ids!(sketch_pick));
        w.press_label(4,false);
        w.press_label(4,true);
        w.type_text("13");w.key(KeyCode::Tab,false);
        w.type_text("40");
        eprintln!("BN7-PRE {mode} backlog={} {:?}",w.app.deferred_input.bn_count(),observe(&w));
        let (second,gate)=std::sync::mpsc::channel();
        w.app.dimension_gate=Some(gate);
        open.send(()).unwrap();
        let end=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        while w.app.dimension_gate.is_some() && w.app.input_is_held(){
            assert!(std::time::Instant::now()<end,"ordinary answer");
            w.event(Event::Signal);std::thread::yield_now();
        }
        let active=w.app.waiting_for_ask();
        let backlog=w.app.deferred_input.bn_count();
        eprintln!("BN7-ASK {mode} active={active} queue={backlog} {:?}",observe(&w));
        if active{
            w.type_text("9");w.key(KeyCode::Tab,false);
            assert_eq!(w.app.deferred_input.bn_count(),backlog);
        }
        let _=second.send(());
        let a=finish(&mut w,false).0;
        eprintln!("BN7-FINISH {mode} {a:?}");
        if !active||backlog==0||!a.disk.contains(&(4,40.)){misses.push(mode);}
    }
    assert!(misses.is_empty(),"did not establish the two waits and 40 in {misses:?}");
}

#[test]
fn bn_seven_geometry(){
    use makepad_widgets::makepad_platform::event::WindowGeomChangeEvent;
    let mut w=distance(&fixed(64));
    send(&mut w,Typed::Value,"12",true,false);
    let id=w.app.ui.window(&w.cx,ids!(main_window)).window_id().unwrap();
    w.framed=false;
    w.type_text("5");
    for (width,dpi,x) in [(760.,2.,1920.),(483.,1.,0.),(1320.,2.,1600.)] {
        let old_geom=w.cx.windows[id].window_geom.clone();
        let mut new_geom=old_geom.clone();
        new_geom.position=dvec2(x,0.);
        new_geom.dpi_factor=dpi;
        new_geom.inner_size=dvec2(width,820.);
        new_geom.outer_size=new_geom.inner_size;
        w.cx.windows[id].window_geom=new_geom.clone();
        w.event(Event::WindowGeomChange(WindowGeomChangeEvent{window_id:id,old_geom,new_geom}));
        w.cx.redraw_all();
        let draw=Event::Draw(std::mem::take(&mut w.cx.new_draw_event));
        w.event(draw);
        eprintln!("BN7-GEOM {width} {dpi} {x} {:?}",observe(&w));
        assert_eq!(w.size_text(),"12");
        assert_eq!(w.bar(),WAIT_TYPE);
        assert!(w.app.waiting_for_ask());
    }
    w.framed=true;
    assert_eq!(finish(&mut w,false).0.disk,kept("12"));
}

#[test]
fn bn_seven_sending_save(){
 let mut misses=vec![];
 for src in [Typed::Size,Typed::Value,Typed::Canvas]{
  for then in [Then::Save,Then::Shortcut,Then::Return,Then::Tab]{
   let mut w=distance(&fixed(64));
   if src==Typed::Canvas{w.canvas();}
   edit(&mut w,src,"44");
   assert_eq!(w.value_text().as_deref(),Some("44"));
   assert_eq!(w.size_text(),"44");
   assert!(w.app.ask().is_some());
   w.withhold=true;
   follow(&mut w,then);
   assert!(w.app.dimension_edit.is_some());
   let live=w.app.waiting_for_ask();
   let n=w.app.deferred_input.bn_count();
   replace(&mut w);
   w.type_text("5");
   let m=w.app.deferred_input.bn_count();
   let note=w.bar();
   let a=finish(&mut w,false).0;
   eprintln!("BN7-SAVE {src:?} {then:?} ask={live} queue={n}->{m} bar={note} {a:?}");
   if !live||n!=m||note!=WAIT_TYPE||a.disk!=kept("44"){misses.push((src,then));}
  }
 }
 assert!(misses.is_empty(),"ask value sent without protection {misses:?}");
}
