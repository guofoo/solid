from pathlib import Path
import os,subprocess
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
old=subprocess.check_output(['git','show','3f06e538:'+str(p)]).decode()
i=s.index('    // Use the same cone as the generator')
j=s.index('/// Build and verify a',i)
a=old.index('    Ok(Some((max_d, max_a)))',old.index('fn rev_bound_against_cone('))
b=old.index('/// Build and verify a',a)
s=s[:i]+old[a:b]+s[j:]
def before(t):return t.index('        SurfaceKind::Cone(cone) => {',t.index('fn build_parent_ref('))
def after(t):return t.index('        SurfaceKind::SurfOfRevolution(rev) => {',before(t))
p.write_text(s[:before(s)]+old[before(old):after(old)]+s[after(s):])
