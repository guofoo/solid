from matrix import *
from subprocess import run
with (o/'special-display.tsv').open('a') as dest:
 for name in sorted(t):
  if all((name,i) in displayed for i in [1,2] if name=='two-roots') and name=='two-roots':continue
  if name!='two-roots' and any(k[0]==name for k in displayed):continue
  run([o/'display',o/'parts'/(name+'.solid')],stdout=dest,stderr=dest)
  dest.flush()
