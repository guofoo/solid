import os,sys,subprocess,ast
from pathlib import Path
d,r=map(lambda k:Path(os.environ[k]),('D','R'))
def git(*a):return subprocess.check_output(['git',*a])
def clean():assert not git('status','--short')
def run(label,*cmd):
 return subprocess.run(['sh',d/'run6.sh',label,*cmd]).returncode
e=Path('crates/engine/src')
def variant(name,changes,cmd):
 clean()
 saved={}
 try:
  for f,change in changes.items():
   f=Path(f)
   old=f.read_text()
   saved[f]=old
   if type(change)==str:new=git('show',change+':'+str(f)).decode()
   elif callable(change):new=change(old)
   else:
    new=old
    for a,b in change:
     assert new.count(a)==1,(f,a)
     new=new.replace(a,b)
   assert new!=old
   f.write_text(new)
  (d/(name+'.patch')).write_bytes(git('diff'))
  rc=run(name,*cmd)
  print(name,rc,flush=True)
 finally:
  for f,s in saved.items():f.write_text(s)
  clean()
def side(name):
 if name=='r5':
  changes={e/f:'40d617b9' for f in ['digits.rs','finish_spread.rs','shell/direct/mod.rs']}
  scope='allcost'
 else:
  changes={e/f:'881d6c4a' for f in ['exact.rs','finish.rs','mesh_engine.rs']}
  scope='sweep'
 variant(name+'cost6',changes,['cargo','run','--release','--offline','--manifest-path',d/'probe6/Cargo.toml','--target-dir','target','--',scope])
def test(name):
 src=ast.parse((r/'takeout/takeouts.py').read_text())
 changeset=next(n.value for n in src.body if isinstance(n,ast.Assign) and n.targets[0].id=='T')
 defs=eval(compile(ast.Expression(changeset),'','eval'),{'__builtins__':{},'E':str(e)+'/'})
 base=['cargo','test','--release','--offline','--no-fail-fast']
 eng=['-p','solid-engine','--test','shell_flat']
 model=['-p','solid-model','--test','shell_documents']
 exact='exact_volume_at_the_body_coordinates'
 pin='a_moved_exact_body_pays_for_its_move_and_not_for_its_size'
 if name in defs:
  f,reps=defs[name]
  cases={'pattern':'bodies_patterned_out_and_back','stock_frame':'bodies_taken_to_the_stock_frame'}
  changes={f:reps}
  args=model+['--',cases.get(name,pin)]
 elif name=='centre':
  def unfix(x):
   old=git('show','02adaa7d:crates/engine/src/digits.rs').decode()
   return x[:x.index('pub fn rounded_within')]+old[old.index('pub fn rounded_within'):old.index('#[cfg(test)]\nmod tests')]+x[x.index('#[cfg(test)]\nmod tests'):]
  changes={e/'digits.rs':unfix}
  args=eng+['--lib','--','digits::tests',exact]
 elif name=='standing':
  changes={e/'digits.rs':[('rounding(reach, 0.) + self.fitted.standing;', 'rounding(reach, 0.);')]}
  args=eng+model+['--',exact,'moves::']
 else:
  if name=='reach':changes={e/'digits.rs':[('crate::finish_spread::rounding(reach, 0.) + self.fitted.standing;', 'self.fitted.standing;')]}
  else:
   assert name=='factor'
   changes={e/'finish_spread.rs':[('4. * f64::EPSILON * (reach + span)','f64::EPSILON * (reach + span)')]}
  args=eng+['--test','crossing_bores','--',exact,'flat_stock_is_written']
 variant(name+'again6',changes,base+args)
for name in sys.argv[1:]:
 if name in ('s4','r5'):side(name)
 else:test(name)
