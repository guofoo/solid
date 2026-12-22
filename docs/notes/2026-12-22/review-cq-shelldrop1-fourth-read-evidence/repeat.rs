use solid_engine::*;
use solid_model::{Document,Shape,ShapeKind};
fn measure(key:&str,s:Solid){
 let mut eng=MeshEngine::new();
 let m=match eng.build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>m,Err(e)=>{eprintln!("ERR\t{key}\t{}",e.message);return}
 };
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,ce)=m.shown_centre(0.);let dims=m.shown_size(0.);
 let mut values=vec![];
 for (i,b) in [v,a,Bounded{value:c[0],error:ce},Bounded{value:c[1],error:ce},Bounded{value:c[2],error:ce}].into_iter().enumerate(){
 let txt=match b.readable(if i<2{None}else{Some(dims[i-2].value)}){Some(v)=>format!("{v:.3}"),None=>"NA".into()};
 values.push(format!("{}\t{}",txt,shown_step(b.error)));
 }
 eprintln!("BUILT\t{key}\t{}\t{:.12}\t{:.12}\t{:?}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.centre,values.join("\t"),m.approximation_reason(),dims.map(|d|d.value));
}
#[test]fn wide(){
 for p in [0.,1e7,2e7,3.5e7,3.52e7,3.6e7,5e7,1e8,3.51e7,3.53e7,6e7,9e7,1.1e8,1.5e8,1.6e8,2e8,3e8,5e8,8e8,1e9,1.1e9,1.2e9,1.5e9,2e9]{for t in [4.,8.]{
 let key=format!("wide_{p}_{t}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size:[128.,96.]}).is_none(){eprintln!("ERR\t{key}\tsketch rejected");continue;}
 let ex=d.extrude(sk,64.).unwrap();
 let shell=d.shell(ex,t,Some(FacePick{point:[p,0.,64.],normal:[0.,0.,1.]})).unwrap();
 let data=d.to_json();let d=Document::from_json(&data).unwrap();
 let s=d.tagged_solid_of(shell).unwrap();
 measure(&key,s);
 }}
}
#[test]fn saved(){
 eprintln!("BEGIN saved");
 let d=Document::open(std::path::Path::new(concat!(env!("B"),"/wide_wide_trial.solid.unchecked"))).unwrap();
 let s=d.tagged_solid_of(d.items().last().unwrap().id).unwrap();
 let m=MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)).unwrap();
 for z in [0.,8.,64.]{
 let area:f64=m.face_triangles().filter(|(_,t)| t.iter().all(|p|(p[2]-z).abs()<1e-5)).map(|(_,[a,b,c])|((b[0]-a[0])*(c[1]-a[1])-(c[0]-a[0])*(b[1]-a[1])).abs()*0.5).sum();
 eprintln!("SECTION {z} {area}");}
 let mut file=StepFile::default();
 eprintln!("BEGIN STEP");
 let result=file.add("Wide",&s,[0.;3],[0.;3]); eprintln!("STEP {result:?}"); if result.is_ok(){eprintln!("STEP bytes {:?}",file.finish().map(|v|v.len()));}
 measure("saved",s);
}
#[test]fn farfil(){
 for p in [0.,1e6,1e7,3.6e7]{
 let key=format!("farfil_{p}_true");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size:[20.,24.]}).is_none(){eprintln!("ERR\t{key}\tsketch rejected");continue;}
 let ex=d.extrude(sk,12.).unwrap();
 let fil=d.fillet(ex,2.,vec![[p-10.,0.,12.]]).unwrap();
 let shell=d.shell(fil,1.,Some(FacePick{point:[p+2.,12.,8.],normal:[0.,1.,0.]})).unwrap();
 measure(&key,d.tagged_solid_of(shell).unwrap());
 }
}
#[test]fn caps(){
 for (w,h,l,t,r) in [(20.,12.,24.,1.,2.),(128.,64.,96.,8.,16.)]{
 for p in [0.,1e6,1e7,3.5e7,3.6e7,5e7,3.52e7,1e8,1.1e8,-3.6e7]{
 for ax in [0,1]{
 let key=format!("caps_{w}_{p}_{ax}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 let (size,edge,pick)=if ax==1{([w,l],[p-w/2.,0.,h],FacePick{point:[p, l/2.,h/2.],normal:[0.,1.,0.]})}
 else{([l,w],[p,-w/2.,h],FacePick{point:[p+l/2.,0.,h/2.],normal:[1.,0.,0.]})};
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size}).is_none(){eprintln!("ERR\t{key}\tsketch rejected");continue;}
 let ex=d.extrude(sk,h).unwrap();
 let fil=d.fillet(ex,r,vec![edge]).unwrap();
 let shell=d.shell(fil,t,Some(pick)).unwrap();
 let d=Document::from_json(&d.to_json()).unwrap();
 let s=d.tagged_solid_of(shell).unwrap();let miss=d.sketch_miss(shell);measure(&key,s);
}}}}
#[test]fn profiles(){
 for p in [0.,1e6,1e7,3.5e7,3.52e7,3.6e7,5e7,1e8]{for width in [20.,100.]{
 let key=format!("profile_{p}_{width}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 if d.sketch_add(sk,Outline::Rect{center:[p,0.],size:[width,24.]}).is_none(){eprintln!("ERR\t{key}\tsketch");continue;}
 let Some(ex)=d.extrude(sk,12.) else{eprintln!("ERR\t{key}\textrude");continue;};
 let Some(shell)=d.shell(ex,1.,Some(FacePick{point:[p,0.,12.],normal:[0.,0.,1.]})) else{eprintln!("ERR\t{key}\tshell");continue;};
 let s=d.tagged_solid_of(shell).unwrap();eprintln!("STOCK {s:?}");
 measure(&key,s);
 }}
}
#[test]fn placed(){
 for p in [1e6,1e7,3.6e7,5e7,1e8] {for fillet in [false,true] {
 let key=format!("placed_{p}_{fillet}");eprintln!("BEGIN {key}");
 let a=Solid::Box{size:[20.,24.,12.]};
 let b=if fillet{Solid::Fillet{solid:Box::new(a),radius:2.,edges:vec![[-10.,0.,6.]]}}else{a};
 let x=Solid::Placed{solid:Box::new(b),position:[p,0.,0.],rotation:[0.;3]};
 let shell=Solid::Shell{solid:Box::new(x),thickness:1.,open:vec![FacePick{point:[p+2.,12.,2.],normal:[0.,1.,0.]}]};
 measure(&key,shell);
 }}
}
