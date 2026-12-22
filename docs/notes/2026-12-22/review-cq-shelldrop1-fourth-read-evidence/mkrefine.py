from pathlib import Path
import os,sys
d=Path(os.environ['D'])
s=(d/'sweep.rs').read_text().split('#[test]')[0]
s=s.replace('fn go(p:f64,dir:usize){','fn go(p:f64,dir:usize)->bool{').replace('use solid_engine::*;', 'use solid_engine::*;use solid_model::Document;')
a=s.index(' let a=Solid::Extrude')
b=s.index(' match MeshEngine')
s=s[:a]+''' let mut doc=Document::new();let sk=doc.add_sketch(Plane::Xy);
 doc.sketch_add(sk,Outline::Circle{center:[x,y],radius:12.}).unwrap();
 let p0=doc.extrude(sk,20.).unwrap();
 let p1=doc.chamfer(p0,1.5,vec![[x+12.,y,20.]]).unwrap();
 let p2=doc.shell(p1,2.,Some(FacePick{point:[x,y,0.],normal:[0.,0.,-1.]})).unwrap();
 let doc=Document::from_json(&doc.to_json()).unwrap();
 let miss=doc.sketch_miss(p2);
 let s=doc.tagged_solid_of(p2).unwrap();
'''+s[b:]
s=s.replace('volume(0.)','volume(miss)').replace('area(0.)','area(miss)')
s=s.replace('m.approximation_reason());}', '''m.approximation_reason());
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
 (v.value-3314.982917698135).abs()>v.error}''').replace('Err(e)=>eprintln!("STOP {dir} {p} {}",e.message)', 'Err(e)=>panic!("STOP {dir} {p} {}",e.message)')
s+='''#[test]fn refine(){
 let (mut a,mut b)=(LO,HI);
 for d in 0..=2{for p in [1e7, a, b]{go(p,d);}}
 while b-a>1.{let x=((a+b)*0.5f64).floor();if go(x,0){b=x;}else{a=x;}}
 eprintln!("CROSS {a} {b}");
 for p in [a-10.,a-1.,a,a+0.5,b,b+1.,b+10.]{go(p,0);}
 for (dir,p) in [MORE] {go(p,dir);}
}
'''.replace('LO',sys.argv[1]+'.').replace('HI',sys.argv[2]+'.').replace('MORE',sys.argv[3])
(d/'refine.rs').write_text(s)
