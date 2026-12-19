from timed import *
import hashlib,difflib
D=R/'head'
T='cargo test --release --offline -p solid --'.split()
def takeouts():
 file='app/src/inspect_view.rs'
 old=(D/file).read_text()
 new=old.replace('crate::fields::field_number(self.offset)','crate::fields::show_number(self.offset)')
 assert old!=new
 (R/'withoutsection.diff').write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+file,'b/'+file)))
 for key,filters in [
 ('receipts','nonzero_spacing_receipt circular_sweep_beside rib_thickness_beside sketch_fillet_uses_size a_combination_shows_which_density a_typed_value_keeps_every_digit'),
 ('digits','placement_from_documents conversions_beside_the_receipt every_length_and_angle'),
 ('floor','numbers_show_without conversions_beside_the_receipt'),
 ('directions','supports_on_both_routes a_plane_still_building a_click_before_replacement'),
 ('section','inspect_view::')]:
  diff=R/('without'+key+'.diff')
  if key!='section':diff.write_bytes((pathlib.Path(os.environ['ENGINEER'])/'stage4'/diff.name).read_bytes())
  paths=[D/p for p in re.findall(r'^\+\+\+ b/(.+)$',diff.read_text(),re.M)]
  assert paths and all(p.is_relative_to(D/'app') or p.is_relative_to(D/'crates/model') for p in paths)
  def hashes():return [hashlib.sha256(p.read_bytes()).hexdigest() for p in paths]
  baseline=hashes()
  sp.run(['git','apply','--check',str(diff)],cwd=D,check=True)
  sp.run(['git','apply',str(diff)],cwd=D,check=True)
  try:
   run('minus-'+key,T+filters.split()+['--nocapture'],D,dict(os.environ,CARGO_TARGET_DIR=str(D/'target')))
  finally:
   sp.run(['git','apply','-R',str(diff)],cwd=D,check=True)
   assert hashes()==baseline
   with (R/'restored.txt').open('a') as f:print(key,'restored',len(paths),file=f)
def suites():
 for label,args in [('bar','bar_answers:: bar_fit:: bar_history:: finish::'),('numbers','fields:: measurement:: mass_properties:: patterns:: dimensions:: inspect_view::'),('map','field_numbers::'),('guards','tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::')]:
  run(label,T+args.split())
 run('model','cargo test --release --offline -p solid-model --'.split()+(R/'modelnames').read_text().split())
 demos=sorted([str(p) for p in pathlib.Path('demos').glob('*.sh') if p.stem not in ['v0.6','v0.17','v0.18','v0.27','v0.29']],key=lambda p:int(re.search(r'0\.(\d+)',p)[1]))
 run('demos',['tools/gate/demos.sh']+demos)
if __name__=='__main__':
 if 'takeouts' in sys.argv:takeouts()
 if 'suites' in sys.argv:suites()
