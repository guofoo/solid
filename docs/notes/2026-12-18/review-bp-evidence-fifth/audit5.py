from pathlib import Path
import json,os,re
root=Path(os.environ['REVIEW'])
def picks(p):
 return [n for i in json.loads((root/p).read_bytes())['items'] for n in i.get('pick_names',[]) if n]
def same(x,y):return (root/x).read_bytes()==(root/y).read_bytes()
a={x.split()[0]:x.split()[1] for x in (root/'ends.txt').read_text().splitlines() if x.endswith('quit 0 pgrep absent')}
files={p.parent.name:p for p in root.glob('*/app.txt')}
assert set(a)==set(files)
for k,p in files.items():
 b=p.read_text()
 assert f'[makepad-remote] pid={a[k]}' in b and 'remote quit' in b,k
print('windows',len(files),'pids',len(set(a.values())))
d=json.loads((root/'readings.json').read_bytes())
for tree in ['main','tag']:
 for case in ['edge','inner']:
  lab='prior-'+tree+'-'+case
  shown=picks(lab+'/saved.solid')[-1]['description']
  old=picks(lab+'-older/saved.solid')[-1]
  assert 'removed_repeats' not in old and old['description']==shown
  for stage in ['/new','-back/back','-older/old','-returned/read','-backmain/read']:
   r=d[lab+stage];phrase=r[4][0].split(': ',1)[1].split('. How far')[0]
   print(lab,stage,phrase,r[-1],phrase in r[0],phrase in r[3],phrase==shown)
  print('note',d[lab+'-older/open'][0][:140])
  assert same(lab+'/saved.solid',lab+'-back/second.solid')
  assert same(lab+'-older/saved.solid',lab+'-returned/resave.solid')
 for side,expected in [('made','bottom'),('below','top')]:
  lab=side+'-handoff-'+tree
  for path in [side+'/removed.solid',lab+'/unchanged.solid']:
   assert 'the '+expected in picks(path)[-1]['description']
  assert same(lab+'/unchanged.solid',lab+'-home/again.solid')
 for f in ['mixed-'+tree+'/'+v+'.solid' for v in ['start','renamed','removed','Undo','Redo']]:
  assert picks(f)[-1]['description']==shown
for lab in sorted(l for l in a if l.startswith('grid-') and l.endswith('-head')):
 k=lab+'/saved.solid'
 n=picks(k)[-1];r=d[lab+'/pick']
 print(lab,n.get('removed_repeats'),'record that could not' in d[lab+'/open'][0],r[5],r[4][0].split('. How far')[0],n['description'] in r[0] and n['description'] in r[3])
 assert same(k,lab+'-back/second.solid')
for v in ['recovery','key','Undo','Redo','overwrite']:
 print(v,picks('roads/'+v+'.solid')[-1]['description'])
 assert same('roads/'+v+'.solid','roads-'+v+'-back/second.solid')
for v in ['pair-0','pair-1']:
 print(v,[pick.get('removed_repeats') for pick in picks(v+'/saved.solid')[-2:]])
for case in ['edge','inner']:
 print('stale',case,same('stale-'+case+'/saved.solid','prior-main-'+case+'/saved.solid'))
for x in ['grid-mixedlong-head/open','grid-mixedlong-head-back/open','made-handoff-main-home/fixed','below-handoff-tag-home/fixed','rim/edit']:
 print(x,d[x][0])
for p in root.glob('rim*/edit.json'):
 print(p.parent.name,[n['name'] for n in json.loads(p.read_bytes()) if 'Distance Point' in n['name']])
