from cuts import *
host=P.cwd()
clone=D/'isolated/head'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='87ea419a'
def sources():
 return {str(f):f.read_bytes() for f in P('app').rglob('*') if f.is_file()}
os.chdir(clone)
assert not os.getenv('CARGO_TARGET_DIR')
original=sources()
assert all(data==(host/path).read_bytes() for path,data in original.items())
for name in sys.argv[1:]:
 safety()
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f)
 call('git','apply',f)
 try:
  if name=='baseControl':
   paths=[x for x in call('git','-C',str(host),'diff','--name-only','5b57745f','HEAD','--','app').splitlines()]
   for p in paths:
    if P(p).exists():assert P(p).read_text()==call('git','-C',str(host),'show','5b57745f:'+p)
    else:assert p in ['app/src/dimensions/ask.rs','app/src/dimensions/ask_table.rs']
   rc,_,_=timed(name,['cargo','build','--release','--offline','-p','solid'])
   assert rc==0
   sp.check_call(['/bin/cp','target/release/solid',str(D/'baseSolid')])
  else:
   rc,s,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--','dimensions::ask_table::'])
   assert rc!=0 and cells and 'the cell failed:' not in s and 'test result: FAILED' in s
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  safety()
  print(name,'restored clean',flush=True)
