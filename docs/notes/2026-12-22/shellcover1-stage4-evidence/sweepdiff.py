from pathlib import Path
import os,csv,re
from hand import section
os.chdir(Path(__file__).parent)
def read(name):
 a={}
 for line in Path(name+'.log').read_text().splitlines():
  if line.startswith('SWEEP '):
   _,k,j,r=line.split(' ',3)
   a[int(k),int(j)]=r
 return a
a,b=read('sweep'),read('after')
assert list(a)==list(b) and len(a)==60
with open('sweep.tsv','w') as f:
 print('scale','wall','width','height','handV','before','after',sep='\t',file=f)
 for (k,j),v in a.items():
  w,h,vol=section(j/10,k)
  print(k,k*j/10,w,h,vol,v,b[k,j],sep='\t',file=f)
  if j in [11,16]:
   assert 'covered' in v and 'do not close' in b[k,j]
  else:assert v.startswith('Ok(') and b[k,j]==v,(k,j,v,b[k,j])
print('56 builds unchanged, 4 restored closure refusals')
