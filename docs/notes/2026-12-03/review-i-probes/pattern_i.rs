#[test]
fn review_i_later_finishes_and_full_volume(){
    use std::f64::consts::PI;
    for tool in TOOLS {
        let mut s=State::default();
        let plate=s.doc.add(ShapeKind::Box);
        s.doc.set_shape(plate,Shape::Box{width:80.,height:20.,depth:80.});
        let hole=s.doc.hole(plate,4.,None,solid_engine::FacePick{point:[-8.,10.,2.],normal:[0.,1.,0.]}).unwrap();
        let mut engine=MeshEngine::new();
        let f=s.doc.fillet(hole,1.,vec![[0.,10.,-40.]]).unwrap();
        let c=s.doc.chamfer(f,2.,vec![[0.,10.,40.]]).unwrap();
        let formula=|n:f64| 128000.-80.*(1.-PI/4.)-80.*2.-n*80.*PI;
        let base=engine.build(&s.doc.solid_of(c).unwrap()).unwrap();
        assert!(base.exact && (base.volume-formula(1.)).abs()<0.0005,"base {} {}",base.volume,formula(1.));
        s.selection=vec![hole];let (row,_)=create(&mut s,tool);
        assert_eq!(s.doc.inputs_of(row)[0].id,hole);assert_eq!(s.doc.parent_of(row),Some(f));assert_eq!(s.doc.parent_of(f),Some(c));
        let rows=s.tree_rows();println!("{tool:?} rows {:?}",rows.iter().map(|r|(&r.name,r.depth)).collect::<Vec<_>>());
        let items=rows.iter().filter(|r|!r.heading).map(|r|r.id).collect::<Vec<_>>();assert_eq!(items,vec![plate,hole,row,f,c]);assert_eq!(rows.iter().filter(|r|r.heading).count(),1);
        let body=engine.build(&s.doc.solid_of(c).unwrap()).unwrap();
        println!("{tool:?}: {} exact {} pattern {:?}",body.volume,body.exact,s.doc.item(row).unwrap().kind);
        let n=match tool{PatternTool::Linear=>3.,PatternTool::Circular=>6.,PatternTool::Mirror=>2.};
        assert!(body.exact && (body.volume-formula(n)).abs()<0.0005,"{tool:?}: actual {}, nominal {} for {n} holes",body.volume,formula(n));
    }
}
#[test]
fn review_i_repeat_of_repeat_with_finishes(){
    let mut s=State::default();let plate=s.doc.add(ShapeKind::Box);
    s.doc.set_shape(plate,Shape::Box{width:60.,height:20.,depth:50.});
    let hole=s.doc.hole(plate,2.,None,solid_engine::FacePick{point:[-9.,10.,3.],normal:[0.,1.,0.]}).unwrap();
    let row=s.doc.pattern(hole,PatternKind::Linear{axis:Axis::Z,spacing:4.,count:3}).unwrap();s.doc.set_whole_body(row,false);
    let mut e=MeshEngine::new();
    let r=e.build(&s.doc.solid_of(row).unwrap()).unwrap();
    let target=|m:&solid_engine::Mesh,z:f64| m.edge_info.iter().filter(|i|(i.middle[2]-z).abs()<1e-8 && i.middle[0].abs()<1e-8).max_by(|a,b|a.middle[1].total_cmp(&b.middle[1])).unwrap().middle;
    let f=s.doc.fillet(row,1.,vec![target(&r,-25.)]).unwrap();
    let m=e.build(&s.doc.solid_of(f).unwrap()).unwrap();
    let c=s.doc.chamfer(f,2.,vec![target(&m,25.)]).unwrap();
    let before=e.build(&s.doc.solid_of(c).unwrap()).unwrap();println!("before second repeat {} exact {}",before.volume,before.exact);
    s.selection=vec![row];
    let (mirror,_)=create(&mut s,PatternTool::Mirror);
    assert_eq!(s.doc.inputs_of(mirror)[0].id,row);assert_eq!(s.doc.parent_of(mirror),Some(f));
    let mesh=MeshEngine::new().build(&s.doc.solid_of(c).unwrap()).unwrap();let pi=std::f64::consts::PI;
    let want=60000.-60.*(1.-pi/4.)-120.-6.*20.*pi;
    println!("repeat of repeat: {} expected {want} exact {}",mesh.volume,mesh.exact);
    assert!(mesh.exact && (mesh.volume-want).abs()<0.0005);
}
