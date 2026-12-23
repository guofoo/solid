from ds import *
from statistics import median
def get(n):
 lines=(w/(n+'-parts.out')).read_text().splitlines()
 result={r[1]:r[2:] for r in [l.split('\t') for l in lines if l.startswith('ENDROW\t')]}
 times=collections.defaultdict(list)
 for line in lines:
  if line.startswith('THREAD_NS '):
   _,label,ns=line.split()
   times[label].append(int(ns))
 return result,times
with (s/'cpu3.tsv').open('w') as f:
 print('tree','scope','calls','total_thread_cpu_s','median_us',sep='\t',file=f)
 for name,tag in [('initial','c607aee4'),('clocked','4e9ff9d7')]:
  data,times=get(name)
  assert data==get('before')[0]
  for label in ['chamfer','weld']:
   nums=times[label]
   print(tag,label,len(nums),sum(nums)/1e9,median(nums)/1e3,sep='\t',file=f)
