from pathlib import Path
import json
from math import *
r=Path(__file__).resolve().parents[1];src=(r.parent/'probes/oracles.py').read_text();exec(src[src.index('def nodes'):src.index("if __name__")]);N=nodes(96)
def intg(f,a=0,b=pi/2):return G(f,a,b,N)
def lens(R):
 # Common disk area, slice along z; circular segment formula.
 if R<=17:return 0.
 x=(400+R*R-9)/40
 def segment(a,b):return a*a*acos(min(1,b/a))-b*sqrt(max(0,a*a-b*b))
 return segment(R,x)+segment(3,20-x)
def angle(R):return 0 if R<=17 else 2*acos(min(1,(R*R+391)/(40*R)))
def wall(R):return 0 if R<=17 else 6*acos(min(1,(409-R*R)/120))
t0=acos(.25);R=lambda t:16+4*cos(t)
def close(f):return intg(lambda s:2*t0*s*f(t0*(1-s*s)),0,1)
def piece(f):return close(f)+intg(f,t0,pi/2)
arc=lambda R:R*(2*pi-12*angle(R))
D=9*pi-(9*acos(2.5/3)-2.5*sqrt(9-2.5**2));per=6*(pi-acos(2.5/3))+2*sqrt(9-2.5**2)
outer=14*arc(20);skin=piece(lambda t:4*arc(R(t)));flute=14*wall(20)+close(lambda t:4*cos(t)*wall(R(t)))
end=pi*12.5**2-D;shoulder=pi*(400-12.5**2)-12*lens(20);stem=2*pi*12.5*6;top=pi*16**2
area=end+shoulder+stem+outer+skin+12*flute+top+D+14*per
def xy(y,P):return pi*P**2-12*lens(P) if P>=17 else pi*P**2
vol=pi*12.5**2*6+xy(0,20)*14+piece(lambda t:4*cos(t)*xy(0,R(t)))-14*D
mom=pi*12.5**2*18+13*xy(0,20)*14+piece(lambda t:(20+4*sin(t))*4*cos(t)*xy(0,R(t)))-98*D
xm=14*2/3*(9-2.5**2)**1.5
def patch(B,s):return 4*B*s*s*intg(lambda t:cos(t)**2/sqrt(B*B-s*s*sin(t)**2))
s=1.65;delta=lambda t:sqrt(12.5**2-s*s*sin(t)**2)-sqrt(9-s*s*sin(t)**2)
cut=4*s*s*intg(lambda t:cos(t)**2*delta(t));new_bore=4*s*intg(delta)
A2=area-patch(12.5,s)-patch(3,s)+new_bore;V2=vol-cut
ans={}
for n,V,A,X,Y,faces in [('knob2.solid',vol,area,xm/vol,mom/vol,[]),('knob-hole-timeout.solid',V2,A2,(xm+(12.5**2-9)*pi*s*s/2)/V2,(mom-3*cut)/V2,[new_bore])]:
 print(n,V,A,X,Y,end,flute,skin)
 for line in Path('tools/gate/volumes.txt').read_text().splitlines():
  p=line.split(' | ')[0]
  if Path(p).name==n:
   ans['G/'+p]={'v':V,'area':A,'x':X,'y':Y,'z':0,'faces':[end,shoulder,top,flute,skin,outer,outer/12,stem,stem-patch(12.5,s),D,14*(6*(pi-acos(2.5/3))),28*sqrt(9-2.5**2),*faces]}
(r/'knob-oracles.json').write_text(json.dumps(ans,indent=2))
