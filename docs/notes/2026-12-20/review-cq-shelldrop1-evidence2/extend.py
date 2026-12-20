from pathlib import Path
import os
d=Path(os.environ['D'])
a=(d/'review_cq2_cyl.rs').read_text().split('#[test] fn review_cq2_depth')[0]
a=a.replace('law_v_cylinder_class_refuses_hidden_bumps','review_cq2_extruded').replace('let mut repl = if on_parent {','let mut repl = if !on_parent {')
a=a[:a.index('let SurfaceKind::SurfOfExtrusion(ext)')] + '''let base=orig_nurb.cpt(0,0)?.to_euclid();
 let ev=(orig_nurb.cpt(0,1)?.to_euclid()-base)*(1./(v_hi-v_lo));
 '''+a[a.index('let mut pts_u ='):]
a=a.replace('pts_u.push(cp.to_euclid());','pts_u.push(cp.to_euclid()-ev*v_lo);').replace('ext.origin(),','base-ev*v_lo,').replace('CYL\\t','EXT\\t')
a=a.replace('let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n);','let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n); assert!(((new_peak-orig_peak_pt).length()-height).abs() < 1e-8, "peak mismatch {new_peak:?} {orig_peak_pt:?}");')
(d/'review_cq2_ext.rs').write_text(a)
p=d/'install.py'
p.write_text(p.read_text().replace("'closed','repeat'","'closed','repeat','ext','c2'"))
