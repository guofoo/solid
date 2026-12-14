import re
from pathlib import Path
t=Path(__file__).parent
print('date PST\tname\tstatus\twall seconds\tpass\tfail\tignored')
used=set()
for l in reversed((t/'times').read_text().splitlines()):
 m=re.match(r'.* (\d\d:\d\d:\d\d) PST 2026 (\S+) exit=(\d+) seconds=(\d+)$',l)
 if not m:continue
 dt,name,rc,wall=m.groups()
 rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', (t/(name+'.log')).read_text(),re.M) if name not in used else []
 used.add(name)
 print(dt,name,rc,wall,*[sum(map(int,x)) for x in zip(*rows)],sep='\t')
