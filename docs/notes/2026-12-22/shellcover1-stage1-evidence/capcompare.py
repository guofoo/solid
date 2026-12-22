from pathlib import Path
import collections
D=Path(__file__).parent
def read(k):
 data={}
 for l in (D/k).read_text().splitlines():
  if l.startswith('TOTAL'):continue
  if l.startswith('ERR'):
   _,shape,tag,i,t,c,n,msg=l.split(maxsplit=7)
   data[(shape,tag,i,t,c,n)]=msg
  else:
   shape,tag,i,t,c,n,j,gap=l.split()
   data.setdefault((shape,tag,i,t,c,n),[]).append(float(gap))
 return data
a=read("capsBase.log");b=read("capsB.log")
assert len(a)==len(b)==448
with (D/'caps.tsv').open('w') as f:
 print('kind','tag','id','t','c','n','openAreasOrRefusal','trial',sep='\t',file=f)
 for k,v in a.items():
  print(*k,v,b[k],sep='\t',file=f)
  if isinstance(v,list) and isinstance(b[k],str) and k[1]=='true':print(*k,v)
