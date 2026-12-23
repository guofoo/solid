from pathlib import Path
import sys
mode=sys.argv[1]
if mode in ('mirror','union'):
 p=Path('vendor/csg_brep_model/src/engine.rs')
 s=p.read_text()
 if mode=='mirror':
  i=s.index('                            if keep && weld.local.is_some()')
  j=s.index('                            weld.mirror',i)
  s=s[:i]+s[j:]
 else:
  i=s.index('        use makepad_csg_brep::{query::face::p1::calculate_shell_bounding_box',s.index('fn separated_union('))
  j=s.index('    fn evict',i)
  s=s[:i]+'''        matches!(step.op, BrepOp::Boolean { mode: BoolMode::Union })
    }

'''+s[j:]
else:
 p=Path('crates/engine/src/exact.rs')
 s=p.read_text()
 if mode=='max':
  s=s.replace('mesh.fitted.weld_volume = dv;', 'mesh.fitted.weld_volume = (dv-mesh.fitted.volume).max(0.);').replace('mesh.fitted.area += da;', 'mesh.fitted.area = mesh.fitted.area.max(da);')
 elif mode=='carried':
  s=s.replace('mesh.fitted.volume = mesh.fitted.volume.max(volume);','mesh.fitted.volume += volume;').replace('mesh.fitted.area = mesh.fitted.area.max(area);','mesh.fitted.area += area;')
assert s!=p.read_text()
p.write_text(s)
