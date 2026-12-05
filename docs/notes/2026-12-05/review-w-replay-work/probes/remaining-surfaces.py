from pathlib import Path
import json,sys,math
from math import *
r=Path(__file__).resolve().parents[1];o=r.parent
src=(o/'probes/oracles.py').read_text();exec(src[src.index('def nodes'):src.index('if __name__')]);N=nodes(48)
quad=lambda f,a,b:G(f,a,b,N);out={};S=json.loads((r/'surface-independent.json').read_text());B=json.loads((r/'oracle-rows.json').read_text());F=json.loads((r/'followup-independent.json').read_text())
def add(k,**kw):out.setdefault(k,{}).update(kw)
def both(n,**kw):
 for far in ['',', a million out']:
  s=kw.copy()
  if far and 'x' in s:s['x']+=1e6
  add('E/'+n+far,**s)
# Bored filleted box. Integrate directly over the hole disk and the cylindrical round it breaks.
t=4;rad=2;zs=13;d=4**2*(1-pi/4);vb=24000-40*d
cb=[0,-40*d*(10-t+t/(6*(1-pi/4)))/vb,-40*d*(15-t+t/(6*(1-pi/4)))/vb]
def depth(z):return 16+sqrt(max(0,16-(z-11)**2))
# Integrate in z=13+2 sin(a). The projected hole segment has width 4cos(a).
dv=quad(lambda a:8*cos(a)**2*depth(13+2*sin(a)),-pi/2,pi/2)
Mz=quad(lambda a:8*cos(a)**2*depth(13+2*sin(a))*(13+2*sin(a)),-pi/2,pi/2)
My=quad(lambda a:8*cos(a)**2*depth(13+2*sin(a))*(depth(13+2*sin(a))/2-10),-pi/2,pi/2)
delA=quad(lambda a:8*cos(a)**2*4/sqrt(16-(2+2*sin(a))**2),-pi/2,pi/2)
# Split at the point where the drill touches the seam of the round.
wall=2*(quad(lambda a:depth(13+2*sin(a)),0,pi/2)+quad(lambda a:depth(13+2*sin(a)),pi/2,2*pi))
V=vb-dv;A=5200+40*t*(pi/2-2)-2*d-delA-pi*rad**2+wall
add('W/fillet-with-bore',v=V,area=A,x=0,y=(vb*cb[1]-My)/V,z=(vb*cb[2]-Mz)/V,face0=640)
# PH sweep. Normal coordinate q, guide angle theta=2atan(t), volume element (speed-q*theta') dt dq dz.
def geom(t,q):return (30*(t-t**3/3)-q*2*t/(1+t*t),30*t*t+q*(1-t*t)/(1+t*t))
def posmom(i):return 10*quad(lambda t:quad(lambda q:geom(t,q)[i]*(30*(1+t*t)-q*2/(1+t*t)),-4,4),0,1)
M=[posmom(0),posmom(1)];C=geom(.5,0);tv=(.6,.8);nv=(-.8,.6)
def ordinate(s,q,mode):
 lo,hi=0,1
 for _ in range(53):
  t=(lo+hi)/2;p=geom(t,q);a=(p[0]-C[0],p[1]-C[1]);g=a[0]*tv[0]+a[1]*tv[1] if mode=='cross' else p[1]
  if g>s:hi=t
  else:lo=t
 rate=(2*atan(t));tangent=(cos(rate),sin(rate))
 if mode=='cross':return a[0]*nv[0]+a[1]*nv[1],1/(tangent[0]*tv[0]+tangent[1]*tv[1])
 return p[0],1/tangent[1]
for mode in ['cross','end']:
 def interval(s):
  if mode=='cross':
   a,ja=ordinate(s,-4,mode);b,jb=ordinate(s,4,mode);return a,b,ja+jb
  b,jb=ordinate(s,-4,mode);return 0,b,1+jb
 def cuts(a):
  z=sin(a);t0,t1,j=interval(z);L=t1-t0;w=2*cos(a)**2
  if mode=='cross':x,y=[C[i]+z*tv[i]+(t0+t1)*nv[i]/2 for i in range(2)]
  else:x,y=(t0+t1)/2,z
  return [w*L,w*x*L,w*y*L,w*j]
 dv,dx,dy,fl=[quad(lambda a:cuts(a)[i],-pi/2,pi/2) for i in range(4)]
 wall=quad(lambda a:interval(cos(a))[1]-interval(cos(a))[0],0,2*pi);V=3200-dv
 if mode=='cross':longwall=400+20*pi-quad(lambda a:2*cos(a)**2*ordinate(sin(a),-4,mode)[1],-pi/2,pi/2)
 for n in (['ph-spline-hole','ph-spline-cut'] if mode=='cross' else ['ph-spline-end-hole']):
  add('W/'+n,v=V,area=1600-fl+wall,x=(M[0]-dx)/V,y=(M[1]-dy)/V,z=0,face0=longwall if n=='ph-spline-hole' else 80 if mode=='cross' else 80-pi)
add('W/ph-spline',v=3200,area=1600,x=M[0]/3200,y=M[1]/3200,z=0,face0=80)
# Gate handle: tangent legs and a quarter annulus. Radial centroid of swept loop is R+r²/(4R).
q=json.loads(Path('samples/handle-and-funnel.solid').read_text())['items'];pts=[p['at'] for p in q[0]['sketch']['points']];p0,p1,p2,p3,cc=pts;A=p1[0]-p0[0];d=p3[1]-p2[1];R=p1[0]*0+cc[1];L=A+pi*R/2+d;cx=cc[0];cy=cc[1]+3
xs=(A*((p0[0]+p1[0])/2)+pi*R/2*(cx+2*(R+9/(4*R))/pi)+d*(cx+R))/L
ys=(A*3+pi*R/2*(cy-2*(R+9/(4*R))/pi)+d*(cy+d/2))/L
add('G/samples/handle-and-funnel.solid#3',v=pi*9*L,area=6*pi*L+18*pi,x=xs,y=ys,z=0,face0=6*pi*L)
# Gate funnel: four planar symmetries in each cross section; its centre moves by 3 mm in X.
H=40
def point(t,s):
 # Parameter on the right-to-upper half of one square side, for phi in [-pi/4,pi/4].
 x0,y0=10,40*t/pi;x1,y1=6*cos(t),6*sin(t)
 return (x0*(1-s)+x1*s,y0*(1-s)+y1*s,-6*s*sin(t),(1-s)*40/pi+6*s*cos(t),x1-x0,y1-y0)
def A(s):return 2*quad(lambda t:(lambda p:p[0]*p[3]-p[1]*p[2])(point(t,s)),-pi/4,pi/4)
def side(j,t,s):
 x,y,xt,yt,xs,ys=point(t,s);c=round(cos(j*pi/2));sn=round(sin(j*pi/2));dx=xt*c-yt*sn;dy=xt*sn+yt*c;ux=3+xs*c-ys*sn;uy=xs*sn+ys*c
 return hypot(H*hypot(dx,dy),dx*uy-dy*ux)
surf=sum(quad(lambda s:quad(lambda t:side(j,t,s),-pi/4,pi/4),0,1) for j in range(4))
V=H*quad(A,0,1);cy=H*H*quad(lambda s:s*A(s),0,1)/V;add('G/samples/handle-and-funnel.solid#6',v=V,area=400+36*pi+surf,x=-43+3*cy/H,y=cy,z=-10,face0=surf)
# First-face identities in the triangles path: cap or grouped swept wall, as traced for each recipe.
both("(facets' table) a ball with a hole",face0=40*pi*sqrt(91))
both("(facets' table) a part of two bodies (a ball and a rod apart)",face0=100*pi)
both("(facets' table) a plate with forty small holes",face0=20000-40*pi)
both("(facets' table) a torus cut flat through its middle",face0=2*pi*pi*20*5,x=-2*(20+25/80)/pi,y=0,z=0)
both("(facets' table) two balls mirrored",face0=400*pi)
both('a block with a round boss, mirrored and kept',face0=560)
both('a torus by a Revolve of a D (20/5)',face0=2*pi*(20*5*pi+50))
for n in ['arc-sweep','arc-sweep-hole']:
 a=S['W/'+n];ff=pi*pi*20*4
 if n.endswith('hole'):
  ff=a['area']-2*pi*16+pi-quad(lambda t:sqrt((20+sqrt(16-sin(t)**2))**2-(20-cos(t))**2),0,2*pi)
 add('W/'+n,face0=ff)
for n,f in [('ball-bore',48*pi*sqrt(128)),('circle-square-loft',S['W/circle-square-loft']['area']-16*pi-144),('circle-square-loft-hole',15*pi),('cone-bore',pi*(81-4)),('mirror-cross',B['W/replay-cross'].get('face0',0)),('pattern-cross',B['W/replay-cross'].get('face0',0))]:
 if f:add('W/'+n,face0=f)
for n in ['mirror-cross','pattern-cross']:
 vals=[v for k,v in B['W/replay-cross'].items() if k.startswith('face') and v>2000]
 if vals:add('W/'+n,face0=vals[0])
for n in ['mirror-pole','pattern-pole']:
 vals=[v for k,v in B['W/ball-trim-pole'].items() if k.startswith('face') and v>1500]
 if vals:add('W/'+n,face0=vals[0])
for n in ['coax-intersection0','coax-union1']:add('W/'+n,face0=900-pi*(5.00001 if 'intersection' in n else 5)**2)
for n in ['inclined-15-2','inclined-30-7.99999','inclined-45-8']:add('W/'+n,face0=100*pi)
a=S['W/inclined-67-8.00001'];R=10;rr=2;d=8.00001;angle=radians(67)
# Area cut out of both sides of stock from the full cylindrical surface.
lo=max(-R,d-rr);hi=min(R,d+rr);m=(hi+lo)/2;half=(hi-lo)/2
def shell(t):
 z=m+half*sin(t);return 4*R*half*cos(t)*sqrt(max(0,(d+rr-z)*(z-d+rr)))/sqrt(max(1e-100,(R-z)*(R+z)))
add('W/inclined-67-8.00001',face0=2400*pi-quad(shell,-pi/2,pi/2)/sin(angle))
# Facets at the translated location sometimes enumerate the same boundary in a different order.
both("a block with a round boss, mirrored and kept",face0=560)
add("E/a block with a round boss, mirrored and kept, a million out",face0=1200-16*pi)
add("E/a round boss and its mirror image on a block, a million out",face0=1200-32*pi)
add("E/(facets' table) a block with a round boss, a million out",face0=1200-25*pi)
add("E/a hole 5 deep from each side of a plate, a million out",face0=1200-9*pi)
add("E/a Sweep of a D along 25, a million out",face0=100*pi)
add("E/a Loft of two circles (10, 5, 20), a million out",face0=pi*15*hypot(5,20))
for direction in ['up','down']:add("E/a drafted Extrude "+direction+", a million out",face0=100*pi)
for name,R,rr,h in [("a cylinder r 10 drilled r 2 along "+a,10,2,40) for a in ['45 degrees','X','Z']]+[('a hole of 0.5 through a cylinder r 1000',1000,.25,100)]:
 ext=2*pi*R*h-8*R*rr*rr*quad(lambda t:cos(t)**2/sqrt(R*R-rr*rr*sin(t)**2),0,pi/2)
 add('E/'+name+', a million out',face0=ext)
 if R==10:
  for n in ['mirror-cross','pattern-cross']:add('W/'+n,face0=ext)
vol=pi*144*35-pi*.1**2*(12-.1/3)
yt=(pi*144*34.9*(-20+34.9/2)+quad(lambda y:pi*(12-(y-14.9))**2*y,14.9,15))/vol
both("(facets' table) a cylinder cut short, the cut's edge chamfered 0.1",x=0,y=yt,z=0)
add("E/(facets' table) a cylinder cut short, the cut's edge chamfered 0.1, a million out",face0=2*pi*12*34.9)
add("E/(facets' table) a cone shelled 0.3, a million out",face0=10*pi*hypot(10,20))
add("E/(facets' table) a cylinder shelled 0.3, a million out",face0=400*pi)
add('W/quarter-1mm',face0=30);add('W/quarter-thin',face0=225*pi)
for file,H,R in [('clamp-built.solid',36,10),('clamp.solid',40,12)]:
 h=H-14;wall=28*(h-sqrt(R*R-1))+2*quad(lambda rr:h-sqrt(rr*rr-1),R,R+1)-pi*2.75**2
 q={f'face{a}':wall for a in [6,7]}
 if file=='clamp-built.solid':
  for index,k in [(15,1.5),(16,.5),(17,1.5),(18,.5)]:q['face'+str(index)]=quad(lambda rr:sqrt(2)*rr*(k*pi-asin(1/rr)),R,R+1)
 both(file+': the chamfer on the slit rims',**q)
patch=4*3*1.65**2*quad(lambda t:cos(t)**2/sqrt(9-1.65**2*sin(t)**2),0,pi/2)
add('G/crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid',face3=14*6*(pi-acos(2.5/3))-patch)
for mode in ['cross','end']:
 def L(s):
  if mode=='cross':return ordinate(s,4,mode)[0]-ordinate(s,-4,mode)[0]
  return ordinate(s,-4,mode)[0]
 wall=quad(lambda a:L(cos(a)),0,2*pi)
 small=quad(lambda a:2*cos(a)**2*ordinate(sin(a),-4,mode)[1],-pi/2,pi/2)
 big=quad(lambda a:2*cos(a)**2*ordinate(sin(a),4,mode)[1],-pi/2,pi/2) if mode=='cross' else 0
 n='ph-spline-cut' if mode=='cross' else 'ph-spline-end-hole'
 add('W/'+n,face2=400+20*pi-small,face3=400-20*pi-big,face6=wall)
# The preview groups both internal tool walls as one face. Its other six faces are the four pierced rectangular sides and both untouched ends.
add('W/saddle-1e-05',face0=S['W/saddle-1e-05']['area']-(2*(1600-16*pi)+2*(1200-16*pi)+2400))
def octant():
 dims=[37,17,27];rad=3;vv=[];mm=[]
 def piece(v,c):vv.append(v);mm.append([v*x for x in c])
 piece(prod(dims),[x/2 for x in dims])
 for i in range(3):
  j,k=(i+1)%3,(i+2)%3;c=[x/2 for x in dims];c[i]=dims[i]+rad/2;piece(dims[j]*dims[k]*rad,c)
  c=[x+4*rad/(3*pi) for x in dims];c[i]=dims[i]/2;piece(dims[i]*pi*rad**2/4,c)
 piece(pi*rad**3/6,[x+3*rad/8 for x in dims])
 return [sum(q[j] for q in mm)/sum(vv)-off for j,off in enumerate([20,10,15])]
c=octant();add('W/trihedral-ball-patch',**dict(zip('xyz',c)))
def C(d):
 R=4-d;block=(20-2*d)*(30-2*d);loss=(1-pi/4)*R*R;y,z=6+R/(6*(1-pi/4)),11+R/(6*(1-pi/4))
 return block-loss,-loss*y,-loss*z
A,Y,Z=C(0)
def portion(i):
 def f(a):
  x=18+2*sin(a);dx=2*cos(a);v,y,z=C(2-2*cos(a))
  return dx*[v,x*v,y,z][i]
 return quad(f,0,pi/2)
v=38*A+portion(0);add('W/two-radii-chain',x=(-38*A+portion(1))/v,y=(38*Y+portion(2))/v,z=(38*Z+portion(3))/v)
both("(facets' table) a block with a ball's pocket",face0=1200-36*pi)
for n in ['sphere-void-0','sphere-void-45']:
 v=4*pi/3*(12**3-5**3);void=4*pi/3*5**3
 add('W/'+n,x=-2*void/v,y=-void/v,z=0,face0=4*pi*12**2)
add('W/two-roots#1',area=2*(120+110+132),x=0,y=0,z=0)
add('W/two-roots#2',area=78*pi,x=25,y=0,z=0)
for p in (o/'parts').glob('torus-plane-x*.solid'):
 it=json.loads(p.read_text())['items'];c=it[2]['position'][0]-25
 angles=sorted(set([-pi/2,pi/2,asin(max(-1,min(1,(abs(c)-12)/3)))]))
 def radial(t,which):
  rr=12+3*sin(t);span=2*pi if c>=rr else 0 if c<=-rr else 2*pi-2*acos(c/rr)
  return 18*rr*cos(t)**2*(span if which=='v' else -2*sqrt(max(0,(rr-abs(c))*(rr+abs(c)))))
 def integrate(which):
  return sum(quad(lambda u:radial(a+(b-a)*sin(u)**2,which)*(b-a)*sin(2*u),0,pi/2) for a,b in zip(angles,angles[1:]))
 V=integrate('v');add('W/'+p.stem,v=V,x=integrate('m')/V if V else 0,y=0,z=0)
# The two semicircular meridian arcs generate separate torus faces. Split the projected drill opening at rho=12.
for name,cx in [('inner',11),('outer',12),('seam',12.5)]:
 def part(lo,hi):
  if hi<=lo:return 0
  def ring(t):
   rho=lo+(hi-lo)*sin(t)**2;phi=4*asin(sqrt(max(0,(1-(rho-cx)**2)/(4*rho*cx))))
   return 6*phi*rho*(hi-lo)*sin(2*t)/sqrt(9-(rho-12)**2)
  return quad(ring,0,pi/2)
 outer=6*pi*(12*pi+6)-part(max(cx-1,12),cx+1)
 inner=6*pi*(12*pi-6)-part(cx-1,min(cx+1,12))
 add('W/torus-side-'+name,face0=outer,face1=inner)
(r/'remaining-independent.json').write_text(json.dumps(out,indent=2))
