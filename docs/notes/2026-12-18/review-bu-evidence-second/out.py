import os,subprocess as sp
from pathlib import Path
p=Path(os.environ['SECOND']);root=p/'mut'
d='crates/engine/src/digits.rs';c='crates/engine/src/shell/closure.rs'
args=[
 ('positive',d,'None => value >= shown_step(0.) / 2.,','None => true,','mass_properties::about::digits::picked_face_and_selection_total'),
 ('centre',d,'Some(span) => shown_step(self.error) < span,','Some(_) => true,','mass_properties::about::digits::centre_uses_the_written_step_on_each_world_axis'),
 ('pair',c,'let mut boundary = sheets.pair(edges);','let mut boundary = edges;','shell::seams::short_paired_edges_are_preserved_even_with_an_unmatched_seam'),
 ('reach',c,'5e-9 * d.x.max(d.y).max(d.z)','5e-9','shell::seams::seams_have_the_same_reach_at_every_scale'),
 ('bar','app/src/health.rs','let id = holds.failure?;','let id = holds.failure?; if holds.failure.is_some() { return None; }','refresh::tests::bar_answers::refused_shell_names_the_body_in_properties_on_every_selection')]
os.environ.update(CARGO_BUILD_JOBS='4',RUST_TEST_THREADS='4',CARGO_TARGET_DIR=str(root/'target'))
for label,file,before,after,test in args:
 path=root/file
 original=Path(file).read_text()
 assert original==path.read_text() and original.count(before)==1,file
 try:
  path.write_text(original.replace(before,after))
  package=['solid-engine','--lib'] if test.startswith('shell::') else ['solid','--bin','solid']
  ret=sp.call(['bash',str(p/'timed.sh'),'out-'+label,'cargo','test','--release','--offline','-p',*package,'--','--exact',test,'--nocapture'],cwd=root)
  print(label,ret,flush=True)
 finally:
  path.write_text(original)
  assert path.read_bytes()==Path(file).read_bytes()
