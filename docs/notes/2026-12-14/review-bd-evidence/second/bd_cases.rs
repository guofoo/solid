use solid_engine::{MeshEngine,Outline,Plane,Segment,P3};
use solid_model::{Document,ItemId};
fn run(which:&str,mut d:Document,sk:ItemId,h:f64,picks:Vec<P3>,size:f64,round:bool){
    eprintln!("CASE {which} h={h:.17} picks={picks:?}");
    let id=d.extrude(sk,h).unwrap();
    let hist=d.build_history(id,&mut MeshEngine::new(),&||false).unwrap();
    let stock=hist.rows[&id].mesh.as_ref().unwrap();
    assert!(stock.exact);
    let names=picks.iter().map(|&p|stock.edge_name(stock.edge_at(p).unwrap() as usize)).collect::<Vec<_>>();
    eprintln!("NAMES {which} {:?}",names.iter().map(|n|n.as_ref().map(|n|&n.description)).collect::<Vec<_>>());
    let f=if round {d.fillet(id,size,picks)}else{d.chamfer(id,size,picks)}.unwrap();
    d.set_pick_names(f,names);
    let hist=d.build_history(f,&mut MeshEngine::new(),&||false).unwrap();
    let panel=d.finish_edges(f).unwrap().stored_words(Some(stock),None);
    eprintln!("RESULT {which} | {panel} | {}",hist.rows[&f].reason().unwrap_or("success"));
}
fn start()->(Document,ItemId){
    let mut d=Document::new();let s=d.add_sketch(Plane::Xy);(d,s)
}
fn path(d:&mut Document,s:ItemId,points:&[[f64;2]]){
    d.sketch_add(s,Outline::Path{start:points[0],segments:points[1..].iter().map(|&to|Segment::Line{to}).collect()}).unwrap();
}
#[test]
fn bd_cases(){
    for (case,points) in [
        ("chamfer",vec![[0.,-25.,2.]]),
        ("all",vec![]),
    ]{
        let (mut d,s)=start();
        d.sketch_add(s,Outline::Rect{center:[0.,0.],size:[80.,50.]}).unwrap();
        run(case,d,s,2.,points,3.,false);
    }
    for h in [2.0,2.+5e-10,2.+2e-9]{
        let(mut d,s)=start();
        for radius in [10.,8.] {d.sketch_add(s,Outline::Circle{center:[0.,0.],radius}).unwrap();}
        run(&format!("annulus-{h:.12}"),d,s,h,vec![],1.5,false);
    }
    for flip in [false,true]{
        let(mut d,s)=start();
        path(&mut d,s,&[[-40.,-25.],[-5.,-25.],[-5.,-15.],[5.,-15.],[5.,-25.],[40.,-25.],[40.,25.],[-40.,25.]]);
        let mut p=vec![[-20.,-25.,2.],[20.,-25.,2.]];
        if flip{p.reverse();}
        run(&format!("notch-{flip}"),d,s,2.,p,3.,false);
    }
    for delta in [0.,5e-10,2e-9]{
        let(mut d,s)=start();
        path(&mut d,s,&[[-40.,-25.],[-5.,-25.],[-5.,-15.],[5.,-15.],[5.,-25.],[40.,-25.],[40.,25.],[-40.,25.]]);
        for center in [[-20.,-16.+delta],[20.,-15.],[0.,16.]]{
            d.sketch_add(s,Outline::Circle{center,radius:4.}).unwrap();
        }
        run(&format!("separate-{delta:e}"),d,s,15.,vec![[20.,-25.,15.],[0.,25.,15.],[-20.,-25.,15.]],7.,false);
    }
    for (case,holes,picks) in [
        ("narrow",vec![[0.,-15.99],[0.,16.]],vec![[0.,-25.,15.]]),
        ("picked",vec![[0.,-16.],[0.,16.]],vec![[0.,25.,15.]]),
        ("steps-left",vec![[-31.,0.],[0.,16.]],vec![[0.,-25.,15.]]),
        ("steps-right",vec![[31.,0.],[0.,16.]],vec![[0.,-25.,15.]]),
        ("steps-arc",vec![[-31.,0.],[31.,0.]],vec![[-30.-5.*2f64.sqrt(),-15.-5.*2f64.sqrt(),15.]]),
        ("steps-arc-right",vec![[-31.,0.],[31.,0.]],vec![[30.+5.*2f64.sqrt(),-15.-5.*2f64.sqrt(),15.]]),
        ("two-ns",vec![[0.,-16.+2e-9],[0.,16.]],vec![[0.,-25.,15.],[0.,25.,15.]]),
        ("half-ns",vec![[0.,-16.+5e-10],[0.,16.]],vec![[0.,-25.,15.],[0.,25.,15.]]),
    ]{
        let (mut d,s)=start();
        path(&mut d,s,&[[-40.,-25.],[40.,-25.],[40.,25.],[-40.,25.]]);
        d.sketch_fillet_corners(s,&[1,2,3,4],10.).unwrap();
        for center in holes {d.sketch_add(s,Outline::Circle{center,radius:4.}).unwrap();}
        run(case,d,s,15.,picks,6.,true);
    }
}
