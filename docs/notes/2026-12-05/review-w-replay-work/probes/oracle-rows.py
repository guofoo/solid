from pathlib import Path
from math import *
import json,re
from collections import defaultdict
r=Path(__file__).resolve().parents[1];old=r.parent
a={};candidates={}
def add(n,v=None,area=None,c=None,faces=None):
 a[n]={k:v for k,v in zip(['v','area','x','y','z'],[v,area]+list(c if c is not None else [None]*3)) if v is not None}
 if faces:candidates[n]=faces
def fun(e,**kw):return eval(e,globals(),kw)
# Local Gauss rule independently implemented in review W.
s=(old/'probes/oracles.py').read_text();exec(s[s.index('def nodes'):s.index("if __name__")]);N=nodes(80)
quad=lambda f,lo=0,hi=pi/2:G(f,lo,hi,N)
def cross(R,b,h,y0):
 root=lambda t:sqrt(max(0,R*R-b*b*sin(t)**2))
 rem=8*b*b*quad(lambda t:cos(t)**2*root(t));outer=2*pi*R*h-8*R*b*b*quad(lambda t:cos(t)**2/root(t));inner=8*b*quad(root);v=pi*R*R*h-rem
 return v,outer+inner+2*pi*R*R,[0,-y0*rem/v,0],[pi*R*R,outer,inner,inner/2,outer/2]
def bores(R,b,d,box):
 X,Y,Z=box
 # Independent slicing in z. The lower-radius bore remains inside the bigger one's height even with the chosen offsets.
 root=lambda t:sqrt(max(0,R*R-(d+b*sin(t))**2));j=pi/2
 V=unequal(R,b,d,N)
 v=X*Y*Z-pi*(R*R*X+b*b*Y)+V
 lo=max(-R,d-b);hi=min(R,d+b);w=(hi-lo)/2
 z=lambda t:(hi+lo)/2+w*sin(t)
 aa=lambda t:sqrt(max(0,(R-z(t))*(R+z(t))))
 bb=lambda t:sqrt(max(0,(b-(z(t)-d))*(b+(z(t)-d))))
 if R==b and d==0:goneX=goneY=8*R*R
 else:
  goneX=4*R*w*quad(lambda t:bb(t)/aa(t)*cos(t),-j,j)
  goneY=4*b*w*quad(lambda t:aa(t)/bb(t)*cos(t),-j,j)
 w1=2*pi*R*X-goneX;w2=2*pi*b*Y-goneY
 area=2*(X*Y+X*Z+Y*Z)-2*pi*(R*R+b*b)+w1+w2
 mz=4*w*quad(lambda t:z(t)*aa(t)*bb(t)*cos(t),-j,j)
 c=[0,0,(mz-pi*b*b*Y*d)/v]
 return v,area,c,[Y*Z-pi*R*R,X*Z-pi*b*b,X*Y,w1,w2,w1/2,w2/2]
# References for controls and generated rows. Translate analytically for the x=10^6 companion.
def both(name,v,A,c,F):
 for far in [False,True]:
  add('E/'+name+(', a million out' if far else ''),v,A,[c[0]+(1e6 if far else 0),*c[1:]],F)
for n,R,b,h,y in [('a cylinder r 10 drilled r 2 along '+k,10,2,40,-10) for k in ['X','Z','45 degrees']]+[('a hole of 0.5 through a cylinder r 1000',1000,.25,100,0)]:
 both(n,*cross(R,b,h,y))
for R,b,d in [(16,16,0),(16,12,0),(16,8,4)]:both(f'bores {R} and {b} crossing in a block, {d} apart',*bores(R,b,d,[160,80,120]))
v,A,c,F=cross(10,2,40,-10);add('W/replay-cross',v,A,c,F)
for n in ['cross-near-axis','cross-block','near-cross--1e-05','near-cross-1e-05','near-cross-0.001','near-cross--0.001']:
 p=old/'parts'/(n+'.solid')
 if not p.exists():continue
 items=json.loads(p.read_text())['items'];tools=[i for i in items if i.get('shape',{}).get('type')=='cylinder']
 if len(tools)==2:
  d=tools[1]['position'][2];add('W/'+n,*bores(4,3,d,[40,30,40]))
def spacing(n,w,h,D,d,far):
 R=D/2;u=pi*R*R+2*R*R*asin(d/D)+d*sqrt(R*R-d*d/4);v=h*(w*w-u);per=2*pi*R+4*R*asin(d/D)
 add(n,v,2*(w*w-u)+h*(4*w+per),[far-h*u*d/(2*v),0,0],[w*w-u,w*h,h*per/2,h*per])
for line in (r/'table.log').read_text().splitlines():
 if not line.startswith('ROW N3:'):continue
 n=line[4:].split(' | ')[0];nums=re.search(r'plate ([\d.]+)x([\d.]+)x[\d.]+ bored ([\d.]+), patterned ([^ ]+) apart',n);w,h,D,d=map(float,nums.groups());spacing('E/'+n,w,h,D,d,1e6 if 'million out' in n else 0)
for n,d in [('same-pattern-1e-5',1e-5),('same-pattern-3e-5',3e-5),('boolean-1e-5',1e-5),('boolean-3e-5',3e-5)]:spacing('W/'+n,30,200,10,d,0)
for n in ['axial','transverse','oblique','pole']:
 rr=1.5;d=10 if n=='pole' else 6;R=12
 def integ(f):return quad(lambda q:q*quad(lambda p:f(d+q*cos(p),q*sin(p)),0,2*pi),0,rr)
 l=lambda x,y:2*sqrt(R*R-x*x-y*y);v=4*pi*R**3/3-integ(l);outer=4*pi*R**2-integ(lambda x,y:4*R/l(x,y));wall=quad(lambda p:rr*l(d+rr*cos(p),rr*sin(p)),0,2*pi)
 c=[0,0,0];c[{'axial':0,'transverse':1,'oblique':2,'pole':1}[n]]=-integ(lambda x,y:x*l(x,y))/v
 add('W/ball-trim-'+n,v,outer+wall,c,[outer,wall])
for p in (old/'parts').glob('sphere-plane-*.solid'):
 n=p.stem;ax='xyz'.index(n[13]);d=json.loads(p.read_text())['items'][2]['position'][ax]-25;h=12+d;v=pi*h*h*(12-h/3);curved=24*pi*h;flat=pi*h*(24-h);c=[0]*3
 if v: c[ax]=-12+h*(8*12-3*h)/(4*(3*12-h))
 add('W/'+n,v,curved+flat,c,[curved,flat,curved/2,flat/2])
# Rectangular stock and closed one-face solids.
for n,dim in [('E/a box',(10,20,30)),('W/replay-box',(10,20,30))]:
 x,y,z=dim;add(n,x*y*z,2*(x*y+x*z+y*z),[0,0,0],[x*y,x*z,y*z])
for d in [.001,.00001,.0000001]:
 R=20.;s=R+d;h=40.;v=pi*h*(R*R+R*s+s*s)/3;sl=pi*(R+s)*hypot(h,d);area=sl+pi*(R*R+s*s);c=[0,h*d*(R+s)/(4*(R*R+R*s+s*s)),0]
 for n in ['E/a frustum of radii 20 and 20 + '+format(d,'.0e').replace('e-0','e-')+', 40 high','W/shallow-'+str(d)]:add(n,v,area,c,[pi*R**2,pi*s*s,sl])
# Torus cut in the plane x=c, by shells and by splitting its meridian at the original two arcs.
def clipped_torus(c):
 R=12;r0=3
 def span(p):return 2*pi if c>=p else (0 if c<=-p else 2*pi-2*acos(c/p))
 cuts=[-pi,0,pi]
 if 9<abs(c)<15:
  m=acos((abs(c)-R)/r0);cuts.extend([-m,m])
 def integrate(f):
  cut=sorted(set(cuts+[-pi/2,pi/2]));return [quad(lambda u:f((a+b+(b-a)*sin(u))/2)*(b-a)*cos(u)/2,-pi/2,pi/2) for a,b in zip(cut,cut[1:])]
 # Surface of revolution. Original sketch consists of the inner and the outer semicircles.
 def surf(t):p=R+r0*cos(t);return r0*p*span(p)
 side=fsum(integrate(surf));outer=fsum(integrate(lambda t:surf(t) if cos(t)>0 else 0))
 lo=max(9,abs(c));hi=15
 if hi<=lo:cap=0
 else:
  def capf(t):
   p=lo+(hi-lo)*sin(t)**2
   return 8*(hi-lo)*sqrt(max(0,9-(p-12)**2))*p*sin(t)*cos(t)/sqrt(max(1e-295,(p-abs(c))*(p+abs(c))))
  cap=quad(capf)
 return side+cap,[outer,side-outer,cap/2,cap]
for p in list((old/'parts').glob('torus-plane-x*.solid'))+[r/'side/torus-cut-x4.25.solid']:
 n=p.stem;c=json.loads(p.read_text())['items'][2]['position'][0]-25;ar,F=clipped_torus(c)
 fam='W/' if 'plane' in n else 'S/';add(fam+n,area=ar,faces=F)
for special in ['cone-areas','knob-oracles']:
 if not (r/(special+'.json')).exists():continue
 for n,row in json.loads((r/(special+'.json')).read_text()).items():
  a[n]={k:v for k,v in row.items() if k!='faces'};candidates[n]=row['faces']
# Face association only when an independently enumerated analytic face is isolated in area.
# Two adjacent faces with indistinguishable areas are left unassigned.
side=json.loads((r/'side-ref-all.json').read_text())
for n,x in side.items():
 if 'face_candidates' in x and 'S/'+n not in candidates:candidates['S/'+n]=x['face_candidates']
for series in ['head','main']:
 for p in r.glob(series+'-*.tsv'):
  if not p.name.endswith(('corpus.tsv','side.tsv','author.tsv','gate.tsv')):continue
  for s in p.read_text().splitlines():
   f=s.split('\t')
   if len(f)!=9 or f[0]!='Q' or not f[2].startswith('face') or f[1] not in candidates:continue
   vals=sorted(set(candidates[f[1]]));y=float(f[3]);near=sorted(vals,key=lambda x:abs(x-y))
   if near and abs(near[0]-y)<max(.025,abs(y)*(.012 if f[7]=="false" else .00005)) and (len(near)==1 or abs(near[1]-y)>max(.025,10*abs(near[0]-y))):
    a.setdefault(f[1],{})[f[2]]=near[0]
(r/'oracle-rows.json').write_text(json.dumps(a,indent=2))
