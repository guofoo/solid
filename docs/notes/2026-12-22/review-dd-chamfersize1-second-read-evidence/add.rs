#[test]fn short(){
 for len in [1.,2.]{
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);let h=len/2.;
 d.sketch_add(sk,Outline::Path{start:[-h,0.],segments:[[h,0.],[10.+h,10.],[10.+h,30.],[-10.-h,30.],[-10.-h,10.],[-h,0.]].map(|to|Segment::Line{to}).to_vec()}).unwrap();
 let x=d.extrude(sk,12.).unwrap();
 let pick=FacePick{point:[0.,20.,12.],normal:[0.,0.,1.]};
 let base=d.hole(x,4.,None,pick).unwrap();
 let t=12.*(500.+30.*len-4.*std::f64::consts::PI);
 for s in [0.04,1.,2.,3.,4.,6.]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();let c=doc.chamfer(base,s,vec![[0.,0.,12.]]).unwrap();
 let name=format!("short-{len}-{s}");save(&doc,&name);
 show(&name,built(&doc,c),t-0.5*s*s*(len+2.*s/3.));
 }
 }}
#[test]fn small(){
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Rect{center:[0.;2],size:[20.;2]}).unwrap();let x=d.extrude(sk,20.).unwrap();
 let c=d.chamfer(x,1.,vec![[10.,10.,10.]]).unwrap();let v=7990.;
 for (i,r) in [0.02,0.04,0.06,0.1].into_iter().enumerate(){
 let mut doc=Document::from_json(&d.to_json()).unwrap();let h=doc.hole(c,2.*r,None,FacePick{point:[0.,0.,20.],normal:[0.,0.,1.]}).unwrap();
 let name=format!("tiny-hole-{i}");save(&doc,&name);show(&name,built(&doc,h),v-20.*std::f64::consts::PI*r*r);
 }
}
