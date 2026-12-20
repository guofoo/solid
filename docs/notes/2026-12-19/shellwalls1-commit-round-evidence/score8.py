exec(open('gate8.py').read())
from collections import Counter
import csv
def right(x):
 return ok(x) and x['rightStep']=='True'
def score(x):
 if x['verdict']=='suppressed':return 'suppressed'
 if not x['V']:return 'refused'
 if right(x):return 'right'
 if ok(x):return 'bodyOnly'
 if max(abs(float(x['raw'+q])/float(x['hand'+q])-1)for q in 'VA')>=0.005:return 'overHalfPercent'
 return 'underHalfPercent'
d=[]
for trial in ['base','a2','both']:
 a=rows(trial)
 for group in ('class','old','track'):
  for r in ('new','for_command','mesh_only'):
   z=[x for k,x in a.items()if k[:2]==(group,r)]
   raw=[x for x in z if x['V']]
   u=dict(trial=trial,group=group,route=r,count=len(z),rawRight=sum(bool(ok(x))for x in z))
   for label in ('right','bodyOnly','overHalfPercent','underHalfPercent','refused','suppressed'):u[label]=sum(score(x)==label for x in z)
   for threshold,name in [(0.1,'stepOverTenth'),(.5,'stepOverHalf')]:u[name]=sum(float(x['stepV'])>float(x['handV'])*threshold for x in raw)
   d.append(u)
with open('counts8.tsv','w')as f:
 w=csv.DictWriter(f,list(d[0]),delimiter='\t',lineterminator='\n')
 w.writeheader();w.writerows(d)
