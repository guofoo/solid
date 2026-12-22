use super::*;
pub fn probe(){
 for kind in ["box","straight","draft"]{
 let slope=if kind=="draft"{0.03_f64}else{0.};
 let z=if kind=="box"{-20.}else{0.};
 let base=if kind=="box"{Solid::Box{size:[80.,60.,40.]}}else{
 let profile=Profile{outlines:vec![Outline::Rect{center:[0.;2],size:[80.,60.]}]};
 if kind=="draft"{Solid::DraftedExtrude{profile,plane:Plane::Xy,height:40.,both:false,draft:slope.atan().to_degrees()}}
 else{Solid::Extrude{profile,plane:Plane::Xy,height:40.,both:false}}
 };
 for t in [0.5,1.,2.,5.]{for n in [1,2]{
 let mut d=Document::new();
 let source=docs::stock(&mut d,base.clone()).unwrap();
 let sketch=d.add_sketch(Plane::Xz);
 d.sketch_add_path(sketch,[-10.,-z-40.],&[[-10.,-z-52.],[10.,-z-52.],[10.,-z-40.]].map(|to|Segment::Line{to}),&[]).unwrap();
 let r=d.commit_built_section(d.revision(),&solid_model::Kind::Rib{source,sketch,thickness:12.,flipped:false}).unwrap();
 let sh=d.shell_faces(r,t,vec![FacePick{point:[0.,0.,z],normal:[0.,0.,-1.]},FacePick{point:[0.,0.,z+52.],normal:[0.,0.,1.]}][..n].to_vec()).unwrap();
 let section=|u:f64|{
 let side=slope.hypot(1.);
 let a=80.-2.*u*side;let b=60.-2.*u*side;
 let h=40.-u;let s=h*slope;let (w,l)=(20.-2.*u,12.-2.*u);let h2=if n==2{12.+u}else{12.};
 let v=h*(a*b-(a+b)*s+4.*s*s/3.)+w*l*h2;
 let area=2.*side*h*(a+b-2.*s)+a*b+(a-2.*s)*(b-2.*s)+2.*(w+l)*h2;
 (v,area,a*b+if n==2{w*l}else{0.})
 };
 let (v,a,_)=section(0.);let (iv,ia,hole)=section(t);
 run(&format!("wrap:rib:{kind}:{t}:{n}"),&d.tagged_solid_of(sh).unwrap(),(v-iv,a+ia-2.*hole),"012");
 }}
 }
}
