use super::*;
use solid_model::CombineMode;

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

