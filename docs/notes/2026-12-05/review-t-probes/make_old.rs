use solid_model::{Document,Kind};
use solid_engine::{Constraint::*,Plane,Outline,Segment};
use std::path::PathBuf;
#[test]
fn make_valid_old_sketches(){
    let out=PathBuf::from(std::env::var("REVIEW_OLD").unwrap());
    for what in ["end-on-circle","actual-fillet","two-arc-chain"]{
        let mut d=Document::new();
        let s=d.add_sketch(Plane::Xy);
        match what {
            "end-on-circle"=>{
                d.try_sketch_add(s,Outline::Circle{center:[0.,0.],radius:10.}).unwrap();
                let l=d.sketch_add_path(s,[1.,9.95],&[Segment::Line{to:[21.,10.2]}],&[]).unwrap()[0];
                let g=d.sketch_geometry(s).unwrap(); let rnd=g.curves[0].0;
                let end=g.curves.iter().find(|c|c.0==l).unwrap().1.ends().unwrap().0;
                d.sketch_constrain(s,PointOn(end,rnd)).unwrap();
                d.sketch_constrain(s,Tangent(l,rnd)).unwrap();
            }
            "actual-fillet"=>{
                d.try_sketch_add(s,Outline::Rect{center:[0.,0.],size:[30.,20.]}).unwrap();
                let corner=d.sketch_geometry(s).unwrap().curves[0].1.ends().unwrap().1;
                d.sketch_fillet(s,corner,3.).unwrap();
            }
            _=>{
                let arcs=d.sketch_add_path(s,[-10.,0.],&[Segment::Arc{through:[0.,-10.],to:[10.,0.]},Segment::Arc{through:[19.,8.],to:[30.,0.]}],&[]).unwrap();
                d.sketch_constrain(s,Tangent(arcs[0],arcs[1])).unwrap();
            }
        }
        assert!(matches!(&d.item(s).unwrap().kind,Kind::Sketch(_)));
        eprintln!("{what} {:?}",d.sketch_state(s));
        d.save(&out.join(format!("{what}.solid"))).unwrap();
    }
}
