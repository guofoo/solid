import os,sys,subprocess as sp,contextlib
from pathlib import Path
r=Path(os.environ['REVIEW']);trial=r/'trial';ctrl=r/'control';base=Path(os.environ['BASE'])
prior=Path(os.environ['FIFTH'])/'cuts'
def run(label,*args,tree=trial):
 assert os.environ['CARGO_BUILD_JOBS']==os.environ['RUST_TEST_THREADS']=='4'
 sp.run(['bash','-c','. "$FIRST/review-run.sh"; review_run "$@"','review',label,'cargo','test','--release','--offline',*args],cwd=tree,env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),SOLID_DATA_DIR=str(r/'private-data'),SOLID_LOCK_DIR=str(r/'private-locks'),MAKEPAD_HIDE_WINDOWS='1'),check=True)
 print('END',label,flush=True)
@contextlib.contextmanager
def temporary(changes):
 original={p:p.read_bytes() if p.exists() else None for p in changes}
 try:
  for p,s in changes.items():p.write_text(s)
  yield
 finally:
  for p,s in original.items():
   if s is None:p.unlink()
   else:p.write_bytes(s);assert p.read_bytes()==s
  print('restored',list(changes),flush=True)
def probe(label):
 src=trial/'crates/model/tests/removealone1.rs'
 doc=trial/'crates/model/src/document.rs'
 text=doc.read_text()
 anchor='let up = self.support_face_up(&self.items[at], slot, &name);'
 assert text.count(anchor)==1
 with temporary({src:src.read_text()+'\n'+(r/'extra.rs').read_text(),doc:text.replace(anchor,anchor+' eprintln!("SUPPORT-UP {} {slot} {up:?}",self.items[at].name);')}):
  run(label,'-p','solid-model','--test','removealone1','--','bp_','--nocapture','--test-threads=1')
def cut(label):
 diff,files,cmd={
 'replay':('bc97fcc8',['document.rs','document/finish_edges.rs'],'solid-model --test copykept -- an_older_save_keeps a_returned_piece a_save_after_renaming --nocapture'),
 'regen':('bc97fcc8',['file.rs','file/names.rs'],'solid -- a_mirrored_sketch_keeps --nocapture'),
 'normal':('3cf3b5a9',['document.rs'],'solid -- a_mirrored_sketch_keeps --nocapture')}[label]
 paths=['crates/model/src/'+f for f in files]
 delta=sp.check_output(['git','-C',base,'diff',diff+'^',diff,'--',*paths])
 with temporary({trial/p:(trial/p).read_text() for p in paths}):
  sp.run(['git','apply','-R','-'],input=delta,cwd=trial,check=True)
  run(label,'-p',*cmd.split())
def routes(label):
 a=trial/'app/src/disk/window_tests.rs';b=trial/'app/src/dimension_edit.rs';t=b.read_text();at=t.rindex('}')
 with temporary({a:a.read_text()+'\n'+(r/'route.rs').read_text(),b:t[:at]+(r/'worker.rs').read_text()+t[at:]}):
  run(label,'-p','solid','--bin','solid','--','bp_review_','--nocapture','--test-threads=1')
def private(label,tree,name,code):
 p=tree/'crates/model/tests'/(name+'.rs')
 assert not p.exists()
 with temporary({p:code}):run(label,'-p','solid-model','--test',name,'--','--nocapture',tree=tree)
def compare():
 os.environ['VOLUME_LIST']=str(r/'volume-list')
 for label,tree in [('main',ctrl),('trial',trial)]:
  private('bodies-'+label,tree,'bp_compare',(r/'bodies.rs').read_text())
def cost():
 for label,tree in [('before',prior),('trial',trial)]:
  private('cpu-'+label,tree,'bp_cost',(r/'cost.rs').read_text())
if __name__=='__main__':
 for label in sys.argv[1:]:
  if label.startswith('probe'):probe(label)
  elif label in ['replay','regen','normal']:cut(label)
  elif label.startswith('routes'):routes(label)
  elif label=='cost':cost()
  elif label=='compare':compare()
  elif label=='merge':run(label,'-p','solid','--','fields::tests::dimensions_from_geometry::','patterns::tests::copy_sequences::','patterns::tests::copysay::','each_command_selects_its_new_feature','a_cylinder_centered_on_the_axis','the_toolbar_and_property_widgets_dispatch','coincident_circular_feature_copies','the_status_counts_copies_of_the_row','every_construction_word_survives_the_bar','nonzero_spacing_receipt','tests::sources::copy_words::','--show-output')
