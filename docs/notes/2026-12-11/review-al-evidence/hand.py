from math import pi,sin,cos,asin,acos,atan,sqrt
def quad(f,b=pi/2,n=20000):
 h=b/n
 return h/3*sum(f(k*h)*(1 if k in (0,n) else 2 if k%2==0 else 4) for k in range(n+1))
def link(r=12.,boss=12.,notch=False):
 a=asin((25-r)/140)
 D=sqrt(140**2-(25-r)**2)
 beta=atan(4/D) if notch else 0
 area=(25+r)*D+ (25**2+r**2)*pi/2+(25**2-r**2)*a
 if notch: area+=-D+(25**2+r**2)*(2*beta-sin(2*beta))/2
 stock=area*6+pi*(625*14+boss**2*8-121*20-36*14-3.5**2*6)-pi*2*(11+6+2/3)
 slot=6*(300+pi*25-(12.25*acos(3/3.5)-3*sqrt(12.25-9)))
 def fillet(radius,theta):
  def strip(t):
   rho=radius+3*(1-sin(t))
   extent=theta-acos(radius/rho)-beta-acos(radius*cos(beta)/rho)
   return rho*extent*9*(1-cos(t))*cos(t)
  return 2*quad(strip)
 add=0 if r!=boss else fillet(25,pi-2*a)+fillet(r,pi+2*a)
 print('link',r,boss,'notch',notch,'arc',boss*(pi+2*a-2*beta) if r==boss else 2*pi*boss,'before slot',stock,'slot',slot,'rounds',add,'total',stock-slot+add)
for r,br,nt in [(12,12,False),(12,12,True),(13,12,False),(12,11,False)]:link(r,br,nt)
s=1-pi/4
for width,span in [(50,68),(60,100),(50,0)]:
 v=100*(width*10+8*55)+2*6*28*28/2-4*10*pi*3.3**2-100*.5-8*(99+pi*4.5**2)+span*9*s
 print('bracket',width,span,v,'G2',v-72*pi)
for w in [20,40]:
 # Overlap of the web footprint with the 15 mm boss disc. Integrate the round at each radius.
 a=asin(min(w/30,1))
 base=100*w*10+pi*225*20-20*(225*a+w/2*sqrt(max(0,225-w*w/4)))
 def swept(t):
  rho=16-sin(t)
  return (1-cos(t))*cos(t)*rho*(2*pi if w==40 else 2*asin(10/rho))
 print('web',w,'rim',30*(pi if w==40 else a),'V',base+quad(swept))
def finish(l,r,fillet=True):
 # Convex edge swept into a half-cylinder. The edge is longer away from the front surface.
 def height(x):return r-sqrt(max(0,r*r-(r-x)**2)) if fillet else r-x
 return (s if fillet else .5)*r*r*l+quad(lambda t:height(r*t*t)*(5-sqrt(25-(r*t*t)**2))*2*r*t,1.)
for l,holes in [(25,2),(65,1),(45,1)]:
 print('half holes',holes,'span',l,'bare',80000-250*pi*holes,'fillet',80000-250*pi*holes-finish(l,1),'chamfer',80000-250*pi*holes-finish(l,1,False))
print('G1',44*800-500-44*4*s,'fail',44*800-500,'Box',44*800-44*4*s,'Chamfer',44*800-22)
print('h4/two become one',80000-500-400*s,'both holes deleted',80000-400*s,'cut off',80000-100*s)
print('mixed same edge',80000-500*pi-100*s,'mixed different edges',80000-750*pi-100*s-finish(65,1))
print('diamond offset',80000-50*20*sqrt(2)-50)
def angle(rho):return pi/2-2*asin(3/rho)
removed=3*(3*sqrt(391)+400*asin(3/20)-102)
bevel=quad(lambda u: (20-u)*angle(20-u)*(1-u),1.)
print('rim cut',removed,'arc',20*angle(20),'bevel',bevel,'V before',8000*pi-3*removed-bevel,'V after',8000*pi-2*removed)
print('diamond before',80000-(50*sqrt(2)*20-10**3/12*1)-22.5-1/(6*sqrt(2)))
print('two picks before',80000-500-250*pi-2*finish(45,2),'mixed failed',80000-500*pi,'STEP cut off',100*40*20,'one notch off',8000*pi-removed)
bare53 = 53*40*20 - 20*(25*pi/2 - (25*acos(3/5)-3*4)/2)
print('surviving side of half hole',bare53,'left round',bare53-finish(45,2))
print('link unfinished triangle gap closed', (25+12)*sqrt(140**2-13**2)+(25**2+12**2)*pi/2+(25**2-12**2)*asin(13/140),'two edges held',2*12*(pi+2*asin(13/140)),'before chamfers',60041.867174+pi*2*(11+6+2/3))
print('two bosses when spaced 12', 20000+500*pi+quad(lambda t: 2*pi*(5+.5*(1-sin(t)))*.25*(1-cos(t))*cos(t)))
