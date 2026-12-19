from pathlib import Path
from collections import defaultdict
p=Path(__file__).parent
r=defaultdict(list)
for l in open(p/'inventory.tsv'):
 a=l.strip().split('\t');flag,f,j,k,ins,res=a[:6]
 if k=='union':continue
 r[(flag,k,res,a[6] if len(a)>6 else '-')].append(f.replace('docs/notes/2026-12-','').split('/')[-1])
for key,v in r.items():print(*key,len(v),' '.join(v)[:165])
