import os,csv
from pathlib import Path
r=Path(os.environ['R'])
def read(base):
 with (base/'ui-final/read.tsv').open() as f:
  return {(row['case'],row['step']):row for row in csv.DictReader(f,delimiter='\t')}
old=read(Path(os.environ['PRE']))
new=read(r)
assert old.keys()==new.keys() and len(old)==30
print('readings',len(new))
for field in ['stored','disk','heading','bar','detail']:
 changes=[(k,old[k][field],new[k][field]) for k in new if old[k][field]!=new[k][field]]
 print(field, 'changed',len(changes),*changes,sep=' ')
ends=(r/'ui-final/ends.txt').read_text().splitlines()
assert all(s.endswith('quit 0 pgrep absent') for s in ends)
print('quit and absent',len(ends))
