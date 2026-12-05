from pathlib import Path
from collections import defaultdict,Counter
import re
r=Path(__file__).resolve().parents[1]
rows=sorted((s[4:].split(' | ')[0] for s in (r/'table.log').read_text().splitlines() if s.startswith('ROW ')),key=len,reverse=True)
with (r/'mutation-details.tsv').open('w') as out:
 for i in [1,2,3,5,4]:
  p=r/f'mut-{i}.log'
  if not p.exists():continue
  s=p.read_text();d=defaultdict(set); tests=[]; raw=Counter()
  for line in s.splitlines():
   if line.startswith("thread '") and 'panicked at' in line:tests.append(line.split("'")[1])
   prefix=next((n for n in rows if line.startswith(n+': ')),None)
   if not prefix:continue
   msg=line[len(prefix)+2:];kind='route' if msg.startswith('written by ') and 'where the table records' in msg else 'figure'
   if 'listed as written by the kernel a million out' in msg:kind='placement'
   if 'a million out' in msg and msg.startswith('writes ['):kind='placement'
   print(i,prefix,kind,msg,sep='\t',file=out);d[kind].add(prefix);raw[kind]+=1
  print(i,'rows',len(set().union(*d.values())),'categories',{k:len(v) for k,v in d.items()},'assertions',dict(raw),'tests',','.join(tests),'done','test result:' in s)
