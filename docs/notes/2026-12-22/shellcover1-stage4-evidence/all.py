from collections import Counter
from pathlib import Path
import csv,os
os.chdir(Path(__file__).parent)
def read(name):
 out={}
 for line in Path(name+'.log').read_text().splitlines():
  k,_,v=line.partition('\t')
  if k=='CASE': key=v;traces=[]
  if k=='TRACE': traces.append(v)
  if k=='OUT':
   assert key not in out
   out[key]=(v,traces)
 assert len(out)==(2 if name.startswith("window") else 251)
 return out
b,h,n=map(read,['original','old','repaired'])
for data,file in zip((b,h,n),("windowBase","windowPrev","windowFixed")):
 data.update(read(file))
assert list(b)==list(h)==list(n)
def why(key):
 if key.startswith("Pocket"): return "rim (40-width)/2 <= 2t"
 if key.startswith('grid L'): return 'arm 3 < 2t'
 if key.startswith('grid lip'):return 'lip 2 - 1.2 - sqrt(2)t < 0'
 if 'draft' in key or 'cell_35' in key:return 'draft 3 - c - t*sqrt(1+(c/4)^2) < 0'
 if key.startswith('DQ cyl_'):return 'open radius 12'
 if key.startswith('DQ narrow'):return 'boss 6 < 2t'
 if key.startswith('DQ pocket') or key.startswith('DQ thin'):return '4 < 2t'
 return 'lip 20g - c - sqrt(2)t < 0'
c=Counter()
with open('pairs.tsv','w') as f:
 print('row','hand','f2009a8f','2a7ca175','83a1d926','triangles and closure by attempt',sep='\t',file=f)
 for k,(new,traces) in n.items():
  assert h[k][0].startswith('A picked face')
  assert traces
  was=b[k][0]
  kind=was.split()[0] if was.startswith(('exact','tri')) else was
  if new.startswith('A picked face'):
   assert all(t.endswith(' true') for t in traces) and 'open radius' not in why(k)
   tag='covered'
  else:
   assert new.startswith('The shell walls do not close') and all(t.endswith(' false') for t in traces)
   tag='unclosed'
  c[k.split()[0],tag,kind]+=1
  print(k,why(k),was,h[k][0],new,'; '.join(traces),sep='\t',file=f)
for x,t in sorted(c.items()):print(x,t)
print('Base',Counter({label:sum(v for (g,t,k),v in c.items() if k==label) for label in set(k for g,t,k in c)}))
print('Now',Counter(new for new,_ in n.values()))

assert len(n)==253
assert sum(new.startswith("A picked face") for new,traces in n.values())==251
print("checked 253 pairs including pockets")
