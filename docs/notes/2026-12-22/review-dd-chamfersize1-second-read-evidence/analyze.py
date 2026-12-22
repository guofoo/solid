from math import *
import csv,re,os
from collections import Counter
from pathlib import Path
os.chdir(Path(__file__).parent)
def conefig(a,c,r=30,w=1):
 # z measured from closed end, away from chamfer. radius r-a*z, inward offset w.
 b=hypot(1,a)-a
 def shape(u):
  side=r-u*hypot(1,a); rim=r-c-u*hypot(1,b)
  q=max(u,(side-rim)/(a+b))
  f=lambda h,i,j:h*pi*(i*i+i*j+j*j)/3
  j=side-a*q
  return f(q-u,rim+b*u,j)+f(60-q,j,side-a*60)
 return shape(0)-shape(w)
def wedge(c=1.2):
 pts=[(-40,-30),(40-c,-30),(40-c*2/sqrt(13),-30+c*3/sqrt(13)),(0,30)]
 def clip(p,x,y,z):
  out=[]
  for a,b in zip(p,p[1:]+p[:1]):
   i=x*a[0]+y*a[1]-z;j=x*b[0]+y*b[1]-z
   if i>=0:out.append(a)
   if (i>0) != (j>0):out.append(tuple((u*j-v*i)/(j-i) for u,v in zip(a,b)))
  return out
 def area(p):return sum(a[0]*b[1]-a[1]*b[0] for a,b in zip(p,p[1:]+p[:1]))/2
 p=pts
 for (x,y),(u,v) in zip(pts,pts[1:]+pts[:1]):
  l,m=y-v,u-x;p=clip(p,l,m,x*l+y*m+hypot(l,m))
 return area(pts),area(p),40*area(pts)-39*area(p)
print('sections',conefig(-1/6,.58,20),conefig(-1/6,.35,20,.5),wedge())
trees=['reviewSm','reviewS']
def lines(job,side):
 f=Path(job+'-'+side+'.log')
 if f.exists():
  for l in f.open():
   yield l.strip()
def write(job,head,rows):
 with open(job+'.tsv','w') as f:
  a=csv.writer(f,delimiter='\t');a.writerow(head);a.writerows(rows)
for job in ['circle']:
 rr=[]
 for side in trees:
  for l in lines(job,side):
   if not l.startswith('DD Circle '):continue
   _,_,k,d,r,route,v,e,disp,step,kept,n,why=l.split(maxsplit=12)
   s=6*float(r)/(2 if side==trees[0] else 1)
   truth=pi*(672-.8*s*s*(6-.4*s/3))*float(k)**3
   rr.append([side,k,d,r,route,v,e,disp,step,truth,abs(float(v)-truth),abs(float(v)-truth)/float(e),kept[2:-1],n[:-2],why])
 write(job,'tree k away fraction route value doubt rounded step own-law delta share kept total reason'.split(),rr)
 for tree in trees:
  g=[x for x in rr if x[0]==tree];print(tree,len(g),Counter(x[4] for x in g),max(x[11] for x in g),sum(int(x[12]) for x in g))
def collect(job):
 paired={};details=[];surfs=[];history=[];why=''
 for side in trees:
  for l in lines(job,side):
   if l.startswith('HIST '):history.append([side,l[5:]])
   if l.startswith('SURF '):surfs.append([side]+l.split()[1:])
   if l.startswith('DETAIL '):details.append([side,l[7:]])
   if l.startswith('METER '):details.append([side,l])
   if l.startswith('BEGIN '):details.append([side,l])
   if 'mesh fallback:' in l:why=l.split('mesh fallback:')[-1].strip()
   if not 'ROW ' in l or ' | ' not in l:continue
   name,tail=l.split('ROW ',1)[1].split(' | ',1);parts=tail.split(maxsplit=6)
   if parts[0]=='failed': parts=[parts[0],parts[1],'-','-','-','-',tail.split(maxsplit=2)[2]]
   route,t,v,e,vol,r,words=parts
   if name.startswith('shell '):
    _,i,c=name.split();c=float(c);a=[0,.1,.15][int(i)]
    t=conefig(a,c)
   t=float(t);delta=abs(t-float(v)) if t>0 and v!='-' else None
   if route=='exact' and delta is not None and delta>float(e)+.001 and side=='reviewS':print('exact miss',name,t,v,e)
   if route in ['L2','L3','L4'] and delta is not None and delta>float(e) and side=='reviewS':print('approx miss',name,t,v,e)
   paired.setdefault(name,{})[side]=[route,t,v,e,vol,r,delta,words,why];why=''
 if not paired:return
 groups=['main','trial']
 write(job,['case']+[g+'_'+h for g in groups for h in 'route target value doubt raw readable delta words trace'.split()],[[n]+sum([p.get(side,['']*9) for side in trees],[]) for n,p in paired.items()])
 for i,side in enumerate(trees):
  print(job,side,Counter(p[side][0] for p in paired.values() if side in p))
 if history:write('history',['tree','row'],history)
 if surfs:write('surface','tree case triangles zero open reused unbalanced'.split(),surfs)
 if details:write(job+'-detail',['tree','record'],details)
 for n,p in paired.items():
  if len(p)!=2:continue
  a,b=p.values()
  if a[0]!='failed' and b[0]=='failed' and not job.startswith('width'):print('LOSS',n,a[0],b[7])
 if job=='hunt2':
  for key in [['away','turned'],['alt1','alt2'],['near','middle','far']]:
   print(key,Counter((p[trees[0]][0],p[trees[1]][0]) for n,p in paired.items() if len(p)==2 and any(s in n for s in key)))
for job in ['width2','width3','ends2','hunt2','additional','later','follow','extra','warm','opposite','clean','printed']:collect(job)
