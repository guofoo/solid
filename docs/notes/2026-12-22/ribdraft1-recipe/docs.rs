use super::*;
use solid_model::{Axis,CombineMode,PatternKind};

pub fn stock(d:&mut Document,s:Solid)->Option<ItemId>{
 let item=match s{
 Solid::Box{size:[width,height,depth]}=>{
 let b=d.add(ShapeKind::Box);
 d.set_shape(b,Shape::Box{width,height,depth});
 d.set_position(b,[0.;3]);b
 }
 Solid::Extrude{ref profile,plane,height,both}|Solid::DraftedExtrude{ref profile,plane,height,both,..}=>{
 let sk=d.add_sketch(plane);
 for outline in profile.outlines.clone(){
 match outline{
 Outline::Rect{center,size}=>{d.sketch_centre_rectangle(sk,center,size,None,false,&[]).ok()?;}
 _=>{d.sketch_add(sk,outline)?;}
 }}
 let ex=d.extrude(sk,height)?;
 if both {d.set_extrude(ex,height,true);}
 if let Solid::DraftedExtrude{draft,profile:_,plane:_,height:_,both:_}=s {d.set_extrude_draft(ex,draft).ok()?;}
 ex
 }
 Solid::Boolean{mode:BoolMode::Difference,a,tools}=>{
 let first=stock(d,*a)?;let mut v=vec![first];
 for solid in tools{v.push(stock(d,solid)?);}
 d.combine(CombineMode::Cut,&v)?
 }
 Solid::Shell{solid,open,thickness}=>{let child=stock(d,*solid)?;d.shell_faces(child,thickness,open)?}
 Solid::Chamfer{solid,edges,size}=>{let child=stock(d,*solid)?;d.chamfer(child,size,edges)?}
 Solid::Fillet{solid,edges,radius}=>{let child=stock(d,*solid)?;d.fillet(child,radius,edges)?}
 _=>unreachable!()
 };
 Some(item)
}

pub fn document(s:Solid)->Option<Solid>{
 let mut d=Document::new();
 let id=stock(&mut d,s)?;
 d.tagged_solid_of(id)
}

pub fn wrapped(kind:&str,wrap:&str,t:f64,n:usize)->(Solid,(f64,f64)){
 let mut d=Document::new();
 let slope=if kind=="draft"{0.03_f64}else{0.};
 let base=if kind=="box"{Solid::Box{size:[80.,60.,40.]}}else{
 let profile=Profile{outlines:vec![Outline::Rect{center:[0.;2],size:[80.,60.]}]};
 if kind=="draft"{Solid::DraftedExtrude{profile,plane:Plane::Xy,height:40.,both:false,draft:slope.atan().to_degrees()}}
 else{Solid::Extrude{profile,plane:Plane::Xy,height:40.,both:false}}
 };
 let mut id=stock(&mut d,base).unwrap();
 let z=if kind=="box"{-20.}else{0.};
 let caps=|x:f64|vec![FacePick{point:[x,0.,z],normal:[0.,0.,-1.]},FacePick{point:[x,0.,z+40.],normal:[0.,0.,1.]}];
 let mut x=0.;
 match wrap{
 "tag"=>(),
 "mirror"=>id=d.mirror(id,Plane3::Yz,0.,false).unwrap(),
 "pattern"=>id=d.pattern(id,PatternKind::Linear{axis:Axis::X,count:2,spacing:10.}).unwrap(),
 "placed"|"boolean"=>{
 if wrap=="placed"{x=7.;d.set_position(id,[x,0.,0.]);}
 let outer=stock(&mut d,Solid::Box{size:[150.;3]}).unwrap();
 id=d.combine(CombineMode::Intersect,&[id,outer]).unwrap();
 }
 "chamfer"=>id=d.chamfer(id,1.,vec![[40.-20.*slope,30.-20.*slope,z+20.]]).unwrap(),
 "shell"=>{id=d.shell_faces(id,12.,caps(0.)).unwrap(); x=34.;}
 _=>unreachable!()
 }
 let sh=d.shell_faces(id,t,caps(x)[..n].to_vec()).unwrap();
 let s=d.tagged_solid_of(sh).unwrap();
 let w=if wrap=="pattern"{90.}else{80.};
 let side=slope.hypot(1.);
 let bevel=(1.+2.*slope*slope).sqrt();
 let layer=|u:f64,h:f64|{
 let a=w-2.*u*side;
 let b=60.-2.*u*side;
 let c=if wrap=="chamfer"{(bevel/side-u*(2.*side-2_f64.sqrt()*bevel)).max(0.)}else{0.};
 let r=slope*h;
 let loss=c*c/2.;
 let v=h*(a*b-(a+b)*r+4.*r*r/3.-loss);
 let area=h*(2.*side*(a+b-2.*r-c)+2_f64.sqrt()*bevel*c);
 (v,area,a*b-loss,(a-2.*r)*(b-2.*r)-loss)
 };
 let ring=|u:f64|{
 let h=40.-(2-n)as f64*u;
 let(v,a,start,end)=layer(u,h);
 if wrap!="shell"{return(v,a,start,end)}
 let (iv,ia,is,ie)=layer(12.-u,h);
 (v-iv,a+ia,start-is,end-ie)
 };
 let (v,a,b,f)=ring(0.);
 let (iv,ia,ib,ifront)=ring(t);
 (s,(v-iv,a+ia+b-ib+f+if n==1{ifront}else{-ifront}))
}
