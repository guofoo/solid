from pathlib import Path
import os,subprocess as sp
p=Path(os.environ['SECOND'])
old=sp.check_output(['git','show','ee7e753b:crates/engine/src/shell.rs'],text=True)
start=old.index('fn closed(')
old=old[start:old.index('/// Compare in a local frame',start)].replace('fn closed(', 'fn old_closed(')
new=Path('crates/engine/src/shell/closure.rs').read_text()
new=new[new.index('use std::'):].replace('pub(super) fn closed','fn closed')
s=Path('crates/engine/src/shell.rs').read_text()
check=s[s.index('pub(super) fn check_volume'):].split('#[cfg(test)]')[0].replace('pub(super) fn','fn')
(p/'geometry.rs').write_text('''use makepad_csg_mesh::TriMesh;
use makepad_csg_math::dvec3;
use std::hint::black_box;
const EPS:f64=1e-8;
struct BuildError;
impl BuildError {fn new(_:&str)->Self{BuildError}}
'''+old+new+check+(p/'probe-body').read_text())
