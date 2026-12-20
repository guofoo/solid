import re
from pathlib import Path as P
from datetime import datetime
for name in ['out','about','engine','model','guards','volumes']:
 file=P(name+'.log')
 if not file.exists():continue
 s=file.read_text()
 time=P(name+'.time').read_text().strip().splitlines()
 nums=[datetime.strptime(t.replace(' PST ', ' '),'%a %b %d %H:%M:%S %Y')for t in time]
 print(name,P(name+'.exit').read_text().strip()if P(name+'.exit').exists()else 'in progress', (nums[-1]-nums[0]).total_seconds(),[sum(int(v)for v in k)for k in zip(*re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',s))],re.findall('^test .* FAILED$',s,re.M)[:4])
