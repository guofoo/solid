
fn inspect(name:&str, solid:Solid, miss:f64, rho:f64, world:[[f64;4];3], truth:f64) {
 use std::{sync::mpsc,time::Duration};
 let timeout=Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
 let (s,r)=mpsc::channel();let worker=DisplayWorker::new(move||{let _=s.send(());});
 worker.submit(Job{revision:1,bodies:vec![(1,solid)]});
 loop {
 if let Some((res,last))=worker.poll(){if !last{continue} for (_,m) in res.bodies {match m {
 Ok(m)=>{let v=m.shown_volume(miss);let a=m.shown_area(miss);let(c,e)=m.shown_centre(miss);
 let q=|key:&str,value:f64,error:f64| {
 println!("Q\t{name}\t{key}\t{value:.17e}\t{error:.17e}\t{}\t{:.8e}\t{}\t{truth:.16e}",chars(Bounded{value,error}),shown_step(error),m.exact);};
 q("v",v.value,v.error);q("area",a.value,a.error);
 let g=v.value/1000.*rho;let kg=g>1000.;let scale=if kg{1000.}else{1.};
 q(if kg{"mass-kg"}else{"mass-g"},g/scale,v.error/1000.*rho.abs()/scale);
 for (k,row) in ["x","y","z"].iter().zip(world.iter()){q(k,row[0]*c[0]+row[1]*c[1]+row[2]*c[2]+row[3],e);}
 for (ix,_) in m.face_info.iter().enumerate(){if let Some(b)=m.shown_face_area(ix as u32,miss){q(&format!("face{ix}"),b.value,b.error);}}
 },Err(e)=>println!("ERR\t{name}\t{}",e.message)}} break}
 if let Some(f)=worker.take_failure(){println!("ERR\t{name}\t{f}");break}
 if r.recv_timeout(timeout).is_err(){println!("ERR\t{name}\tfinal worker timeout");break}
 }
}
fn main(){let args:Vec<String>=std::env::args().collect();
 if args[1]=="author" {
 for (what,solid,v,_) in rows(){inspect(&format!("E/{what}"),solid.clone(),0.,1.,IDENTITY_PLACEMENT,v);
 inspect(&format!("E/{what}, a million out"),Solid::Placed{solid:Box::new(solid),position:[1e6,0.,0.],rotation:[0.;3]},0.,1.,IDENTITY_PLACEMENT,v);}
 for d in [1e-3,1e-5,1e-7]{let r=20.;let s=r+d;inspect(&format!("E/a frustum of radii 20 and 20 + {d:e}, 40 high"),Solid::Cylinder{radius:r,top_radius:s,height:40.},0.,1.,IDENTITY_PLACEMENT,PI*40./3.*(r*r+r*s+s*s));}
 }else{
 for rec in std::fs::read_to_string(&args[1]).unwrap().lines(){
 let f:Vec<_>=rec.split('\t').collect();let doc=Document::open(Path::new(f[1])).unwrap();
 let ids:Vec<u64>=if f[2]=="-" {doc.roots().into_iter().filter(|i|i.is_body()).map(|i|i.id).collect()}else{vec![f[2].parse().unwrap()]};let multi=ids.len()>1;
 for id in ids{let name=if multi{format!("{}#{id}",f[0])}else{f[0].to_string()};
 match doc.tagged_solid_of(id){Ok(s)=>inspect(&name,s,doc.sketch_miss(id),doc.item(id).unwrap().density,doc.world_matrix(id),f[3].parse().unwrap_or(f64::NAN)),Err(e)=>println!("ERR\t{name}\t{:?}",e)}}
 }}
}
