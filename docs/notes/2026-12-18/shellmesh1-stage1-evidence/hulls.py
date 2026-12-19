from data import *
import subprocess
from replay import save
def convex(m,points):
 vs,ix,_=m
 scale=max(x.as_integer_ratio()[1] for p in vs+points for x in p)
 def exact(p):return tuple(int(x*scale) for x in p)
 v=[exact(p) for p in vs];q=[exact(p) for p in points]
 edges=collections.Counter()
 worst=0
 for f in ix:
  a,b,c=[v[j] for j in f];norm=cross(sub(b,a),sub(c,a))
  assert any(norm)
  worst=max(worst,max(sum(l*(x-y) for l,x,y in zip(norm,p,a)) for p in q)/math.hypot(*norm)/scale)
  for l,r in zip(f,f[1:]+f[:1]):edges[(l,r)]+=1
 assert all(e==1 and edges[(r,l)]==1 for (l,r),e in edges.items()) and set(v)<=set(q)
 return worst
f=open('hulls.tsv','w');tsv(f,'case','8 signed offsets','sweep points','hull checks','bad hulls','count','max outward mm','ulp H')
for n,d in cases():
 m=d['false'];h=hand(n);t=float(h['t']);stock=tri(m['stock']);u=m['offsets']
 good=len(u)==8 and all(abs(abs(x)-t)<=math.ulp(t)*3 for p in u for x in p) and len(set(tuple(x>0 for x in p) for p in u))==8
 swept=all(pts==[[a+b for a,b in zip(v,o)] for v in stock[j] for o in u] for j,pts in m['tool'])
 save('test.in',m['stock'],m['tool'])
 masks=[list(map(json.loads,l.split('\t')[1:])) for l in subprocess.check_output(['./intern'],stdin=open('test.in'),text=True).splitlines() if l.startswith('tool\t')]
 assert len(masks)==len(m['tool'])
 err=[convex(x,pts) for (j,pts),x in zip(m['tool'],masks)]
 worst=max(err);wrong=[j for (j,pts),e in zip(m['tool'],err) if e>0]
 tsv(f,n,good,swept,not wrong,fmt(wrong),len(masks),worst,math.ulp(float(h['H'])))
