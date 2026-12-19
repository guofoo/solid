from finishgroups import *
def prod(a,b,c):
 return (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
def clip(tr,b):
 poly=tr
 if prod(*b)<0:b=b[::-1]
 if not prod(*b):return 0.
 for a,c in zip(b,b[1:]+b[:1]):
  out=[]
  for u,v in zip(poly,poly[1:]+poly[:1]):
   x=prod(a,c,u);y=prod(a,c,v)
   if x>=0:out.append(u)
   if (x>=0)!=(y>=0):out.append(tuple(p+(q-p)*(x/(x-y)) for p,q in zip(u,v)))
  poly=out
 return sum(abs(prod(poly[0],a,b))/2 for a,b in zip(poly[1:],poly[2:]))
def exactvol(ts):
 scale=max(x.as_integer_ratio()[1] for tr in ts for p in tr for x in p)
 val=0
 for tr in ts:
  a,b,c=[tuple(int(x*scale) for x in p) for p in tr]
  val+=sum(v*w for v,w in zip(a,cross(b,c)))
 return D(val)/D(6*scale**3)
f=open('coverage.tsv','w')
tsv(f,'name','triangle support verdict','kept planes','projected area','hand area','pair overlap','max area residual plus overlaps','allowance','coverage','V exact sum rounded 28 digits','V hand','A on +X within 1e-6','A strict on +X')
for n,d in itertools.chain(cases(),cases('extra.out'),cases('small.out')):
 h=hand(n);x=s[n];m=d['false'];ts=tri(m['raw']);tol=x['r']['tol'];areas=[];expected=[];over=[];kept=[0,4,5] if h['U'] else [0,1,4,5]
 for j in kept:
  k=j//2
  rect=[[(p[(k+1)%3],p[(k+2)%3]) for p in tr] for tr in ts if all(abs(p[k]-float(h['b'][j]))<=tol for p in tr)]
  areas.append(math.fsum(abs(prod(*t))/2 for t in rect))
  expected.append(float(h['a'][j]))
  over.append(math.fsum(clip(a,b) for a,b in itertools.combinations(rect,2)))
 err=max(abs(a-b)+o for a,b,o in zip(areas,expected,over));lim=8*tol*float(h['H'])
 X=float(h['b'][1]);near=math.fsum(math.hypot(*cross(sub(t[1],t[0]),sub(t[2],t[0])))/2 for t in ts if all(abs(p[0]-X)<=1e-6 for p in t))
 tsv(f,n,x['r']['why'],fmt(kept),fmt(areas),fmt(expected),fmt(over),err,lim,'OK' if err<=lim else 'missing/overlap',exactvol(ts),h['V'],near,x['r']['ar'][1])
 assert x['r']['why']!='OK' or err<=lim,(n,err,lim)
print('checked',len(s))
