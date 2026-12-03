#[test]
fn review_i_undo_redo_and_escape_queued_behind_a_held_dimension(){
    for escape in [false,true]{
        let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();app.s.doc=large_sketch();edit_sketch(&mut app,&mut cx);app.pick_label(&mut cx,1,false,None);
        let(tx,rx)=std::sync::mpsc::channel();app.dimension_gate=Some(rx);
        commit(&mut app,&mut cx,1,"3.5");assert!(app.input_is_held());app.command(&mut cx,Command::Undo);
        if escape{key(&mut app,&mut cx,KeyCode::Escape);}
        app.command(&mut cx,Command::Undo);app.command(&mut cx,Command::Redo);
        value(&app,1,"2");tx.send(()).unwrap();drop(tx);settle(&mut app,&mut cx);
        value(&app,1,"3.5");assert_eq!(app.s.editor.as_ref().unwrap().id,1);
        app.command(&mut cx,Command::Undo);value(&app,1,"2");app.command(&mut cx,Command::Undo);value(&app,1,"2");assert!(!app.s.doc.can_undo());
        println!("held dimension, Undo, Escape {escape}, boundary Undo, Redo, then Undo: 3.5 then 2");
    }
}
