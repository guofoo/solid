import sys
from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
mode=sys.argv[1]
if mode=='plane':s=s.replace('let is_plane = kappa_w == 0.0;','if kappa_w == 0. {return Some((0.,0.,1));} let is_plane = false;')
if mode=='cyl':s=s.replace('let w_min = w.min_val();','return Some((0.,0.,1)); let w_min = w.min_val();')
if mode=='cone':s=s.replace('let pos = rev.position();','return Ok(Some((0.,0.))); let pos = rev.position();',1)
if mode=='range':s=s.replace('if !(g1 > g0) || g0 < k_lo - tol_g || g1 > k_hi + tol_g {','if !(g1 > g0) {')
if mode=='F':s=s.replace('if let Some(thin) = wall_too_thin','return Ok(None); if let Some(thin) = wall_too_thin')
assert s!=p.read_text()
p.write_text(s)
