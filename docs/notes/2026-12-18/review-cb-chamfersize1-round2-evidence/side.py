from pathlib import Path
import os
p=Path(os.environ['P'])
root=p/'br/vendor/csg_brep_model'
s=(p/'cb.rs').read_text()
s=s[:s.index('#[test]fn sweeps')]+(p/'more_cb.rs').read_text()
(root/'tests/side.rs').write_text(s)
for file in ['ops','tess']:
 path=root/f'src/{file}.rs'
 s=path.read_text().replace('pub(crate) enum EdgeAngle','pub enum EdgeAngle').replace('pub(crate) fn edge_dihedral_angle_samples','pub fn edge_dihedral_angle_samples').replace('pub(crate) fn chamfer_radius_from_samples','pub fn chamfer_radius_from_samples')
 for func in ['collect_surface_knot_crossings','surface_uv_knots','is_simple_surface']:
  s=s.replace('\nfn '+func,'\npub fn '+func)
 path.write_text(s)
