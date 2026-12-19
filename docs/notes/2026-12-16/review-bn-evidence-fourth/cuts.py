import ast,pathlib,os,sys,subprocess as sp,collections,difflib,re
P=pathlib.Path
D=P(__file__).parent
assert os.environ['CARGO_BUILD_JOBS']==os.environ['RUST_TEST_THREADS']=='4'
def call(*args):return sp.check_output(args,text=True)
def clean():
 assert call('git','rev-parse','--short=8','HEAD').strip()=='87ea419a'
 assert not call('git','status','--short')
def stamp():return call('/bin/date','+%s %T').strip()
def timed(name,args):
 start=stamp()
 print(start,name,' '.join(args),flush=True)
 out=D/(name+'.out')
 with out.open('w') as stream:rc=sp.call(args,stdout=stream,stderr=sp.STDOUT)
 end=stamp()
 (D/(name+'.times')).write_text(start+'\n'+end+'\n')
 s=out.read_text()
 cells={line.split(':')[0] for line in s.splitlines() if line.startswith('RED ')}
 print(end,name,'status',rc,'red',len(cells),'by key',dict(collections.Counter(c.split()[-1] for c in cells)),'by state',dict(collections.Counter(c.split()[-2] for c in cells)),re.findall('^test result:.*',s,re.M),flush=True)
 return (rc,s,cells)
def prepare():
 defs=ast.parse((D.parent.parent/'dimvalue1'/'stage2'/'takeouts.py').read_text())
 cuts=ast.literal_eval(next(node for node in defs.body if isinstance(node,ast.Assign) and node.targets[0].id=='T').value)
 for name,edits in cuts.items():
  files={}
  for file,old,new in edits:
   s=files.get(file,P(file).read_text())
   assert s.count(old)==1
   files[file]=s.replace(old,new)
  diff=''.join(''.join(difflib.unified_diff(P(file).read_text().splitlines(True),s.splitlines(True),'a/'+file,'b/'+file)) for file,s in files.items())
  (D/(name+'.diff')).write_text(diff)
 (D/'baseControl.diff').write_text(call('git','diff','HEAD','5b57745f','--','app'))
def run(name):
 clean()
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f)
 call('git','apply',f)
 try:
  if name=='baseControl':
   assert not call('git','diff','5b57745f','--','app')
   rc,_,_=timed(name,['cargo','build','--release','--offline','-p','solid'])
   assert rc==0
   sp.check_call(['/bin/cp','target/release/solid',str(D/'baseSolid')])
  else:
   rc,s,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--','dimensions::ask_table::'])
   assert rc!=0 and cells and 'the cell failed:' not in s and 'test result: FAILED' in s
 finally:
  call('git','apply','-R',f)
  clean()
  print(name,'restored clean',flush=True)
if __name__=='__main__':
 for name in sys.argv[1:]:
  if name=='prepare':prepare()
  elif name=='restore':
   clean();assert timed('restored',['cargo','build','--release','--offline','-p','solid','-p','solid-remote-client'])[0]==0
  else:run(name)
