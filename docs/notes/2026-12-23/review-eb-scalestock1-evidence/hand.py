from check import *
from math import pi,tan,sqrt,sin,cos,radians,acos
def polygon(p):
 c=[(x*v-u*y,x+u,y+v,math.hypot(u-x,v-y)) for (x,y),(u,v) in zip(p,p[1:]+p[:1])]
 a=sum(r[0] for r in c)/2
 return a,sum(r[3] for r in c),*(sum(r[0]*r[j] for r in c)/6/a for j in [1,2])
def mix():
 t=tan(radians(14));x=80-40*t
 a,p,x0,z0=polygon([(-80,0),(80,0),(x,40),(x,62),(-80,62)])
 b,q,x1,z1=polygon([(-78,2),(80-2*t-2*sqrt(1+t*t),2),(x-2,40-2*(sqrt(1+t*t)-1)/t),(x-2,60),(-78,60)])
 v=a*140;w=b*138
 yield 'shell',[v-w,2*a+140*p+138*q,(v*x0-w*x1)/(v-w),-w/(v-w),(v*z0-w*z1)/(v-w)]
 yield 'rib',[v+1920,2*a+140*p+2*12*28,(v*x0+1920*30)/(v+1920),0,(v*z0+1920*68)/(v+1920)]
 for name in ['loft','sweep']:yield name,[24000,5200,20,0,0]
 for name,h in [('hole',1),('arc',0.5)]:
  area=1200-h*9*pi
  yield name,[area*20,2*area+20*(140+6*pi*h+(6 if h<1 else 0)),0,0,0 if h==1 else 18/area]
 t=tan(radians(10));w=0.5*t*225
 yield 'cut',[(1200-w)*20,2*(1200-w)+20*(125-15*t+15*sqrt(1+t*t)),-w*(20-5*t)/(1200-w),0,10*w/(1200-w)]
 w=9-9*pi/4;d=(13.5-9)/w
 for name,b in [('fillet',0),('fc',2)]:
  area=1200-w-b
  yield name,[20*area,2*area+20*(134+1.5*pi+b*(sqrt(2)-2)),(b*(20-2/3)-w*(17+d))/area,0,(b*(15-2/3)-w*(12+d))/area]
def check(name,f,h):
 if not f or f[0].startswith('ERR'):return 'refusal'
 vals=[f[2],f[4]]+f[6].split(',')
 steps=[float(f[3]),float(f[5])]+[float(f[7])]*3
 bad=[(i,v,r,s) for i,(v,r,s) in enumerate(zip(vals,h,steps)) if v=='NA' or abs(float(v)-r)>s*1.000001]
 return bad or 'ok'
def caps():
 v=4*pi*12**3/3-pi*0.1**2*(12-0.1/3)
 a=4*pi*144-pi*0.1**2
 c=-pi*(144-11.9**2)**2/4/v
 yield 'sphere-plane-x11.9',[v,a,c,0,0]
 yield 'sphere-plane-z11.9',[v,a,0,0,c]
 # radial section at rho=R+r cos(theta), azimuth in [-alpha,alpha].
 for n in [2000,20000]:
  V=A=M=D=0;du=pi/(2*n);tm=acos(2.99/3)
  for i in range(n):
   u=(i+0.5)*du;t=tm*sin(u);dt=tm*cos(u)*du;rho=12+3*cos(t);alpha=acos(14.99/rho)
   V+=4*alpha*rho*3*sin(t)*3*sin(t)*dt
   M+=4*sin(alpha)*rho**2*3*sin(t)*3*sin(t)*dt
   A+=4*alpha*rho*3*dt
   D+=4*3*sin(t)*3*sin(t)/sin(alpha)*dt
  v=216*pi*pi-V
  yield 'torus-plane-x14.99',[v,144*pi*pi-A+D,-M/v,0,0]
if __name__=='__main__':
 for part in sys.argv[1:]:
  for tree in ['base','trial']:
   for key,f in data(tree+'-'+part).items():
    if part=='band':h=ast.literal_eval(f[0]);f=f[2:]
    if part=='mix':
     if key=='inner':continue
     h=dict(mix())[key]
    if part=='tracked':
     if 'review-w-work' not in key:continue
     h=dict(caps())[key.split('/')[-1][:-6]];f=f[1:]
    print(tree,key,h,check(key,f,h),sep='\t')
