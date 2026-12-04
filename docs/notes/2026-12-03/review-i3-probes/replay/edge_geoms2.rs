#[test]
fn ri2_preview_indices_after_refinement(){
    for typ in ["box","hole","cylinder"]{
       let(mut cx,mut app)=widget_tree_without_a_window();let b=app.s.doc.add(if typ=="cylinder"{ShapeKind::Cylinder}else{ShapeKind::Box});
       let b=if typ=="hole"{app.s.doc.hole(b,4.,None,solid_engine::FacePick{point:[0.,10.,0.],normal:[0.,1.,0.]}).unwrap()}else{b};
       let solid=app.s.doc.tagged_solid_of(b).unwrap();let preview=MeshEngine::mesh_only().build(&solid).unwrap();
       let exact=MeshEngine::new().build(&solid).unwrap();
       let differences=preview.edge_info.iter().enumerate().filter_map(|(i,e)|exact.edge_at(e.middle).filter(|j|*j as usize!=i).map(|j|(i,e.middle,j))).collect::<Vec<_>>();
       println!("PREVIEW {typ} differing {} of {}",differences.len(),preview.edge_info.len());
       if let Some(&(i,pt,j))=differences.first(){
           let f=app.s.doc.fillet(b,1.,vec![pt]).unwrap();app.s.selection=vec![f];
           app.s.accept_body(b,Ok(preview));app.command(&mut cx,Command::EditEdges);
           let before=app.s.doc.to_json();let rev=app.s.doc.revision();app.s.accept_body(b,Ok(exact));
           println!("PREVIEW {typ} edit starts={i} ends={j} picks={:?} unchanged={}",app.s.picks.iter().map(|p|p.part).collect::<Vec<_>>(),app.s.edges_unchanged());
           app.command(&mut cx,Command::FinishEdges);if app.s.pending_modifier.is_some(){let r=ri2_reply(&mut app);println!("PREVIEW {typ} reply={r:?}");}
           println!("PREVIEW {typ} json_same={} undo_added={} status={}",before==app.s.doc.to_json(),rev!=app.s.doc.revision(),status(&app,&cx));
       }
    }
}
#[test]
fn ri2_edge_change_resizes_and_repeats(){
 use std::f64::consts::PI;
 use solid_model::{Axis,PatternKind,Shape};
 for which in ["fillet","chamfer","mirror","linear","rim"]{
  let(mut cx,mut app)=widget_tree_without_a_window();let b=app.s.doc.add(ShapeKind::Box);app.s.doc.set_position(b,[0.;3]);
  let stock=if which=="rim"{app.s.doc.hole(b,8.,None,solid_engine::FacePick{point:[0.,10.,0.],normal:[0.,1.,0.]}).unwrap()}else{b};
  let m=MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();let first=if which=="rim"{[4.,10.,0.]}else{TOP_FRONT};
  let second=if which=="rim"{[4.,-10.,0.]}else{[0.,10.,-15.]};let i=m.edge_at(first).unwrap();
  let f=if which=="chamfer"{app.s.doc.chamfer(stock,1.,vec![first]).unwrap()}else{app.s.doc.fillet(stock,1.,vec![first]).unwrap()};app.s.doc.set_pick_names(f,vec![m.edge_name(i as usize)]);
  let root=match which{"mirror"=>app.s.doc.mirror(f,solid_engine::Plane3::Yz,45.,true).unwrap(),"linear"=>app.s.doc.pattern(f,PatternKind::Linear{axis:Axis::X,spacing:65.,count:2}).unwrap(),_=>f};
  let copies=if f!=root{2.}else{1.};
  let hand=|w:f64,n:f64|{
    if which=="rim"{ // rotate the removed square minus a quarter disk about the bore axis
        let loss=2.*PI*(5.*(1.-PI/4.)-(0.5-1./3.));w*20.*30.-20.*16.*PI-n*loss
    }else{copies*(w*20.*30.-n*w*(if which=="chamfer"{0.5}else{1.-PI/4.}))}
  };
  let v=|d:&solid_model::Document|{let m=MeshEngine::new().build_within(&d.tagged_solid_of(root).unwrap(),crate::worker_failures::GATE_WAIT).unwrap();(m.volume,m.exact)};
  let initial=v(&app.s.doc);println!("CHANGE {which} initial {initial:?} expected {}",hand(40.,1.));
  app.s.accept_body(stock,Ok(m));app.s.selection=vec![f];app.command(&mut cx,Command::EditEdges);ri2_hit(&mut app,&mut cx,stock,second);
  app.command(&mut cx,Command::FinishEdges);println!("CHANGE {which} finish {}",status(&app,&cx));
  if app.s.pending_modifier.is_some(){println!("CHANGE {which} reply {:?}",ri2_reply(&mut app));}
  let edited=app.s.doc.to_json();println!("CHANGE {which} edited {:?} expected {} names={:?}",v(&app.s.doc),hand(40.,2.),app.s.doc.item(f).unwrap().pick_names.iter().map(Option::is_some).collect::<Vec<_>>());
  app.command(&mut cx,Command::Undo);println!("CHANGE {which} undo {:?}",v(&app.s.doc));app.command(&mut cx,Command::Redo);assert_eq!(app.s.doc.to_json(),edited);
  app.s.doc.set_shape(b,Shape::Box{width:44.,height:20.,depth:30.});
  println!("CHANGE {which} resize {:?} expected {}",v(&app.s.doc),hand(44.,2.));
 }
}

