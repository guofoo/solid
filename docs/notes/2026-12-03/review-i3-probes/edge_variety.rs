#[test]fn i3_lasting_names_on_new_topology(){
 use solid_model::{Shape,CombineMode};use solid_engine::Plane3;
 for which in ["mixed","copy","groove","boss"]{
 let(mut cx,mut app)=widget_tree_without_a_window();let d=&mut app.s.doc;
 let stock=match which{
 "mixed"=>{let a=d.add(ShapeKind::Box);d.set_position(a,[0.;3]);let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:10.,height:12.,depth:10.});d.set_position(b,[0.,12.,0.]);d.combine(CombineMode::Union,&[a,b]).unwrap()},
 "copy"=>{let a=d.add(ShapeKind::Box);d.set_position(a,[0.;3]);d.mirror_with_mode(a,Plane3::Yz,28.,true,true).unwrap()},
 "groove"=>{*d=solid_model::Document::open(&std::path::PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap()).join("turn-shaft.solid")).unwrap();5},
 _=>{let a=d.add(ShapeKind::Box);d.set_position(a,[0.;3]);let c=d.add(ShapeKind::Cylinder);d.set_shape(c,Shape::Cylinder{radius:5.,height:10.});d.set_position(c,[0.,12.,0.]);d.combine(CombineMode::Union,&[a,c]).unwrap()}};
 let mesh=MeshEngine::new().build(&d.tagged_solid_of(stock).unwrap()).unwrap();let initial_v=mesh.volume;
 let (one,two)=match which{"mixed"=>([0.,-10.,-15.],[0.,18.,5.]),"copy"=>([0.,10.,15.],[56.,10.,15.]),
 "groove"=>([4.,12.,0.],[8.,12.,0.]),_=>([0.,-10.,-15.],[5.,17.,0.])};
 let (i,j)=(mesh.edge_at(one).unwrap(),mesh.edge_at(two).unwrap());let n=mesh.edge_name(i as usize).unwrap();
 let f=if which=="boss"{d.chamfer(stock,0.5,vec![one]).unwrap()}else{d.fillet(stock,0.5,vec![one]).unwrap()};d.set_pick_names(f,vec![Some(n)]);
 let first=volume(&app.s.doc,f);app.s.accept_body(stock,Ok(mesh.clone()));app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);let receipt=click(&mut app,&mut cx,stock,two);app.command(&mut cx,Command::FinishEdges);answered(&mut app,&mut cx);
 let after=MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap());let result=after.map(|m|(m.volume,m.exact));let set=app.s.doc.finish_edges(f).unwrap();
 let r=0.5;let length=mesh.edge_info[j as usize].length;let hand=if which=="mixed"||which=="copy"{initial_v-(mesh.edge_info[i as usize].length+length)*(1.-PI/4.)*r*r}
 else if which=="boss"{initial_v-(40.*r*r/2.)-PI*(5.*r*r-r*r*r/3.)}
 else{initial_v-2.*(2.*PI*((12.-r)*r*r*(1.-PI/4.)+r.powi(3)/6.))};
 println!("SPECIAL {which} before={initial_v} one={first} result={result:?} hand={hand} msg={receipt} names={:?}",set.names.iter().map(|n|n.as_ref().map(|n|n.description.clone())).collect::<Vec<_>>());
 }}
