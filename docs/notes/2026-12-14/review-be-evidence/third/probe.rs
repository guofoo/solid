
fn proof(name:&str,d:&Document)->Document {
    let at=std::path::PathBuf::from(std::env::var_os("E").unwrap());
    let folder=temp_place::TempPlace::inside(&at,"check");
    let p=folder.join("part.solid");
    std::fs::write(&p,d.to_json()).unwrap();
    std::fs::copy(&p,at.join(format!("{name}.solid"))).unwrap();
    let back=Document::open(&p).unwrap();
    assert!(back.open_notes().is_empty(),"{name} {:?}",back.open_notes());
    assert!(back.to_json()==d.to_json(),"{name} bytes differ");
    back
}

#[test]
fn third_read_ends(){
 for (i,x) in [(2,15.),(5,19.)] {
  let mut d=Document::new();
  let w=way(&mut d,WAYS[i]);
  let f=reference(&mut d,&w,KINDS[10]);
  let cut=f-1;
  let n=d.item(f).unwrap().pick_names[0].clone().unwrap();
  println!("ORIGINAL way={i} edge={n:?}");
  for (phase,dx,dy,spacing) in [
     ("initial",0.,0.,0.),("table",0.,3.,0.),
     ("both",if i==2 {7.5} else {11.5},3.,0.),
     ("first",if i==2 {10.} else {13.25},3.,0.),
     ("bothKept",9.,3.,if i==2 {3.} else {3.5}),
     ("clear",0.,29.,0.)] {
    let mut doc=Document::from_json(&d.to_json()).unwrap();
    if spacing!=0. {
        if i==2 {assert!(doc.set_pattern(w.body,PatternKind::Linear{axis:Axis::X,spacing,count:2}));}
        else {assert!(doc.set_mirror(w.body,solid_engine::Plane3::Yz,spacing,true));}
    }
    doc.set_position(w.body,[dx,dy,0.]);
    let back=proof(&format!("end{i}-{phase}"),&doc);
    let saved=state(&doc,f);
    assert_eq!(saved,state(&back,f));
    let m=build(&back,cut);
    let took=saved.0.map(|v|m.volume-v);
    let now=m.named_edge_index(&n).map(|idx|(&m.edge_info[idx].middle,m.edge_info[idx].length));
    let pieces:Vec<_>=m.edge_info.iter().enumerate().filter(|(_,e)|(e.middle[0]-x).abs()<1e-5 && (e.middle[2]-15.).abs()<1e-5).map(|(k,e)|(e.middle[1],e.length,m.edge_name(k).map(|p|p.ends.iter().flatten().filter(|f|f.item==3).map(|f|(f.curve,f.copies())).collect::<Vec<_>>()))).collect();
    println!("END {i} {phase} exact={} at={now:?} removed={took:?} unheld={} why={:?} pieces={pieces:?}",m.exact,saved.3,saved.2);
  }
 }
}

#[test]
fn third_read_more_routes(){
 for route in ["grid","patternOfPattern","mirrorPattern","patternOfPart","joinedLinear","joinedMirror","joinedCircular","mirrorOnly","filletedPattern","sideHolePattern"] {
    let mut d=Document::new();
    let w=way(&mut d,"directly");let l=w.loft;
    let lin=|d:&mut Document,b,axis,spacing|d.pattern(b,PatternKind::Linear{axis,spacing,count:2}).unwrap();
    let body=match route {
      "grid"=>d.pattern(l,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:30.,count:2,second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2}}).unwrap(),
      "patternOfPattern"=>{let p=lin(&mut d,l,Axis::X,30.);lin(&mut d,p,Axis::Y,24.)},
      "mirrorPattern"=>{let p=lin(&mut d,l,Axis::X,30.);d.mirror(p,solid_engine::Plane3::Yz,50.,true).unwrap()},
      "patternOfPart"=>{let s=sketch(&mut d,-5.,rect([0.;2],24.,18.));let block=d.extrude(s,5.).unwrap();let joined=d.combine_at(CombineMode::Union,&[block,l]).unwrap();let p=lin(&mut d,joined,Axis::X,30.);d.set_whole_body(p,true);p},
      "joinedLinear"=>lin(&mut d,l,Axis::X,12.),
      "joinedMirror"=>d.mirror(l,solid_engine::Plane3::Yz,8.,true).unwrap(),
      "joinedCircular"=>d.pattern(l,PatternKind::Circular{axis:Axis::Z,center:[9.,0.,0.],angle:90.,count:2}).unwrap(),
      "mirrorOnly"=>d.mirror(l,solid_engine::Plane3::Yz,15.,false).unwrap(),
      _=>{let prev=reference(&mut d,&w,if route=="filletedPattern"{KINDS[0]}else{KINDS[4]});let p=lin(&mut d,prev,Axis::X,30.);d.set_whole_body(p,true);p},
    };
    let Ok(m)=MeshEngine::new().build(&d.tagged_solid_of(body).unwrap()) else {println!("FAILEDSTOCK {route}");continue;};
    let mut across=vec![];let mut count=0;let mut depth=0;
    for (k,e) in m.edge_info.iter().enumerate(){
        let Some(p)=m.edge_name(k) else{continue};
        count+=1;
        if p.faces.iter().all(|f|f.item==l && f.role=="side") && p.faces.len()==2 {
          let slots:Vec<_>=p.faces.iter().map(|f|f.parents.iter().filter(|g|g.role.starts_with("instance ")).map(|g|(&g.role,g.item)).collect::<Vec<_>>()).collect();
          depth=depth.max(slots[0].len());
          if slots[0]!=slots[1] && !slots[0].is_empty() && !slots[1].is_empty(){
            println!("CROSS {route} {:?} {:?} {:?}",e.middle,slots,p.faces.iter().map(|f|f.curve).collect::<Vec<_>>());
            across.push(k);
          }
        }
    }
    let faces:Vec<_>=(0..m.face_info.len()).filter_map(|i|Some((i,m.face_name(i)?.clone()))).collect();
    println!("ROUTE {route} exact={} vol={:.6} namedEdges={count} faces={} maxdepth={depth} cross={}",m.exact,m.volume,faces.len(),across.len());
    if !m.exact || count==0 {continue}
    let mut all=Document::from_json(&d.to_json()).unwrap();
    let edges:Vec<_>=(0..m.edge_info.len()).filter_map(|k|Some((k,m.edge_name(k)?))).collect();
    let f=all.fillet(body,0.5,edges.iter().map(|(k,_)|m.edge_info[*k].middle).collect()).unwrap();
    all.set_pick_names(f,edges.iter().map(|(_,p)|Some(p.clone())).collect());
    let shell=all.shell_faces(f,0.5,faces.iter().map(|(k,_)|FacePick{point:m.face_info[*k].middle,normal:m.face_info[*k].normal.unwrap_or([0.,0.,1.])}).collect()).unwrap();
    all.set_pick_names(shell,faces.iter().map(|(_,p)|Some(p.clone())).collect());
    let read=proof(&format!("names-{route}"),&all);
    for id in [f,shell] {assert_eq!(read.item(id).unwrap().pick_names,all.item(id).unwrap().pick_names);}
    let target=match route{
       "grid"|"patternOfPattern"=>[37.,25.,20.],
       "mirrorPattern"=>[63.,1.,20.],
       "patternOfPart"|"sideHolePattern"=>[37.,1.,20.],
       "filletedPattern"=>[27.,1.,20.],
       "mirrorOnly"=>[33.,1.,20.],
       _=>if let Some(idx)=across.first(){m.edge_info[*idx].middle}else{continue}
    };
    let Some(idx)=m.edge_at(target) else{println!("NOEDGE {route}");continue};
    let Some(name)=m.edge_name(idx as usize) else {println!("UNNAMED {route}");continue};
    let f=d.chamfer(body,0.3,vec![target]).unwrap();
    d.set_pick_names(f,vec![Some(name.clone())]);
    d.set_position(body,[0.,3.,0.]);
    let back=proof(&format!("finish-{route}"),&d);
    let saved=state(&d,f);
    assert_eq!(saved,state(&back,f));
    let stock=build(&back,body);
    let expected=[target[0],target[1]+3.,target[2]];
    let resolved=stock.named_edge_index(&name).map(|k| {
      let local=stock.edge_info[k].middle;
      let off=back.item(body).unwrap().position;
      [local[0]+off[0],local[1]+off[1],local[2]+off[2]]
    });
    let h=back.build_history(f,&mut MeshEngine::new(),&||false).unwrap();
    if let Some(m)=h.rows[&f].mesh.as_ref(){
       let near=m.face_info.iter().filter(|info|(0..3).all(|k|(info.middle[k]-expected[k]).abs()<5.)).map(|f|f.middle).collect::<Vec<_>>();
       println!("FINISHED {route} exact={} near={near:?} words={}",m.exact,back.pick_description(&name));
    }
    println!("PLACEMENT {route} expect={expected:?} got={resolved:?} volume={:?} issues={:?} name={}",saved.0,saved.2,name.description);
    if let Ok(at)=resolved{assert!((0..3).all(|k|(at[k]-expected[k]).abs()<1e-4),"{route}");}
 }
}

#[test]
fn third_read_distinct(){
 for (i,x) in [(2,15.),(5,19.)]{
    let mut d=Document::new();
    let w=way(&mut d,WAYS[i]);
    let f=reference(&mut d,&w,KINDS[10]);
    let cut=f-1;
    let name=d.item(f).unwrap().pick_names[0].clone().unwrap();
    for dy in [-11.,11.,-16.,16.] {
        let mut doc=Document::from_json(&d.to_json()).unwrap();
        if i==2{
            assert!(doc.set_pattern(w.body,PatternKind::Linear{axis:Axis::Y,spacing:-dy,count:2}));
        }else{
            assert!(doc.set_mirror(w.body,solid_engine::Plane3::Xz,-dy/2.,true));
        }
        doc.set_position(w.body,[x-3.,dy,0.]);
        let read=proof(&format!("distinct{i}-{dy}"),&doc);
        let m=build(&read,cut);
        let saved=state(&doc,f);
        assert_eq!(saved,state(&read,f));
        let edges:Vec<_>=m.edge_info.iter().enumerate().filter(|(_,e)|(e.middle[0]-x).abs()<1e-5 && (e.middle[2]-15.).abs()<1e-5)
         .map(|(k,e)|(e.middle[1]-e.length/2.,e.middle[1]+e.length/2.,m.edge_name(k).map(|p|p.ends.iter().flatten().filter(|f|f.item==3).map(|f|(f.curve,f.copies())).collect::<Vec<_>>()))).collect();
        let resolves=m.named_edge_index(&name).ok().map(|idx|(&m.edge_info[idx].middle,m.edge_info[idx].length));
        println!("DISTINCT {i} {dy} exact={} at={resolves:?} unheld={} issues={:?} pieces={edges:?}",m.exact,saved.3,saved.2);
    }
 }
}

#[test]
fn third_read_grid_copy_number(){
    let mut d=Document::new();
    let l=loft(&mut d,&[square(10.),square(10.)]);
    let p=d.pattern(l,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:30.,count:2,
        second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2}}).unwrap();
    let m=build(&d,p);
    assert!(m.exact && (m.volume-8000.).abs()<1e-6);
    let mut bad=vec![];
    for x in [0.,30.] { for y in [0.,24.] {
        let side=m.face_at([x+5.,y,10.],[1.,0.,0.]).unwrap() as usize;
        let edge=m.edge_at([x+5.,y,20.]).unwrap() as usize;
        let vertical=m.edge_at([x+5.,y+5.,10.]).unwrap() as usize;
        for pick in [m.face_name(side).unwrap().clone(),m.edge_name(edge).unwrap(),m.edge_name(vertical).unwrap()] {
            let words=d.pick_description(&pick);
            println!("GRID {x} {y} {words}");
            if words.contains("copy 201 ") || words.contains("copy 202 "){bad.push(words);}
        }
    }}
    assert!(bad.is_empty(),"a two-by-two pattern only contains four copies, got {bad:?}");
}
