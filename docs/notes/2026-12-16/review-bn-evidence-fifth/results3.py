from review import *
import collections
for name in ['build','modules','visit','actions','guards','viewport','demos','main','second','no-O','no-R2','no-C2']:
 t=D/(name+'.times')
 if not t.exists():continue
 stamps=t.read_text().splitlines()
 if len(stamps)<2:continue
 out=(D/(name+'.out')).read_text().splitlines()
 counts=[0,0,0]
 for line in out:
  found=re.search(r'^test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored',line)
  if found:counts=[a+int(b) for a,b in zip(counts,found.groups())]
  if line.startswith('demos:'):counts=[int(line.split()[1]),int(line.split()[3]),0]
 print(name,stamps[-1].split()[-1],counts,int(stamps[1].split()[0])-int(stamps[0].split()[0]))
 if name.startswith('no-'):
  print([v for v in out if v.startswith('CELLS')])
  red=[(j+1,v) for j,v in enumerate(out) if v.startswith('RED ')]
  print('fails',len(red),'caught panic',[v[:90] for j,v in red if 'panick' in v or 'cell failed' in v][:1])
  for term in ['AtOnce standing=true Value 14 Return','Worker standing=false Size 0 Return','Worker standing=false Size 0.000000001 Save','Worker standing=false Size 12.3456789 Shortcut','Worker standing=false Size 12 Tab','AtOnce BeforePick Some(Return)']:
   for j,v in red:
    if term+':' in v:print(j,v[:180]);break
  print('first',red[0][0],red[0][1][:180])
  print('cell groups',collections.Counter((s.split()[1],s.split()[2]) for s in set(v.split(':')[0] for j,v in red)))
