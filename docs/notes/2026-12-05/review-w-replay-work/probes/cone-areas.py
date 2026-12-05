from math import *
import json
from pathlib import Path
r=Path(__file__).resolve().parents[1];old=r.parent
src=(old/'probes/oracles.py').read_text();exec(src[src.index('def nodes'):src.index("if __name__")]);N=nodes(80)
def q(f,a,b):return G(f,a,b,N)
def Q(f):return q(f,0,2*pi)
ans={}
for d in [0,2.2]:
 R=lambda y:6-y/3
 def disk(f):return q(lambda rad:Q(lambda u:rad*f(rad*cos(u),d+rad*sin(u))),0,2)
 chord=lambda y,z:2*sqrt(R(y)**2-z*z)
 v=pi*18*(81+27+9)/3-disk(chord);cy=(q(lambda y:y*pi*R(y)**2,-9,9)-disk(lambda y,z:y*chord(y,z)))/v;cz=-disk(lambda y,z:z*chord(y,z))/v
 skin=pi*12*hypot(18,6)-disk(lambda y,z:4*R(y)*sqrt(1+1/9)/chord(y,z))
 bore=Q(lambda u:2*chord(2*cos(u),d+2*sin(u)))
 ans['W/cone-cross-'+str(d)]={'v':v,'area':skin+bore+90*pi,'x':0,'y':cy,'z':cz,'faces':[81*pi,9*pi,skin,bore,bore/2,skin/2]}
# In fixed-x slices, the cone exposes a band |z|<sqrt(81-x²). When the circular section would pass outside the stock, keep its two arcs near z=0.
def rt(x):return 2+x/15
a=1+1/225;b=4/15;c=-77;x1=(-b-sqrt(b*b-4*a*c))/(2*a);x2=(-b+sqrt(b*b-4*a*c))/(2*a)
def P(f):
 def term(l,h):
  return q(lambda t:f((l+h+(h-l)*sin(t))/2)*(h-l)*cos(t)/2,-pi/2,pi/2)
 return fsum(term(l,h) for l,h in [(-9,x1),(x1,x2),(x2,9)])
def strip(x):
 rad=rt(x);lim=min(rad,sqrt(max(0,81-x*x)));return 2*(lim*sqrt(max(0,rad*rad-lim*lim))+rad*rad*asin(min(1,lim/rad)))
v=1620*pi-P(strip)
tool=P(lambda x:4*rt(x)*asin(min(1,sqrt(81-x*x)/rt(x)))*sqrt(1+1/225))
def removed(x):
 z=sqrt(max(0,81-x*x));y=sqrt(max(0,rt(x)**2-z*z))
 return 36*y/z
outer=2*pi*9*20-P(removed)
ans['W/conical-tool-cross']={'v':v,'area':162*pi+outer+tool,'x':-P(lambda x:x*strip(x))/v,'y':0,'z':0,'faces':[81*pi,outer,tool,tool/2,outer/2]}
for n,x in ans.items():print(n,x)
(r/'cone-areas.json').write_text(json.dumps(ans,indent=2))
