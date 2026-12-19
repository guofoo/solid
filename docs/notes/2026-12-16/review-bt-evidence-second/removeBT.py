from timed import *
import ast,difflib
D=R/'head'
def changes(which):
 script=pathlib.Path(os.environ['ENGINEER'])/(which+'.py')
 return ast.literal_eval(next(n.value for n in ast.parse(script.read_text()).body if isinstance(n,ast.Assign) and n.targets[0].id=='cases'))
cases=changes('without')
cases['drop']=changes('comparison')['typed']
for name,(file,filter_name,changeset)in cases.items():
 rel=pathlib.Path('app/src')/file
 path=D/rel
 old=path.read_text()
 assert old==rel.read_text()
 new=old
 for start,end in changeset:
  assert new.count(start)==1
  new=new.replace(start,end)
 diff=R/('omit-'+name+'.diff')
 diff.write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+str(rel),'b/'+str(rel))))
 sp.run(['git','apply','--check',str(diff)],cwd=D,check=True)
 sp.run(['git','apply',str(diff)],cwd=D,check=True)
 try:
  run('minus-'+name,'cargo test --release --offline -p solid --'.split()+[filter_name,'--nocapture'],D,dict(os.environ,CARGO_TARGET_DIR=str(D/'target')))
 finally:
  sp.run(['git','apply','-R',str(diff)],cwd=D,check=True)
  assert path.read_bytes()==rel.read_bytes()
  with (R/'restored.tsv').open('a') as f:print(name,rel,'restored',file=f)
