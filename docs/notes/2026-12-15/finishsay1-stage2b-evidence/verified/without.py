from run import run,base
from pathlib import Path
import subprocess as sp,os,sys
def clean():
 assert sp.check_output(['git','branch','--show-current']).strip()==b'finishsay1'
 assert not sp.check_output(['git','status','--short'])
cases={
 'Projection':('inspect_view.rs','Self::Geometry(v) => crate::fields::geometry_field(v)','Self::Geometry(v) => crate::fields::field_number(v)','on_face_sets_an_oblique_section'),
 'Floor':('fields.rs','    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }\n','','numbers_show_without the_centred_hole overlapping_coplanar_faces'),
 'Spacing':('patterns.rs','crate::fields::field_number(spacing)','show_number(spacing)','nonzero_spacing_receipt'),
 'Digits':('fields.rs','if v == 0. { "0".into() } else { v.to_string() }','if v == 0. { "0".into() } else { without_noise(v).to_string() }','numbers_show_without every_length_and_angle sketch_fillet_uses_size a_combination_shows_which_density converted_angles_and_fractional_lengths_use_the_field_precision_in_status'),
}
for label in sys.argv[1:] or cases:
 clean()
 name,before,after,tests=cases[label]
 path=Path('app/src')/name
 saved=path.read_text()
 code=saved
 if label=='Spacing':
  i=code.index('    fn status(&self, name: &str, source: &str)')
  j=code.index('            Self::Circular { axis, on_axis',i)
  assert code[i:j].count(before)==3
  code=code[:i]+code[i:j].replace(before,after)+code[j:]
 else:
  assert code.count(before)==1
  code=code.replace(before,after)
 key='without'+label
 try:
  path.write_text(code)
  (base/(key+'.diff')).write_bytes(sp.check_output(['git','diff','--',str(path)]))
  rc=run(key,'cargo test --release --offline -p solid --'.split()+tests.split()+['--nocapture'])
 finally:
  path.write_text(saved)
  clean()
 output=(base/(key+'.txt')).read_text()
 assert rc and 'test result: FAILED' in output and 'panicked' in output
 print(key,'restored; status clean',flush=True)
