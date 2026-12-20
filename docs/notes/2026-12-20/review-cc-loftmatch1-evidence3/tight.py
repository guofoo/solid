import os
from pathlib import Path
root=Path(os.environ['REVIEW']);p=root/'review_cc3_probe.rs';s=p.read_text()
for item in ['bounds','bclass']:
 a=s.index('fn '+item+'()')
 b=s.index('\nfn ',a+5)
 frag=s[a:b].replace('fn '+item+'()', 'fn tight'+item+'()').replace('["angle","lean","width","shear"]','["width"]').replace('[1e-14_f64,1e-13,1e-12,1e-11,1e-9,1e-6,1e-3]','[4e-10_f64,4.9e-10,6e-10,8e-10]')
 if item=='bounds':frag=frag[:frag.index(' let tilt=')]+'}\n'
 s+='\n'+frag+'\n'
s=s.replace('"A"=>sweep()', '"A"=>sweep(),"tight"=>{tightbounds();if mode()=="head"{tightbclass()}}')
p.write_text(s)
for tree in ('MAIN','TREE'):
 (Path(os.environ[tree])/'crates/model/examples/review_cc3_probe.rs').write_text(s)
