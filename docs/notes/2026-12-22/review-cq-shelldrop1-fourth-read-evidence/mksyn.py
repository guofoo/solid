from pathlib import Path
import os
d=Path(os.environ['D']);p=d.parent;b=p/'read3';a=p/'read2'
s=Path(os.environ['S']).read_text()
helpers=s[s.index('    fn install_surface('):s.index("    /// Review CQ's second read, finding 1")]
(d/'helpers.rs').write_text(helpers)
(d/'reach.rs').write_text((b/'review_cq3_reach.rs').read_text())
(d/'oldsyn.rs').write_text((p/'synthetic5.rs').read_text().replace('let ss=face_samples(k,b,f)?;','').replace('let err=ss.iter().map(|(p,_)|(p.z-z).abs()).fold(0.,f64::max);','').replace('samples={} max_err={err:e} ','').replace(',ss.len()',''))
(d/'second.rs').write_text((a/'review_cq2_rev.rs').read_text().replace('verify_main(k,&mut src,&open,&mut out,2.)?.is_none()','false'))
for n in ['cyl','ext','d','plane','feet']:
 (d/(n+'.rs')).write_text((a/('review_cq2_'+n+'.rs')).read_text())
(d/'minimum.rs').write_text((b/'review_cq3_min.rs').read_text())
for mode in ['before','after']:
 out='''fn verify(k:&Kernel,src:&mut Body,open:&[FaceId],out:&mut Body,t:f64)->Result<Option<String>,BrepError>{
 let ans=super::verify(k,src,open,out,t);eprintln!("VERDICT\\t{ans:?}");ans}
'''
 if mode=='before':out+='include!("helpers.rs");'
 else:out+='include!("reach.rs");'
 out+='include!("common.rs");include!("rev.rs");include!("wedge.rs");include!("A.rs");include!("cone.rs");include!("floors.rs");include!("gap.rs");'
 out+='mod min{use super::*;include!("minimum.rs");}'
 for n in ['oldsyn','second','cyl','ext','d','plane','feet','arms']:
  t=(d/(n+'.rs')).read_text()
  if n=='arms' and mode=='before':t=t.replace('par.matches(c,2.,0.)','par.matches(c,2.)')
  out+='mod s'+n+'{use super::*;\n'+t+'\n}\n'
 (d/('all'+mode+'.rs')).write_text(out)
