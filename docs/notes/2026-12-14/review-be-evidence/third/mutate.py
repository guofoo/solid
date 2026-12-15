import pathlib as pl,os,subprocess as sp,difflib
E=pl.Path(os.environ['E'])
def clean():
 s=sp.check_output(['git','status','--short'])
 assert not s,s
 print('clean',sp.check_output(['date'],text=True).strip(),flush=True)
def trial(label,f,old,new,args):
 clean()
 f=pl.Path(f)
 before=f.read_text()
 assert before.count(old)==1
 after=before.replace(old,new)
 (E/(label+'.diff')).write_text(''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True))))
 try:
  f.write_text(after)
  r=sp.run(['bash',E/'run.sh',label,'cargo','test','--release','--offline','-p',*args.split()])
  assert r.returncode==101
 finally:
  assert f.read_text()==after
  f.write_text(before)
  clean()
f=pl.Path('crates/model/src/file/names.rs')
def findfn(s):return s[s.index('    fn old_loft('):s.index('    fn upgrade(f: &mut SurfaceName')]
trial('old',f,findfn(f.read_text()),findfn(sp.check_output(['git','show','81c5c76d:'+str(f)],text=True)),'solid-model --test loftcopies --test loftsides --test named_files --no-fail-fast -- --nocapture --test-threads=1')
trial('lookup','crates/engine/src/exact/names.rs','Some(sides) => (*sides.get(*i as usize)?)?,','Some(sides) => sides.get(*i as usize)?.unwrap_or(*i as usize),','solid-engine --lib -- be_unknown_side_is_never_guessed')
trial('producer','crates/engine/src/exact/recipe.rs','(Some(k), None) => Some(k), _ => None','(Some(k), None) => Some(k), _ => Some(0)','solid-engine --lib -- be_collapsed_rectangle_has_no_unique_line')
