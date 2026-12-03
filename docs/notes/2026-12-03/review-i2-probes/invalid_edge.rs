#[test] fn ri2_adding_a_short_edge_to_an_initially_good_fillet(){
    use solid_model::{Shape,CombineMode};
    let (mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;let a=d.add(ShapeKind::Box);d.set_position(a,[0.;3]);
    let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:1.,height:1.,depth:1.});d.set_position(b,[35.,0.,0.]);
    let c=d.combine(CombineMode::Union,&[a,b]).unwrap();let stock=MeshEngine::new().build(&d.tagged_solid_of(c).unwrap()).unwrap();
    let pt=[0.,10.,15.];let f=d.fillet(c,2.,vec![pt]).unwrap();d.set_pick_names(f,vec![stock.edge_name(stock.edge_at(pt).unwrap() as usize)]);
    let vol=|d:&solid_model::Document|MeshEngine::new().build(&d.tagged_solid_of(f).unwrap()).map(|m|(m.volume,m.exact)).map_err(|e|e.message);
    let before=d.to_json();let hand=24001.-160.*(1.-std::f64::consts::PI/4.);println!("SHORT before {:?} hand={hand}",vol(d));
    app.s.accept_body(c,Ok(stock));app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);ri2_hit(&mut app,&mut cx,c,[35.,0.5,0.5]);
    app.command(&mut cx,Command::FinishEdges);println!("SHORT finish {}",status(&app,&cx));let r=ri2_reply(&mut app);
    println!("SHORT result={r:?} after={:?} saved count={}",vol(&app.s.doc),app.s.doc.finish_edges(f).unwrap().points.len());
    app.command(&mut cx,Command::Undo);println!("SHORT undo bytes={} body={:?}",app.s.doc.to_json()==before,vol(&app.s.doc));
}

