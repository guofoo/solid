from pathlib import Path
import os,subprocess
d=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=subprocess.check_output(['git','show','4e4d8471:'+str(p)]).decode()
old=subprocess.check_output(['git','show','HEAD:'+str(p)]).decode()
s=s[:s.index('pub(super) fn verify')]+old[old.index('pub(super) fn verify'):old.index('// Near the apex')]+s[s.index('// Near the apex'):]
probe=(d/'synthetic4.rs').read_text().replace(' eprintln!("RESULT',''' let v=crate::query::volume(k,&mut out,1e-9);
 eprintln!("INTEGRAL {v:?}");
 eprintln!("RESULT''').replace('eprintln!("SYNERR {err:?}");','panic!("SYNERR {err:?}");')
(d/'synthetic5.rs').write_text(probe)
p.write_text(s.rstrip()[:-1]+f'include!("{d}/synthetic5.rs");\n}}\n')
