import os,collections
from pathlib import Path
p=Path(os.environ['SECOND'])
wanted=[tuple(l.strip().split('\t')[:2]) for l in open(p/'corpus')]
def load(f):
 rows={}
 for l in open(f):
  a=l.rstrip().split('\t')
  if tuple(a[:2]) not in wanted:continue
  key=tuple(a[:3]);record=a[3:] if key[2] in ('true','false') else ['NO']
  if key in rows:assert record==rows[key]
  rows[key]=record
 return rows
new,prior,main=map(load,[p/'corpus.out',p.parent/'newresults.out',p.parent/'oldresults.out'])
assert new.keys()==prior.keys()==main.keys()
c=collections.Counter();out=open(p/'corpus.tsv','w')
for key,record in new.items():
 f,i,m=key;states=[r[key][0] for r in (main,prior,new)]
 c[('generated' if (f,i) in wanted[143:] else 'tracked',m,*states)]+=1
 if len(set(states))>1:print(Path(f).name,i,m,states,main[key][1],record[1])
 if record[0] in ['E','A'] and prior[key][0]==record[0] and abs(float(prior[key][1])-float(record[1]))>1e-8:print('volume change',f)
 print(*key,*states,sep='\t',file=out)
for key,n in sorted(c.items()):print(*key,n)
print('largest',max((int(v[-1]),k) for k,v in new.items() if v[0] in ('A','E')))
