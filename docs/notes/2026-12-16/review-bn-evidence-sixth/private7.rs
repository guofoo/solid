#[test]
fn bn_six_compose() {
    let mut red=vec![];
    for source in [Typed::Size,Typed::Value] {
        for mode in ["settled","held","split","click","after"] {
            let mut w=distance(&fixed(64));
            send(&mut w,source,"12",true,false);
            if mode=="settled" {release(&mut w);}
            if mode=="click"||mode=="after"{press(&mut w,Fit);}
            if mode=="after"{release(&mut w);}
            let preview=|s:&str| Event::TextInput(TextInputEvent {input:s.into(),replace_last:true,..Default::default()});
            w.event(preview("4"));
            w.event(preview("40"));
            if mode=="split"{release(&mut w);}
            w.event(Event::TextInput(TextInputEvent{input:"40".into(),..Default::default()}));
            let a=finish(&mut w,false).0;
            eprintln!("BN-IME2 {source:?} {mode} {a:?}");
            let want=if mode=="click" {kept("12")}else{vec![(4,40.)]};
            if a.disk!=want {red.push((source,mode,a.disk));}
        }
    }
    assert!(red.is_empty(),"composition {red:?}");
}
