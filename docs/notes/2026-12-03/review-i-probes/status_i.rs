#[test]
fn review_i_history_reply_preserves_typed_chamfer(){
    let(mut cx,mut app)=opened(BRACKET);
    app.pick_tree_row(&mut cx,CHAMFER,false,false,false);
    type_size(&mut app,&mut cx,CHAMFER,"15");
    let field=app.ui.text_input(&cx,ids!(param0));
    assert_eq!(field.text(),"15");
    field.set_key_focus(&mut cx);field.set_text(&mut cx,"1");
    assert_eq!(field.text(),"1");
    let seen=round(&mut app,&mut cx);
    println!("field after history '{}' last {:?}",field.text(),seen.last());
    assert_eq!(field.text(),"1","the failed part's history overwrote the designer's active draft");
}
#[test]
fn review_i_rows_during_unanswered_build(){
    let(mut cx,mut app)=opened(BRACKET);
    type_size(&mut app,&mut cx,CHAMFER,"15");
    let rows=app.s.tree_rows();
    let mut missing=vec![];
    for id in &app.s.nested_builds.pending{
        if let Some(row)=rows.iter().find(|r| r.id==*id && !r.heading){
            println!("nested {id} {:?} build_note={:?}",row.name,row.build_note);
            if row.build_note.is_none() && !row.name.contains("checking"){missing.push(row.name.clone());}
        }
    }
    println!("missing {missing:?}");assert!(missing.is_empty());
}
#[test]
fn review_i_unbuildable_first_extrusion_and_indirect_datum_consumers(){
    let(mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    app.s.doc=solid_model::Document::from_json(include_str!(concat!(env!("REVIEW_I_PROBES"),"/../first-extrude.solid"))).unwrap();
    app.s.worker=Some(display_worker());app.document_changed(&mut cx);let mut seen=Vec::new();
    let deadline=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    loop{
        app.take_built(&mut cx);let s=app.ui.label(&cx,ids!(status)).text();let rows:Vec<String>=app.s.tree_rows().into_iter().map(|r|r.name).collect();
        if seen.last()!=Some(&(s.clone(),rows.clone())){seen.push((s,rows));}
        if app.s.nested_builds.pending.is_empty() && app.s.root_builds.pending.is_empty() && app.s.history.parts.contains_key(&13){break;}
        assert!(std::time::Instant::now()<deadline,"waiting for last body history and worker replies");std::thread::yield_now();
    }
    for (s,r) in &seen{println!("first geometry status {:?} rows {:?}",s,r);}
    for i in app.s.doc.items(){
        let hist=app.s.history.row(i.id);
        println!("row {} {} inputs {:?} inherited {:?} failure {:?} history {:?}",i.id,i.name,app.s.doc.inputs_of(i.id).iter().map(|k|k.id).collect::<Vec<_>>(),
            app.s.failed_input(i.id).map(|r|r.id),app.s.failure_text(i.id),hist.map(|h|(&h.waiting_for,h.failure.as_ref().map(|e|&e.message))));
    }
    assert_round(&seen,&["Extrude 1"]);
}
