#[test]
fn audit_coalesced_set() {
    for take_away in [false,true] {
        let (mut cx,mut app)=widget_tree_without_a_window();
        let path=std::path::PathBuf::from(std::env::var("R").unwrap()).join("parts/two-become-one.solid");
        app.s.doc=solid_model::Document::open(&path).unwrap();
        let f=app.s.doc.items().iter().find(|i|i.name=="Fillet 1").unwrap().id;
        let input=app.s.doc.finish_edges(f).unwrap().input;
        let m=exact_input(&mut app,input);
        let part=MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).unwrap();
        app.s.accept_body(f,Ok(part));
        app.s.set_input_rows(vec![f]);
        app.command(&mut cx,Command::EditEdges);
        eprintln!("start {} lit={} {}",count(&app,&cx),app.s.inputs().parts().len(),status(&app,&cx));
        if take_away {
            let msg=click(&mut app,&mut cx,input,[-30.,-20.,20.]);
            eprintln!("after click {} lit={} {msg}",count(&app,&cx),app.s.inputs().parts().len());
        }
        finish_with_round(&mut app,&mut cx);
        answered(&mut app,&mut cx);
        eprintln!("return {} editing={} {:?}",status(&app,&cx),app.s.edge_edit.is_some(),app.s.doc.finish_edges(f));
        let stored=app.s.doc.finish_edges(f).unwrap();
        let actual=m.stored_edges(&stored.points,&stored.names,stored.input_pose);
        eprintln!("edges {actual:?} volume {} reopened {:?}",volume(&app.s.doc,f),reopened(&app.s.doc).finish_edges(f));
    }
}
