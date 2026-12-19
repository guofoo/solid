from pathlib import Path
from collections import Counter
import sys
def rows(name):
 a=Path(name).read_text().splitlines()
 return {t[1]:t[2:] for t in (s.split('\t') for s in a if s.startswith('CELL\t'))}
def checkrow(t):
 return t[0]=='true' and (t[2]!='true' or abs(float(t[1])-float(t[3]))>0.03)
for key in sys.argv[1:]:
 data=[rows(f'probe-{v}-{key}.txt') for v in ('e787d107','eed457b2')]
 assert data[0].keys()==data[1].keys()
 print(key,len(data[0]),Counter((x[0],y[0]) for x,y in zip(*[d.values() for d in data])))
 groups={}
 for label,x in data[0].items():
  y=data[1][label]
  if checkrow(x) or checkrow(y) or (x[0]==y[0]=='true' and x!=y):print('CHECK',label,x,y)
  if x[0]!=y[0] or y[0]=='false':
   mode=label.split('/')[1] if '/' in label else ''
   groups.setdefault((x[0],y[0],mode),[]).append('/'.join(label.split('/')[2:]))
 for t,ls in groups.items():print(t,*ls)
