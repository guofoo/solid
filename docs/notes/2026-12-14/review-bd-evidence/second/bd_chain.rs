use solid_engine::{MeshEngine,Outline,Plane,Segment};
use solid_model::{Document,ShapeKind,Shape,CombineMode};

fn part(split:bool)->(Document,u64) {
    let mut d=Document::new();
    let sk=d.add_sketch(Plane::Xy);
    d.sketch_add(sk,Outline::Path{start:[-40.,-25.],segments:[[40.,-25.],[40.,25.],[-40.,25.]].map(|to|Segment::Line{to}).to_vec()}).unwrap();
    d.sketch_fillet_corners(sk,&[1,2,3,4],10.).unwrap();
    let holes=if split { [[-20.,-15.],[20.,-16.]] }else{ [[0.,-16.],[0.,16.]] };
    for center in holes {d.sketch_add(sk,Outline::Circle{center,radius:4.}).unwrap();}
    let id=d.extrude(sk,15.).unwrap();
    if !split{return (d,id)}
    let slot=d.add(ShapeKind::Box);
    d.set_shape(slot,Shape::Box{width:10.,height:20.,depth:20.});
    d.set_position(slot,[0.,-25.,7.5]);
    let id=d.combine(CombineMode::Cut,&[id,slot]).unwrap();
    (d,id)
}
fn run(split:bool,reverse:bool){
    let (mut d,id)=part(split);
    let history=d.build_history(id,&mut MeshEngine::new(),&||false).unwrap();
    let stock=history.rows[&id].mesh.as_ref().unwrap();
    assert!(stock.exact);
    let mut pts=if split {vec![[-20.,-25.,15.],[20.,-25.,0.]]}else{vec![[0.,-25.,15.],[0.,25.,15.]]};
    if reverse{pts.reverse();}
    let ids=pts.iter().map(|&p|stock.edge_at(p).unwrap() as usize).collect::<Vec<_>>();
    let names=ids.iter().map(|&idx|Some(stock.edge_name(idx).unwrap())).collect::<Vec<_>>();
    eprintln!("BD CHAIN split={split} reverse={reverse} picks={pts:?} ids={ids:?}");
    for (i,n) in names.iter().enumerate(){eprintln!("BD name {} {} run {:?}",i,n.as_ref().unwrap().description,stock.tangent_run(&[ids[i]]));}
    let win_idx=if split && !reverse {stock.edge_at([20.,-25.,15.]).unwrap() as usize} else {ids[0]};
    let expect=stock.edge_description(win_idx).unwrap().to_string();
    if split {
        let left=stock.edge_at([-20.,-25.,15.]).unwrap() as usize;
        let right=stock.edge_at([20.,-25.,15.]).unwrap() as usize;
        assert_ne!(left,right);
        eprintln!("BD split left={left} right={right} expected={expect}");
        assert!(stock.tangent_run(&[left]).contains(&right));
    } else {assert!(stock.tangent_run(&[ids[0]]).contains(&ids[1]));}
    let f=d.chamfer(id,7.,pts).unwrap();
    d.set_pick_names(f,names);
    let reopened=Document::from_json(&d.to_json()).unwrap();
    let hist=reopened.build_history(f,&mut MeshEngine::new(),&||false).unwrap();
    let said=hist.rows[&f].reason().unwrap_or("success");
    eprintln!("BD said {said}");
    assert!(said.contains(&format!("5 mm wide beside this edge, {expect}. A 7 mm chamfer needs 7 mm.")),"{said} (expected {expect})");
}
#[test]
fn bd_chain(){for reverse in [false,true]{run(false,reverse)}}
#[test]
fn bd_through_slot(){for reverse in [false,true]{run(true,reverse)}}

// First and third picks share one run. The second belongs to the other run.
// Neither the second's nor the third's rank should come from a different pick.
#[test]
fn bd_same_chain_separated_by_another_pick(){
    for reverse in [false,true] {
        let mut d=Document::new();
        let sk=d.add_sketch(Plane::Xy);
        d.sketch_add(sk,Outline::Path{start:[-40.,-25.],segments:[[40.,-25.],[40.,25.],[-40.,25.]].map(|to|Segment::Line{to}).to_vec()}).unwrap();
        d.sketch_fillet_corners(sk,&[1,2,3,4],10.).unwrap();
        for center in [[0.,-15.],[0.,16.]] {d.sketch_add(sk,Outline::Circle{center,radius:4.}).unwrap();}
        let id=d.extrude(sk,15.).unwrap();
        let hist=d.build_history(id,&mut MeshEngine::new(),&||false).unwrap();
        let stock=hist.rows[&id].mesh.as_ref().unwrap();
        assert!(stock.exact);
        let mut pts=vec![[0.,-25.,15.],[0.,25.,0.],[0.,25.,15.]];
        if reverse{pts.swap(1,2);}
        let ids=pts.iter().map(|&p|stock.edge_at(p).unwrap() as usize).collect::<Vec<_>>();
        let run=stock.tangent_run(&[ids[0]]);
        assert!(run.contains(&ids[if reverse{1}else{2}]));
        assert!(!run.contains(&ids[if reverse{2}else{1}]));
        let names=ids.iter().map(|&i|Some(stock.edge_name(i).unwrap())).collect::<Vec<_>>();
        let expect=names[1].as_ref().unwrap().description.clone();
        eprintln!("BD different runs picks={pts:?} ids={ids:?} first run={run:?} expected={expect}");
        let f=d.chamfer(id,7.,pts).unwrap();
        d.set_pick_names(f,names);
        let reopened=Document::from_json(&d.to_json()).unwrap();
        let hist=reopened.build_history(f,&mut MeshEngine::new(),&||false).unwrap();
        let said=hist.rows[&f].reason().unwrap_or("success");
        eprintln!("BD said {said}");
        assert!(said.contains(&format!("5 mm wide beside this edge, {expect}. A 7 mm chamfer needs 7 mm.")),"{said} (expected {expect})");
    }
}
