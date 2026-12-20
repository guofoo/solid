from pathlib import Path as P
from math import *
import csv,sys,ast
from collections import Counter
def read(p):
 with open(p)as f:yield from csv.DictReader(f,delimiter='\t')
def write(p,x):
 with open(p,'w')as f:
  w=csv.DictWriter(f,x[0].keys(),delimiter='\t',lineterminator='\n');w.writeheader();w.writerows(x)
def step(e):return max(.001,10**ceil(log10(2*e)))if e>0 else .001
def rnd(v,s):return float('%.3f'%v)if s<=.001 else copysign(floor(abs(v/s)+.5)*s,v)
def calc(x):
 y=x.copy()
 for q,f,g in [('v',['v'],['volume']),('a',['a'],['area']),('c',['cx','cy','cz'],['x','y','z'])]:
  e=float(x[q+'e']);s=step(e);vals=list(map(lambda k:float(x[k]),f));truth=[float(x[k])for k in g]
  shown=[rnd(u,s)for u in vals];miss=max(abs(v-w) for v,w in zip(vals,truth));d=max(abs(v-w) for v,w in zip(shown,truth))
  y.update({q+'step':s,q+'shown':shown,q+'miss':miss,q+'estimate_out':int(miss>e),q+'half_out':int(d>s*.5),q+'step_out':int(d>s)})
 return y
def table(n):
 rows=[calc(x)for x in read(n+'/short.tsv')if x['e']]
 for g in ['single','chain','class','line']:
  m=[x for x in rows if x['group']==g and x['route']=='new']
  print(n,g,len(m),*[tuple(sum(x[q+u+'_out']for x in m)for u in ['estimate','half','step'])for q in 'vac'])
  for x in m:
   for q in 'vac':
    if x[q+'step_out']:print(' ',q,*list(x.values())[1:6],x[q+'shown'])
 write(n+'/measured.tsv',rows)
if __name__=='__main__':
 for n in sys.argv[1:]:table(n)
