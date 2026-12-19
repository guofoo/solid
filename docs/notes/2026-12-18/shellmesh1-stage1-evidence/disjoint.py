from stage import *
from groups import *
f=open('skips.tsv','w')
for n,d in cases():
 if n not in Path('stages.out').read_text().split():continue
 m=d['false'];a,b=details(n,m,'c')
 prev=m['stock']
 for j,(_,x) in enumerate((k,x) for k,x in graph('tmp.in',['prefix']) if k=='partial'):
  ma=bounds(tri(prev));mb=bounds(tri(a[j]['tool']))
  sep=max(max(ma[k]-mb[k+1],mb[k]-ma[k+1]) for k in [0,2,4])
  tol=max(.001,1e-9*max(map(abs,ma+mb)))
  if x[:2]!=a[j]['out'][:2]:
   print(n,j+1,sep,tol,x[:2]==prev[:2],tri(x)==tri(a[j]['out']))
   tsv(f,n,j+1,sep,tol,x[:2]==prev[:2],tri(x)==tri(a[j]['out']))
  prev=x
