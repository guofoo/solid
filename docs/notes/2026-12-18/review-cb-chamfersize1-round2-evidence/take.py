from pathlib import Path
import os,sys
d=Path(os.environ['P']); mode=sys.argv[1]
for name in ['ops.rs','tess.rs']:
 path=Path('vendor/csg_brep_model/src')/name
 s=path.read_text()
 if name=='tess.rs' and mode=='b': s=s.replace('let ts = if is_simple_surface(k, s1) && is_simple_surface(k, s2) {','let ts = if true {')
 if name=='ops.rs' and mode=='c':
  a=s.index('crate::tess::EdgeAngle::Unknown =>'); b=s.index('crate::tess::EdgeAngle::Known',a)
  s=s[:a]+'crate::tess::EdgeAngle::Unknown => radii.push(size),\n            '+s[b:]
 if name=='ops.rs' and mode=='mixed': s=s.replace('if mixed || hi - lo','if hi - lo')
 dst=d/'br'/path
 if dst.read_text()!=s: dst.write_text(s)
