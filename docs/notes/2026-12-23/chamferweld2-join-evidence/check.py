import csv,os,sys
from pathlib import Path
w=Path(os.environ['W'])
d={}
for line in (w/'before.out').read_text().splitlines():
 if 'READING\t' not in line: continue
 gap,run,route,key,x,h,e,s,t,a,b,why=line.split('READING\t',1)[1].split('\t')
 step=float(t); raw=float(x); hand=float(h); doubt=float(e)
 shown=round(float(s),3)
 d[float(gap),run,key]=[route,raw,hand,doubt,shown,step,abs(raw-hand)<=doubt,abs(shown-hand)<=step,why]
print('rows',len(d))
with (w/'before.tsv').open('w') as f:
 print('gap pass field route raw hand doubt written step in_doubt in_step reason'.replace(' ','\t'),file=f)
 for k,v in d.items():print(*k,*v,file=f,sep='\t')
for k,v in d.items():
 if k[1]=='built' and (k[2]=='V' or k[0]<0):print(*k,*v[:8])
assert len(d)==70
assert all(v==d[g,'built',key] for (g,run,key),v in d.items())
assert all(v[6] and v[7] for v in d.values())
