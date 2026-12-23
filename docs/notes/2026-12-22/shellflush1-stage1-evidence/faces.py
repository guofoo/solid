from planes import *
from math import dist
import re
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def diff(a,b):return [x-y for x,y in zip(a,b)]
def cross(a,b):return [a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3)]
def fmt(pts):return ' '.join(','.join(f'{x:.10f}' for x in p) for p in pts)
def report(prefix,mini):
 k=.25;t=.05;s=hypot(k,1)
 X=-80+t;Y=70-t;Z=40-t;U=52-t
 xb=80-s*t;xd=xb-k*Z; xf=70-t;zf=(xb-xf)/k
 L=X if mini else 50+t
 lo=t if mini else -4+t
 hi=Y if mini else 4-t
 # hand loops
 a,b,c,d=(X,-Y,0),(xb,-Y,0),(xb,Y,0),(X,Y,0)
 e,f,g,h=(X,-Y,Z),(xd,-Y,Z),(xd,Y,Z),(X,Y,Z)
 i,j,q,r=(L,lo,Z),(xd,lo,Z),(xf,lo,zf),(xf,lo,U)
 m,n,o,p=(L,hi,Z),(xd,hi,Z),(xf,hi,zf),(xf,hi,U)
 l,u=(L,lo,U),(L,hi,U)
 hand={
 'left':[a,d,u,l,i,e] if mini else [a,d,h,e],
 'stock-':[a,b,f,e],
 'stock+':[d,c,o,p,u] if mini else [d,c,g,h],
 'slope':[b,c,o,q,j,f] if mini else [b,c,g,n,o,q,j,f],
 'deck':[e,f,j,i] if mini else [e,f,j,i,m,n,g,h],
 'front':[r,p,o,q],
 'cap':[l,r,p,u],
 'boss-':[i,j,q,r,l]}
 if not mini:hand.update({'back':[i,m,u,l],'boss+':[m,n,o,p,u]})
 dest='small-faces.tsv' if mini else 'faces.tsv'
 with (D/dest).open('w') as out:
  wr=csv.writer(out,delimiter='\t',lineterminator='\n')
  wr.writerow('trial face name parentOffsetNormal offsetConstant areaByPlanes integratedArea difference maximumVertexPlaneMiss handCorners builtCorners missing extra carrier'.split())
  for trial,file in prefix:
   fs=[line.split('\t') for line in (D/(file+'.out')).read_text().splitlines() if line.startswith('FACE\t')]
   print(trial,len(fs))
   seen=set()
   for _,num,area,points,carrier in fs:
    ps=[tuple(map(float,p.split(':')[1].split(','))) for p in points.split()]
    org,axis=[tuple(map(float,r)) for r in re.findall('x: ([^,]+), y: ([^,]+), z: ([^ ]+)',carrier)]
    def score(n):
     return max(abs(dot(axis,diff(p,org))) for p in hand[n])
    name=min(hand,key=score)
    if score(name)>1e-7:continue
    seen.add(name)
    vs=hand[name]
    A=abs(sum(dot(axis,cross(x,y)) for x,y in zip(vs,vs[1:]+vs[:1])))/2
    def miss(x,y):return [pt for pt in x if min(dist(pt,p) for p in y)>1e-7]
    wr.writerow([trial,num,name,fmt([axis]),dot(axis,vs[0]),A,area,float(area)-A,max(abs(dot(axis,diff(p,org))) for p in ps),fmt(vs),points,fmt(miss(vs,ps)),fmt(miss(ps,vs)),carrier])
   print('missing planes',set(hand)-seen)
report([('base','trace'),('K-equivalent','Ktrace2')],False)
if (D/'basesmall.out').exists():report([('base','basesmall'),('K','Ksmall')],True)
