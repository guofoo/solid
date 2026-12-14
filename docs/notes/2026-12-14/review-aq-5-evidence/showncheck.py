import os,json,pathlib,collections
v=pathlib.Path(os.environ['V']); w=pathlib.Path(os.environ['P']); seen={}
for x in map(json.loads,(v/'shown.jsonl').read_text().splitlines()):seen[x['name'],x['side']]=x
print('windows',len(seen),sum(len(x['sketches']) for x in seen.values()),sum(not x['same'] for x in seen.values()))
for k in ['open','root','select','editor','finish']:
 cells=[]
 for (n,p),x in seen.items():
  if p=='new' or (n,'new') not in seen:continue
  y=seen[n,'new']
  if k in ('open','root'):
   if x.get(k)!=y.get(k):cells.append((n,x.get(k),y.get(k)))
  else:
   for s,z in x['sketches'].items():
    q=y['sketches'].get(s,{})
    if z[k]!=q.get(k):cells.append((n,s,z[k],q.get(k),q.get('press')))
 print(k,len(cells),[c[0] for c in cells])
 for c in cells:print('delta',c)
i=0
for row in (w/'crates/model/tests/shown-as-tag/words.tsv').read_text().splitlines():
 if row.startswith('#'):continue
 f,s,st,read,b,note=row.split('\t'); k=pathlib.Path(f).stem
 if (k,'old') not in seen:continue
 x=seen[k,'old']['sketches'].get(s) or seen[k,'old']['sketches'].get(s+' (failed)')
 if not x:print('MISSING',k,s);continue
 if (st and st not in x['select'][1]) or (read and read not in x['select'][1]) or [b,note]!=x['finish'][:2]:
  print('TAG',k,s,st,read,b,note,'GOT',x['select'],x['finish'])
 else:i+=1
print('words matched',i)
