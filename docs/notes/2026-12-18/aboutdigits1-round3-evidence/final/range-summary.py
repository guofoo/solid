from pathlib import Path
from collections import Counter,defaultdict
import os
from decimal import Decimal as D
p=Path(os.environ['PROBE'])
rows=[s.split('\t') for s in (p/'range.tsv').read_text().splitlines()]
cases={(Path(l.split('\t')[0]).stem):l for l in (p/'range.list').read_text().splitlines(True)}
counts=Counter();errors=set(); result=defaultdict(list)
worst=defaultdict(list)
for s in rows:
 key,route,method,verdict=s[:4]
 name,n,k,t=key.split('-')
 if verdict!='ok':errors.add(key)
 shown=[(idx,abs(D(val)-D(truth))/D(step)) for idx,truth,val,step in zip('VAXYZ',s[4:9],s[11::3],s[10::3]) if val!='-']
 if method!='ERR':
  for i,err in shown:worst[i].append((err,key,route))
 counts[route,method,verdict,len(shown)]+=1
 result[name,n,k,route].append(verdict if verdict!='ok' else str(len(shown)))
print(len(cases),len(rows))
for k,v in result.items():print(*k,*v)
print(counts)
for i,arr in worst.items():print(i,max(arr))
(p/'range-check.list').write_text(''.join(cases[key] for key in sorted(errors)))
