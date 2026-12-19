from pathlib import Path
from collections import Counter
import re
def read(name):
 a=Path(name).read_text().splitlines()
 return {t[1]:t[2:] for t in (s.split('\t') for s in a if s.startswith('CELL\t'))}
a,b=map(read,['probe-e787d107-raw.txt','probe-eed457b2-raw.txt'])
b.pop("off");assert a.keys()==b.keys()
for pref in ['sweep/','toggle/','pure/','extra']:
 rows=[l for l in a if (l.startswith(pref) if pref!='extra' else not l.startswith(('sweep/','toggle/','pure/')))]
 print(pref,len(rows),Counter((a[l][0],b[l][0]) for l in rows))
 for l in rows:
  x,y=a[l],b[l]
  if x[0]==y[0]=='true' and x!=y:print('DIFF',l,x,y)
  for j,c in enumerate([x,y]):
   if c[0]=='true' and (c[2]!='true' or abs(float(c[1])-float(c[3]))>.03):print('CHECK',l,j,c)
 if pref=='sweep/':
  for mode in dict.fromkeys(l.split('/')[1] for l in rows):
   print(mode,' '.join(l.split('/')[2]+'-'+l.split('/')[3] for l in rows if l.split('/')[1]==mode and a[l][0]!=b[l][0]))
 if pref=='extra':print('extra',[(l,b[l][0]) for l in rows])
for f in ['probe-e787d107-raw.txt','probe-eed457b2-raw.txt','probe-b963972b-isolated.txt']:
 if not Path(f).exists():continue
 d=read(f)
 print(f)
 for name in ['whole_on_to_off','whole_off_to_on','keep_on_to_off','keep_off_to_on','pure/']:
  print(name,Counter(x[0] for l,x in d.items() if name in l))
 print('toggle before',Counter(re.findall(r'BEFORE \d+ (\w+)',Path(f).read_text())))
 print('mismatch with evidence',[(i,x[0]) for i,x in enumerate([x for l,x in d.items() if l.startswith('toggle/')],1) if x[0]!=Path('toggle.tsv').read_text().splitlines()[i].split('\t')[6]])
