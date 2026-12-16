from pathlib import Path
import os,json
p=Path(os.environ['REVIEW'])
for f in (p/'parts').glob('*.solid'):
 if f.name.split('-')[0] not in ['box','bar','drilled','slot']:continue
 a=json.load(open(f));k=float(f.stem.split('-')[1])
 for i in a['items']:
  for name in ['shell','hole','fillet','chamfer']:
   if name not in i: continue
   feature=i[name]
   if name=='shell' and f.name.startswith('slot'):continue
   def shift(x):
    if type(x)==dict:
     for key,v in x.items():
      if key=='point':v[1]-=12*k
      elif key=='edges':
       for edge in v:edge[1]-=12*k
      else:shift(v)
    if type(x)==list:
     for j in x:shift(j)
   shift(feature)
 f.write_text(json.dumps(a))
