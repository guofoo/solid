from pathlib import Path
from math import *
import json,re
r=Path(__file__).resolve().parents[1];refs={}
def box(x,y,z):return x*y*z,2*(x*y+x*z+y*z)
def sphere(r):return 4*pi*r**3/3,4*pi*r*r
def tor(R,r):return 2*pi*pi*R*r*r,4*pi*pi*R*r
def cylinder(r,h):return pi*r*r*h,2*pi*r*(h+r)
def cone(a,b,h):return pi*h*(a*a+a*b+b*b)/3, pi*((a+b)*hypot(h,a-b)+a*a+b*b)
def rounded(a,b,c,r):
 # Parallel body of a rectangular core: six slabs, quarter-cylinder edge roundings and eight octants.
 x,y,z=a-2*r,b-2*r,c-2*r
 v=x*y*z+2*r*(x*y+x*z+y*z)+pi*r*r*(x+y+z)+4*pi*r**3/3
 A=2*(x*y+x*z+y*z)+2*pi*r*(x+y+z)+4*pi*r*r
 return v,A
def reg(n,v,A=None,centre=[0,0,0],facet=False):
 name='E/'+("(facets' table) " if facet else '')+n
 for far in [False,True]:
  d={'v':v}
  if A is not None:d['area']=A
  if centre is not None:d.update(x=centre[0]+(1e6 if far else 0),y=centre[1],z=centre[2])
  refs[name+(', a million out' if far else '')]=d
def F(n,*a):reg(n,*a,facet=True)
reg('a box',*box(10,20,30));reg('a cylinder',*cylinder(10,40));reg('a ball r 10',*sphere(10))
def fr(n,a,b,h,base=0,facet=False):
 y=h*(a*a+2*a*b+3*b*b)/(4*(a*a+a*b+b*b));reg(n,*cone(a,b,h),[0,base+y,0],facet)
fr('a cone (frustum 6/2, 15)',6,2,15,-7.5)
for t in [2,5,.2]:
 for count,name in [(1,'one edge'),(4,'four edges')]:
  loss=t*t*(1-pi/4);v=24000-count*40*loss;A=5200+count*(40*t*(pi/2-2)-2*loss)
  y=10-t+t/(6*(1-pi/4));z=15-t+t/(6*(1-pi/4));c=[0,-40*loss*y/v,-40*loss*z/v] if count==1 else [0,0,0]
  if t in [2,5]:F(f'a box with {name} filleted {t}',v,A,c)
  if (count,t) in [(1,2),(4,5)]:reg(f'a box, {name} filleted {t}',v,A,c)
  if t==.2 and count==1:F('a block with one tiny fillet',v,A,c)
 if t in [2,5]:F(f'a box with every edge filleted {t}',*rounded(40,20,30,t))
reg('a box, one edge chamfered 3',24000-180,5200+40*3*(sqrt(2)-2)-9,[0,-180*9/23820,-180*14/23820])
reg('a torus by a Revolve of a D (20/5)',2*pi*(20*25*pi/2+2*125/3),2*pi*(20*5*pi+2*25+20*10))
for direction,sgn in [('up',1),('down',-1)]:
 a=10;b=10-20*tan(radians(5));h=20;y=h*(a*a+2*a*b+3*b*b)/(4*(a*a+a*b+b*b));reg('a drafted Extrude '+direction,*cone(a,b,h),[3,4,sgn*y])
for ax,h in [('X',40),('Y',20),('Z',30),('45 degrees',20*sqrt(2))]:
 name='a bore '+(('at ' if ax=='45 degrees' else 'along ')+ax)+' through a block';reg(name,24000-pi*9*h,5200+2*pi*3*h-2*pi*9*(sqrt(2) if ax=='45 degrees' else 1))
reg('two equal cylinders r 5 crossed (Steinmetz)',16*125/3,16*25)
for n,fac,c in [('a block with a round boss, mirrored and kept',2,[12*pi*16*10/(16800+160*pi),12*pi*16*10/(16800+160*pi),20]),('a round boss and its mirror image on a block',1,[0,2*160*pi*12/(16800+320*pi),0])]:
 copies=1 if fac==2 else 2;reg(n,fac*(16800+copies*160*pi),fac*(2*(560+420+1200)+copies*80*pi),c)
reg('a round cut and its mirror image in a block',16800-2*16*pi*14,4360+2*(2*pi*4*14-2*pi*16))
reg('a box shelled 2',24000-prod([36,16,26]),5200+box(36,16,26)[1])
for fac in [True,False]:
 prefix=F if fac else reg
 if fac:
  F('a ball',*sphere(10));F('a torus',*tor(20,5));F('a cylinder',*cylinder(10,20))
  fr('a frustum',10,4,20,-10,True);fr('a cone',10,0,20,-10,True)
  for R in [.7,500]:F(f'a ball r{R}',*sphere(R))
  F('a ball moved and turned',*sphere(10),[3,4,5]);F('two balls mirrored',2*sphere(10)[0],2*sphere(10)[1])
  for R,s in [(10,9),(50,1)]:F(f'a torus {R}/{s}',*tor(R,s))
  fr('a cone r1 h50',1,0,50,-25,True);fr("a needle (a cone's tip)",.3,0,30,-15,True)
  F('a shelled box',24000-36*16*26,5200+box(36,16,26)[1])
  v=24000+500*pi;F('a block with a round boss',v,5200+200*pi,[0,500*pi*20/v,0])
  for name,x,y,z,num,rad in [('a plate with four holes',100,10,50,4,3.3),('a plate with forty small holes',200,5,100,40,1)]:
   V,A=box(x,y,z);F(name,V-num*pi*rad**2*y,A+num*2*pi*rad*(y-rad))
  F('a thin washer',18*pi,2*pi*(36+18*.5));F('a long thin rod',*cylinder(.5,200))
  h=sqrt(91);F('a ball with a hole',4*pi*h**3/3,4*pi*h*(10+3))
  F('a torus cut flat through its middle',tor(20,5)[0]/2,tor(20,5)[1]/2+2*pi*25,None)
  v=sphere(5)[0]+90*pi;F('a part of two bodies (a ball and a rod apart)',v,sphere(5)[1]+cylinder(3,10)[1],[30*90*pi/v,0,0])
  F('two bores crossed (edges the kernel fits)',16*125/3,400)
  V,A=cylinder(12,35);c=.1;F("a cylinder cut short, the cut's edge chamfered 0.1",V-pi*c*c*(12-c/3),A-pi*(144-(12-c)**2)-2*pi*12*c+pi*(24-c)*c*sqrt(2),None)
  for name,h in [('a block with a blind bore',10),('a block with a through bore',20)]:
   v=24000-25*pi*h;A=5200+10*pi*h-(50*pi if h==20 else 0);F(name,v,A,[0,-25*pi*h*(10-h/2)/v,0])
  v=24000-sphere(6)[0]/2;F("a block with a ball's pocket",v,5200+pi*36,[0,-(10-6*3/8)*sphere(6)[0]/(2*v),0])
  F('a ring',51*pi*5,2*pi*(51+17*5))
  for t in [.3,1,2]:
   for name,outer,inner in [('ball',sphere(10),sphere(10-t)),('torus',tor(20,5),tor(20,5-t)),('cylinder',cylinder(10,20),cylinder(10-t,20-2*t)),('rounded box',rounded(40,20,30,5),rounded(40-2*t,20-2*t,30-2*t,5-t))]:
    F(f'a {name} shelled {t}',outer[0]-inner[0],outer[1]+inner[1])
    if name=='rounded box' and t==2:F('a filleted and shelled box',outer[0]-inner[0],outer[1]+inner[1])
   h=20-t;V,A=cylinder(10,20);vi,ai=cylinder(10-t,h);F(f'a cylinder shelled {t}, its top open',V-vi,A+ai-2*pi*(10-t)**2,[0,-vi*(t/2)/(V-vi),0])
   h=20-(1+sqrt(5))*t;vi,ai=cone(h/2,0,h);V,A=cone(10,0,20);F(f'a cone shelled {t}',V-vi,A+ai,[0,(-5*V-(-10+t+h/4)*vi)/(V-vi),0])
(r/'author-independent.json').write_text(json.dumps(refs,indent=2))
