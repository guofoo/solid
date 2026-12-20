import csv,sys,os,math,ast
from pathlib import Path as P
sys.path.insert(0,os.environ['F'])
from table import read,write,calc,Counter
from hand import truth
from math import *
selected=list(read('selection.tsv'))
rows=list(read('results.tsv'))
assert len(rows)==150
out=[]
for i,x in enumerate(rows):
 z=selected[i//3]
 assert all(z[k]==x[k]for k in ['group','deg','r','shape','size','span','type','f'])
 assert x['route']==['new','command','mesh'][i%3]
 hand=truth(x,24)
 assert all(abs(float(z[k])-v)<1e-10 for k,v in zip('volume area x y z'.split(),hand))
 x.update(dict(zip('volume area x y z'.split(),hand)))
 y={k:z[k]for k in 'cohort group deg r shape size span type scale f'.split()}
 y.update(id=1+i//3,route=x['route'],answer='refused',sentence=x['why'],hand_volume=hand[0],hand_area=hand[1],hand_centre=hand[2:],raw_volume=x['raw'],raw_area=x['avol'])
 for k in 'v a c'.split():
  for suffix in ['value','error','step','shown','estimate_out','half_out','step_out']:y[k+suffix]=''
 y['unavailable']=''
 if x['state']=='built':
  m=calc(x)
  for k in 'vac':
   y[k+'value']=x[k] if k!='c' else [float(x['c'+j]) for j in 'xyz']
   y[k+'error']=x[k+'e']
   for suffix in ['step','shown','estimate_out','half_out','step_out']:y[k+suffix]=m[k+suffix]
  y['answer']='wrong' if any(y[k+'step_out']for k in 'vac') else 'right'
  s=float(x['ce'])
  u=10**ceil(log10(2*s)) if s>0 else 0
  y['unavailable']=''.join(k for k in 'va' if m[k+'shown'][0]<.0005)+''.join(k for k,t in zip('xyz',ast.literal_eval(x['span3'])) if u>=t)
 out.append(y)
write('../round3b_finish.tsv',out)
for i in range(0,150,3):
 a,b,c=out[i:i+3]
 assert all(a[k]==b[k]==c[k] for k in a if k!='route')
m=out[::3]
print(Counter((x['cohort'],x['answer'])for x in m))
print(Counter(x['sentence']for x in m))
print(Counter(x['unavailable']for x in m))
print('id, answer, estimates out, v,a,c stepped')
for x in m:
 if x['answer']!='refused':
  print(x['id'],x['answer'],[x[k+'estimate_out']for k in 'vac'],*[str(x[k+'shown'])+'/'+str(x[k+'step'])for k in 'vac'])
