use solid_model::Document;
use solid_engine::{Curve, P2};
use std::path::PathBuf;
fn kink(d:&Document)->f64{
    let g=d.sketch_geometry(1).unwrap();let get=|id|g.points.iter().find(|p|p.0==id).unwrap().1;
    let (Curve::Arc{center:c1,end:p1,..},Curve::Arc{center:c2,start:p2,..})=(g.curves[0].1,g.curves[1].1)else{panic!()};assert_eq!(p1,p2);
    let radius=|p:P2,c:P2|[p[0]-c[0],p[1]-c[1]];let a=radius(get(p1),get(c1));let b=radius(get(p2),get(c2));
    ((a[0]*b[1]-a[1]*b[0]).abs()).atan2((a[0]*b[0]+a[1]*b[1]).abs()).to_degrees()
}
#[test]fn removing_the_supposed_redundancy_allows_a_kink(){
    let dir=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());
    for leave_in_place in [true,false]{
        for (point,newxy) in [(1,[11.,3.]),(2,[1.,12.]),(3,[-11.,3.]),(4,[3.,0.]),(5,[-3.,1.])]{
            let mut d=Document::open(&dir.join("coarcs/same-support.solid")).unwrap();
            if !leave_in_place{assert!(d.sketch_unconstrain(1,1));}
            let moved=d.sketch_move_point(1,point,newxy);
            eprintln!("Tangent present {leave_in_place} point {point} result {moved:?} kink {:.10} deg freedom {:?}",kink(&d),d.sketch_state(1).map(|s|(s.freedom,s.redundant.clone())));
            if !leave_in_place && point==1 {d.save(&dir.join("coarcs-kink-after-delete.solid")).unwrap();}
        }
    }
}

