from review import *
def follow():
 done=set()
 def check():
  if len(done)==12 or len([l for l in (D/'quits').read_text().splitlines() if l.startswith('bn-open-')])==12:return True
  for p in (D/'windows').glob('bn-open-*'):
   if p.name in done or (p/'saved.json').exists() or not (p/'states').exists():continue
   if not any('"step": "saved"' in l and 'Click not taken' in l for l in (p/'states').read_text().splitlines()): continue
   log=(p/'steps.jsonl').read_text().splitlines()
   if len(log)<4 or not all('path=status' in x and 'while the sketch was solving' in x and 'Saved' not in x for x in log[-3:]): continue
   pid=re.search(r'^\[makepad-remote\] pid=(\d+) app=solid',(p/'app.out').read_text())[1]
   cmd=sp.check_output(['/bin/ps','-p',pid,'-o','command='],text=True)
   assert '--remote '+str(p/'part.solid') in cmd and (p/'part.solid').exists()
   result=sp.run(['./target/release/solid-remote',pid,'key','c=KeyS','logo=1','wait=1'],capture_output=True,text=True)
   print(p.name,pid,result.stdout[:142])
   done.add(p.name)
  return False
 until(check,bool,'the 12 second-ask windows')
follow()
