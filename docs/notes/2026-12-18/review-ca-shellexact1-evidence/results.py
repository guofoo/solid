import os,re
from pathlib import Path
root=Path(os.environ['REVIEW'])
for line in (root/'times').read_text().splitlines():
 if len(line.split())!=3:continue
 label,exitcode,elapsed=line.split()
 s=(root/(label+'.log')).read_text()
 results=re.findall(r'test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored',s)
 print(label,exitcode,elapsed,[sum(map(int,t)) for t in zip(*results)])
