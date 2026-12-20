import os
from pathlib import Path
root=Path(os.environ['REVIEW']);p=root/'review_cc3_probe.rs'
s=p.read_text()
s=s.replace('fn main(){',(root/'extra.rs').read_text()+'\nfn main(){')
s=s.replace('"A"=>sweep()', '"A"=>sweep(),"E2"=>cavity(2),"E7"=>cavity(7),"limits"=>bclass()')
p.write_text(s)
for tree in ('MAIN','TREE'):
 (Path(os.environ[tree])/'crates/model/examples/review_cc3_probe.rs').write_text(s)
