from cuts import *
import shutil
host=P.cwd()
tree=D.parent/'isolated/second'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='bbd29610'
def sources():
 return {str(f):f.read_bytes() for p in ['app','crates/viewport'] for f in P(p).rglob('*') if f.is_file()}
os.chdir(tree)
assert not os.getenv('CARGO_TARGET_DIR')
original=sources()
assert all(data==(host/path).read_bytes() for path,data in original.items())
# Use only the data entries identifying the seven mutations, with no access to the original driver's execution functions.
nodes=ast.parse((P(os.environ['E'])/'takeouts2.py').read_text())
class Literals(ast.NodeTransformer):
 def visit_Name(self,n):
  if n.id=='SAVE_END':return constant
  return n
constant=next(n.value for n in nodes.body if isinstance(n,ast.Assign) and n.targets[0].id=='SAVE_END')
groups=ast.literal_eval(Literals().visit(next(n.value for n in nodes.body if isinstance(n,ast.Assign) and n.targets[0].id=='T')))
for name,edits in groups.items():
 files={}
 for file,a,b,count in edits:
  s=files.get(file,original[file].decode());assert s.count(a)==count
  files[file]=s.replace(a,b)
 changes=''.join(''.join(difflib.unified_diff(original[f].decode().splitlines(True),data.splitlines(True),'a/'+f,'b/'+f)) for f,data in files.items())
 (D/(name+'.diff')).write_text(changes)
 call('git','apply','--check',str(D/(name+'.diff')))
if sys.argv[1:]==['prepare']:sys.exit(0)
for name in sys.argv[1:] or ['main','first']+list(groups)+['paste']:
 safety()
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f)
 call('git','apply',f)
 try:
  if name=='paste':
   rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--','dimensions::ask_ends::review_bn_private_paste'])
   assert rc==0 and '1 passed' in out
  elif name in ['main','first']:
   ref={'main':'2c75ef29','first':'87ea419a'}[name]
   for path in call('git','-C',str(host),'diff','--name-only',ref,'HEAD','--','app','crates').splitlines():
    if P(path).is_file():assert P(path).read_bytes()==sp.check_output(['git','-C',str(host),'show',ref+':'+path])
    else:assert not call('git','-C',str(host),'ls-tree',ref,path)
   rc,_,_=timed(name,['cargo','build','--release','--offline','-p','solid'])
   assert rc==0
   shutil.copy2('target/release/solid',D/(name+'Solid'))
  else:
   rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--','dimensions::ask_ends::'])
   assert rc==101 and 'test result: FAILED' in out and 'error[' not in out
   if name=='law5-click-on-a-label':
    rc,out,cells=timed('label-view',['cargo','test','--release','--offline','-p','solid-viewport','--','a_click_on_a_label_keeps'])
    assert rc==101 and 'test result: FAILED' in out
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  safety()
  print(name,'restored clean',flush=True)
