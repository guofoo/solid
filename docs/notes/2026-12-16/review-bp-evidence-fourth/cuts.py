import os,subprocess as sp,hashlib
from pathlib import Path
root=Path(os.environ['REVIEW']); tree=root/'cuts'
assert os.environ['CARGO_BUILD_JOBS']==os.environ['RUST_TEST_THREADS']=='4'
def hashes(d):
 return {str(p.relative_to(d)):hashlib.sha256(p.read_bytes()).digest() for folder in ['app','crates'] for p in (d/folder).rglob('*.rs')}
source=hashes(Path.cwd());assert hashes(tree)==source
doc=tree/'crates/model/src/document.rs';reader=tree/'crates/model/src/file/names.rs'
old=sp.check_output(['git','show','8659fe71:crates/model/src/file/names.rs'],text=True)
after='            if let Some(ends) = v.get("ends") {'
prev=old[old.index('            if let Some(repeats) = v.get("removed_repeats") {'):old.index(after)]
for name,p,a,b,filter in [
 ('isolate',reader,after,prev+after,'a_bad_kind_cannot_move'),
 ('slot',reader,'|| !slots.contains(&id)','', 'bad_entries_leave'),
 ('sync',doc,'name.removed_repeats.remove(&id);','', 'a_loss_replaces_stale'),
 ('whole',doc,'if self.has_returned_sentence(pick) {','if false {','older_builds_return'),
 ('border',doc,'if pick.faces.len() == 1 && !pick.ends.is_empty() && self.has_returned_sentence(pick) { return None; }','','a_returned_piece')]:
 text=p.read_text(); assert text.count(a)==1
 try:
  p.write_text(text.replace(a,b))
  sp.run(['bash','-c','. "$FIRST/review-run.sh"; review_run "$1" cargo test --release --offline -p solid-model --test copykept "$2"','review','cut-'+name,filter],cwd=tree,env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target')),check=True)
 finally:
  p.write_text(text)
  assert hashes(tree)==source
  print('restored',name,flush=True)
 out=(root/('cut-'+name+'.out')).read_text()
 print('\n'.join(l for l in out.splitlines() if any(w in l for w in ('cells say','drawings wrong','panicked','test result:', 'error[E'))),flush=True)
