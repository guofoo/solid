import os
from pathlib import Path
root=Path(os.environ['REVIEW']);p=root/'review_cc3_probe.rs'
s=p.read_text()
s=s.replace('fn main(){',(root/'additional.rs').read_text()+'\nfn main(){')
s=s.replace('"A"=>sweep()', '"A"=>sweep(),"proof"=>proof(),"large"=>large()')
s=s.replace('for b in 0..16{','for b in 0..16{for n in 2..=4{for lean in [0.,10.]{')
s=s.replace('let n=2+(b+q+s+l)%3;let lean=if (q+b/2+s+l)%2==0{0.}else{10.};','')
s=s.replace(' }}}}}\n}', ' }}}}}}}\n}')
s=s.replace('Ok(m)=>record(n,"worker",&m)', 'Ok(m)=>{if n.starts_with("proof"){tri(n,&m)}record(n,"worker",&m)}')
s=s.replace('let m=cap::get();let blob','let m=cap::get();let blob')
s=s.replace('Ok(m)=>record(n,"stock",&m)', 'Ok(m)=>{if n.starts_with("proof"){tri(&format!("{n}-preview"),&m)}record(n,"stock",&m)}')
p.write_text(s)
for tree in ('MAIN','TREE'):
 (Path(os.environ[tree])/'crates/model/examples/review_cc3_probe.rs').write_text(s)
