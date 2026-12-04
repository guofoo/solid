#[test]
fn ri2_multiple_and_only(){
    let (mut cx,mut app)=widget_tree_without_a_window();let (block,cut,c)=keyway(&mut app);
    let before=app.s.doc.to_json();
    app.s.selection=vec![cut];app.command(&mut cx,Command::Delete);
    let q=app.s.delete_question.as_ref().unwrap();println!("ALONE {} / {:?}",q.question(),q.alone_label());
    app.command(&mut cx,Command::AnswerDelete(DeleteAnswer::Alone));println!("ALONE {} rows={:?}",app.ui.label(&cx,ids!(status)).text(),app.s.doc.items().iter().map(|i|i.id).collect::<Vec<_>>());
    app.command(&mut cx,Command::Undo);assert_eq!(app.s.doc.to_json(),before);
    app.s.selection=vec![block,c];app.command(&mut cx,Command::Delete);println!("TWO {:?}",app.s.delete_question.as_ref().map(|p|(p.question(),&p.rows)));
    app.command(&mut cx,Command::AnswerDelete(DeleteAnswer::All));assert!(app.s.doc.items().is_empty());app.command(&mut cx,Command::Undo);assert_eq!(app.s.doc.to_json(),before);
    use solid_engine::{Plane,Outline};
    let sk=app.s.doc.add_sketch(Plane::Xz);app.s.doc.sketch_add(sk,Outline::Circle{center:[0.;2],radius:2.}).unwrap();let e=app.s.doc.extrude(sk,3.).unwrap();
    for rows in [vec![e,sk],vec![sk,e]]{app.s.selection=rows;let json=app.s.doc.to_json();app.command(&mut cx,Command::Delete);println!("OWN selection={:?} q={:?} status={} same={}",app.s.selection,app.s.delete_question.as_ref().map(|p|p.question()),app.ui.label(&cx,ids!(status)).text(),json==app.s.doc.to_json());}
}
#[test]
fn ri2_long_question(){
    let (mut cx,mut app)=widget_tree_without_a_window();let b=app.s.doc.add(ShapeKind::Box);let mut top=b;
    for _ in 1..200{top=app.s.doc.fillet(top,1.,vec![[0.,10.,15.]]).unwrap();app.s.doc.set_suppressed(top,true);}
    app.s.selection=vec![b];let before=app.s.doc.to_json();app.command(&mut cx,Command::Delete);
    let q=app.s.delete_question.as_ref().unwrap();println!("LONG {} rows={} marks={} confirm={}",q.question(),q.rows.len(),app.s.tree_rows().iter().filter(|r|r.selected).count(),q.confirm_label());
    app.command(&mut cx,Command::Fit);assert!(app.s.delete_question.is_some());app.command(&mut cx,Command::AnswerDelete(DeleteAnswer::No));assert_eq!(app.s.doc.to_json(),before);
}


include!(concat!(env!("I2_PROBES"),"/extra_question.rs"));
#[test]fn i3_delete_question_visits(){for how in ["escape","undo","switch","click"]{
 let(mut cx,mut a)=widget_tree_without_a_window();let(b,c,f)=keyway(&mut a);a.s.doc.set_position(c,[0.,1.,0.]);let original=a.s.doc.items().iter().map(|i|i.id).collect::<Vec<_>>();a.s.selection=vec![c];a.command(&mut cx,Command::Delete);assert!(a.s.delete_question.is_some());
 match how{"escape"=>escape(&mut a,&mut cx),"undo"=>{a.command(&mut cx,Command::Undo);},"switch"=>{a.command(&mut cx,Command::Plane);},_=>{a.command(&mut cx,Command::Part(None,false));}}
 let selected=a.s.selection.clone();a.command(&mut cx,Command::Delete);println!("QUESTION EXIT {how} pre={c} b={b} f={f} selected={selected:?} gone={:?} new_question={:?}",original.iter().filter(|id|a.s.doc.item(**id).is_none()).collect::<Vec<_>>(),a.s.delete_question.as_ref().map(|p|&p.rows));
}}
