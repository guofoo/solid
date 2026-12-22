import os,csv
from pathlib import Path
from collections import Counter
os.chdir(Path(__file__).parent)
def read(f):
 a={}
 for r in csv.reader(open(f+'.log'),delimiter='\t'):
  if r[0:1]!=['ROW']:continue
  def desc(s):
   if s in ('None','Exact'):return 'Exact'
   t='UNPROVED' if 'one is on' in s else 'TRIANGLE_CHECK' if 'triangle check' in s else 'NO_OFFSET' if 'inward' in s else 'NOT_VERIFIED' if 'normal offset' in s else 'other'
   return ('Triangles' if 'false)' in s else 'AtSize')+'('+t+')'
  a[tuple(r[1:3])]=[desc(r[3]),desc(r[5]),*r[6:]]
 return a
a,b=read('out'),read('netall')
assert len(b)==22
c=Counter()
with open('net.tsv','w') as f:
 print('X Y expected without with volume error area error priorVolume priorError priorArea priorError'.replace(' ','\t'),file=f)
 for k,(e,n,*r) in b.items():
  _,o,*s=a.get(k,['','no result'])
  print(*k,e,o,n,*r,*s,sep='\t',file=f)
  c[n]+=1
  if e!=n or n!=o:print(*k,e,o,n)
print(len(a),len(b),c)
