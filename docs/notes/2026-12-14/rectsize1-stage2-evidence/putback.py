from pathlib import Path
import subprocess as proc,os,sys
root=Path(__file__).parent
def clean():
 assert not proc.check_output(['git','status','--short'])
def run(key,filename,good,bad,test):
 clean()
 content=Path(filename).read_text()
 assert content.count(good)==1,good
 try:
  Path(filename).write_text(content.replace(good,bad))
  delta=proc.check_output(['git','diff','--',filename])
  (root/(key+'.diff')).write_bytes(delta)
  print('put-back',key,proc.check_output(['git','rev-parse','HEAD']).decode(),flush=True)
  result=proc.run(['/bin/sh',str(root/'run.sh'),key,'cargo','test','--release','--offline','-p','solid','--',test,'--nocapture'],stdout=proc.PIPE)
  print(result.returncode,flush=True)
 finally:
  proc.run(['git','apply','-R',str(root/(key+'.diff'))],check=True)
  clean()
 assert result.returncode==101 and 'test result: FAILED' in (root/(key+'.out')).read_text()
if sys.argv[1]=='first':
 run('without-order','crates/model/src/document/sketch/loops.rs','(ordered || !self.vertices','(!self.vertices','fourteen_overlaps_keep')
 run('without-measure','crates/model/src/document/sketch/fields.rs','if !accept(&actual) {','if false && !accept(&actual) {','by_hand_width_from_the_origin')
elif sys.argv[1]=='last':
 run('without-size','crates/model/src/document/sketch/fields.rs','old.as_ref().filter(|_| ordered)','old.as_ref().filter(|_| false)','by_hand_width_from_the_origin')
