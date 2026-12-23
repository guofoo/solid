use super::*;
use solid_engine::{BoolMode, PatternStep,P3};
fn frame(pl:Plane,[x,y,z]:P3)->P3{match pl{Plane::Xy=>[x,y,z],Plane::Xz=>[x,z,-y],Plane::Yz=>[z,y,-x]}}
fn rotated(mut p:P3,axis:usize,a:f64)->P3{
 let (u,v)=((axis+1)%3,(axis+2)%3);
 let (s,c)=a.to_radians().sin_cos();
 (p[u],p[v])=(p[u]*c-p[v]*s,p[u]*s+p[v]*c);p
}
fn vec_at(axis:usize,x:f64)->P3{let mut r=[0.;3];r[axis]=x;r}
fn part(pl:Plane,upright:bool,skin:bool)->(Document,ItemId,Figures){
 let mut d=Document::new();
 let sk=d.add_sketch(pl);
 let (pts,h,s,p)=if upright{(vec![[20.,0.],[20.,1.5],[16.,10.],[0.,10.],[0.,0.]],200.,1.49999,[20.,0.,100.])}else{(vec![[30.,0.],[30.,6.],[15.,2.],[0.,6.],[0.,0.]],20.,1.999955,[15.,0.,0.])};
 d.sketch_add(sk,Outline::Path{start:[0.;2],segments:pts.iter().map(|&to|Segment::Line{to}).collect()}).unwrap();
 let ex=d.extrude(sk,h).unwrap();
 let mut f=if upright{contact::polygon(&[[0.,0.],[20.-s,0.],[20.,s],[20.,1.5],[16.,10.],[0.,10.]]).prism(h)}else{contact::wedge(&pts,s)};
 let stock=if skin{
 let q=[4.,3.5,h/2.];let dv=PI*0.25*h;
 for j in 0..3{f.c[j]=(f.c[j]*f.v-q[j]*dv)/(f.v-dv);}
 f.v-=dv; f.a+=PI*(h-0.5);
 d.hole(ex,1.,None,FacePick{point:frame(pl,[4.,3.5,h]),normal:frame(pl,[0.,0.,1.])}).unwrap()
 }else{ex};
 let c=d.chamfer(stock,s,vec![frame(pl,p)]).unwrap();
 f.c=frame(pl,f.c);
 (d,c,f)
}
fn placed(solid:Solid,position:P3,rotation:P3)->Solid{Solid::Placed{solid:Box::new(solid),position,rotation}}
fn union(a:Solid,b:Solid)->Solid{Solid::Boolean{mode:BoolMode::Union,a:Box::new(a),tools:vec![b]}}
#[test]
fn mechanism(){
for pl in [Plane::Yz]{for up in [false]{for skin in [false,true]{
 let (d,c,f)=part(pl,up,skin);
 let solid=d.tagged_solid_of(c).unwrap();
 for axis in 2..3{for angle in [37.]{for dir in 0..1{for gap in [2000.,19999.,20000.,20001.,30000.]{
 let r=vec_at(axis,angle);
 let a=placed(solid.clone(),[0.;3],r);
 let b=placed(solid.clone(),vec_at(dir,gap),r);
 let pat=Solid::Pattern{solid:Box::new(a.clone()),step:PatternStep::Linear(vec_at(dir,gap)),count:2};
 for (name,s) in [("single",b.clone()),("pattern",pat),("union",union(a,b))]{
 let mut hand=f;
 hand.c=rotated(f.c,axis,angle);
 if name=="single"{hand.c[dir]+=gap;}else if gap!=0.{
 hand.c[dir]+=gap/2.;hand.v*=2.;hand.a*=2.;
 if up&&gap==200.&&rotated(frame(pl,[0.,0.,1.]),axis,angle)[dir].abs()>0.999999{hand.a-=hand.v/200.;}
 }
 let k=format!("{pl:?}\t{up}\t{skin}\t{axis}\t{angle}\t{dir}\t{gap}\t{name}");
 match built(&s){
 Ok(m)=>{eprintln!("BOX {k} {:?} {} {}",m.positions.iter().fold([f32::INFINITY,f32::NEG_INFINITY],|b,p|[b[0].min(p[0]),b[1].max(p[0])]),m.positions.iter().filter(|p|p[0]<500.).count(),m.positions.len());let v=m.shown_volume(0.);let a=m.shown_area(0.);let (p,dc)=m.shown_centre(0.);
 eprintln!("DATA\t{k}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{dc}",if m.exact{"exact"}else{"about"},hand.v,v.value,v.error,hand.a,a.value,a.error,hand.c,p);},
 Err(e)=>eprintln!("DATA\t{k}\tfailed\t{}",e.message)
 }
 }
 }}}}
}}}
}
