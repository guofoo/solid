from pathlib import Path
from collections import Counter,defaultdict
import sys,os,ast,csv,math
w=Path(os.environ['W'])
def read(tag):
 rows={}
 for l in (w/(tag+'.out')).read_text().splitlines():
  if 'DATA\t' not in l:continue
  r=l[l.index('DATA\t'):].split('\t')[1:]
  k=tuple(r[:8]);v=r[8:]
  if len(v)==10:
   e=[float(v[i+1])-float(v[i]) for i in (1,4)]+[x-y for x,y in zip(ast.literal_eval(v[8]),ast.literal_eval(v[7]))]
   d=[float(v[j]) for j in [3,6,9,9,9]]
   v+=e+[''.join(c for c,a,b in zip('VAxyz',e,d) if abs(a)>b) or 'ok']
  else:v=[v[0]]+['-']*14+[v[1]]
  rows[k]=v
 return rows
if __name__=='__main__':
 tag=sys.argv[1]
 d=read(tag)
 with (w/(tag+'.tsv')).open('w') as f:
  print('plane upright skin rotation_axis degrees translation_axis distance construction route handV V dV handA A dA handC C dC errV errA errX errY errZ misses_or_reason'.replace(' ','\t'),file=f)
  for k,v in d.items():print(*k,*v,file=f,sep='\t')
 print(len(d),Counter(v[0] for v in d.values()))
 for skin in ['true','false']:
  print(skin,Counter(v[-1] for k,v in d.items() if k[2]==skin and v[0]=='exact'))
  for i in [10,11,14]:
   print(max(((abs(v[i]),k) for k,v in d.items() if v[0]=='exact' and k[2]==skin),default='-'))
 print('about misses',Counter(v[-1] for k,v in d.items() if v[0]=='about'))
