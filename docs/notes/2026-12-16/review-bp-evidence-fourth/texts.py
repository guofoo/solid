from pathlib import Path
import os,json,re
root=Path(os.environ['REVIEW'])
def extract(f):
 nodes=json.loads(f.read_bytes())
 spec=lambda s:next((n['name'] or n['value'] for n in nodes if n['path'].endswith('.'+s)),None)
 statuses=[n['name'] for n in nodes if n['role']=='button' and 'object_list' in n['path'] and n['name']]
 edge=[n['name'] for n in nodes if 'edge picked:' in n['name']]
 return [spec('status'),statuses,spec('selection_note'),spec('build_state'),edge,spec('measure')]
allread={}
for p in sorted(root.glob('*/*.json')):
 if (p.parent/'app.txt').exists():allread[p.parent.name+'/'+p.stem]=extract(p)
(root/'readings.json').write_text(json.dumps(allread,ensure_ascii=False,indent=1))
for k,v in allread.items():
 if k.startswith(('parent-','to-')): continue
 if 'parent-'+k in allread and allread['parent-'+k][5]!=v[5]:print('DIFF',k, v[5],allread['parent-'+k][5])
 if k.endswith(('/gone','/first','/start','/standing','/panel','/back','/undo','/renamed','/redo','/removed','/action','/restored','/twice','/afterone','/pick','/refusal','/open')):
  if k.startswith(('legacy/','rename/','side-','linear','mirror','fix-keep','pair/','near/','close','nested-','reverse-','orig-','fresh-')):
   if k.endswith(('/gone','/first','/standing','/panel','/start','/renamed','/twice','/refusal','/pick')): print(k, v[1][-1:],v[5], (v[4] or [v[2]])[0])
for k,v in allread.items():
 if k.endswith('/gone') or k.endswith('/first') and k.startswith(('near','pair','close')):
  lab,stage=k.split('/')
  other=lab+'-back/back'
  if other in allread:
   for key in [lab+'/redo' if stage=='gone' else lab+'/restored',other]:
    if key not in allread:continue
    if v!=allread[key]: print('Changed',k,key,[i for i,(a,b) in enumerate(zip(v,allread[key])) if a!=b])
print('windows',len({k.split('/')[0] for k in allread}),len(allread),'paired',sum('parent-'+k in allread for k in allread))
