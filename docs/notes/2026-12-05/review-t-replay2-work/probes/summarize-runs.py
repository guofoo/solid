import re
from pathlib import Path
r=Path(__file__).resolve().parents[1]
for name in ['model','engine','app','volumes','demos']:
 p=r/'logs'/(name+'.log');f=r/'logs'/(name+'.status');t=p.read_text(errors='replace');rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',t,re.M)
 print(name,'exit',f.read_text().strip() if f.exists() else 'running','totals',tuple(map(sum,zip(*[tuple(map(int,x)) for x in rows]))),'failed',re.findall(r'^test (.*?) \.\.\. FAILED$',t,re.M))
 if name in ['volumes','demos']:print([x for x in t.splitlines() if x.startswith(('volumes: 39','demos:','FAIL '))])
