from pathlib import Path
import os,resource
from collections import Counter
resource.setrlimit(resource.RLIMIT_CPU,(15,15))
s=Path(os.environ['S'])
def parse(name):
 d={}
 for l in (s/f'probe_{name}.out').read_text().splitlines():
  if l.startswith('CASE\t'):
   case=l[5:]
   gaps=[]
  elif l.startswith('GAP '):gaps.append(l[4:])
  elif l.startswith('ANSWER\t'):d[case]=[','.join(gaps) or '-',*l[7:].split('\t')]
 return d
a=parse('both')
b={**parse('inset'),**parse('operation')}
assert len(a)==len(b)==72,(len(a),len(b))
with (s/'guards.tsv').open('w') as f:
 print('mode','distance','option','different',*[kind+'_'+metric for kind in ('base','drop') for metric in ('gaps','faces','vertices','volume','points')],sep='\t',file=f)
 for k,v in a.items():
  print(k,v[1:]!=b[k][1:],*v,*b[k],sep='\t',file=f)
for mode in range(6):
 rows=[k for k in a if k.startswith(str(mode))]
 print('mode',mode,len(rows),'gaps on drop',sum(b[k][0]!='-' for k in rows),'changed',sum(a[k][1:]!=b[k][1:] for k in rows))
 for k in [k for k in rows if a[k][1:]!=b[k][1:]][:2]: print(k,*[str(x[k][:4])[:154] for x in (a,b)])
