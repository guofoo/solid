// Arc in a sketch, a bore through the sketch, or a bore across a
// chamfered cylinder. These are whole-skin stocks by construction.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tangent { ArcDip, Bore, Rim }

impl Tangent{
fn cut(self)->(Document,ItemId,Figures){
match self{
 Self::Rim=>contact::rim(-1e-5),
 _=>contact::dip(self==Self::Bore,-1e-5),
}
}
}

#[test]
fn tangent_motions(){
let mut rows=Rows::new();
for shape in [Tangent::ArcDip,Tangent::Bore,Tangent::Rim]{
let rim=shape==Tangent::Rim;
let s:f64=1.99999;
let heights=if rim{[-10.;3]}else{[0.;3]};
for (i,plane) in [Plane3::Yz,Plane3::Xz,Plane3::Xy].into_iter().enumerate(){
for offset in [-100.,heights[i]]{for keep in [false,true]{
let (mut d,id,mut f)=shape.cut();
let root=d.mirror_with_mode(id,plane,offset,keep,true).unwrap();
if keep{
 let shared=if offset!=heights[i]{0.}else if rim{[0.,100.*PI,0.][i]}else{
 let section=if shape==Tangent::Bore{300.-4.*PI}else{
 let r:f64=241./8.;
 180.-(r*r*(15./r).asin()-15.*(r-4.))
 };
 let side=if shape==Tangent::Bore{10.}else{6.};
 [side*20.-s*s/2.,30.*(20.-s),section-30.*s][i]
 };
 f.c[i]=offset;f.v*=2.;f.a=2.*(f.a-shared);
}else{f.c[i]=2.*offset-f.c[i];}
rows.check(format!("{shape:?} mirror {i} {offset} {keep}"),d,root,f,false);
}}
}
for mode in ["linear","circular","union"]{for apart in [false,true]{
 let (mut d,id,mut f)=shape.cut();
 let (axis,i)=if rim{(Axis::Y,1)}else{(Axis::Z,2)};
 let spacing=if apart{2000.}else if mode=="union"{20.}else{10.};
 let root=match mode{
 "linear"=>pattern(&mut d,id,PatternKind::Linear{axis,spacing,count:2}),
 "circular"=>{
 let center=if apart{[-100.,0.,0.]}else if rim{[0.;3]}else{[15.,0.,10.]};
 pattern(&mut d,id,PatternKind::Circular{axis:Axis::Y,center,angle:360.,count:2})
 }
 _=>{let other=d.duplicate(&[id])[0];d.set_position(other,vec_at(i,spacing));d.combine(CombineMode::Union,&[id,other]).unwrap()}
 };
 let section=if rim{100.*PI}else{(f.v+15.*s*s)/20.};
 if apart{
 if mode=="circular"{f.c[0]=-100.;f.c[2]=0.;}else{f.c[i]+=spacing/2.;}
 f.a*=2.;f.v*=2.;
 }else if mode=="union"{
 let shared=if rim{PI*(10.-s).powi(2)}else{section-30.*s};
 f.v*=2.;f.a=2.*(f.a-shared);f.c[i]+=10.;
 }else if rim{
 // A half turn about Y reproduces the cylinder and bore.
 // In axial overlap the upper cylinder fills the lower bore
 // and chamfer. Add ten millimetres below the upper cylinder.
 if mode=="linear"{
 let dv=section*10.;
 f.c[1]=((f.c[1]+10.)*f.v-5.*dv)/(f.v+dv);
 f.v+=dv;f.a+=200.*PI;
 }
 }else{
 let dv=15.*s*s;
 let v=section*20.;
 let a=f.a-30.*s*(2f64.sqrt()-2.)+s*s;
 let y=(f.c[1]*f.v+dv*s/3.)/v;
 if mode=="linear"{
 f.c[1]=(f.c[1]*f.v+y*v/2.)/(f.v+v/2.);
 f.c[2]=(f.c[2]*f.v+25.*v/2.)/(f.v+v/2.);
 f.v+=v/2.;f.a+=(a-2.*section)/2.;
 }else{
 // Through-bores coincide after the turn about y.
 f=Figures{v,a,c:[15.,y,10.]};
 }
 }
 rows.check(format!("{shape:?} {mode} {apart}"),d,root,f,false);
}}
}
rows.finish();
}
