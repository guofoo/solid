//! Review CU, third read (scratch; copied into crates/model/tests for one run, then removed).
use solid_engine::{rotation, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, P3};
use solid_model::{Axis, Document, ItemId, PatternKind};
use std::{io::Write, sync::Arc, time::Duration};

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}
fn built(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
}

fn show(name:&str,out:Result<Arc<Mesh>,solid_engine::BuildError>,truth:f64){
 match out{Ok(m)=>{let v=m.shown_volume(0.);let why=m.approximation_reason().unwrap_or("-");
 let r=if m.exact{"exact"}else if why.contains("built as before"){"L3"}else if !m.finish_runs.is_empty(){"L2"}else{"L4"};
 eprintln!("ENDROW\t{name}\t{r}\t{truth}\t{}\t{}\t{}\t{:?}\t{}\t{why}",v.value,v.error,m.volume,v.readable(None),m.chamfer_unmeasured);},
 Err(e)=>eprintln!("ENDROW\t{name}\tfailed\t{truth}\t-\t-\t-\t-\t-\t{}",e.message)}
}
fn widths(){
 for a in [60f64,100.,120.,150.,170.,143.13010235415598,119.99,170.17,143.32,110.28,93.63]{
 for curved in [false,true]{
 let b=(180.-a).to_radians();let (x,y)=(20.+1.5*b.cos(),1.5*b.sin());
 let (x,y)=if a==170.17{(21.478,0.256)}else if a==143.32{(21.203,0.896)}else if a==110.28{(20.52,1.407)}else if a==93.63{(20.095,1.497)}else if a==119.99{(20.75f64,1.299f64)}else if a==143.13010235415598{(21.2,0.9)}else{(x,y)}; let w=(x-20.).hypot(y);let mut seg=vec![Segment::Line{to:[20.,0.]},Segment::Line{to:[x,y]}];
 if curved{seg.push(Segment::Arc{through:[x-5.+5./2f64.sqrt(),y+5./2f64.sqrt()],to:[x-5.,y+5.]});}
 seg.extend([Segment::Line{to:if curved{[x-5.,10.]}else{[x,10.]}},Segment::Line{to:[0.,10.]},Segment::Line{to:[0.,0.]}]);
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Path{start:[0.;2],segments:seg}).unwrap();let ex=d.extrude(sk,200.).unwrap();
 let stock=200.*(10.*x-(x-20.)*y/2.-if curved{5.*(10.-y)-25.*std::f64::consts::PI/4.}else{0.});
 eprintln!("BEGIN {w}");show(&format!("stock {a} {curved}"),built(&d,ex),stock);
 for s in [1.499,1.4999,1.49995,1.49999,1.5,1.50001,1.5001,1.501,1.51,1.55]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();
 let c=doc.chamfer(ex,s,vec![[20.,0.,5.]]).unwrap();
 let name=format!("{a} {curved} {s}");
 let truth=if s<=w+1e-12{stock-100.*s*s*y/w}else{-1.};
 eprintln!("BEGIN {w}");let built1=built(&doc,c);if !curved && s==1.5 {if let Ok(ref m)=built1{
 println!("DETAIL {a} {x} {y} {w} {:?} {:?}", m.shown_volume(0.),m.positions.iter().filter(|p|p[2]==0.&&p[0]>17.&&p[1]<2.).take(24).collect::<Vec<_>>());}}
 show(&name,built1,truth);

 if s==1.5&&!curved{let r=Document::from_json(&doc.to_json()).unwrap();eprintln!("BEGIN {w}");show(&format!("reopen {name}"),built(&r,c),truth);}
 }}}
}
fn band(file:&str){
 for line in std::fs::read_to_string(file).unwrap().lines(){
 let v:Vec<_>=line.split_whitespace().map(|x|x.parse::<f64>().unwrap()).collect();
 let (a,curved,h,l,w,s)=(v[0],v[1]>0.,v[2],v[3],v[4],v[5]);
 let b=(180.-a).to_radians();let (x,y)=(l+w*b.cos(),w*b.sin());
 let mut seg=vec![Segment::Line{to:[l,0.]},Segment::Line{to:[x,y]}];
 let dx=if a==90.{4.}else{0.};
 let adjustment=if curved{
 let r=5.;let ang=|deg:f64|{let u=deg.to_radians();[x+r*(u.cos()-30f64.to_radians().cos()),y+r*(u.sin()-0.5)]};
 let q=ang(90.);seg.push(Segment::Arc{through:ang(60.),to:q});
 seg.push(Segment::Line{to:[q[0],10.]});
 (x-q[0])*(10.-y)-r*r*(std::f64::consts::PI/6.-3f64.sqrt()/8.)
 }else{seg.push(Segment::Line{to:[x-dx,10.]});dx*(10.-y)/2.};
 seg.extend([Segment::Line{to:[0.,10.]},Segment::Line{to:[0.,0.]}]);
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Path{start:[0.;2],segments:seg}).unwrap();let ex=d.extrude(sk,h).unwrap();
 let stock=h*(10.*x-(x-l)*y/2.-adjustment);

 let m=built(&d,ex).unwrap();
 let p=[l,0.,h/2.];let ix=m.edge_at(p).unwrap();
 let c=d.chamfer(ex,s,vec![p]).unwrap();
 d.set_pick_names(c,vec![m.edge_name_at(ix as usize,p)]);
 let t=stock-h/2.*s.min(w).powi(2)*b.sin();
 eprintln!("BEGIN {w}");show(line,built(&d,c),t);
 }}
fn main(){
 let arg=std::env::args().nth(1).unwrap();
 if arg=="parts" {
 let input=std::fs::read_to_string(format!("{}/parts",std::env::var("S").unwrap())).unwrap();
 let paths=std::sync::Mutex::new(input.lines());
 let pass=|| {
 for _ in 0..=input.lines().count(){
 let Some(path)=paths.lock().unwrap().next() else {break};
 let d=match Document::open(std::path::Path::new(path)){Ok(d)=>d,Err(e)=>{eprintln!("OPEN {path} {e}");continue}};
 for item in d.roots().iter().filter(|i|i.is_body()){
 eprintln!("BEGIN -");show(&format!("{path} #{}",item.id),built(&d,item.id),-1.);
 }
 }
 };
 std::thread::scope(|scope|{scope.spawn(pass);pass();});
 }else if arg=="width"{widths()}else{band(&arg)}
}
