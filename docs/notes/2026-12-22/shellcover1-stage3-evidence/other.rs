use solid_model::{Document,Kind,Axis,PatternKind};
use solid_engine::*;
use std::f64::consts::{PI,SQRT_2};
fn main(){
 let x=1e7;
 for k in ["stock","Hole","Chamfer","Rib","Pattern"]{
 let mut d=Document::new();
 let sk=d.add_sketch(Plane::Xy);
 d.sketch_add(sk,Outline::Rect{center:[x,0.],size:[20.,24.]}).unwrap();
 let ex=d.extrude(sk,12.).unwrap();
 let id=d.fillet(ex,2.,vec![[x-10.,0.,12.]]).unwrap();
 let ar=240.-(4.-PI);let v=24.*ar;let a=2.*ar+24.*(64.-4.+PI);
 let (id,hv,ha)=match k{
 "Hole"=>(d.hole(id,4.,None,FacePick{point:[x,0.,12.],normal:[0.,0.,1.]}).unwrap(),v-48.*PI,a+40.*PI),
 "Chamfer"=>(d.chamfer(id,1.,vec![[x+10.,0.,12.]]).unwrap(),v-12.,a+24.*(SQRT_2-2.)-1.),
 "Rib"=>{let sk=d.add_sketch_placed(Plane::Xz,[x,0.,0.],[0.;3]).unwrap();
 d.sketch_add_path(sk,[-3.,-12.],&[Segment::Line{to:[-3.,-16.]},Segment::Line{to:[3.,-16.]},Segment::Line{to:[3.,-12.]}],&[]).unwrap();
 let id=d.commit_built_section(d.revision(),&Kind::Rib{source:id,sketch:sk,thickness:2.,flipped:false}).unwrap();
 (id,v+48.,a+64.)},
 "Pattern"=>{let id=d.pattern(id,PatternKind::Linear{axis:Axis::X,spacing:40.,count:2}).unwrap();d.set_whole_body(id,true);(id,2.*v,2.*a)},
 _=>(id,v,a)};
 let d=Document::from_json(&d.to_json()).unwrap();
 for (mode,mut e) in [("final",MeshEngine::new()),("tri",MeshEngine::mesh_only())]{
 match e.build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(120)){
 Ok(m)=>{let miss=d.sketch_miss(id);let v=m.shown_volume(miss);let a=m.shown_area(miss);
 println!("{k}\t{mode}\t{}\t{hv}\t{ha}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}",m.exact,m.volume,m.area,v.value,v.error,(v.value-hv).abs()<=v.error,a.value,a.error,(a.value-ha).abs()<=a.error,m.approximation_reason())},
 Err(e)=>println!("{k}\t{mode}\trefused\t{}",e.message)
 }}
 }}
