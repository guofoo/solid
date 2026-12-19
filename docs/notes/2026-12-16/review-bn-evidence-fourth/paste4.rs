
#[test]
fn bn_four_canvas_paste_and_pad() {
    for &path in Path::ALL {
        let m=specimen(path==Path::Worker,false);
        for (t,stored,paste) in [("14.25",14.25,true),("-3",10.,true),(" 7",7.,true),("-3",10.,false),(".3",0.3,false)] {
            let mut w=label(&m,"");
            assert_eq!(w.focus(),"view");
            if paste {
                w.event(Event::TextInput(TextInputEvent{input:t.into(),was_paste:true,..Default::default()}));
            } else {
                for c in t.chars() {
                    let key_code=match c { '-'=>KeyCode::NumpadSubtract,'.'=>KeyCode::NumpadDecimal,_=>KeyCode::Numpad3 };
                    let key=KeyEvent{key_code,modifiers:Default::default(),is_repeat:false,time:0.};
                    w.event(Event::KeyDown(key.clone()));
                    w.event(Event::TextInput(TextInputEvent{input:c.to_string(),..Default::default()}));
                    w.event(Event::KeyUp(key));
                }
            }
            assert_eq!(w.size_text(),t);
            assert_eq!(w.value_text().as_deref(),Some(t));
            w.key(if paste{KeyCode::ReturnKey}else{KeyCode::NumpadEnter},false);
            eprintln!("BN input {path:?} {t:?} {paste} {:?} {}",w.value_text(),bar(&w));
            w.save();
            assert_eq!(disk(&w),vec![stored]);
        }
    }
}
