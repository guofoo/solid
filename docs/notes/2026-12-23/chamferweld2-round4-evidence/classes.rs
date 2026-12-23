//! Rigid motions of a weld. Integrate the stock once by hand and move
//! its mass and centre independently of the engine's final frame.
use super::*;
use solid_engine::P3;

fn frame(pl:Plane,[x,y,z]:P3)->P3{match pl{Plane::Xy=>[x,y,z],Plane::Xz=>[x,z,-y],Plane::Yz=>[z,y,-x]}}
fn rotated(mut p:P3,axis:usize,a:f64)->P3{
 let (u,v)=((axis+1)%3,(axis+2)%3);
 let (s,c)=a.to_radians().sin_cos();
 (p[u],p[v])=(p[u]*c-p[v]*s,p[u]*s+p[v]*c);p
}
fn vec_at(axis:usize,x:f64)->P3{let mut r=[0.;3];r[axis]=x;r}

#[derive(Clone,Copy,Debug,PartialEq)]
enum StockKind{Upright,V,Square,Trap,Slant}
use StockKind::*;
const STOCKS:[StockKind;5]=[Upright,V,Square,Trap,Slant];

struct Part{
d:Document,
id:ItemId,
hand:Figures,
stock:Figures,
h:f64,
s:f64,
length:f64,
left:f64,
}
fn part(pl:Plane,kind:StockKind,skin:bool)->Part{
 let mut d=Document::new();
 let sk=d.add_sketch(pl);
 let pts=match kind{
 Upright=>vec![[20.,0.],[20.,1.5],[16.,10.],[0.,10.],[0.,0.]],
 V=>vec![[30.,0.],[30.,6.],[15.,2.],[0.,6.],[0.,0.]],
 Square=>vec![[30.,0.],[30.,6.],[18.,6.],[18.,2.],[12.,2.],[12.,6.],[0.,6.],[0.,0.]],
 Trap=>vec![[30.,0.],[30.,6.],[20.,6.],[17.,2.],[13.,2.],[10.,6.],[0.,6.],[0.,0.]],
 Slant=>vec![[30.,0.],[30.,6.],[2./15_f64.to_radians().tan(),2.],[0.,0.]],
 };
 let (h,s,p)=if kind==Upright{(200.,1.49999,[20.,0.,100.])}else{(20.,1.999955,[15.,0.,0.])};
 d.sketch_add(sk,Outline::Path{start:[0.;2],segments:pts.iter().map(|&to|Segment::Line{to}).collect()}).unwrap();
 let ex=d.extrude(sk,h).unwrap();
 let mut stock=contact::polygon(&pts).prism(h);
 let mut hand=if kind==Upright{contact::polygon(&[[0.,0.],[20.-s,0.],[20.,s],[20.,1.5],[16.,10.],[0.,10.]]).prism(h)}else{contact::wedge(&pts,s)};
 // The extra loop on the bottom face precludes a single clipped polygon.
 let base=if skin{
 let x=if kind==Slant{26.}else{4.};
 let q=[x,3.5,h/2.];let dv=PI*0.25*h;
 for f in [&mut stock,&mut hand]{
 f.c=std::array::from_fn(|j|(f.c[j]*f.v-q[j]*dv)/(f.v-dv));
 f.v-=dv; f.a+=PI*(h-0.5);
 }
 d.hole(ex,1.,None,FacePick{point:frame(pl,[x,3.5,h]),normal:frame(pl,[0.,0.,1.])}).unwrap()
 }else{ex};
 let id=d.chamfer(base,s,vec![frame(pl,p)]).unwrap();
 hand.c=frame(pl,hand.c);
 Part{d,id,hand,stock,h,s,length:pts[0][0],left:pts[pts.len()-2][1]}
}

struct Rows{
 dir:TempPlace,
 misses:Vec<String>,
 count:usize,
}
impl Rows{
fn new()->Self{Self{dir:TempPlace::new("motion"),misses:vec![],count:0}}
fn check(&mut self,name:String,mut d:Document,id:ItemId,hand:Figures,single:bool){
 let path=self.dir.join("posed.solid");
 let mut first=None;
 for pass in ["built","open"]{
 if pass=="open"{d.save(&path).unwrap();d=Document::open(&path).unwrap();}
 let mut solid=d.tagged_solid_of(id).unwrap();
 // The root's pose belongs to the view. Exercise the same Place
 // as when the root is an input of another feature.
 if single{let item=d.item(id).unwrap();solid=Solid::Placed{solid:Box::new(solid),position:item.position,rotation:item.rotation};}
 let mesh=built(&solid);
 let key=format!("{name} {pass}");
 self.count+=1;
 let m=match mesh{Ok(m)=>m,Err(e)=>{self.misses.push(format!("{key} refused {}",e.message)); continue;}};
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let (p,dc)=m.shown_centre(0.);
 if let Some(before)=first.replace(m.exact){assert_eq!(before,m.exact,"{key}");}
 if (v.value-hand.v).abs()>v.error || (a.value-hand.a).abs()>a.error || (0..3).any(|i|(p[i]-hand.c[i]).abs()>dc){
 self.misses.push(format!("{key} hand {hand:?} got {v:?} {a:?} {p:?} +/- {dc}, exact {}",m.exact));
 }
 }
}
fn finish(self){
assert!(self.misses.is_empty(),"{} of {} outside, first {:?}",self.misses.len(), self.count,self.misses.first());
}
}
#[test]
fn moves_and_copies(){
 let mut rows=Rows::new();
 for pl in [Plane::Xy,Plane::Xz,Plane::Yz]{for kind in STOCKS{
 if pl!=Plane::Xy && !matches!(kind,Upright|V){continue;}
 for skin in [false,true]{
 for axis in 0..3{for angle in [0.,90.,37.]{
 if angle==0. && axis!=0{continue;}
 let normal=rotated(frame(pl,[0.,0.,1.]),axis,angle);
 for (dir,along) in [Axis::X,Axis::Y,Axis::Z].into_iter().enumerate(){for gap in [0.,200.,2000.,20000.]{
 if gap==0. && dir!=0{continue;}
 for name in ["single","pattern","union"]{
 if gap==0. && name!="single"{continue;}
 let Part{d:mut doc,id,hand,..}=part(pl,kind,skin);
 let mut f=hand;
 f.c=rotated(f.c,axis,angle);
 let r=vec_at(axis,angle);
 let root=match name{
 "single"=>{doc.set_position(id,vec_at(dir,gap));id}
 "pattern"=>{let pat=doc.pattern(id,PatternKind::Linear{axis:along,spacing:gap,count:2}).unwrap();doc.set_whole_body(pat,true);pat}
 _=>{let other=doc.duplicate(&[id])[0];doc.set_rotation(other,r);doc.set_position(other,vec_at(dir,gap));doc.combine(CombineMode::Union,&[id,other]).unwrap()}
 };
 doc.set_rotation(id,r);
 if name=="single"{f.c[dir]+=gap;}else{
 f.c[dir]+=gap/2.;f.v*=2.;f.a*=2.;
 if kind==Upright&&gap==200.&&normal[dir].abs()>0.999999{f.a-=f.v/200.;}
 }
 rows.check(format!("{pl:?} {kind:?} {skin} {axis} {angle} {dir} {gap} {name}"),doc,root,f,name=="single");
 }
 }}}}
 }}}
 rows.finish();
}
fn pattern(d:&mut Document,id:ItemId,step:PatternKind)->ItemId{
let pat=d.pattern(id,step).unwrap();
d.set_whole_body(pat,true);
pat
}

#[test]
fn intersections(){
 let mut rows=Rows::new();
 for kind in STOCKS{
 for skin in [false,true]{
 for (i,plane) in [Plane3::Yz,Plane3::Xz,Plane3::Xy].into_iter().enumerate(){
 for offset in [-10.,0.]{for keep in [false,true]{
 let Part{mut d,id,hand:mut f,h,s,length,left,stock}=part(Plane::Xy,kind,skin);
 let root=d.mirror_with_mode(id,plane,offset,keep,true).unwrap();
 if keep{
 let shared=if offset!=0.{0.}else if kind==Upright{[left*h,(length-s)*h,f.v/h][i]}else if kind!=Slant{[left*h-s*s/2.,length*(h-s),stock.v/h-length*s][i]}else{
 // The inclined end meets x=0 on a line. On z=0 the
 // removed footprint stops at x=y cot(15°).
 [0.,length*(h-s),stock.v/h-length*s+s*s/2./15_f64.to_radians().tan()][i]
 };
 f.c[i]=offset;f.v*=2.;f.a=2.*(f.a-shared);
 }else{f.c[i]=2.*offset-f.c[i];}
 rows.check(format!("{kind:?} {skin} mirror {i} {offset} {keep}"),d,root,f,false);
 }}
 }
 for mode in ["linear","circular","union"]{for apart in [false,true]{
 if mode=="circular"&&!apart&&kind==Slant{continue;}
 let Part{mut d,id,hand:mut f,h,length,stock,s,..}=part(Plane::Xy,kind,skin);
 let root=match mode{
 "linear"=>{
 let spacing=if apart{2000.}else{h/2.};
 if apart{f.c[2]+=spacing/2.;f.v*=2.;f.a*=2.;}
 else{
 // Overlap fills the second bevel. Add a half height of prism.
 let extension=if kind==Upright{f}else{stock};
 let dv=extension.v/2.;
 for i in 0..3{
 let c=if i==2{1.25*h}else{extension.c[i]};
 f.c[i]=(f.v*f.c[i]+dv*c)/(f.v+dv);
 }
 f.v+=dv;
 f.a+=(extension.a-2.*extension.v/h)/2.;
 }
 pattern(&mut d,id,PatternKind::Linear{axis:Axis::Z,spacing,count:2})
 }
 "circular"=>{
 let (axis,center)=if apart{
 f.v*=2.;f.a*=2.;f.c[1]=-100.;f.c[2]=h/2.;
 (Axis::X,[0.,-100.,h/2.])
 }else if kind==Upright{
 // Half-turn about the centre of the common 16 x 10
 // rectangle. Each copy fills the other's bore.
 if skin{f.v+=PI*h/4.;f.a-=PI*(h-0.5);}
 f.v=2.*f.v-160.*h;
 f.a=2.*f.a-2.*160.-(2.*16.+2.*10.)*h;
 f.c=[8.,5.,h/2.];
 (Axis::Z,[8.,5.,0.])
 }else{
 // The footprint is symmetric. Opposite ends fill both
 // bevels and the bores, leaving the original prism.
 f=stock;
 if skin{
 let dv=PI*h/4.;
 f.c[1]=(f.c[1]*f.v+3.5*dv)/(f.v+dv);
 f.c[0]=length/2.;f.v+=dv;f.a-=PI*(h-0.5);
 }
 (Axis::Y,[length/2.,0.,h/2.])
 };
 pattern(&mut d,id,PatternKind::Circular{axis,center,angle:360.,count:2})
 }
 _=>{
 let spacing=if apart{2000.}else{h};
 let other=d.duplicate(&[id])[0];d.set_position(other,[0.,0.,spacing]);
 let shared=if apart{0.}else if kind==Upright{f.v/h}else{
 stock.v/h-length*s+if kind==Slant{s*s/2./15_f64.to_radians().tan()}else{0.}
 };
 f.v*=2.;f.a=2.*(f.a-shared);f.c[2]+=spacing/2.;
 d.combine(CombineMode::Union,&[id,other]).unwrap()
 }};
 rows.check(format!("{kind:?} {skin} {mode} {apart}"),d,root,f,false);
 }}
 }}
 rows.finish();
}
