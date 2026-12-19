#[test]
fn bn_seven_backlog(){
    let mut misses=vec![];
    for mode in ["ordinary","dimension","picks","points"]{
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
        match mode {
         "dimension"=>{hit(&mut w,ids!(sketch_dimension)); point(&mut w,[20.,29.]);point(&mut w,[27.,29.]);}
         "picks"=>{hit(&mut w,ids!(sketch_pick));point(&mut w,[20.,29.]);hit(&mut w,ids!(sketch_dimension));}
         "points"=>{hit(&mut w,ids!(sketch_dimension));point(&mut w,[20.,37.]);point(&mut w,[20.,20.]);}
         _=>{hit(&mut w,ids!(sketch_pick));w.press_label(4,false);w.press_label(4,true);}
        }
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
            let n=w.app.deferred_input.bn_count();
            w.type_text("9");w.key(KeyCode::Tab,false);
            assert_eq!(w.app.deferred_input.bn_count(),backlog);
        }
        let _=second.send(());
        let a=finish(&mut w,false).0;
        eprintln!("BN7-FINISH {mode} {a:?}");
        if active{
          assert!(backlog>0);
          assert!(a.disk.iter().any(|&(_,v)|v==40.||v==13.));
        }else{misses.push(mode);}
    }
    assert!(!misses.contains(&"ordinary") && misses.len()<3,"did not establish the two waits in {misses:?}");
}
