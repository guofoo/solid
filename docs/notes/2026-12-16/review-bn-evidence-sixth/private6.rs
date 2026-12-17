use makepad_widgets::makepad_platform::event::finger::TouchState;

fn bn_close_request(w:&mut Win) -> bool {
    let window_id=w.app.ui.window(&w.cx,ids!(main_window)).window_id().unwrap();
    let accept_close=std::rc::Rc::new(std::cell::Cell::new(true));
    w.event(Event::WindowCloseRequested(WindowCloseRequestedEvent{window_id,accept_close:accept_close.clone()}));
    accept_close.get()
}

#[test]
fn bn_six_stopped() {
    for clicked in [false,true] {
        let mut w=distance(&fixed(64));
        let (give,gate)=std::sync::mpsc::channel();
        w.app.dimension_gate=Some(gate);
        send(&mut w,Typed::Size,"12",true,false);
        if clicked { press(&mut w,Fit); }
        w.key(KeyCode::Escape,false);
        let closed=bn_close_request(&mut w);
        w.event(Event::Signal);
        eprintln!("BN-STALLED click={clicked} closed={closed} prompt={} held={} before={:?}",w.app.close_prompt.is_some(),w.app.input_is_held(),observe(&w));
        assert!(!closed && w.app.waiting_for_ask() && w.app.close_prompt.is_none());
        give.send(()).unwrap();
        release(&mut w);
        eprintln!("BN-UNBLOCK click={clicked} prompt={} after={:?}",w.app.close_prompt.is_some(),observe(&w));
        if w.app.close_prompt.is_some(){w.press(ids!(close_cancel));}
        eprintln!("BN-RECOVER {clicked} {:?}",finish(&mut w,false).0);
    }
}
#[test]
fn bn_six_later_wait() {
    let mut red=vec![];
    for source in [Typed::Value,Typed::Size] {
        for click in [false,true] {
            let mut w=distance(&fixed(64));
            send(&mut w,source,"12",true,false);
            let (give,gate)=std::sync::mpsc::channel();
            w.app.dimension_gate=Some(gate);
            w.type_text("13");
            assert_eq!(w.app.deferred_input.bn_text(),"13");
            w.key(KeyCode::ReturnKey,false);
            if click { press(&mut w,Fit); }
            let limit=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
            while w.app.dimension_gate.is_some() && w.app.dimension_edit.is_some() {
                assert!(std::time::Instant::now()<limit,"waiting for second solve");
                w.event(Event::Signal);std::thread::yield_now();
            }
            let active=w.app.waiting_for_ask();
            eprintln!("BN-SECOND {source:?} click={click} active={active} {:?}",observe(&w));
            w.type_text("40");
            eprintln!("BN-TEXT second held {:?}",w.app.deferred_input.bn_text());
            let _=give.send(());
            let a=finish(&mut w,false).0;
            eprintln!("BN-RESULT {source:?} click={click} {a:?}");
            if a.disk!=[(4,40.)]{red.push((source,click));}
        }
    }
    assert!(red.is_empty(),"correction lost in the next wait {red:?}");
}

#[test]
fn bn_six_ime() {
    use makepad_widgets::makepad_platform::event::{TextRangeReplaceEvent,ImeAction,ImeActionEvent};
    for kind in ["text","replace","compose","done","repeat","held"] {
        for refused in [false,true] {
            let mut w=distance(&fixed(64));
            send(&mut w,Typed::Value,"12",true,false);
            if refused {press(&mut w,Fit);}
            match kind {
                "replace"=>w.event(Event::TextRangeReplace(TextRangeReplaceEvent{start:0,end:2,text:"40".into(),replaced_text:Some("12".into()),fallback_to_insert:false})),
                "text"=>w.event(Event::TextInput(TextInputEvent{input:"40".into(),..Default::default()})),
                "compose"=>{
                    w.event(Event::TextInput(TextInputEvent{input:"4".into(),composition:Some(0..1),..Default::default()}));
                    w.event(Event::TextInput(TextInputEvent{input:"40".into(),replace_last:true,..Default::default()}));
                }
                "done"=>w.event(Event::ImeAction(ImeActionEvent{action:ImeAction::Done})),
                _=>{
                    let mut k=KeyEvent{key_code:KeyCode::Key4,time:101.,..Default::default()};
                    w.event(Event::KeyDown(k.clone()));
                    w.event(Event::TextInput(TextInputEvent{input:"4".into(),..Default::default()}));
                    release(&mut w);
                    eprintln!("BN-HELD {kind} click={refused} {:?}",observe(&w));
                    if kind=="repeat"{
                        k.is_repeat=true;
                        w.event(Event::KeyDown(k.clone()));
                        w.event(Event::TextInput(TextInputEvent{input:"4".into(),..Default::default()}));
                    }
                    w.event(Event::KeyUp(k));
                }
            }
            let wait=w.bar();
            let a=finish(&mut w,false).0;
            eprintln!("BN-IME {kind} click={refused} wait={wait} {a:?}");
            if refused && kind!="repeat" { assert_eq!(a.disk,kept("12")); }
        }
    }
}

fn bn_touch(w:&mut Win,time:f64,points:&[(u64,TouchState,DVec2)]) {
    use makepad_widgets::makepad_platform::event::{TouchUpdateEvent,TouchPoint};
    let window_id=w.app.ui.window(&w.cx,ids!(main_window)).window_id().unwrap();
    let touches=points.iter().map(|&(uid,state,abs)|TouchPoint{uid,state,abs,time,rotation_angle:0.,force:0.,radius:dvec2(1.,1.),handled:Default::default(),sweep_lock:Default::default()}).collect();
    w.event(Event::TouchUpdate(TouchUpdateEvent{time,window_id,modifiers:Default::default(),touches}));
    for &(id,state,_) in points {if matches!(state,TouchState::Cancel|TouchState::Stop){w.cx.release_touch_captures(id);}}
}

#[test]
fn bn_six_touch(){
    use TouchState::{Start,Stop,Cancel,Move};
    for kind in ["two","mixed","cancel","lost","late","release"] {
        let mut w=distance(&fixed(64));
        edit(&mut w,Typed::Value,"12");
        let p=bn_field(&w,Typed::Value);
        let end=bn_field(&w,Typed::Size);
        let fit=w.app.ui.widget(&w.cx,ids!(view_fit)).area().rect(&w.cx).center();
        if kind=="mixed"{bn_touch(&mut w,98.,&[(9,Start,p)]);}
        w.withhold=true;
        assert_eq!(w.value_text().as_deref(),Some("12"));
        w.key(KeyCode::ReturnKey,false);
        assert!(w.app.waiting_for_ask());
        if kind=="mixed"{
            bn_touch(&mut w,100.,&[(1,Start,fit),(9,Move,p-dvec2(72.,0.))]);
            bn_touch(&mut w,100.1,&[(9,Stop,p-dvec2(72.,0.)),(1,Stop,fit)]);
        } else {
            bn_touch(&mut w,100.,&[(1,Start,fit),(2,Start,end)]);
            bn_touch(&mut w,100.05,&[(1,Move,fit),(2,Move,p)]);
            if kind=="lost"{
                bn_motion(&mut w,"lost",p,100.08,false);bn_motion(&mut w,"got",p,100.09,false);
            }
            if kind=="late"||kind=="lost"{ release(&mut w); }
            if kind!="release"{
                let done=if kind=="cancel"{Cancel}else{Stop};
                bn_touch(&mut w,100.1,&[(1,done,fit),(2,done,p)]);
            }
        }
        release(&mut w);
        eprintln!("BN-TOUCH {kind} {:?} {:?}",observe(&w),carets(&w));
        bn_touch(&mut w,102.,&[(1,Start,fit)]);
        bn_touch(&mut w,102.05,&[(1,Stop,fit)]);
        let a=finish(&mut w,false).0;
        eprintln!("BN-TOUCH-NEXT {kind} {a:?}");
        assert_eq!(a.disk,kept("12"));
    }
}

#[test]
fn bn_six_while_down() {
    use crate::answer_gate::Answer::Display;
    for first in [false,true] {
        let mut m=fixed(64);
        let mut doc=Document::from_json(&m.json).unwrap();
        let body=doc.add(solid_model::ShapeKind::Box);
        m.json=doc.to_json(); m.part=true;
        let mut w=distance(&m);
        w.app.s.gate_hold_all();
        w.app.rebuild_part(&mut w.cx,body);
        send(&mut w,Typed::Value,"12",true,false);
        let p=bn_field(&w,Typed::Size);
        bn_motion(&mut w,"down",p,100.,false);
        let end=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        while w.app.s.gate_has_all(Display)==Some(false) {
            crate::tests::worker_notice::wait(end,format_args!("BN box display answer"));
        }
        assert_eq!(w.app.s.gate_has_all(Display),Some(true));
        if first { release(&mut w); }
        assert!(!w.app.s.bodies[&body].current);
        w.app.s.gate_release(Display);
        if first {w.event(Event::Signal);} else {w.app.hold_reply_signal(&mut w.cx);}
        eprintln!("BN-BUILD first={first} current={} {:?}",w.app.s.bodies[&body].current,observe(&w));
        assert!(w.app.s.bodies[&body].current);
        release(&mut w);
        assert!(w.bar().starts_with(CLICK));
        bn_motion(&mut w,"up",p,100.3,false);
        assert!(w.bar().starts_with(CLICK));
        assert_eq!(finish(&mut w,false).0.disk,kept("12"));
    }
}

#[test]
fn bn_six_replacement() {
    let mut red=vec![];
    for click in [false,true] {
        for accessibility in [false,true] {
            let mut w=distance(&fixed(64));
            send(&mut w,Typed::Value,"12",true,false);
            let input=w.app.ui.text_input(&w.cx,&[w.value_key().unwrap()]);
            if click { press(&mut w,Fit); }
            if accessibility {
                w.event(Event::A11yAction(a11y_tree::ActionRequest{
                    req:0, node:a11y_tree::NodeId::widget(input.widget_uid().0),
                    action:a11y_tree::Actions::REPLACE_TEXT,
                    arg:a11y_tree::ActionArg::Replace(0,2,"34".into()),
                }));
            } else {w.type_text("34");}
            w.type_text("5");
            assert!(w.app.waiting_for_ask());
            let a=finish(&mut w,false).0;
            eprintln!("BN-REPLACE click={click} a11y={accessibility} {a:?}");
            let want=if click {kept("12")} else {vec![(4,345.)]};
            if a.disk!=want {red.push((click,accessibility,a.disk));}
        }
    }
    assert!(red.is_empty(),"partial correction: {red:?}");
}
