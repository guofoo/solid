from cuts import *
import shutil
host=P.cwd()
tree=D.parent/'isolated/fourth'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='28549000'
def sources():
 return {str(f):f.read_bytes() for p in ['app','crates'] for f in P(p).rglob('*') if f.is_file()}
os.chdir(tree)
assert not os.getenv('CARGO_TARGET_DIR')
original=sources()
assert all(data==(host/path).read_bytes() for path,data in original.items())
safety()
tests={'K':'product::printable_starters product::first_key','A':'product::first_key','Q':'product::first_key','owner':'wait::an_ended_ask','press':'wait::review_bn_three','repeat':'wait::review_bn_three','frame':'wait::gestures','control':'wait::gestures','clear':'wait::gestures','save':'wait::corrections'}
groups={'no-'+k:v for k,v in tests.items()}
refs={'third':'c71a3c8a','main':'2e40edb0'}
for name in [*refs,*groups]:
 call('git','apply','--check',str(D/(name+'.diff')))
if sys.argv[1:]==['prepare']:sys.exit(0)
for name in sys.argv[1:] or [*refs,*groups]:
 safety()
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f)
 call('git','apply',f)
 try:
  if name in refs:
   ref=refs[name]
   for path in call('git','-C',str(host),'diff','--name-only',ref,'HEAD','--','app','crates').splitlines():
    if P(path).is_file():assert P(path).read_bytes()==sp.check_output(['git','-C',str(host),'show',ref+':'+path])
    else:assert not call('git','-C',str(host),'ls-tree',ref,path)
   rc,_,_=timed(name,['cargo','build','--release','--offline','-p','solid'])
   assert rc==0
   shutil.copy2('target/release/solid',D/(name+'Solid'))
  elif name=="paste":
   rc,out,cells=timed(name,["cargo","test","--release","--offline","-p","solid","--","ask_ends::product::bn_four_canvas_paste_and_pad","--nocapture"])
   assert rc==0 and "1 passed" in out
  else:
   rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--',*['ask_ends::'+q for q in groups[name].split()],'--nocapture'])
   assert rc==101 and 'test result: FAILED' in out and 'error[' not in out and 'the cell failed' not in out
   assert cells or 'the receipt wrote over' in out
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  safety()
  print(name,'restored clean',flush=True)
