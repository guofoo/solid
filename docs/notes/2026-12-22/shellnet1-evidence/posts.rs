use solid_engine::*;
#[test]fn posts() {
for (x,y,c) in [(250000.,0.,1.5),(0.,200000.,1.5),(0.,225000.,1.5),(130000.,130000.,1.5),(0.,0.,2.),(0.,1000.,2.5),(0.,10000.,3.)].into_iter().chain([262144.,262160.,500000.,3500000.,4e6,1e7,2e7].into_iter().flat_map(|p|[(0.,p,1.5),(p,0.,1.5),(p,p,1.5)])){
eprintln!("BEGIN {x} {y} {c}");
let post=Solid::Extrude{profile:Profile{outlines:vec![Outline::Circle{center:[x,y],radius:12.}]},height:20.,plane:Plane::Xy,both:false};
let bevel=Solid::Chamfer{solid:Box::new(post),size:c,edges:vec![[x+12.,y,20.]]};
let s=Solid::Shell{solid:Box::new(bevel),thickness:2.,open:vec![FacePick{point:[x,y,0.],normal:[0.,0.,-1.]}]};
match MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)){
Ok(m)=>{
let b=m.shown_volume(0.);let a=m.shown_area(0.);
let zs=m.face_triangles().flat_map(|(_,t)|t).map(|p|((p[0]-x).hypot(p[1]-y),p[2])).collect::<Vec<_>>();
let mut resid=0f64;
for &(r,z) in &zs{
let tar=if z<18.1 && r<10.1{32.-c-2.*2f64.sqrt()}else{32.-c};
let e=(r+z-tar).abs()/2f64.sqrt();
resid=resid.max(e.min((r-10.).abs()).min((r-12.).abs()).min((z-20.).abs()).min((z-18.).abs()).min(z.abs()));
}
eprintln!("ROW\t{x}\t{y}\t{c}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{resid}\t{:?}",m.exact,m.volume,m.area,b.value,b.error,a.value,a.error,m.approximation_reason());}
Err(e)=>eprintln!("ERR\t{x}\t{y}\t{c}\t{}",e.message)}
}}
