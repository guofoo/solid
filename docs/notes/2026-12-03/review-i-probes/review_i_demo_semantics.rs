use solid_model::{Document,Kind};
use std::path::PathBuf;
#[test]
fn saved_demo_geometry_and_freedom(){
    let data=PathBuf::from(std::env::var("O").unwrap());
    for (version,file) in [("30","bracket"),("30","row"),("31","plate"),("33","fillet-trim-parallel")]{
        let load=|tag:&str|Document::from_json(&std::fs::read_to_string(data.join(tag).join(version).join(format!("{file}.solid"))).unwrap()).unwrap();
        let a=load("baseline");let b=load("current");
        for item in a.items().iter().filter(|i|matches!(i.kind,Kind::Sketch(_))){
            let id=item.id;let get=|d:&Document|{let sk=match &d.item(id).unwrap().kind{Kind::Sketch(s)=>s,_=>panic!()};let g=d.sketch_geometry(id).unwrap();
                let endpoints=sk.outlines.iter().map(|(_,es)|es.iter().flat_map(|e|g.curves.iter().find(|(k,_)|k==e).unwrap().1.ends().into_iter().flat_map(|(p,q)|[p,q])).map(|i|g.points.iter().find(|(p,_)|*p==i).unwrap().1).collect::<Vec<_>>()).collect::<Vec<_>>();
                (endpoints,d.sketch_state(id).unwrap().freedom)};
            let(before,fa)=get(&a);let(after,fb)=get(&b);assert_eq!(before.len(),after.len());let mut max=0.0_f64;
            for (x,y) in before.iter().zip(after){assert_eq!(x.len(),y.len());for (p,q) in x.iter().zip(y){max=max.max((p[0]-q[0]).hypot(p[1]-q[1]));}}
            println!("{version} {file} {} outline endpoint max difference {max}, DOF {fa} -> {fb}",item.name);assert!(max<0.00001);
        }
        for root in a.roots().iter().filter(|i|i.is_body()){
            let eval=|d:&Document|solid_engine::MeshEngine::new().build_within(&d.tagged_solid_of(root.id).unwrap(),std::time::Duration::from_secs(120)).unwrap();
            let (ma,mb)=(eval(&a),eval(&b));println!("{version} {file} {} V {} {} exact {} {}",root.name,ma.volume,mb.volume,ma.exact,mb.exact);assert!((ma.volume-mb.volume).abs()<0.0005);
        }
    }
}
