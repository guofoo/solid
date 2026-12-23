import resource,math,csv,pathlib
resource.setrlimit(resource.RLIMIT_CPU,(90,90))
from math import sqrt,asin,cos,sin,pi
from analyze import write
p=pathlib.Path(__file__).parent
def integral(d,f,n=200):
 return (d/(3*n))*sum(f(d*i/n)*(1 if i==0 or i==n else 2 if i%2==0 else 4) for i in range(n+1))
def truth(l,b,tool,s,loss):
 # Cut the y>=0 half of the ring, at -5..l in its own axial coordinate.
 n=2 if b else 1
 ang=pi/2+asin(l/5)
 q=lambda w:sqrt(25-(l-w)**2)
 area=(l*q(0)+25*ang)/2
 v=80000-n*24*pi*area-loss
 # Top half annulus, two front chord strips, inner and outer swept walls.
 skin=13600+n*(120*pi*ang-24*pi*q(0)-4*area)
 x=lambda u,w:sqrt((12+q(w))**2-u*u)
 length=lambda u,w:50-n*x(u,w)
 skin-=integral(s,lambda u:length(u,0))+integral(s,lambda w:length(0,w))
 def add(t):
  if tool=='Chamfer':u,w,j,ds=t,s-t,1,sqrt(2)
  else:u,w,j,ds=s*(1-cos(t)),s*(1-sin(t)),s*sin(t),s
  # The other end is square in the one notched case.
  caps=integral(w,lambda d:(2-n)+n*5*(12+q(d))/(q(d)*x(u,d)))
  return ds*length(u,w)-j*caps
 skin+=integral(s if tool=='Chamfer' else pi/2,add)
 return v,skin
walls=list(csv.DictReader(open(p/'walls.tsv'),delimiter='\t'))
out=[]
for build in ['Before','After']:
 rows=[l.split('\t')[1:] for l in (p/('torus'+build+'.out')).read_text().splitlines() if l.startswith('DATA\t')]
 assert len(rows)==24
 for r,base in zip(rows,walls):
  l,b,op,s,hand,loss,v,dv,a,da,rv,ra,exact,sentence=r
  assert abs(float(loss)-float(base[build.lower()]))<0.000001
  volume,skin=truth(float(l),b=='true',op,float(s),float(hand))
  out.append(dict(build=build,wall=base['wall'],finish=base['finish'],V=volume,shownV=v,dV=dv,insideV=abs(float(v)-volume)<=float(dv),A=skin,shownA=a,dA=da,insideA=abs(float(a)-skin)<=float(da),rawV=rv,rawA=ra,exact=exact,sentence=sentence))
 print(build,len(rows),sum(not r['insideV'] for r in out[-24:]),sum(not r['insideA'] for r in out[-24:]))
write('torus',out)
