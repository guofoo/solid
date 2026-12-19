import re,os,json
from pathlib import Path
r=Path(os.environ['REVIEW'])
logs={p.parent.name:re.search(r'\[makepad-remote\] pid=(\d+)',p.read_text())[1] for p in r.glob('*/app.txt')}
ends={s.split()[0]:s.split()[1] for s in (r/'ends.txt').read_text().splitlines() if s.endswith('quit 0 pgrep absent')}
print('windows',len(logs),'quit and pgrep absent',len(ends),'diff',set(logs.items())^set(ends.items()))
print('missing quit',[p.parent.name for p in r.glob('*/app.txt') if 'remote quit' not in p.read_text()])
resaves=0
for p in r.glob('*-back/second.solid'):
 src=p.parent.with_name(p.parent.name[:-5]+('-old' if p.parent.name.startswith(('names-','retry-')) else ''))/'saved.solid'
 if not src.exists():print('missing',p.parent.name);continue
 if p.read_bytes()!=src.read_bytes():print('diff',p.parent.name);continue
 resaves+=1
print('regular resaves',resaves)
x=json.loads((r/'readings.json').read_text())
for case in ['legacy','rename','side-double','side-rev','solidpick','entire','collision','mirror','linear','linear-fillet','mirror-fillet','side-count','side-rows']:
 a,b,c=[x[case+label] for label in ['/gone','/redo','-back/back']]
 print('REPLAY',case,[a[j]==b[j]==c[j] for j in [0,3,4]],a[1][-1],c[5],(r/case/'saved.solid').read_bytes()==(r/(case+'-back')/'second.solid').read_bytes())
for case in ['legacy','rename','collision','entire','side-double','side-rev','solidpick']:
 for tree in ['main','tag']:
  lab='old-'+tree+'-'+case
  inp=json.loads((r/case/'saved.solid').read_bytes())['items'][-1]['pick_names']
  for p in inp:p.pop('removed_repeats',None)
  saved=(r/lab/'saved.solid').read_bytes()
  back=x[lab+'-back/back']
  print('RETURN',lab,inp==json.loads(saved)['items'][-1]['pick_names'],saved==(r/(lab+'-back')/'again.solid').read_bytes(),'removed_repeats' in x[lab+'/open'][0],inp[0]['description'] in back[0] and inp[0]['description'] in back[3] and inp[0]['description'] in str(back[4]),back[5])
for key,a in x.items():
 if key.endswith('-back/open') and 'removed repeat record' in a[0]:print('REWARNING',key)
 if key.startswith(('flow-', 'names-')) and 'removed repeat record' in a[0]:print('WARNING',key)
for p in r.glob('*/*.solid'):
 if not (p.parent/'app.txt').exists() or p.name=='part.solid':continue
 for item in json.loads(p.read_bytes())['items']:
  for pick in item.get('pick_names',[]):
   if not pick:continue
   known=set()
   for i,n,k in pick.get('removed_repeats',[]):
    if i in known or [i,n] not in pick.get('removed_owners',[]):print('BAD RECORD',p)
    known.add(i)
for key in ['freeze-head-collision','freeze-main-collision','freeze-head-intact','freeze-head-legacy','freeze-main-legacy','prior-main-edge-returned','prior-main-inner-returned','prior-main-inner-backmain','prior-main-edge-backmain','older-rule-main','older-rule-head']:
 for stage in ['after','redo','read']:
  if key+'/'+stage in x:
   a=x[key+'/'+stage];print('FROZEN',key,a[0].split(' Press')[0],a[1],a[4])
for k,a in x.items():
 if k.startswith('kind-head-') and k.endswith('/pick'):print('KIND',k,a[0].split(' Press')[0])
