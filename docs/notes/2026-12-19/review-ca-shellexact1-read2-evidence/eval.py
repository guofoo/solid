from pathlib import Path
import os
r=Path(os.environ["R"])
rows={}
for fn in ["cost","shellcost"]:
 for l in (r/(fn+'.log')).read_text().splitlines():
  a=l.split()
  if l.startswith("START "):
   typ=Path(a[1]).stem
   name=typ+"-"+a[2]
   row=rows.setdefault(name,[])
  if l.startswith('COST '):
   row.append((int(a[3]),int(a[4]),float(a[5][5:-1]),float(a[6][5:-1])))
  if l.startswith('DENSE '):
   print(name,l,'gap',row[-1])
  if l.startswith('ROW ') and a[1] in ('split','rim'):print(l)
def subset(n):
 return not (n.endswith(('-other','-back','-split','straight-obround')))
total=[0,0,0,0]
for n,z in rows.items():
 if not z:print(n,'EMPTY');continue
 x,y,a,b=zip(*z)
 values=[len(z),sum(x),sum(y),sum(abs(i-j)>1e-11 for i,j in zip(a,b))]
 if subset(n):total=[i+j for i,j in zip(total,values)]
 print(n,values,round(100*(sum(y)/sum(x)-1),4),f'{max(a):.6g}',f'{max(b):.6g}')
print('TOTAL',len([n for n in rows if subset(n)]),total)
