
fn export_case(d:&mut Document, label:&str) {
    let r=std::path::PathBuf::from(std::env::var("R").unwrap()).join("parts");
    let tmp=temp_place::TempPlace::inside(&r,"audit");
    let path=tmp.join("run.solid");
    d.save(&path).unwrap();
    let mut reopened=Document::open(&path).unwrap();
    let b=built(&reopened);
    reopened.save(&tmp.join("two.solid")).unwrap();
    let same=std::fs::read(&path).unwrap()==std::fs::read(tmp.join("two.solid")).unwrap();
    eprintln!("CASE {label} byte_equal={same} {b:?}");
    std::fs::copy(path,r.join(format!("{label}.solid"))).unwrap();
}
#[test]
fn audit_notch() {
    for out in [false,true] {
        let mut d=open("link.solid"); let s=by_name(&d,"Sketch 1");
        notch(&mut d,s,5,out).unwrap();
        export_case(&mut d,if out {"notch-out"} else {"notch-in"});
    }
}
#[test]
fn audit_coalesced(){
    let mut b=block(&[LEFT,RIGHT]);
    let cut=b.d.inputs_of(b.cut2)[0].id;
    export_case(&mut b.d,"two-picks");
    assert!(b.d.set_suppressed(cut,true));
    export_case(&mut b.d,"two-become-one");
    let mut d=b.d;
    d.rename(b.extrude,"élément");
    export_case(&mut d,"unicode");
    d.rename(b.extrude,"stock");
    export_case(&mut d,"lowercase");
}
#[test]
fn audit_two_at_one_end(){
    let mut d=Document::new();
    let s=d.add_sketch(Plane::Xy);
    d.sketch_add(s,Outline::Rect{center:[0.,0.],size:[100.,40.]}).unwrap();
    let stock=d.extrude(s,20.).unwrap();
    let t=d.add_sketch(Plane::Xy);
    let segs=[[0.,5.],[5.,0.],[0.,-5.],[-5.,0.]].map(|to|Segment::Line{to});
    let ids=d.sketch_add_path(t,[-5.,0.],&segs,&[]).unwrap();
    let tool=d.extrude(t,80.).unwrap();
    d.set_rotation(tool,[45.,0.,0.]);
    d.set_position(tool,[0.,10.,-10.]);
    let cut=d.combine(CombineMode::Cut,&[stock,tool]).unwrap();
    let mesh=stock_mesh(&d,cut);
    let name=name_at(&d,cut,LEFT);
    eprintln!("diamond name {name:?} init lengths {:?}",mesh.edge_info.iter().map(|i|i.length).collect::<Vec<_>>());
    let f=d.chamfer(cut,1.,vec![LEFT]).unwrap();
    d.set_pick_names(f,vec![Some(name.clone())]);
    export_case(&mut d,"diamond-before");
    redraw(&mut d,t,ids[0],false).unwrap();
    export_case(&mut d,"diamond-redraw");
    d.set_position(tool,[0.,16.,-4.]);
    export_case(&mut d,"diamond-shift");
    assert!(name.ends.iter().any(|end|end.iter().filter(|face|face.item==tool).count()==2));
    let m=stock_mesh(&d,cut);
    let changed=m.unheld_end(&name,&[]).unwrap();
    eprintln!("diamond shifted {changed:?}");
    assert_eq!(changed.missing.len(),2);
    assert!(changed.gone.is_empty());
}
#[test]
fn audit_one_edge_both_kinds() {
    let (mut d,s,f)=two_circles(&[[-20.,-20.],[20.,-20.]],[0.,-20.,20.]);
    let g=geometry(&d,s);
    let right=circle_at(&d,s,20.);
    let Curve::Circle{center,..}=crv(&g,right) else {panic!()};
    d.sketch_move_point(s,center,[20.,0.]).unwrap();
    d.sketch_remove_curve(s,circle_at(&d,s,-20.)).unwrap();
    export_case(&mut d,"mixed-middle");
    let b=built(&d);
    assert_eq!(b.says.len(),1);
    assert!(b.says[0].contains("no longer ends") && b.says[0].contains("face is gone"));
    assert!((b.volumes[0]-(80000.-500.*std::f64::consts::PI-100.*(1.-std::f64::consts::PI/4.))).abs()<0.001);
    d.set_fillet(f,30.);
    export_case(&mut d,"mixed-failed");
}
#[test]
fn audit_import(){
    let mut file=solid_engine::StepFile::default();
    file.add("Stock",&solid_engine::Solid::Box{size:[100.,20.,40.]},[0.;3],[0.;3]).unwrap();
    let (mut d,omitted)=Document::from_step(&String::from_utf8(file.finish().unwrap()).unwrap()).unwrap();
    assert!(omitted.is_empty());
    let stock=d.items()[0].id;
    let tool=d.add(ShapeKind::Cylinder);
    d.set_shape(tool,Shape::Cylinder{radius:5.,height:40.});
    d.set_position(tool,[0.,0.,20.]);
    let cut=d.combine(CombineMode::Cut,&[stock,tool]).unwrap();
    let p=[-30.,10.,20.];
    let n=name_at(&d,cut,p);
    let f=d.chamfer(cut,1.,vec![p]).unwrap();
    d.set_pick_names(f,vec![Some(n.clone())]);
    export_case(&mut d,"step-before");
    assert!(d.set_suppressed(cut,true));
    let m=stock_mesh(&d,cut);
    eprintln!("import before {n:?} after {:?} {:?}",m.named_edge(&n,"Chamfer"),m.unheld_end(&n,&[]));
    export_case(&mut d,"step-after");
}
#[test]
fn audit_mirror_chamfer() {
    for (label,at,deleted) in [("mirror",[40.,-20.,20.],20.),("left",[-40.,-20.,20.],-20.)] {
        let (mut d,s,f)=two_circles(&[[-20.,-20.],[20.,-20.]],at);
        d.sketch_remove_curve(s,circle_at(&d,s,deleted)).unwrap();
        export_case(&mut d,&format!("fillet-{label}"));
        let names=d.item(f).unwrap().pick_names.clone();
        let cut=d.inputs_of(f)[0].id;
        d.delete_unasked(&[f],&Default::default()).unwrap();
        let c=d.chamfer(cut,1.,vec![at]).unwrap();
        d.set_pick_names(c,names);
        export_case(&mut d,&format!("chamfer-{label}"));
        d.set_chamfer(c,30.);
        export_case(&mut d,&format!("chamfer-{label}-failed"));
    }
}
#[test]
fn audit_case_collision() {
    let (mut d,s,f)=two_circles(&[[-20.,-20.],[20.,-20.]],[-40.,-20.,20.]);
    let base=by_name(&d,"Extrude 1");
    let tool=by_name(&d,"Extrude 2");
    d.rename_row(base,"stock").unwrap();
    d.rename_row(tool,"Stock").unwrap();
    d.sketch_remove_curve(s,circle_at(&d,s,-20.)).unwrap();
    export_case(&mut d,"case-collision");
    let n=d.finish_edges(f).unwrap().names[0].clone().unwrap();
    eprintln!("row #{base} stock, row #{tool} Stock, stored and live {n:?}");
    assert!(n.faces.iter().all(|face|face.item==base));
    assert!(n.description.starts_with("stock edge"));
    assert!(!built(&d).says[0].contains("Stock edge"),"The cutter is not the edge's owner");
}
#[test]
fn audit_case_unicode() {
    let (mut d,s,_)=two_circles(&[[-20.,-20.],[20.,-20.]],[-40.,-20.,20.]);
    d.rename_row(by_name(&d,"Extrude 1"),"étau").unwrap();
    d.sketch_remove_curve(s,circle_at(&d,s,-20.)).unwrap();
    export_case(&mut d,"case-accent");
    assert!(!built(&d).says[0].contains(": étau edge"),"no initial capital");
}
