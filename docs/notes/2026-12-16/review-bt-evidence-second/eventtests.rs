
#[test]
fn review_bt_clipboard_and_composition() {
    use makepad_widgets::makepad_platform::event::keyboard::CharOffset;
    let place = TempPlace::new("bt-field-events");
    for (i, which) in ["paste","cut","compose","escape","samepaste","samereturn","rangereplace"].iter().enumerate() {
        let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
        let cx=&mut cx;
        let id=app.s.doc.add(solid_model::ShapeKind::Box);
        app.s.doc.set_position(id,[2.123456789,0.,0.]);
        let path=place.join(format!("bt-{i}.solid"));
        app.s.path=Some(path.clone());
        app.document_changed(cx);
        super::super::bar_answers::click(&mut app,cx,id,false,false,1);
        app.refresh_panels(cx);
        let key=live_id!(pos_x);
        let widget=app.ui.widget(cx,&[key]);
        let mut target=UiCheckTarget::new(cx);
        target.draw(cx,&widget,dvec2(170.,32.));
        focus(&mut app,cx,&widget,&widget);
        let input=app.ui.text_input(cx,&[key]);
        assert_eq!(input.text(),"2.123457");
        input.borrow_mut().unwrap().select_all(cx);
        let text=|s:&str,was_paste:bool,replace_last:bool|Event::TextInput(TextInputEvent{input:s.into(),was_paste,replace_last,..Default::default()});
        let mut want="2.123457";
        match *which {
            "paste"=>{want="14.12345678";deliver(&mut app,cx,&widget,text(want,true,false));}
            "cut"=>{deliver(&mut app,cx,&widget,Event::TextCut(Default::default()));assert_eq!(input.text(),"");deliver(&mut app,cx,&widget,text(want,true,false));}
            "compose"|"escape"=>{deliver(&mut app,cx,&widget,text("1",false,true));deliver(&mut app,cx,&widget,text("17",false,true));assert_eq!(input.text(),"17");deliver(&mut app,cx,&widget,text(want,false,false));}
            "samepaste"=>deliver(&mut app,cx,&widget,text(want,true,false)),
            "samereturn"=>deliver(&mut app,cx,&widget,text(want,false,false)),
            "rangereplace"=>{want="2.123455";deliver(&mut app,cx,&widget,Event::TextInput(TextInputEvent{input:"5".into(),replace_range:Some((CharOffset(7),CharOffset(8))),..Default::default()}));}
            _=>unreachable!()
        }
        assert_eq!(input.text(),want,"{which}");
        let key_code=if *which=="escape"{KeyCode::Escape}else{KeyCode::ReturnKey};
        deliver(&mut app,cx,&widget,Event::KeyDown(KeyEvent{key_code,..Default::default()}));
        let other=app.ui.widget(cx,ids!(viewport));
        focus(&mut app,cx,&widget,&other);
        assert!(app.command(cx,Command::Save));
        crate::tests::wait_for_file(cx,&mut app);
        let saved=Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let x=saved.item(id).unwrap().position[0];
        eprintln!("BT {which} {want} saved {x}");
        assert_eq!(x,if *which=="escape"{2.123456789}else{want.parse().unwrap()},"{which}");
    }
}
