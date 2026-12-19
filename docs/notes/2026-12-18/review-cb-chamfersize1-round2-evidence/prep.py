from pathlib import Path
from math import comb,prod
import os,json,copy
p=Path(os.environ['P'])
s=(p/'cb.rs').read_text()
s=s.replace(' ops::sweep(k,&sk', ''' if single{
 let sections:Vec<_>=scale.iter().enumerate().map(|(i,&scale)| (sk.scaled(scale),Frame{origin:[0.,i as f64,0.],u:[1.,0.,0.],v:[0.,0.,-1.]})).collect();
 return ops::loft(k,&sections,3)
 }
 ops::sweep(k,&sk''')
(p/'cb.rs').write_text(s)
(p/'br/vendor/csg_brep_model/tests/cb.rs').write_text(s)
e=Path('crates/engine/tests/chamfer_size.rs').read_text()
src=e[e.index('fn bumped_prism_step'):e.index('#[test]\nfn bumped_sweep')]
(p/'gen.rs').write_text(src+'fn main(){print!("{}",bumped_prism_step(0.1,64.,3.));}')
# polynomial with 17 simple roots, convert from power to Bernstein
a=[1.]
for i in range(17):
 a=[x-i/16*y for x,y in zip([0.]+a,a+[0.])]
def f(t):return prod(t-i/16 for i in range(17))
mx,t=max((abs(f(j/65536)),j/65536) for j in range(65537))
v=[sum(a[j]*comb(i,j)/comb(17,j) for j in range(i+1))/mx for i in range(18)]
v[0]=v[-1]=0.
print(mx,t,v)
h=src[:src.index('    let n =')]+'''    let n = 18usize;
    let ctrl_y:Vec<_>=(0..n).map(|i|128.*i as f64/17.).collect();
    let extra: [f64;18]='''+repr(v)+''';
'''+src[src.index('    let mut out ='):].replace('signs[c][0] * ctrl_s[i]','signs[c][0]').replace('signs[c][1] * ctrl_s[i]','signs[c][1]+if c==3{peak*extra[i]}else{0.}')
h=h[:h.index('    let mults:')]+'    let mults="18,18";let uknots="0.,1.";\n'+h[h.index('    let id_list'):]
h=h.replace("('',3,","('',17,").replace("('',1,3,","('',1,17,")
h=h.replace('fn bumped_prism_step','fn alias_step')
eprobe=Path(os.environ['B']+'/review_by_engine.rs').read_text().split('#[test]')[0]+h+'''
#[test] fn curved(){
 let mut eng=MeshEngine::new();
 for h in [10.0_f64,-10.,0.]{
 let a=Solid::Boolean{mode:BoolMode::Difference,a:Box::new(Solid::Sphere{radius:20.}),tools:vec![Solid::Placed{solid:Box::new(Solid::Box{size:[160.,100.,160.]}),position:[0.,50.+h,0.],rotation:[0.;3]}]};
 say(&mut eng,&format!("base h {h}"),&a);
 let ch=Solid::Chamfer{solid:Box::new(a),size:2.,edges:vec![[0.,h,(400.-h*h).sqrt()]]};
 say(&mut eng,&format!("ch h {h}"),&ch);
 }}
#[test]fn high(){
 for h in [0.01,0.1,0.5]{
 let txt=alias_step(h,0.,0.);
 std::fs::write(format!("{}/alias{h}.step",std::env::var("P").unwrap()),&txt).unwrap();
 let mut eng=MeshEngine::new();
 match ImportedBody::from_step_source(&txt){
 Ok(b)=>{let a=Solid::Imported(b);say(&mut eng,&format!("base {h}"),&a);
 let ch=Solid::Chamfer{solid:Box::new(a),size:2.,edges:vec![[10.,20.,10.]]};
 say(&mut eng,&format!("ch {h}"),&ch);},
 Err(e)=>println!("import {h} {e}")}}}
'''
(p/'engine_cb.rs').write_text(eprobe)
for dest in ['br','main']:(p/dest/'crates/engine/tests/cb.rs').write_text(eprobe)
