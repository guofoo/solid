use solid_model::{Document,Shape,ShapeKind,DrawRelation,ItemId};
use solid_engine::{Constraint::*,Engine,MeshEngine,ProjectedCurve,Plane,Curve,Outline,Segment,P2,DisplayWorker,Job};
use std::{path::PathBuf,sync::mpsc,time::Duration};
fn dir()->PathBuf{PathBuf::from(std::env::var("REVIEW_SIDE").unwrap())}
fn line(d:&mut Document,s:u64,a:P2,b:P2)->u32{d.sketch_add_path(s,a,&[Segment::Line{to:b}],&[]).unwrap()[0]}
fn ends(d:&Document,s:u64,c:u32)->(u32,u32){d.sketch_geometry(s).unwrap().curves.iter().find(|z|z.0==c).unwrap().1.ends().unwrap()}
fn state(d:&Document,s:u64){let g=d.sketch_geometry(s).unwrap();eprintln!("STATE {:?} points {:?} constraints {:?}",d.sketch_state(s).map(|a|(a.freedom,&a.redundant)),g.points,g.constraints);}
fn part()->(Document,u64){let mut d=Document::new();let s=d.add_sketch(Plane::Xy);(d,s)}
#[test]fn weld_receipt(){
    let(mut d,s)=part();let target=line(&mut d,s,[-10.,0.],[10.,0.]);let a=line(&mut d,s,[0.,0.],[0.,5.]);let b=line(&mut d,s,[0.,0.],[3.,5.]);let p=ends(&d,s,a).0;let q=ends(&d,s,b).0;
    d.sketch_constrain(s,Coincident(p,q)).unwrap();state(&d,s);d.save(&dir().join("coincident-weld-before.solid")).unwrap();
    eprintln!("WELD {:?}",d.sketch_trim(s,target,[-5.,0.]));state(&d,s);d.save(&dir().join("coincident-weld-after.solid")).unwrap();
}
#[test]fn fixed_cutter_points(){
    let(mut d,s)=part();d.try_sketch_add(s,Outline::Circle{center:[0.,0.],radius:10.}).unwrap();
    let (c,k)=d.sketch_geometry(s).unwrap().curves[0];d.sketch_constrain(s,Fix(k.center().unwrap())).unwrap();d.sketch_constrain(s,Diameter(c,20.)).unwrap();
    for(y,sign)in [(10.,1.),(-10.,-1.)]{let l=line(&mut d,s,[0.,y],[5.,y+sign*3.]);let(a,b)=ends(&d,s,l);d.sketch_constrain_many(s,&[Fix(a),Fix(b)]).unwrap();}
    state(&d,s);d.save(&dir().join("fixed-ends-before.solid")).unwrap();eprintln!("FIXED {:?}",d.sketch_trim(s,c,[10.,0.]));state(&d,s);d.save(&dir().join("fixed-ends-after.solid")).unwrap();
}
#[test]fn later_tangency_at_geometric_touch(){
    let(mut d,s)=part();d.try_sketch_add(s,Outline::Circle{center:[0.,0.],radius:10.}).unwrap();let c=d.sketch_geometry(s).unwrap().curves[0].0;
    let l=line(&mut d,s,[-15.,10.],[15.,10.]);line(&mut d,s,[-15.,-10.],[15.,-10.]);
    eprintln!("GEOMETRIC {:?}",d.sketch_trim(s,c,[10.,0.]));state(&d,s);
    eprintln!("NEW TANGENT {:?}",d.sketch_constrain(s,Tangent(c,l)));state(&d,s);
}
#[test]fn converted_and_attached(){
    let mut d=Document::new();let body=d.add(ShapeKind::Box);d.set_shape(body,Shape::Box{width:80.,height:10.,depth:60.});
    let mut e=MeshEngine::new();let mesh=e.build(&d.tagged_solid_of(body).unwrap()).unwrap();let face=mesh.face_at([0.,5.,0.],[0.,1.,0.]).unwrap();let (n,g,p)=mesh.sketch_support(face as usize).unwrap();let frame=mesh.resolve_sketch_plane(&n,&g,p).unwrap();
    let edges=mesh.project_edges(&n,frame).unwrap();let s=d.add_sketch(p);d.attach_sketch(s,body,n,g,p,(frame.position,frame.rotation)).unwrap();
    let border=edges.iter().find(|x|x.boundary&&matches!(x.curve,Some(ProjectedCurve::Line{a,b}) if a[1]==30.&&b[1]==30.)).unwrap();
    let r=d.convert_edges(s,std::slice::from_ref(border),false).unwrap()[0];
    let ref_p=ends(&d,s,r).0;
    let at=d.sketch_geometry(s).unwrap().points.into_iter().find(|t|t.0==ref_p).unwrap().1;
    d.sketch_add_path(s,at,&[Segment::Line{to:[at[0]+5.,at[1]+4.]}],&[DrawRelation::Shared(0,ref_p)]).unwrap();
    let l=line(&mut d,s,[-24.,12.],[-24.,45.]);d.save(&dir().join("attached-window.solid")).unwrap();
    let text=d.to_json();let refused=d.sketch_trim(s,r,[-10.,30.]).unwrap_err();assert_eq!(text,d.to_json());eprintln!("REFERENCE RECEIPT {refused}");
    let pose=e.build(&d.sketch_plane_query(s).unwrap()).unwrap().sketch_geometry.clone().unwrap();let receipt=d.edit_on_part(s,Some(&pose),|d|d.sketch_trim(s,l,[-24.,39.])).unwrap();
    eprintln!("ATTACHED {receipt}");state(&d,s);
    let opened=Document::from_json(&d.to_json()).unwrap();assert_eq!(opened.to_json(),d.to_json());d.set_shape(body,Shape::Box{width:80.,height:10.,depth:72.});
    let q=e.build(&d.sketch_plane_query(s).unwrap()).unwrap().sketch_geometry.clone().unwrap();let pts=|pt|q.points.iter().find(|t|t.0==pt).unwrap().1;
    let end=ends(&d,s,l).1; eprintln!("MOVED end {:?} shared part point {:?}",pts(end),pts(ref_p));assert!((pts(end)[1]-36.).abs()<1e-6&&(pts(ref_p)[1]-36.).abs()<1e-6);
}
#[test]fn trim_during_the_final_display_build(){
    let mut d=Document::open(&dir().parent().unwrap().join("inputs/crates/model/tests/fixtures/by-hand-5/cap.solid")).unwrap();
    let s=d.sketches().next().unwrap().id;let l=line(&mut d,s,[300.,300.],[320.,300.]);line(&mut d,s,[310.,290.],[310.,315.]);
    let body=d.roots().into_iter().find(|i|i.is_body()&&i.visible).unwrap().id;
    d.save(&dir().join("rebuilding-before.solid")).unwrap();
    let jobs=|d:&Document,rev|Job{revision:rev,bodies:vec![(body,d.tagged_solid_of(body).unwrap())]};
    let(tx,rx)=mpsc::channel();let worker=DisplayWorker::new(move||{let _=tx.send(());});
    let hang=Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap());
    worker.submit(jobs(&d,1));let mut edited=false;
    loop{
        if worker.poll_retry()==Some((1,body)){
            let r=d.sketch_trim(s,l,[317.,300.]).unwrap();eprintln!("TRIM DURING ACTIVE EXACT BUILD {r}");edited=true;
            worker.submit(jobs(&d,2));
        }
        if let Some((built,last))=worker.poll(){
            if last{eprintln!("FINAL REVISION {}",built.revision);if built.revision==2 {
                let m=built.bodies[0].1.as_ref().unwrap();eprintln!("REBUILT volume {} exact {}",m.volume,m.exact);
                assert!(m.exact && (m.volume-85877.942336).abs()<1e-5);
                assert!(edited);break;
            }else if !edited{panic!("original exact build finished before the five-second CPU progress notice; overlap untested");}}
            continue;
        }
        assert!(worker.take_failure().is_none());rx.recv_timeout(hang).expect("waiting for active exact build or final revised body");
    }
}

