#[test]fn i3_twenty_points_and_dimensions(){
 let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);press(&mut cx,&mut app,ids!(sketch_centreline));
 click(&mut cx,&mut app,[-80.,12.]);click(&mut cx,&mut app,[80.,12.]);press(&mut cx,&mut app,ids!(sketch_point));
 let mut points=vec![];for n in 0..20{let at=[-70.+7.*n as f64,12.];click(&mut cx,&mut app,at);
 let g=app.s.doc.sketch_geometry(id).unwrap();let p=g.points.iter().min_by(|(_,a),(_,b)|(a[0]-at[0]).hypot(a[1]-at[1]).total_cmp(&(b[0]-at[0]).hypot(b[1]-at[1]))).unwrap().0;
 let ties=ties_of(&app,id,p);let solved=solid_engine::solve_sketch(&g,None).unwrap();println!("CLICK{n} point={p} ties={ties:?} state={:?} dof={} redun={:?}",solved.state,solved.freedom,solved.redundant);points.push(p);}
 press(&mut cx,&mut app,ids!(finish_sketch));
 for pair in points.windows(2){let g=app.s.doc.sketch_geometry(id).unwrap();let a=g.points.iter().find(|p|p.0==pair[0]).unwrap().1;let b=g.points.iter().find(|p|p.0==pair[1]).unwrap().1;let distance=(a[0]-b[0]).hypot(a[1]-b[1]);let c=app.s.doc.sketch_constrain(id,Constraint::Distance(pair[0],pair[1],distance));println!("DIM {} {} distance={distance} result={c:?}",pair[0],pair[1]);}
}
#[test]fn i3_twenty_lines_from_curve_to_curve(){
 let(mut cx,mut app)=widget_tree_without_a_window();press(&mut cx,&mut app,ids!(sketch_front));let id=sketch_id(&app);
 for y in [-24.,24.]{press(&mut cx,&mut app,ids!(sketch_centreline));click(&mut cx,&mut app,[-86.,y]);click(&mut cx,&mut app,[86.,y]);press(&mut cx,&mut app,ids!(sketch_point));}
 press(&mut cx,&mut app,ids!(sketch_line));let mut pts=vec![];
 for i in 0..=20{let a=[-71.+7.*(i as f64),if i%2==0{-24.}else{24.}];click(&mut cx,&mut app,a);
 let g=app.s.doc.sketch_geometry(id).unwrap();let solved=solid_engine::solve_sketch(&g,None).unwrap();
 if let Some((p,_))=g.points.iter().find(|(_,q)|(q[0]-a[0]).hypot(q[1]-a[1])<0.75){pts.push(*p);}
 println!("ZIG {i} curves={} ties={} dof={} status={:?} redundant={:?} msg={}",g.curves.len(),g.constraints.len(),solved.freedom,solved.state,solved.redundant,status(&cx,&app));
 }
 app.handle_event(&mut cx,&Event::KeyDown(KeyEvent{key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:0.}));println!("COLLECTED {pts:?}");let g=app.s.doc.sketch_geometry(id).unwrap();let pts:Vec<_>=(0..=20).map(|i|{let a=[-71.+7.*i as f64,if i%2==0{-24.}else{24.}];g.points.iter().find(|(_,p)|(p[0]-a[0]).hypot(p[1]-a[1])<0.75).unwrap().0}).collect();let mut accepted=0;
 for pair in pts.windows(3){let c=app.s.doc.sketch_constrain(id,Constraint::Distance(pair[0],pair[2],14.));println!("PITCH {} {} {c:?}",pair[0],pair[2]);accepted+=usize::from(c.is_ok());}
 println!("ZIG TOTAL curve_count={} pitched={accepted} state={:?}",g.curves.len(),solid_engine::solve_sketch(&app.s.doc.sketch_geometry(id).unwrap(),None).map(|s|(s.state,s.freedom,s.redundant)));
}
