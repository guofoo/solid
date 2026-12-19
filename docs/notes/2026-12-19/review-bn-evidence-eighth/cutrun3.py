from cuts import *
import shutil
host=P.cwd()
tree=D.parent/'isolated/third'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='c71a3c8a'
def sources():
 return {str(f):f.read_bytes() for p in ['app','crates'] for f in P(p).rglob('*') if f.is_file()}
os.chdir(tree)
assert not os.getenv('CARGO_TARGET_DIR')
original=sources()
assert all(data==(host/path).read_bytes() for path,data in original.items())
safety()
target='app/src/dimensions/ask.rs'
before=original[target].decode()
for name,old,new in [
 ('no-O','let draft = self.ui.text_input(cx, ids!(sketch_size)).text();','self.clear_size(cx); let draft = String::new();'),
 ('no-R2','self.retry_ask(cx, source, text);','let _ = (source, text);'),
 ('no-C2','None => whole_name(doc, id, k).expect','None => doc.sketch_constraint_name(id, k).expect')]:
 assert before.count(old)==1
 data=before.replace(old,new)
 (D/(name+'.diff')).write_text(''.join(difflib.unified_diff(before.splitlines(True),data.splitlines(True),'a/'+target,'b/'+target)))
for name in ['main','second','no-O','no-R2','no-C2']:
 call('git','apply','--check',str(D/(name+'.diff')))
if sys.argv[1:]==['prepare']:sys.exit(0)
for name in sys.argv[1:] or ['main','second','no-O','no-R2','no-C2']:
 safety()
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f)
 call('git','apply',f)
 try:
  if name in ['main','second']:
   ref={'main':'3a925bed','second':'bbd29610'}[name]
   for path in call('git','-C',str(host),'diff','--name-only',ref,'HEAD','--','app','crates').splitlines():
    if P(path).is_file():assert P(path).read_bytes()==sp.check_output(['git','-C',str(host),'show',ref+':'+path])
    else:assert not call('git','-C',str(host),'ls-tree',ref,path)
   rc,_,_=timed(name,['cargo','build','--release','--offline','-p','solid'])
   assert rc==0
   shutil.copy2('target/release/solid',D/(name+'Solid'))
  else:
   rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--','dimensions::ask_ends::product::','--nocapture'])
   assert rc==101 and 'test result: FAILED' in out and 'error[' not in out
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  safety()
  print(name,'restored clean',flush=True)
