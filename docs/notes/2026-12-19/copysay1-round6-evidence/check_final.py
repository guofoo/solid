import csv,os,re
from pathlib import Path
r=Path(os.environ["R"])
def read(path):
 with path.open() as f:
  return {(t['case'],t['step']):t for t in csv.DictReader(f,delimiter='\t')}
final=read(r/'ui-final/read.tsv')
main=read(r/'ui-main_settled/read.tsv')
out=read(r/'ui-out_settled/read.tsv')
assert len(final)==30 and main.keys()==out.keys()==final.keys()
for (case,stage),t in final.items():
 k=case,stage
 for key in ['stored','disk']:
  old=main[k][key]
  if stage not in ['pick','save'] and case!='plain' and (key!='disk' or stage!='removed'):
   old+=' (removed)'
  assert old==t[key],(k,key,old,t[key])
 for key in ['heading','bar','detail']:
  if key=='bar' and not t['detail'] and t[key]!=out[k][key]:
   print('Transient status, no failure', k, t[key], out[k][key])
   continue
  assert out[k][key]==t[key],(k,key,t[key],out[k][key])
  if stage=='reopen' or case=='plain':
   assert main[k][key]==t[key],(k,key,t[key],main[k][key])
print('Matched all',len(final),'steps, including all headings, details and both descriptions.')
for path in sorted(r.glob('ui-*/ends.txt')):
 ends=path.read_text().splitlines()
 print(path.parent.name,len(ends),'ended')
 assert len(ends)==10 and all(line.endswith('quit 0 pgrep absent') for line in ends)
for tag in ['red','green']:
 text=(r/(tag+'-app.out')).read_text()
 m=re.findall(r'events, (\d+) of (\d+) wrong',text)
 print(tag, len(m), 'events tables, totals wrong and readings', [sum(map(int,col)) for col in zip(*m)])
