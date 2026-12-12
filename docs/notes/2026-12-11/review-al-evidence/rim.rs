
#[test]
fn audit_partly_restored_rim(){
    let mut d=Document::new();
    let stock=d.add(ShapeKind::Cylinder);
    d.set_shape(stock,Shape::Cylinder{radius:20.,height:20.});
    d.set_position(stock,[0.;3]);
    let mut body=stock;
    let mut cuts=vec![];
    for pos in [[20.,10.,0.],[0.,10.,20.],[-20.,10.,0.]] {
        let tool=d.add(ShapeKind::Box);
        d.set_shape(tool,Shape::Box{width:6.,height:6.,depth:6.});
        d.set_position(tool,pos);
        body=d.combine(CombineMode::Cut,&[body,tool]).unwrap();
        cuts.push(body);
    }
    let x=200f64.sqrt();
    let at=[x,10.,x];
    let m=stock_mesh(&d,body);
    let e=m.edge_at(at).unwrap();
    let name=m.edge_name(e as usize).unwrap();
    eprintln!("rim pick: {name:?} length {}",m.edge_info[e as usize].length);
    let c=d.chamfer(body,1.,vec![at]).unwrap();
    d.set_pick_names(c,vec![Some(name)]);
    export_case(&mut d,"rim-three");
    let before=built(&d); assert!(before.failing.is_empty());
    let plan=d.plan_deletion(&[cuts[0]],&HashSet::new(),false).unwrap();
    eprintln!("Delete first Cut says {:?}, built on {:?}",plan.question(),plan.built_on);
    d.delete_rows(&[cuts[0]],&HashSet::new()).unwrap();
    export_case(&mut d,"rim-two");
    let after=built(&d);
    let changed=after.failing.iter().any(|(n,why)|n=="Chamfer 1"&&why.contains("has changed its ends"));
    assert_eq!(plan.built_on.contains(&c),changed,"Delete's answer disagrees with the build");
}
