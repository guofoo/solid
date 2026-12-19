import os,csv,collections
from pathlib import Path
r=Path(os.environ['R'])
tags=['main','head','out']
rows=[]
for tag in tags:
 with (r/('ui-'+tag+'_settled')/'read.tsv').open() as f:
  table=list(csv.reader(f,delimiter='\t'))
  assert len(table)==31
  rows.extend(table[1:])
with (r/'measurement.tsv').open('w') as f:
 writer=csv.writer(f,delimiter='\t',lineterminator='\n')
 writer.writerow(table[0]);writer.writerows(rows)
def probes(tag):
 result={}
 for line in (r/(tag+'-261.out')).read_text().splitlines():
  if line.startswith('CELL '):cell=line
  if line.startswith('PROBE\t'):
   _,stage,holder,body,record,words,notice=line.split('\t')
   result[cell,stage]=(body,record,words,notice)
 return result
a,b=map(probes,['head','out'])
assert len(a)==522 and a.keys()==b.keys()
for label in ('true','false'):
 keys=[k for k,v in a.items() if v[1]==label]
 print(label,len(keys),'checks, mismatches by body state, record presence, displayed, notice', [sum(a[k][i]!=b[k][i] for k in keys) for i in range(4)])
 for k in keys:
  assert a[k][:2]==b[k][:2],k
  if label=='true':assert a[k]==b[k],k
print('measured',len(rows),'rows')
for tag,case,step,stored,disk,heading,bar,detail in rows:
 if step in ['removed','reopen']:print(tag,case,step,stored,heading,detail)
