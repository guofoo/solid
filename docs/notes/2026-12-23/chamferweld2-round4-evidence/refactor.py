import os
from pathlib import Path
w=Path(os.environ['W'])
base=Path('crates/model/tests/chamfer_weld')
p=base/'motion.rs'
t=p.read_text()
i=t.index('#[test]\nfn moves_and_copies')
j=t.index('fn pattern(',i)
t=t[:i]+'''
// A root carries its own pose outside tagged_solid_of. A Pattern
// or Union instead sees the placed operands inside its frame.
fn sweep(rows:&mut Rows,label:&str,prism_axis:Option<P3>,make:impl Fn()->(Document,ItemId,Figures)){
 for (axis,angle) in [(0,0.),(0,90.),(0,37.),(1,90.),(1,37.),(2,90.),(2,37.)]{
 let r=vec_at(axis,angle);
 for (dir,along) in [Axis::X,Axis::Y,Axis::Z].into_iter().enumerate(){
 for gap in [0.,200.,2000.,20000.]{
 for name in ["single","pattern","union"]{
 // A zero translation is the same on all axes. A zero
 // spacing is not a Linear Pattern the document can save.
 if gap==0. && (dir!=0 || name!="single"){continue;}
 let (mut doc,id,mut f)=make();
 f.c=rotated(f.c,axis,angle);
 let root=match name{
 "single"=>{doc.set_position(id,vec_at(dir,gap));id}
 "pattern"=>pattern(&mut doc,id,PatternKind::Linear{axis:along,spacing:gap,count:2}),
 _=>{let other=doc.duplicate(&[id])[0];doc.set_rotation(other,r);doc.set_position(other,vec_at(dir,gap));doc.combine(CombineMode::Union,&[id,other]).unwrap()}
 };
 doc.set_rotation(id,r);
 if name=="single"{f.c[dir]+=gap;}else{
 f.c[dir]+=gap/2.;f.v*=2.;f.a*=2.;
 if gap==200.&&prism_axis.is_some_and(|n|rotated(n,axis,angle)[dir].abs()>0.999999){f.a-=f.v/200.;}
 }
 rows.check(format!("{label} {axis} {angle} {dir} {gap} {name}"),doc,root,f,name=="single");
 }
 }
 }
 }
}

#[test]
fn moves_and_copies(){
 let mut rows=Rows::new();
 for pl in [Plane::Xy,Plane::Xz,Plane::Yz]{for kind in STOCKS{
 if pl!=Plane::Xy && !matches!(kind,Upright|V){continue;}
 for skin in [false,true]{
 let normal=(kind==Upright).then(||frame(pl,[0.,0.,1.]));
 sweep(&mut rows,&format!("{pl:?} {kind:?} {skin}"),normal,||{
 let p=part(pl,kind,skin);
 (p.d,p.id,p.hand)
 });
 }
 }}
 rows.finish();
}

#[test]
fn mixed_union(){
 let mut rows=Rows::new();
 for skin in [false,true]{
 for gap in [200.,2000.,20000.]{
 let Part{mut d,id,mut hand,..}=part(Plane::Xy,V,skin);
 let sk=d.add_sketch(Plane::Xy);
 d.sketch_add(sk,Outline::Rect{center:[15.,3.],size:[30.,6.]}).unwrap();
 let tool=d.extrude(sk,20.).unwrap();
 d.set_position(tool,[0.,0.,gap]);
 let out=d.combine(CombineMode::Union,&[id,tool]).unwrap();
 let dv=3600.;
 let q=[15.,3.,gap+10.];
 hand.c=std::array::from_fn(|i|(hand.c[i]*hand.v+q[i]*dv)/(hand.v+dv));
 hand.v+=dv;hand.a+=1800.;
 rows.check(format!("mixed {skin} {gap}"),d,out,hand,false);
 }}
 rows.finish();
}
''' + t[j:]
t+='\nmod tangencies;\n'
p.write_text(t)
dir=base/'motion'
dir.mkdir(exist_ok=True)
t='use super::*;\n'+(w/'curve.rs').read_text()
t+='''
#[test]
fn tangent_turns(){
 let mut rows=Rows::new();
 for shape in [Tangent::ArcDip,Tangent::Bore,Tangent::Rim]{
 sweep(&mut rows,&format!("{shape:?}"),None,||shape.cut());
 }
 rows.finish();
}
'''
(dir/'tangencies.rs').write_text(t)
