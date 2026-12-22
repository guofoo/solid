use solid_engine::*;use solid_model::Document;
fn go(p:f64,dir:usize)->bool{
 let (x,y)=match dir{0=>(p,0.),1=>(0.,p),_=>(p,p)};
 eprintln!("BEGIN {dir} {p}");
 let mut doc=Document::new();let sk=doc.add_sketch(Plane::Xy);
 doc.sketch_add(sk,Outline::Circle{center:[x,y],radius:12.}).unwrap();
 let p0=doc.extrude(sk,20.).unwrap();
 let p1=doc.chamfer(p0,1.5,vec![[x+12.,y,20.]]).unwrap();
 let p2=doc.shell(p1,2.,Some(FacePick{point:[x,y,0.],normal:[0.,0.,-1.]})).unwrap();
 let doc=Document::from_json(&doc.to_json()).unwrap();
 let miss=doc.sketch_miss(p2);
 let s=doc.tagged_solid_of(p2).unwrap();
 match MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>{
 let mut sections=vec![];
 for z in [0.,2.,18.,20.]{
 let area:f64=m.face_triangles().filter(|(_,t)|t.iter().all(|q|(q[2]-z).abs()<1e-5)).map(|(_,[a,b,c])|0.5*((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])).abs()).sum();sections.push(area);}
 let v=m.shown_volume(miss);let a=m.shown_area(miss);
 eprintln!("BOUNDS\t{dir}\t{p}\t{}\t{}\t{}\t{}",v.value,v.error,a.value,a.error);eprintln!("SW\t{dir}\t{p}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{sections:?}\t{:?}",m.exact,m.volume,m.area,v.error,a.error,shown_step(v.error),v.readable(None),m.approximation_reason());
 let mut z0=Vec::new();
 for (_,tri) in m.face_triangles(){
 let [a,b,c]=tri;
 let x=x+0.137;let y=y-0.133;
 let det=(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]); if det.abs()<1e-14{continue;}
 let u=((x-a[0])*(c[1]-a[1])-(y-a[1])*(c[0]-a[0]))/det;
 let w=((b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]))/det;
 if u>=0.&&w>=0.&&u+w<=1.{z0.push(a[2]+u*(b[2]-a[2])+w*(c[2]-a[2]));}
 }
 z0.sort_by(f64::total_cmp);
 eprintln!("HITS {dir} {p} {miss:?} {z0:?}");
 (v.value-3314.982917698135).abs()>v.error}
 Err(e)=>{eprintln!("STOP {dir} {p} {}",e.message); false}}
}
#[test]fn refine(){
 let (mut a,mut b)=(3500000.,4000000.);
 for d in 0..=2{for p in [1e7, a, b]{go(p,d);}}
 while b-a>1.{let x=((a+b)*0.5f64).floor();if go(x,0){b=x;}else{a=x;}}
 eprintln!("CROSS {a} {b}");
 for p in [a-10.,a-1.,a,a+0.5,b,b+1.,b+10.]{go(p,0);}
 for (dir,p) in [(0,131072.),(0,131073.),(0,131083.),(0,131084.),(0,140000.),(0,150000.),(0,250000.),(1,262130.),(1,262144.),(2,131084.),(0,35e6)] {go(p,dir);}
}
