from pathlib import Path
import json,math,re
from math import *
root=Path(__file__).resolve().parents[1];old=root.parent
src=(old/'probes/oracles.py').read_text();exec(src[src.index('def nodes'):src.index('if __name__')]);N=nodes(48)
quad=lambda f,a,b:G(f,a,b,N)
refs={};faces={}
def put(n,a,c,ff,**kwargs):
 k='W/'+n;refs[k]=dict(area=a,**dict(zip('xyz',c)),**kwargs);faces[k]=ff
def crossed(R,r,d):
 lo=max(-R,d-r);hi=min(R,d+r)
 if hi<=lo:return [0]*4
 if R==r and d==0:return 16*R**3/3,0,8*R**2,8*r**2
 # Resolve endpoint square roots separately, including a nearly-coincident second root outside the interval.
 knots={lo,hi,(lo+hi)/2}
 for edge,sign,gap in [(lo,1,abs(-R-(d-r))),(hi,-1,abs(R-(d+r)))]:
  if gap>0:
   while gap<hi-lo:
    knots.add(edge+sign*gap);gap*=4
 knots=sorted(knots);sums=[0]*4
 for a,b in zip(knots,knots[1:]):
  for t,w0 in N:
   phi=(1+t)*pi/4;w=w0*pi/4;step=(b-a)*sin(phi)**2;z=a+step;h=(b-a)*sin(2*phi)*w
   # Compute distance to each cylinder endpoint without subtracting rounded values near the endpoint.
   zl=step;zh=(b-a)*cos(phi)**2
   A=sqrt(max(0,(R+a+zl)*(R-b+zh)));B=sqrt(max(0,((a-(d-r))+zl)*((d+r-b)+zh)))
   if not A or not B:continue
   for i,f in enumerate([4*A*B,4*z*A*B,4*R*B/A,4*r*A/B]):sums[i]+=h*f
 return sums
for p in (old/'parts').glob('*.solid'):
 n=p.stem;it=json.loads(p.read_text())['items']
 if n.startswith(('near-cross','saddle','cross-near','cross-block','inclined')):
  angled=n.startswith('inclined')
  R=10 if angled else 4;r=it[1 if angled else 2]['shape']['radius'];tool=it[1 if angled else 2];d=tool['position'][2]
  ang=radians(tool['rotation'][2]) if angled else pi/2;sn=abs(sin(ang));common,M,outer,inner=crossed(R,r,d)
  if angled:
   v=pi*R**2*120-common/sn;ff=[pi*R**2,2*pi*R*120-outer/sn,inner/sn];ar=2*ff[0]+ff[1]+ff[2];c=[0,0,-M/sn/v]
  else:
   v=48000-pi*R**2*40-pi*r**2*30+common;w1=2*pi*R*40-outer;w2=2*pi*r*30-inner
   ff=[30*40-pi*R**2,40*40-pi*r**2,40*30,w1,w2];ar=2*sum(ff[:3])+w1+w2;c=[0,0,(M-pi*r*r*30*d)/v]
  put(n,ar,c,ff+[a/2 for a in ff],v=v)
 elif n in ['arc-sweep','arc-sweep-hole']:
  t=4;R=20;A=2*pi*t*t+pi*pi*R*t;v=pi*pi*R*t*t/2;cx=2*(R+t*t/(4*R))/pi;cy=20-cx
  ff=[pi*t*t,pi*pi*R*t]
  if n.endswith('hole'):
   # The drill travels along +x. The terminal surface is x=sqrt((R+sqrt(t²-z²))²-(R-y)²).
   def exit(y,z):return sqrt((R+sqrt(t*t-z*z))**2-(R-y)**2)
   disk=lambda f:quad(lambda s:s*quad(lambda theta:f(s*cos(theta),s*sin(theta)),0,2*pi),0,1)
   dv=disk(exit);mx=disk(lambda y,z:exit(y,z)**2/2);my=disk(lambda y,z:y*exit(y,z))
   wall=quad(lambda a:exit(cos(a),sin(a)),0,2*pi)
   rem=disk(lambda y,z:hypot(1,hypot((R-y)/exit(y,z),-z*(R+sqrt(t*t-z*z))/(sqrt(t*t-z*z)*exit(y,z)))))
   ff=[ff[0],ff[0]-pi,ff[1]-rem,wall];A=sum(ff);cx=(v*cx-mx)/(v-dv);cy=(v*cy-my)/(v-dv);v-=dv
  put(n,A,[cx,cy,0],ff,v=v)
 elif n in ['circle-square-loft','circle-square-loft-hole']:
  R=4;A=6;H=20;hole=n.endswith('hole')
  # A side is the ruled blend between an octant of circle and half of a straight square side.
  # Both profiles start at the corresponding square diagonal as in the W construction.
  def f(t,s,side):
   x0=R*cos(t);y0=R*sin(t);x1=A;y1=4*A*t/pi
   x=(1-s)*x0+s*x1;y=(1-s)*y0+s*y1;xt=-(1-s)*y0;yt=(1-s)*x0+s*4*A/pi
   if side:return hypot(hypot(H*yt,H*xt),xt*(y1-y0)-yt*(x1-x0))
   return x*yt-y*xt
  sec=lambda s:4*quad(lambda t:f(t,s,False),0,pi/4)
  wall=8*quad(lambda s:quad(lambda t:f(t,s,True),0,pi/4),0,1)
  v=H*quad(sec,0,1)-hole*pi*H;z=(H*H*quad(lambda s:s*sec(s),0,1)-hole*pi*H*H/2)/v
  ff=[pi*R**2-hole*pi,4*A*A-hole*pi,wall]+([2*pi*H] if hole else [])
  put(n,sum(ff),[0,0,z],ff+[wall/4,wall/8],v=v)
 elif n in ['concentric-blind','opposed-blind']:
  b=it[2]['hole']['diameter']/2;a=it[1]['hole']['diameter']/2;d=it[2]['hole']['at']['point'][0];Aa=pi*a*a;Ab=pi*b*b
  if d==0:U=Ab;per=2*pi*b;mu=0
  else:U=Aa+2*a*a*asin(d/(2*a))+d*sqrt(a*a-d*d/4);per=2*pi*a+4*a*asin(d/(2*a));mu=d*U/2
  v=180000-90*(Aa+Ab)-20*U;ff=[900-Aa,900-Ab,6000,90*2*pi*a,90*2*pi*b,20*per,U-Aa,U-Ab];A=sum(ff)+3*6000
  c=[-(90*Ab*d+20*mu)/v,-(55*90*(Aa-Ab))/v,0];put(n,A,c,ff,v=v)
 elif n in ['pattern-round','mirror-round']:
  a=it[0]['shape']['radius'];h=it[0]['shape']['height'];num=2 if n.startswith('mirror') else 3
  put(n,num*2*pi*a*(a+h),[0 if num==2 else 24,0,0],[pi*a*a,2*pi*a*h])
 elif n=='parted':
  ff=[18*20,18*30,20*30];put(n,4*sum(ff),[0]*3,ff)
 elif n=='hundred-metres':
  ff=[100000**2-pi*.25,4*100000,4*pi];put(n,2*ff[0]+4*ff[1]+ff[2],[0]*3,ff)
 elif n.startswith('torus-side-'):
  R=12;rr=3;cx=it[2]['position'][0];z=lambda x,y:sqrt(rr*rr-(hypot(x,y)-R)**2)
  disk=lambda f:quad(lambda t:t*quad(lambda a:f(cx+t*cos(a),t*sin(a)),0,2*pi),0,1)
  dv=2*disk(z);v=2*pi*pi*R*rr*rr-dv;rem=2*disk(lambda x,y:rr/z(x,y));wall=2*quad(lambda a:z(cx+cos(a),sin(a)),0,2*pi)
  ff=[4*pi*pi*R*rr-rem,wall];put(n,sum(ff),[-2*disk(lambda x,y:x*z(x,y))/v,0,0],ff+[x/2 for x in ff],v=v)
 else:continue
# Face candidates are analytical. Match only an isolated value.
for nm in ['head-corpus.tsv','main-corpus.tsv']:
 for s in (root/nm).read_text().splitlines():
  q=s.split('\t')
  if len(q)!=9 or not q[2].startswith('face') or q[1] not in faces:continue
  y=float(q[3]);vals=sorted(set(faces[q[1]]),key=lambda v:abs(v-y));tol=max(5e-5,abs(y)*1e-5)
  if abs(y-vals[0])<tol and (len(vals)==1 or abs(y-vals[1])>max(1e-7,8*abs(y-vals[0]))):refs[q[1]][q[2]]=vals[0]
refs['S/tiny-prism']={'face0':.01*.012}
(root/'surface-independent.json').write_text(json.dumps(refs,indent=2))
