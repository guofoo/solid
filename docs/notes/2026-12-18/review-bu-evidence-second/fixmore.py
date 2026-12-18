import os,json
from pathlib import Path
p=Path(os.environ['SECOND'])
with open(p/'local-corpus','w') as out:
 for l in open(p/'extra-corpus'):
  f,i=l.strip().split('\t')
  a=json.load(open(f));s=a['items'][-1];v=s['position'][1]
  if v:
   faces=s['shell']['open']
   for pick in faces if isinstance(faces,list) else [faces]:pick['point'][1]-=v
   if 'Soft' in f:
    t=a['items'][1]['fillet'];t['edges'][0][1]=0.;t['radius']*=2
   f=str(p/'parts'/('Local'+Path(f).name))
   Path(f).write_text(json.dumps(a))
  print(f,i,sep='\t',file=out)
