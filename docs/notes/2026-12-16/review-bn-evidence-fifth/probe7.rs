
fn bn_field(w:&Win,source:Typed) -> DVec2 {
    let key=if source==Typed::Size {live_id!(sketch_size)} else {w.value_key().unwrap()};
    w.app.ui.text_input(&w.cx,&[key]).area().rect(&w.cx).center()
}

#[test]
fn bn_five_quick() {
    let m=fixed(64);
    let mut red=Vec::new();
    for f in [Typed::Size,Typed::Value] {
        for (delay,count) in [(0.1,1),(2.,1),(2.,2),(2.,3),(0.1,2),(0.1,3)] {
            let mut orders=vec![];
            for held in [false,true] {
                let mut w=distance(&m);
                let p=bn_field(&w,f);
                mouse_at(&mut w,p,MouseButton::PRIMARY,100.,false);
                w.key(KeyCode::KeyA,true); w.type_text("12");
                assert_eq!((w.size_text(),w.value_text()),("12".into(),Some("12".into())));
                ask::ENDS.with(|e|e.borrow_mut().clear());
                w.withhold=held; w.key(KeyCode::ReturnKey,false);
                for i in 0..count {
                    mouse_at(&mut w,p,MouseButton::PRIMARY,100.+delay+0.09*i as f64,false);
                }
                assert_eq!(w.app.dimension_edit.is_some(),held);
                w.type_text("40");
                assert_eq!(w.app.dimension_edit.is_some(),held);
                let Trial(a,bytes,b)=finish(&mut w,false);
                eprintln!("BN-TAP {f:?} {delay} {count} {held} {:?} {b:?}",a.disk);
                orders.push((a,bytes,b));
            }
            if orders[0]!=orders[1] {red.push((f,delay,count));}
        }
    }
    assert!(red.is_empty(),"nonidentical orders {red:?}");
}

#[test]
fn bn_five_no_frame() {
    let mut w=distance(&fixed(64));
    send(&mut w,Typed::Size,"12",true,false);
    press(&mut w,Field(Typed::Size,2));
    w.framed=false;
    let deadline=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    while w.app.dimension_edit.is_some() {
        assert!(std::time::Instant::now()<deadline,"awaiting worker reply");
        w.event(Event::Signal);std::thread::yield_now();
    }
    w.type_text("40");
    eprintln!("BN-NODRAW held={} reading={:?}",w.app.input_is_held(),observe(&w));
    assert!(w.app.input_is_held() && w.size_text()=="12", "input took effect ahead of the next frame: {:?}", observe(&w));
    w.framed=true;
    w.withhold=false;
    while w.app.input_is_held() {
        assert!(std::time::Instant::now()<deadline,"waiting for press frame");
        w.draw();w.event(Event::Signal);std::thread::yield_now();
    }
    let Trial(a,_,_)=finish(&mut w,false);
    eprintln!("BN-NODRAW after {:?}",a.disk);
    assert_eq!(a.disk,[(4,1240.)]);
}
fn bn_motion(w:&mut Win,kind:&str,p:DVec2,time:f64,pan:bool) {
    use makepad_widgets::makepad_platform::studio::{RemoteMouseDown, RemoteMouseUp, StudioToApp};
    let window_id=w.app.ui.window(&w.cx,ids!(main_window)).window_id().unwrap();
    let button=MouseButton::PRIMARY;
    let modifiers=KeyModifiers{shift:pan,..Default::default()};
    match kind {
        "down"=>{
            w.cx.dispatch_studio_msg(StudioToApp::MouseDown(RemoteMouseDown{x:p.x,y:p.y,time,button_raw_bits:button.bits(),..Default::default()}),window_id,DVec2::default());
            w.event(Event::MouseDown(MouseDownEvent{abs:p,button,window_id,modifiers,handled:Default::default(),time}));
        }
        "move"=>w.event(Event::MouseMove(MouseMoveEvent{abs:p,window_id,modifiers,handled:Default::default(),time,lock_delta:Default::default()})),
        "lost"=>w.event(Event::WindowLostFocus(window_id)),
        "got"=>w.event(Event::WindowGotFocus(window_id)),
        "up"=>{
            w.event(Event::MouseUp(MouseUpEvent{abs:p,button,window_id,modifiers,time}));
            w.cx.dispatch_studio_msg(StudioToApp::MouseUp(RemoteMouseUp{x:p.x,y:p.y,time,button_raw_bits:button.bits(),..Default::default()}),window_id,DVec2::default());
        }
        _=>unreachable!()
    }
}
fn bn_camera(w:&Win)->Vec<Option<[f64;2]>> {
    let view=w.app.ui.solid_viewport(&w.cx,ids!(viewport));
    [[0.,0.],[10.,0.],[0.,10.]].into_iter().map(|p|view.project_sketch_point(p)).collect()
}
#[test]
fn bn_five_motion() {
    let m=fixed(64);
    let mut red=vec![];
    for kind in ["orbit","pan","off","release","loss","loss_up","up_loss","touch","twice","before","loss_between"] {
        let mut orders=vec![];
        for held in [false,true] {
            let mut w=distance(&m);
            let ui=&w.app.ui;
            let fit=ui.widget(&w.cx,ids!(view_fit)).area().rect(&w.cx).center();
            let blank=ui.widget(&w.cx,ids!(viewport)).area().rect(&w.cx).center()+dvec2(180.,70.);
            let size=bn_field(&w,Typed::Size);
            let pan=kind=="pan";
            let p=match kind {"orbit"|"pan"=>blank, "before"|"twice"|"touch"=>size,_=>fit};
            if kind=="before" {
                edit(&mut w,Typed::Size,"12");
                bn_motion(&mut w,"down",p,99.,false);
                assert_eq!(w.size_text(),"12");
                ask::ENDS.with(|e|e.borrow_mut().clear());
                w.withhold=held;w.key(KeyCode::ReturnKey,false);
            } else {send(&mut w,Typed::Size,"12",held,false);}
            assert_eq!(w.app.dimension_edit.is_some(),held);
            let camera=bn_camera(&w);
            if kind=="touch" {
                w.touch(p,false);w.type_text("40");
            } else if kind=="twice" {
                mouse_at(&mut w,p,MouseButton::PRIMARY,100.,false);
                w.type_text("40");
                mouse_at(&mut w,fit,MouseButton::PRIMARY,101.,false);
            } else {
                if kind!="before" {bn_motion(&mut w,"down",p,100.,pan);}
                if kind=="release" || kind=="loss_between" {release(&mut w);}
                if matches!(kind,"loss"|"loss_up"|"loss_between"){
                    bn_motion(&mut w,"lost",p,100.01,pan);bn_motion(&mut w,"got",p,100.02,pan);
                }
                let end=if matches!(kind,"orbit"|"pan"|"off"|"before") {
                    bn_motion(&mut w,"move",p+dvec2(14.,10.),100.03,pan);
                    bn_motion(&mut w,"move",p+dvec2(40.,24.),100.04,pan);
                    p+dvec2(50.,33.)
                } else {p};
                if kind!="loss" {bn_motion(&mut w,"up",end,100.05,pan);}
                if kind=="up_loss" {bn_motion(&mut w,"lost",p,100.07,pan);bn_motion(&mut w,"got",p,100.08,pan);}
            }
            if held && !matches!(kind,"release"|"loss_between"){assert!(w.app.dimension_edit.is_some());}
            let midway=bn_camera(&w);
            release(&mut w);
            let after=bn_camera(&w);
            let first=(observe(&w),carets(&w));
            let p=bn_field(&w,Typed::Size);
            mouse_at(&mut w,p,MouseButton::PRIMARY,104.,false);
            let following=(observe(&w),carets(&w));
            let Trial(a,bytes,_)=finish(&mut w,false);
            eprintln!("BN-MOTION {kind} {held} camera_changed_before={} changed_after={} camera={after:?} first={first:?} next={following:?} disk={:?}",camera!=midway,camera!=after,a.disk);
            orders.push((first,following,after,bytes));
        }
        if orders[0]!=orders[1]{red.push(kind);}
    }
    assert!(red.is_empty(),"motion mismatch {red:?}");
}

#[test]
fn bn_five_cpu() {
    let m=fixed(200);
    for value in ["12","44","12","44","12","44"] {
        let mut w=distance(&m);
        send(&mut w,Typed::Size,value,true,false);
        assert_eq!(w.bar(),"Solving sketch");
        press(&mut w,Field(Typed::Size,2));
        eprintln!("BN-SOLVE {value} {:?} {}",carets(&w),w.bar());
        assert!(w.app.dimension_edit.is_some());
        release(&mut w);
        eprintln!("BN-SOLVED {value} {:?}",observe(&w));
    }
}

#[test]
fn bn_five_before() {
    let m=fixed(64);
    let mut red=vec![];
    for source in [Typed::Size,Typed::Value] {
        for pos in [5.,14.] {
            let mut trials=vec![];
            for held in [false,true] {
                let mut w=distance(&m);
                edit(&mut w,source,"12");
                let begin=bn_field(&w,source);
                let key=if source==Typed::Size {live_id!(sketch_size)} else {w.value_key().unwrap()};
                let rect=w.app.ui.text_input(&w.cx,&[key]).area().rect(&w.cx);
                let dest=dvec2(rect.pos.x+pos,begin.y);
                bn_motion(&mut w,"down",begin,98.,false);
                assert_eq!(w.value_text().as_deref(),Some("12"));
                assert_eq!(w.size_text(),"12");
                w.withhold=held;ask::ENDS.with(|e|e.borrow_mut().clear());
                w.key(KeyCode::ReturnKey,false);
                bn_motion(&mut w,"move",dest,100.,false);
                bn_motion(&mut w,"up",dest,100.02,false);
                let early=carets(&w);
                w.type_text("40");
                assert_eq!(w.app.dimension_edit.is_some(),held);
                let Trial(a,b,c)=finish(&mut w,false);
                eprintln!("BN-BEFORE {source:?} {pos} {held} early={early:?} {a:?} {c:?}");
                trials.push((a,b,c))
            }
            if trials[0]!=trials[1] {red.push((source,pos));}
        }
    }
    assert!(red.is_empty(),"pre-held mismatch {red:?}");
}

#[test]
fn bn_five_wheel() {
    use makepad_widgets::makepad_platform::event::{ScrollEvent,ScrollPhase};
    let m=fixed(64);
    let mut red=vec![];
    for dx in [0.,60.,141.,282.] {
        let mut trials=vec![];
        for held in [false,true] {
            let mut w=distance(&m);
            w.canvas();w.key(KeyCode::KeyQ,false);assert!(w.app.s.editor.as_ref().unwrap().drawing.tool == SketchTool::Pick);
            let label=bn_field(&w,Typed::Value);
            assert!(label.x>0.);
            send(&mut w,Typed::Value,"12",held,false);
            let window_id=w.app.ui.window(&w.cx,ids!(main_window)).window_id().unwrap();
            let [x,y]=w.app.ui.solid_viewport(&w.cx,ids!(viewport)).project_sketch_point([-20.,-26.]).unwrap();
            let p=dvec2(x,y);
            let q=dvec2(x+dx,y);
            bn_motion(&mut w,"down",p,100.,false);
            bn_motion(&mut w,"move",q,100.05,false);
            w.event(Event::Scroll(ScrollEvent{window_id,scroll:dvec2(0.,120.),abs:q,modifiers:Default::default(),handled_x:Default::default(),handled_y:Default::default(),is_mouse:true,time:100.1,phase:ScrollPhase::None}));
            bn_motion(&mut w,"move",p+dvec2(34.,35.),100.15,false);
            bn_motion(&mut w,"up",p+dvec2(44.,46.),100.20,false);
            assert_eq!(w.app.dimension_edit.is_some(),held);
            release(&mut w);
            let camera=bn_camera(&w);
            let first=(observe(&w),carets(&w));
            let q=bn_field(&w,Typed::Size);
            mouse_at(&mut w,q,MouseButton::PRIMARY,104.,false);
            let Trial(a,b,c)=finish(&mut w,false);
            eprintln!("BN-WHEEL {dx} {held} {first:?} {camera:?} {:?} {c:?}",a.disk);
            trials.push((a,b,c));
        }
        if trials[0].1!=trials[1].1 {red.push(dx);}
    }
    assert!(red.is_empty(),"wheel file mismatch {red:?}");
}
