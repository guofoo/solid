import os
from pathlib import Path
from decimal import Decimal as D
from collections import Counter,defaultdict
p=Path(os.environ['PROBE'])
counts=Counter(); rows=defaultdict(list)
with (p/'compared.tsv').open('w') as out:
 for line in (p/'table.out').read_text().splitlines():
  name,mesh,route,*values=line.split('\t')
  shape,n,k,r=name.split('-',3);k=D(k);r=D(r);t=24*r;n=int(n)
  inner=(20-(1 if n==3 else 2)*t)*(24-(t if n==1 else 0))*(12-2*t)
  v=5760-inner
  area={1:3552-256*t+8*t*t,2:3072-64*t-8*t*t,3:2496+56*t-4*t*t}[n]
  truth=[v*k**3,area*k*k,-inner*t/2/v*k if n==3 else D(0),(12-inner*t/2/v if n==1 else D(12))*k,D(0)]
  if route=='ERR':entry='R'
  else:
   fail=''.join(tag for tag,x,step,y in zip('VAXYZ',truth,values[1::3],values[2::3]) if y!='-' and abs(D(y)-x)>D(step))
   entry=fail or 'ok'
  print(name,mesh,route,entry,*truth,*values,sep='\t',file=out)
  counts[mesh,route,entry if entry in ['R','ok'] else 'bad']+=1
  rows[k,r,mesh].append(entry)
print(counts)
for (k,r,mesh),row in rows.items():
 if mesh=='false' or row!=rows[k,r,'false']:print(k,r,mesh,*row)
