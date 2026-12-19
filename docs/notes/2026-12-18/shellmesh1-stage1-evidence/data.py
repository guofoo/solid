import json,os,math,collections,itertools,sys,re
from pathlib import Path
from decimal import Decimal as D
P=Path(os.environ['P']);os.chdir(P)
bad=json.load(open('bad.json'));selected=Path('selected').read_text().split()
def cases(f='capture.out'):
 data=None
 for l in open(f):
  a=l.strip().split('\t');k=a[0]
  if k=='case':
   if data:yield name,data
   name=a[1];data={};continue
  if k=='mode':m=data[a[1]]={'open':[],'tool':[]}
  elif k in ['stock','inner','raw']:m[k]=list(map(json.loads,a[1:]))
  elif k in ['display','offsets']:m[k]=json.loads(a[1])
  elif k=='open':m[k].append([int(a[1]),json.loads(a[2]),int(a[3]),int(a[4])])
  elif k=='tool':m[k].append([int(a[1]),json.loads(a[2])])
  else:m[k]=a[1:]
 if data:yield name,data
def hand(n):
 kind,o,k,t=re.fullmatch(r'(\w+)_(\d)K(\d+)T([.\d]+)',n).groups()
 k=D(k);t=D(t);U=o=='3';W,H,Z=20*k,24*k,12*k
 w=W-(1 if U else 2)*t;z=Z-2*t;S=W*Z-w*z;Y=H/2 if kind=='box' else D(0)
 b=[-W/2,W/2,-Y,H-Y,-Z/2,Z/2]
 i=[-W/2+t,W/2 if U else W/2-t,-Y,H-Y,-Z/2+t,Z/2-t]
 a=[H*Z]*2+[W*Z]*2+[W*H]*2
 c=[H*z]*2+[w*z]*2+[H*w]*2
 r=[H*Z,H*2*t if U else H*Z,S,S,W*H,W*H,H*z,0 if U else H*z,0,0,H*w,H*w]
 return dict(t=t,b=b,i=i,a=a,c=c,r=r,V=S*H,A=sum(r),stock=W*H*Z,inner=w*z*H,X=-w*z*t/(2*S) if U else D(0),Y=H/2-Y,U=U,H=H)
def tri(m):
 v,t,_=m
 return [[v[i] for i in x] for x in t]
def cross(a,b):return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def sub(a,b):return tuple(x-y for x,y in zip(a,b))
def dot(a,b):return math.fsum(x*y for x,y in zip(a,b))
def bounds(ts):return [f(p[j] for t in ts for p in t) for j in range(3) for f in (min,max)]
def fmt(xx):return ','.join(str(x) for x in xx)
def tsv(f,*vals):print(*vals,sep='\t',file=f)
def overlap(t,axis,i,tol):
 poly=t
 for ax in range(3):
  if ax==axis:continue
  for sign,cut in [(1,i[2*ax]+tol),(-1,i[2*ax+1]-tol)]:
   q=[]
   for a,b in zip(poly,poly[1:]+poly[:1]):
    da,db=sign*(a[ax]-cut),sign*(b[ax]-cut)
    if da>=0:q.append(a)
    if (da<0)!=(db<0):q.append([x+(y-x)*da/(da-db) for x,y in zip(a,b)])
   poly=q
 if len(poly)<3:return 0
 return sum(abs(cross(sub(b,poly[0]),sub(c,poly[0]))[axis])/2 for b,c in zip(poly[1:],poly[2:]))
def measure(ts,h,phase,eps=None):
 b,i=([float(x) for x in h[k]] for k in ('b','i'));H=float(h['H']);tol=eps or max(1e-9,16*math.ulp(H))
 t=float(h['t']);U=h['U'];rims=[2,3]+([1] if U else [])
 target=list(map(float,h[phase])); planes=b if phase=='a' else i if phase=='c' else b+i
 loc=[(j,(j//2)%3,p) for j,p in enumerate(planes) if target[j]]
 areas=[[] for _ in planes]; counts=[0]*len(planes);other=[];rev=cover=outside=0;ds=collections.defaultdict(list);edges=collections.Counter();flat=0;vols=[];maxerr=0;worst=None
 for idx,tr in enumerate(ts):
  a,y,z=tr;v=cross(sub(y,a),sub(z,a));area=math.hypot(*v)/2
  if not area:flat+=1;continue
  for l,q in zip(tr,tr[1:]+tr[:1]):
   l=tuple(l);q=tuple(q);edges[(l,q)]+=1
  vols.append(dot(a,v)/6)
  err,j,ax=min((max(abs(a[d]-p),abs(y[d]-p),abs(z[d]-p)),j,d) for j,d,p in loc)
  if err>maxerr:maxerr=err;worst=(idx,j,tr)
  if phase!='a' and (j>=6 or phase=='c') and j%6 not in rims and err<t/2:
   ds[j%6].extend(abs(q[ax]-b[j%6]) for q in tr)
  if err>tol:other.append(area);continue
  areas[j].append(area);counts[j]+=1
  if v[ax]*(-1 if j%2==0 else 1)*(-1 if j>=6 else 1)<0:rev+=area
  if phase=='r':
   if j in rims:cover+=overlap(tr,ax,i,tol)
   if j>=6 and any(q[0]>i[1]+tol or q[0]<i[0]-tol or q[2]>i[5]+tol or q[2]<i[4]-tol for q in tr):outside+=area
 ar=[math.fsum(x) for x in areas];volume=math.fsum(vols);otherarea=math.fsum(other)
 err=max(abs(x-y) for x,y in zip(ar,target));gap=sum(max(0,n-edges[(q,l)]) for (l,q),n in edges.items());multi=sum(n>1 for n in edges.values())
 wrong=[]
 if maxerr>tol:wrong.append('off')
 if cover>tol*H:wrong.append('rim')
 if outside>tol*H:wrong.append("outside")
 if rev>tol*H:wrong.append('reverse')
 if err>tol*H*8:wrong.append('coverage')
 if max(map(abs,sub(bounds(ts),i if phase=='c' else b)))>tol:wrong.append('extent')
 return dict(n=len(ts),bounds=bounds(ts),vol=volume,area=sum(ar)+otherarea,ar=ar,other=otherarea,rev=rev,overlap=cover,outside=outside,maxerr=maxerr,worst=worst,counts=counts,flat=flat,multi=multi,gap=gap,ds={k:(min(v),max(v)) for k,v in ds.items()},why=','.join(wrong) or 'OK',tol=tol)
