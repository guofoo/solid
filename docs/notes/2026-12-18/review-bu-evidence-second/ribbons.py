import json,os
from pathlib import Path
p=Path(os.environ['SECOND'])
for count in [2,3]:
 for k in [1,2,5,10,100,1000]:
  for i in [1.2,2,3,4,5,6,7,8,9,10,11,12,14,16,20,25,40,60,100,200]:
   a=json.load(open(p/f'parts/LocalNarrowWall-1-{count}.solid'));b=a['items'][0]['shape'];c=a['items'][1];s=c['shell'];s['thickness']=i*1e-8*k
   for key in ['width','height','depth']: b[key]*=k
   for f in s['open']:f['point']=[x*k for x in f['point']]
   c['position'][1]*=k
   path=p/f'parts/W-{k}-{count}-{i}.solid';path.write_text(json.dumps(a));print(path,2,sep='\t')
