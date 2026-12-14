use super::*;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_engine::{Engine,Outline,Segment,Constraint};

fn fixture(case:&str)->(State,ItemId){
    let mut s=State::default();
    if case=="axis"{
        s.doc=Document::from_json(include_str!("../../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid")).unwrap();
        return (s,1);
    }
    let id=if case.starts_with("face") {
        let b=s.doc.add(ShapeKind::Box);
        s.accept_body(b,MeshEngine::new().build(&s.doc.solid_of(b).unwrap()));
        s.doc.add_sketch_placed(Plane::Xz,[0.,20.,0.],[0.;3]).unwrap()
    }else{s.doc.add_sketch(Plane::Xy)};
    let rect=|x|Outline::Rect{center:[x,0.], size:[8.,4.]};
    match case{
        "empty"=>{},
        "nested"=>{
           let o=s.doc.sketch_add(id,rect(0.)).unwrap();
           s.doc.extrude(id,7.).unwrap();
           assert!(s.doc.sketch_remove(id,o));
        }
        "tangent"|"holes"=>{
            s.doc.sketch_add(id,rect(0.)).unwrap();
            for x in if case=="holes"{vec![-1.,1.]}else{vec![3.]}{
              s.doc.sketch_add(id,Outline::Circle{center:[x,0.],radius:1.}).unwrap();
            }
        }
        "cross"|"retrace"=>{
            let spec=if case=="cross"{"0,0; 10,0; 10,10; 0,10"}else{"0,0; 10,0; 5,2; 5,10; 0,10"};
            let o=sketch_tools::parse_path(spec).unwrap();
            s.doc.sketch_add(id,o).unwrap();
            let m=if case=="cross"{s.doc.sketch_move_point(id,3,[5.,-3.])}else{s.doc.sketch_move_point(id,3,[5.,0.])};
            eprintln!("MOVE {case} {m:?}");
        }
        "free_arc"|"facefree_arc"=>{
           let arc=sketch_tools::parse_path("-5,0; 0,-5 ~ 5,0; 5,5; -5,5").unwrap();s.doc.sketch_add(id,arc).unwrap();
        }
        
        "point"=>{s.doc.sketch_add_point(id,[15.,15.],&[]).unwrap();},
        "line"|"path"=>{let seg=[Segment::Line{to:[10.,10.]},Segment::Line{to:[25.,10.]}];
            s.doc.sketch_add_path(id,[1.,2.],&seg[..if case=="line"{1}else{2}],&[]).unwrap();},
        "overlap"|"touch"=>{s.doc.sketch_add(id,rect(0.)).unwrap();s.doc.sketch_add(id,Outline::Rect{center:[if case=="touch"{8.}else{4.},1.], size:[8.,4.]}).unwrap();},
        "arc"|"turn"|"faceturn"|"facearc"=>{
            let arc=sketch_tools::parse_path("-5,0; 0,-5 ~ 5,0; 5,5; -5,5").unwrap();
            s.doc.sketch_add(id,arc).unwrap();
            s.doc.sketch_constrain(id,Constraint::Radius(1,5.)).unwrap();
            if case.ends_with("turn") {
                let geom=s.doc.sketch_geometry(id).unwrap();
                let solid_engine::Curve::Arc{center,..}=geom.curves[0].1 else {panic!()};
                s.doc.sketch_constrain(id,Constraint::Fix(center)).unwrap();
            }
        },
        "circle"|"facecircle"|"full"|"facefull"|"one"|"faceone"=>{
            s.doc.sketch_add(id,Outline::Circle{center:[2.,1.],radius:3.}).unwrap();
            if case.ends_with("full") || case.ends_with("one") {s.doc.sketch_constrain(id,Constraint::Fix(1)).unwrap();}
            if case.ends_with("full") {s.doc.sketch_constrain(id,Constraint::Radius(1,3.)).unwrap();}
        },
        _=>{
            s.doc.sketch_add(id,rect(0.)).unwrap();
            if case.starts_with("number") {
                for n in 0..5 {s.doc.sketch_add_point(id,[n as f64+10.,10.],&[]).unwrap();}
                s.doc.rename_row(id,"Left outer mounting adjustment plate").unwrap();
            }
            if case.ends_with("long"){s.doc.rename_row(id,&"W".repeat(200)).unwrap();}
            if case.ends_with("mid"){s.doc.rename_row(id,"Front plate").unwrap();}
            if case.ends_with("wide"){s.doc.rename_row(id,"Lower spindle housing with upper mounting flange and six tapped holes").unwrap();}
            if case=="words"{s.doc.rename_row(id,&"Mounting ".repeat(30)).unwrap();}
        }
    }
    (s,id)
}

fn collect(cx:&mut Cx,app:&mut App,t:&mut UiCheckTarget,case:&str,route:&str){
    let bar=app.ui.widget(cx,ids!(status_bar));
    let st=app.ui.label(cx,ids!(status));
    let ro=app.ui.label(cx,ids!(sketch_status));
    let hint=app.ui.label(cx,ids!(hint));
    for w in [640,900,1320,640]{
        let mut runs=vec![];
        if ro.visible(){
           app.refit_bar(cx);
           eprintln!("EARLY\t{case}\t{route}\t{w}\t{:.2}\t{}",app.ui.view(cx,ids!(status_box)).area().rect(cx).size.x,st.text());
        }
        for _ in 0..4{
            runs=t.draw(cx,&bar,dvec2(w as f64,40.));
            app.refit_bar(cx);
        }
        let sw=st.area().rect(cx).size.x;
        let boxw=app.ui.view(cx,ids!(status_box)).area().rect(cx).size.x;
        let rr=ro.area().rect(cx);
        let note=if ro.visible(){ro.text()}else{String::new()};
        let actual=st.text();
        let (said,pieces)=&app.status_said;
        let ideal=app.bar_shows(cx,said,pieces.as_ref(),w as f64-19.);
        let ideal_lines=app.bar_lines(cx,&ideal,w as f64-19.);
        let slines=if sw>0. && st.visible() {(st.area().rect(cx).size.y/19.2).round() as usize}else{0};
        let layout=st.borrow().unwrap().draw_text.layout(cx,0.,0.,Some(w as f32-19.),true,Align::default(),&ideal);
        let last=layout.rows.last().unwrap().width_without_hanging_in_lpxs();
        eprintln!("ROOM\t{case}\t{route}\t{w}\t{last:.2}\t{}",app.status_said.1.as_ref().map_or(0,|p|p.rows.len()));
        let nw=|label:LabelRef, text:&str,cx:&mut Cx|label.borrow().unwrap().draw_text.layout(cx,0.,0.,None,false,Align::default(),text).size_in_lpxs.width;
        let natural=nw(ro.clone(),&note,cx);
        let left=nw(st.clone(),said,cx);
        if slines>0 {
          let l=st.borrow().unwrap().draw_text.layout(cx,0.,0.,Some(sw as f32),true,Align::default(),&actual);
          let lines=l.rows.iter().map(|r|r.text.trim()).collect::<Vec<_>>().join(" | ");
          eprintln!("BREAKS\t{case}\t{route}\t{w}\t{}\t{}\t{lines}",l.rows.len(),slines);
        }
        
        let mut prefix=note.clone();
        if ro.visible(){
            let first=note.split_whitespace().next().unwrap();
            let min=nw(ro.clone(),&format!("{first}…"),cx);
            let dot=nw(ro.clone(),"…",cx);
            eprintln!("SPACE\t{case}\t{route}\t{w}\t{min:.2}\t{dot:.2}");
        }
        if ro.visible(){
            let laid=ro.borrow().unwrap().draw_text.layout(cx,0.,0.,None,false,Align::default(),&note);
            let room=w as f32-rr.pos.x as f32-3.;
            if let Some(g)=laid.rows[0].glyphs.iter().find(|g| g.origin_in_lpxs.x+g.advance_in_lpxs()>room) {prefix=note[..g.cluster].to_owned(); if case.starts_with("number"){eprintln!("BOUND {case} {w} {} {}",g.origin_in_lpxs.x,g.advance_in_lpxs());}}
        }
        if case=="rect" && route=="finish" {eprintln!("DBG w={w} box={boxw} s={:?} r={rr:?} runs={:?}",st.area().rect(cx),runs.iter().map(|r| (r.rect,r.truncated)).collect::<Vec<_>>());}
        eprintln!("CELL\t{case}\t{route}\t{w}\t{sw:.2}\t{boxw:.2}\t{slines}\t{ideal_lines}\t{left:.2}\t{natural:.2}\t{:.2}\t{:.2}\t{}\t{said}\t{actual}\t{ideal}\t{note}\t{prefix}",rr.pos.x,rr.size.x,hint.visible());
    }
}

#[test]
fn measured(){
 for case in ["rect","axis","circle","one","full","point","path","line","touch","overlap","arc","turn","number640","number900","number1320","words","long","face","facefull","facecircle","facearc","facelong","faceone","faceturn","mid","facemid","wide","facewide","nested","holes","tangent","cross","retrace","free_arc","facefree_arc","empty"]{
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let cx=&mut cx;
    let mut target=UiCheckTarget::new(cx);
    let (s,id)=fixture(case);
    app.s=s;
    if case=="nested"{
       app.s.worker=Some(display_worker());
       app.document_changed(cx);
       round(&mut app,cx);
    }
    if let Some(w)=case.strip_prefix("number"){
       let name=nname(cx,&app,id,w.parse().unwrap());
       app.s.doc.rename_row(id,&name).unwrap();
    }
    eprintln!("DOC\t{case}\t{:?}",app.s.doc.to_json());
    app.s.set_input_rows(vec![id]);
    let entry=app.s.edit_sketch();
    assert!(app.s.editor.is_some(),"{case} {entry}");
    app.sketch_command(cx,SketchCommand::Finish);
    collect(cx,&mut app,&mut target,case,"finish");
    if case.starts_with("face"){
        assert!(app.pending_sketch_hint.is_some());
        let until=std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        while app.pending_sketch_hint.is_some() {
            assert!(std::time::Instant::now()<until,"no face query answer");
            app.take_built(cx);
            std::thread::yield_now();
        }
        collect(cx,&mut app,&mut target,case,"reply");
    }
 }
}
fn nname(cx:&mut Cx,app:&App,id:ItemId,w:usize)->String{
 let s=app.ui.label(cx,ids!(sketch_status));
 let b=s.borrow().unwrap();
 let mut best=(1000.,String::new());
 let n=app.s.doc.sketch_state(id).unwrap().freedom;
 assert_eq!(n,14);
 let extra=match w {640=>"Top ",900=>"Forward Deck mounting plate, removable insert, ",_=>"Removable front Deck mounting plate and removable insert with holes for two pins and a pair of stops in the long slot, "};
 for a in ["Left","Main","End","Rear","Lower","Front","Upper","Right","Outer","Side","Small","Inner"]{
  for d in ["mounting","adjustment","machined","toggle","vertical","horizontal","bearing","spindle","side","support","bracket"]{
   for e in ["plate","insert","bracket","spacer","flange","support","boss","post","retainer","arm","rib","lever","housing","slot"]{
    for h in ["left","lower","front","upper","outer","rear","inner","right","side","base","top","cross","centre","back"]{
     let name=format!("{extra}{a} {d} {e} with {h} holes");
     let text=format!("An under-constrained sketch can still be extruded. {name} has 1");
     let sz=b.draw_text.layout(cx,0.,0.,None,false,Align::default(),&text).size_in_lpxs.width;
     let error=(w as f32-14.-sz).abs();
     if error<best.0 {best=(error,name);}
     if error<0.35{return best.1;}
    }
   }
  }
 }
 eprintln!("BEST {w} {best:?}");
 best.1
}

#[test]
fn exits(){
 use solid_viewport::view::PartHit;
 for key in ["command","field","save","row","hover","leave","worker","saving","opening","import","close","quit","elsewhere"]{
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let cx=&mut cx;
    let mut target=UiCheckTarget::new(cx);
    let (mut s,id)=fixture("rect");
    let body=s.doc.add(ShapeKind::Box);
    s.accept_body(body,MeshEngine::new().build(&s.doc.solid_of(body).unwrap()));
    app.s=s;
    app.s.set_input_rows(vec![id]);app.s.edit_sketch();
    app.sketch_command(cx,SketchCommand::Finish);
    assert!(app.ui.label(cx,ids!(sketch_status)).visible());
    collect(cx,&mut app,&mut target,"start",key);
    let (_sender,receive)=std::sync::mpsc::channel();
    match key{
       "command"=>app.status(cx,"Fit to view"),
       "field"=>app.field_answer(cx,"Renamed to Plate"),
       "save"=>app.receipt(cx,"Saved Plate.solid"),
       "row"=>app.pick(cx,Some(body),false),
       "worker"=>app.build_status(cx,"Rebuilt".into()),
       "hover"|"leave"=>{
          app.command(cx,Command::Finish(Finish::Fillet));
          let hit=PartHit{body,part:solid_viewport::Part::Edge(0),point:app.s.bodies[&body].mesh.edge_info[0].middle,normal:[0.;3]};
          app.part_hover(cx,Some(hit));
          if key=="leave"{app.part_hover(cx,None);}
       }
       "elsewhere"=>{
          let path=PathBuf::from(format!("{}.solid","W".repeat(60)));
          app.status(cx,"Opening ...");
          app.apply_file_result(cx,FileOperation::Open,path.clone(),Ok(FileResult::Elsewhere(Elsewhere::Open(path))));
       }
       _=>{
          let operation=match key{"opening"=>FileOperation::Open,"import"=>FileOperation::Import,_=>FileOperation::Save};
          app.s.file=Some(PendingFile{path: PathBuf::from("Plate.solid"),operation,receive});
          if key=="close"{app.closing=Closing::AfterSave(Discard::Close);}
          if key=="quit"{app.closing=Closing::AfterCopy(Discard::Quit);}
          app.status(cx,"Front view");
       }
    }
    collect(cx,&mut app,&mut target,"exit",key);
    if key=="elsewhere"{
      for w in [640,900,1320] {
        let bar=app.ui.widget(cx,ids!(status_bar));
        target.draw(cx,&bar,dvec2(w as f64,40.));
        let lab=app.ui.label(cx,ids!(open_conflict_text));
        eprintln!("ELSE\t{w}\t{:?}\t{:?}\t{}",lab.area().rect(cx),app.ui.view(cx,ids!(open_conflict)).area().rect(cx),lab.text());
      }
    }
 }
}

#[test]
fn health(){
 let (mut cx,mut app)=broken_bracket();
 let cx=&mut cx;
 let id=app.s.doc.add_sketch(Plane::Xy);
 app.s.doc.sketch_add(id,Outline::Rect{center:[0.,0.],size:[8.,4.]}).unwrap();
 app.document_changed(cx);
 round(&mut app,cx);
 eprintln!("DOC\tmarked\t{:?}",app.s.doc.to_json());
 app.s.set_input_rows(vec![id]);app.s.edit_sketch();
 app.sketch_command(cx,SketchCommand::Finish);
 let mut target=UiCheckTarget::new(cx);
 collect(cx,&mut app,&mut target,"marked","finish");
}

#[test]
fn ordinary(){
 use solid_viewport::Part;
 for kind in ["orbit","flat","curved","edge","curved-long","edge-long","flat-long"] {
  let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
  let cx=&mut cx;let mut t=UiCheckTarget::new(cx);
  let s=&mut app.s;
  if kind!="orbit"{
    s.tool=Tool::Select;
    let body=s.doc.add(ShapeKind::Cylinder);
    if kind.ends_with("long"){s.doc.rename_row(body,&"W".repeat(200)).unwrap();}
    s.accept_body(body,MeshEngine::new().build(&s.doc.solid_of(body).unwrap()));
    let mesh=&s.bodies[&body].mesh;
    let (part,point,normal)=if kind.starts_with("edge"){
        (Part::Edge(0),mesh.edge_info[0].middle,[0.;3])
    }else{
        let (i,f)=mesh.face_info.iter().enumerate().find(|(_,f)|f.normal.is_none()==kind.starts_with("curved")).unwrap();
        (Part::Face(i as u32),f.middle,f.normal.unwrap_or([1.,0.,0.]))
    };
    s.pick_part(Some(crate::parts::PickedPart{body,part,point,normal}),false);
    app.refresh_pick_labels(cx);
  }
  app.status(cx,"Ready");
  for w in [640,900,1320]{
    let bar=app.ui.widget(cx,ids!(status_bar));
    for _ in 0..3{t.draw(cx,&bar,dvec2(w as f64,40.));app.refit_bar(cx);}
    let hint=app.ui.label(cx,ids!(hint));
    let text=hint.text();
    let width=hint.borrow().unwrap().draw_text.layout(cx,0.,0.,None,false,Align::default(),&text).size_in_lpxs.width;
    eprintln!("HINT\t{kind}\t{w}\t{width:.2}\t{:.2}\t{text}",hint.area().rect(cx).size.x);
  }
 }
}

#[test]
fn full_width(){
    let (mut cx,app)=crate::tests::widget_tree_without_a_window();
    let cx=&mut cx;
    let mut t=UiCheckTarget::new(cx);
    let bar=app.ui.widget(cx,ids!(status_bar));
    let hint=app.ui.label(cx,ids!(hint));
    hint.set_visible(cx,true);
    {let mut h=hint.borrow_mut().unwrap();h.walk.width=Size::Fixed(0.);h.walk.margin.left=-BAR_SPACING;}
    for w in [640,900,1320]{
        t.draw(cx,&bar,dvec2(w as f64,40.));
        eprintln!("FULL {w} {}",app.ui.label(cx,ids!(status)).area().rect(cx).size.x);
    }
}
