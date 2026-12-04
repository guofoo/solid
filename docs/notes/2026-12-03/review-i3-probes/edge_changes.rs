#[test]fn i3_edge_split_or_join(){use solid_model::{Shape,CombineMode};
 for split in [true,false]{let(mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;
 let a=d.add(ShapeKind::Box);d.set_shape(a,Shape::Box{width:60.,height:10.,depth:30.});d.set_position(a,[0.;3]);
 let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:8.,height:6.,depth:6.});
 let (z,new_z)=if split{(-15.,15.)}else{(15.,-15.)};d.set_position(b,[0.,5.,z]);let cut=d.combine(CombineMode::Cut,&[a,b]).unwrap();
 let old=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();let pts=vec![[-15.,5.,15.],[0.,-5.,-15.]];let ns=pts.iter().map(|&p|old.edge_name(old.edge_at(p).unwrap() as usize)).collect::<Vec<_>>();
 let feature=d.chamfer(cut,0.5,pts.clone()).unwrap();d.set_pick_names(feature,ns.clone());let oldvol=MeshEngine::new().build(&d.tagged_solid_of(feature).unwrap()).unwrap().volume;
 d.set_position(b,[0.,5.,new_z]);let new=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();let before=MeshEngine::new().build(&d.tagged_solid_of(feature).unwrap()).map(|m|m.volume);
 println!("TOPO split={split} oldvol={oldvol} rebuilt={before:?} matches={:?} names={:?}",new.stored_edges(&pts,&ns,([0.;3],[0.;3])),ns.iter().map(|n|n.as_ref().map(|n|(&n.description,n.ends.len()))).collect::<Vec<_>>());
 app.s.accept_body(cut,Ok(new));app.s.selection=vec![feature];app.command(&mut cx,Command::EditEdges);println!("TOPO set split={split} {}",status(&app,&cx));
 app.command(&mut cx,Command::TakeAwayLostEdge);app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);println!("TOPO finish split={split} n={} after={:?}",app.s.doc.finish_edges(feature).unwrap().points.len(),MeshEngine::new().build(&app.s.doc.tagged_solid_of(feature).unwrap()).map(|m|m.volume));
 }}
#[test]fn i3_every_after_an_upstream_gain(){use solid_model::{Shape,CombineMode};
 for changed in [false,true]{let(mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;
 let a=d.add(ShapeKind::Box);d.set_position(a,[0.;3]);let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:8.,height:6.,depth:6.});d.set_position(b,[0.;3]);
 let u=d.combine(CombineMode::Union,&[a,b]).unwrap();let f=d.chamfer(u,0.25,vec![]).unwrap();let before=exact_input(&mut app,u);app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);
 if changed{click(&mut app,&mut cx,u,[0.,-10.,-15.]);}
 app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);app.s.doc.set_position(b,[0.,10.,0.]);let after=exact_input(&mut app,u);
 let mesh=MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap());println!("GAIN changed={changed} before_n={} after_n={} stored={} every={} built={:?}",before.edge_info.len(),after.edge_info.len(),app.s.doc.finish_edges(f).unwrap().points.len(),app.s.doc.finish_edges(f).unwrap().every,mesh.map(|m|(m.volume,m.exact)));}}

#[test]fn i3_resize_split_or_join(){use solid_model::{Shape,CombineMode};
 for split in [true,false]{let(mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;
 let a=d.add(ShapeKind::Box);d.set_shape(a,Shape::Box{width:60.,height:10.,depth:30.});d.set_position(a,[0.;3]);
 let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:8.,height:6.,depth:6.});
 let (initial_depth,final_depth)=if split{(8.,24.)}else{(24.,8.)};d.set_shape(b,Shape::Box{width:8.,height:6.,depth:initial_depth});d.set_position(b,[0.,5.,5.]);let cut=d.combine(CombineMode::Cut,&[a,b]).unwrap();
 let old=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();let pts=vec![[-15.,5.,15.],[0.,-5.,-15.]];let ns=pts.iter().map(|&p|old.edge_name(old.edge_at(p).unwrap() as usize)).collect::<Vec<_>>();
 let feature=d.chamfer(cut,0.5,pts.clone()).unwrap();d.set_pick_names(feature,ns.clone());let oldvol=MeshEngine::new().build(&d.tagged_solid_of(feature).unwrap()).unwrap().volume;
 d.set_shape(b,Shape::Box{width:8.,height:6.,depth:final_depth});let new=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();let before=MeshEngine::new().build(&d.tagged_solid_of(feature).unwrap()).map(|m|m.volume);
 println!("SIZE-TOPO split={split} oldvol={oldvol} rebuilt={before:?} matches={:?} names={:?}",new.stored_edges(&pts,&ns,([0.;3],[0.;3])),ns.iter().map(|n|n.as_ref().map(|n|(&n.description,n.ends.len()))).collect::<Vec<_>>());
 app.s.accept_body(cut,Ok(new));app.s.selection=vec![feature];app.command(&mut cx,Command::EditEdges);println!("SIZE-TOPO set split={split} {}",status(&app,&cx));
 app.command(&mut cx,Command::TakeAwayLostEdge);app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);println!("SIZE-TOPO finish split={split} n={} after={:?}",app.s.doc.finish_edges(feature).unwrap().points.len(),MeshEngine::new().build(&app.s.doc.tagged_solid_of(feature).unwrap()).map(|m|m.volume));
 }}
