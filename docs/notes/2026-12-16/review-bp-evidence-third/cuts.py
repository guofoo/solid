from pathlib import Path
import os,subprocess as sp
r=Path(os.environ['REVIEW']);tree=r/'cuts'
doc=tree/'crates/model/src/document.rs';f=tree/'crates/model/src/file/names.rs'
assert os.environ['CARGO_BUILD_JOBS']==os.environ['RUST_TEST_THREADS']=='4'
os.environ['CARGO_TARGET_DIR']=str(tree/'target')
def check():
 for name in ['app','crates']:sp.run(['diff','-rq',name,str(tree/name)],check=True)
 print('source restored',flush=True)
check()
for case,src,orig,mut in [
 ('kind',doc,'name.removed_repeats.insert(id, row);','name.removed_repeats.insert(id, solid_engine::RepeatName { kind: solid_engine::RepeatKind::Mirror, ..row });'),
 ('second',doc,'if slots.contains(&id) {','if slots.contains(&id) && pick.removed_repeats.is_empty() {'),
 ('use',doc,'let repeat = |id| {','if leaving.is_none() && !pick.removed_repeats.is_empty() { return None; }\n        let repeat = |id| {'),
 ('read',f,'if let Some(repeats) = v.get("removed_repeats") {','if let Some(repeats) = v.get("removed_repeats").filter(|_|false) {'),
 ('write',f,'let repeats = if n.removed_repeats.is_empty()','let repeats = if true || n.removed_repeats.is_empty()')]:
 s=src.read_text();assert s.count(orig)==1
 try:
  src.write_text(s.replace(orig,mut))
  sp.run(['bash','-c','. "$FIRST/review-run.sh"; review_run cut-'+case+' cargo test --release --offline -p solid-model --test copykept records_outlive'],cwd=tree,check=True)
 finally:
  src.write_text(s);check()
 text=(r/('cut-'+case+'.out')).read_text()
 print(case,[line for line in text.splitlines() if 'cells say' in line or line.startswith('test result:')],flush=True)
