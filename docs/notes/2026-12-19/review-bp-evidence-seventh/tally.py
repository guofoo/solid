from pathlib import Path
import re,os
R=Path(os.environ['REVIEW'])
for p in (R/'times').read_text().splitlines():
 name=p.split()[0];s=(R/(name+'.out')).read_text()
 rows=re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',s)
 print(p,len(rows),[sum(map(int,col)) for col in zip(*rows)],s.strip().splitlines()[-1] if not rows else '')
