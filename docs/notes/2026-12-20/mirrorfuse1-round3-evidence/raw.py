from pathlib import Path
import os,re
s=Path(os.environ['S'])
nums=set(map(float,(s/'figures').read_text().split()))
for path in s.glob('*-fallback.log'):
 nums.update(map(float,re.findall(r'\bvol=([0-9.]+)',path.read_text())))
for path in s.glob('*-unavailable.log'):
 nums.update(map(float,re.findall(r'\bvol=([0-9.]+)',path.read_text())))
terms=set()
for n in nums:
 for digits in range(1,7):
  v=('%.*f'%(digits,n))
  terms.add(v)
  terms.add(format(int(n),'_')+'.'+v.split('.')[1])
(s/'raw-terms').write_text('\n'.join(sorted(terms))+'\n')
