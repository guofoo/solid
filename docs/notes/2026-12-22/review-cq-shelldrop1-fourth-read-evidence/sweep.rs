use solid_engine::*;
fn go(p:f64,dir:usize){
 let (x,y)=match dir{0=>(p,0.),1=>(0.,p),_=>(p,p)};
 eprintln!("BEGIN {dir} {p}");
 let a=Solid::Extrude{profile:Profile{outlines:vec![Outline::Circle{center:[x,y],radius:12.}]},height:20.,plane:Plane::Xy,both:false};
 let b=Solid::Chamfer{solid:Box::new(a),size:1.5,edges:vec![[x+12.,y,20.]]};
 let s=Solid::Shell{solid:Box::new(b),thickness:2.,open:vec![FacePick{point:[x,y,0.],normal:[0.,0.,-1.]}]};
 match MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>{
 let mut sections=vec![];
 for z in [0.,2.,18.,20.]{
 let area:f64=m.face_triangles().filter(|(_,t)|t.iter().all(|q|(q[2]-z).abs()<1e-5)).map(|(_,[a,b,c])|0.5*((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])).abs()).sum();sections.push(area);}
 let v=m.shown_volume(0.);let a=m.shown_area(0.);
 eprintln!("BOUNDS\t{dir}\t{p}\t{}\t{}\t{}\t{}",v.value,v.error,a.value,a.error);eprintln!("SW\t{dir}\t{p}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{sections:?}\t{:?}",m.exact,m.volume,m.area,v.error,a.error,shown_step(v.error),v.readable(None),m.approximation_reason());}
 Err(e)=>eprintln!("STOP {dir} {p} {}",e.message)}
}
#[test]fn sweep(){
for dir in 0..3{
for x in [100000.,120000.,130000.,131060.,131071.,131072.,131084.,140000.,150000.,175000.,200000.,225000.,250000.,262130.,262144.,262160.,275000.,300000.,350000.,400000.,450000.,500000.,524288.,550000.,600000.,700000.,800000.,900000.,1000000.] {go(x,dir);}
}
for p in [1.1e6,1.5e6,2e6,2097152.,2.5e6,3e6,3.5e6,4e6,4194291.,4194304.,4194317.,4.5e6,5e6,5.5e6,6e6,6.5e6,7e6,7.5e6,8e6,8388595.,8388607.,8388608.,8388609.,8388621.,8.5e6,9e6,9.5e6,1e7,1.1e7,1.2e7,1.5e7,1.6e7,16777216.,1.7e7,2e7,3e7,3.5e7]{go(p,0);}
}
