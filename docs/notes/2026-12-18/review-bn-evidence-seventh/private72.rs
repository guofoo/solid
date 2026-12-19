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
        let n=w.app.deferred_input.bn_count();
        assert_eq!(w.app.deferred_input.queued_inputs(),0);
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
        assert_eq!(w.app.deferred_input.bn_count(),n);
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
        let n=w.app.deferred_input.bn_count();
        assert_eq!(w.app.deferred_input.queued_inputs(),0);
        while w.app.waiting_for_ask(){
            assert!(std::time::Instant::now()<deadline,"delivery between inputs");
            w.type_text("9");
            assert_eq!(w.app.deferred_input.bn_count(),n);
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
    for mode in ["ordinary","circle","line"]{
        let mut w=distance(&fixed(64));
        w.key(KeyCode::Escape,false);
        hit(&mut w,ids!(sketch_pick));
        let (open,hold)=std::sync::mpsc::channel();
        w.app.dimension_gate=Some(hold);
        if mode!="ordinary" {
            if mode=="line" {hit(&mut w,ids!(sketch_line));} else {hit(&mut w,ids!(sketch_circle));}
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
        if mode=="line" && w.app.dimension_edit.is_none(){hit(&mut w,ids!(sketch_pick));}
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

