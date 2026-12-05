use solid_engine::{Segment,DisplayWorker,Job};
use solid_model::{Document,DrawRelation};
use std::{sync::mpsc,time::Duration,path::PathBuf};
#[test]fn a_half_round_boss_with_one_tangent_relation(){
 let o=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());let mut d=Document::open(&o.join("integer-arcs/three-four-five.solid")).unwrap();let s=1;
 d.sketch_add_path(s,[-5.,0.],&[Segment::Line{to:[5.,0.]}],&[DrawRelation::Shared(0,3),DrawRelation::Shared(1,1)]).unwrap();
 let id=d.extrude(s,10.).expect("the two arcs and their diameter form the D section");
 d.save(&o.join("semicircle-boss-main.solid")).unwrap();
 let (tx,rx)=mpsc::channel();let worker=DisplayWorker::new(move||{let _=tx.send(());});
 worker.submit(Job{revision:1,bodies:vec![(id,d.tagged_solid_of(id).unwrap())]});
 let max=Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap());
 loop{while worker.poll_retry().is_some(){}if let Some((built,last))=worker.poll(){if last{let m=built.bodies[0].1.as_ref().unwrap();eprintln!("MAIN SEMICIRCLE BOSS exact {}, volume {:.12}",m.exact,m.volume);assert!(m.exact && (m.volume-125.*std::f64::consts::PI).abs()<1e-6);break}continue}assert!(worker.take_failure().is_none());rx.recv_timeout(max).expect("waiting for exact half-round boss");}
}

