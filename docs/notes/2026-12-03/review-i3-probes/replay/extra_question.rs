#[test] fn ri2_delete_while_part_outstanding(){
    let(mut cx,mut app)=widget_tree_without_a_window();let(block,cut,c)=keyway(&mut app);app.s.worker=Some(crate::DisplayWorker::new(||{}));app.document_changed(&mut cx);
    let before=app.s.doc.to_json();println!("OUTSTANDING before root={} cut={} last={}",app.s.part_round_running(block),app.s.part_round_running(cut),app.s.part_round_running(c));assert!(app.s.part_round_running(block));
    app.s.selection=vec![cut];app.command(&mut cx,Command::Delete);let q=app.s.delete_question.as_ref().unwrap();println!("OUTSTANDING {} count={}",q.question(),q.rows.len());app.command(&mut cx,Command::AnswerDelete(DeleteAnswer::All));
    let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
    while app.s.part_round_running(block){assert!(std::time::Instant::now()<until,"waiting for survivor after Delete");app.take_built(&mut cx);std::thread::yield_now();}
    println!("OUTSTANDING surviving {:?}",app.s.doc.items().iter().map(|i|(i.id,&i.name)).collect::<Vec<_>>());
    assert!(app.s.doc.item(c).is_none()&&app.s.doc.item(block).is_some());app.command(&mut cx,Command::Undo);assert_eq!(before,app.s.doc.to_json());
}

