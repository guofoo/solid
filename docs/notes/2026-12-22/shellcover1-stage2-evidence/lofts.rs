use solid_engine::{FacePick,MeshEngine,Plane,Segment,Outline,shown_step};
use solid_model::Document;
use std::time::Duration;

fn lean(g:f64, t:f64, p:f64) {
    let mut doc = Document::new();
    let (x,y,z) = (p,-p*0.61803,p*0.2971);
    let mut sections = Vec::new();
    for j in [0.,1.] {
        let at = [x+10.*g*j, y,z+25.*g*j];
        let sk=doc.add_sketch_placed(Plane::Xy,at,[0.;3]).unwrap();
        let pts=[[-15.,-15.],[15.,-15.],[15.,5.],[5.,5.],[5.,15.],[-15.,15.]].map(|q| q.map(|c| c*g));
        doc.try_sketch_add(sk,Outline::Path{start:pts[0],segments:pts[1..].iter().map(|&to| Segment::Line{to}).collect()}).unwrap();
        sections.push(sk);
    }
    let loft=doc.loft(&sections).unwrap();
    let pick=FacePick{point:[x+2.5*g,y-7.5*g,z+25.*g],normal:[0.,0.,1.]};
    let id=doc.shell(loft,t,Some(pick)).unwrap();
    let d=Document::from_json(&doc.to_json()).unwrap();
    let s=d.tagged_solid_of(id).unwrap();
    // Each horizontal slice is a square less the same 10g square notch.
    // The leaning walls travel sqrt(1 + (10/25)^2) per unit rise.
    let stretch=1_f64.hypot(0.4);
    let side=30.*g;
    let height=25.*g;
    let area=800.*g*g;
    let inner=(side-2.*t*stretch)*(side-2.*t)-100.*g*g;
    let v=area*height-inner*(height-t);
    let walls=|u:f64| 2.*(side-2.*u*stretch+stretch*(side-2.*u));
    let a=2.*area+height*walls(0.)+(height-t)*walls(t);
    let Ok(m)=MeshEngine::new().build_within(&s,Duration::from_secs(120)) else {return};
    for (r,h) in [(m.shown_volume(0.),v),(m.shown_area(0.),a)]{
        println!("{g} {t} {p} {h} {} {} {} {}",m.exact,r.value,r.error,shown_step(r.error));
        assert!((r.shown()-h).abs()<=shown_step(r.error),"{g} {t} {p} {h} {r:?}");
    }
}
fn main(){
    for (g,t) in [(1.,0.5),(10.,0.05),(100.,0.05)] {
        for p in [0.,98_765_432.1] {lean(g,t,p);}
    }
}
