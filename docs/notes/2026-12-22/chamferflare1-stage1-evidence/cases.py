import math,csv,pathlib
from math import pi,sqrt,tan,sin,cos,asin,radians,hypot
p=pathlib.Path(__file__).parent
cases={}
def integral(f,u):
 n=1024
 return u/(3*n)*sum((1 if i==0 or i==n else 2 if i%2==0 else 4)*f(i*u/n) for i in range(n+1))
def add(op='C',pre='hole',l=2,A=45,B=45,h=12,s=4,mode='normal',id=None):
 def slope(a):return 1 if a==45 else -1 if a==-45 else tan(radians(a))
 a,b=slope(A),slope(B)
 name=id or f'{op}-{pre}-L{l}-a{A}-b{B}-h{h}-s{s}'
 if name in cases:return
 k=a+b
 W=l+10*k
 base=30*l+250*k
 sec=hypot(1,a)+hypot(1,b)
 per=l+W+40+10*sec
 vol=base*h; area=2*base+per*h
 C=op=='C'
 U=(.5 if C else 1-pi/4)*s**2
 M=(1/6 if C else 5/6-pi/4)*s**3
 removed=l*U+k*M
 new=s*sqrt(2)*(l+k*s/2) if C else s*(pi/2*l+k*s*(pi/2-1))
 loss=l*s+(l*s+k*s*s/2)+sec*U-new
 if pre in ['hole','after','small','near','inside','cross','arcHole']:
  r={'small':.2,'near':1,'inside':1,'cross':1}.get(pre,2)
  vol-=pi*r*r*h;area+=2*pi*r*(h-r)
  if pre in ['inside','cross']:
   assert C
   half=pre=='cross'
   removed-=2/3 if half else pi*s/2
   loss+=(sqrt(2)-1)*pi*(.5 if half else 1)+(2 if half else pi*s)
 if pre.startswith('mini'):
  vol-=20*W*h;area-=40*(W+h)
  if pre=='miniHole':vol-=pi*h/4;area+=pi*(h-.5)
 if pre=='cut':vol-=16*h;area+=16*h-32
 if pre=='round' or pre=='bevel':
  q=.5 if pre=='bevel' else 1-pi/4
  vol-=q*W;area-=2*q+W*(2-(sqrt(2) if pre=='bevel' else pi/2))
 if pre=='support':
  vol+=4*34*(h+2);area+=2*(4*34+38*(h+2))-2*30*h
  loss-=2*U
 if pre in ['pattern','keep']:vol*=2;area*=2
 if pre=='shell':
  # Inner wall x=1+y-3sqrt(2), x=8, back y=27
  start=3*sqrt(2)-1; q=27-start-8
  inner=64+16*q
  vol-=inner*(h-6);area+=inner*2+(h-6)*(16*sqrt(2)+16+2*q)
 if pre.startswith('arc'):
  # right wall from (w,0) along a radius 10 until (w+4,8)
  dh=lambda y:sqrt(100-(8-y)**2)-6
  ds=lambda y:10/(6+dh(y))
  base0=base
  base+=integral(dh,8)+4*22
  vol+=(base-base0)*h
  area+=2*(base-base0)+h*(4+10*asin(.8)-8)
  if C:
   removed+=integral(lambda y:dh(y)*(s-y),s)
   loss+=integral(lambda y:(1-sqrt(2))*dh(y)+(ds(y)-1)*(s-y),s)
  else:
   removed+=integral(lambda t:dh(s*(1-cos(t)))*s*s*sin(t)*(1-sin(t)),pi/2)
   loss+=integral(dh,s)+integral(lambda t:(ds(s*(1-cos(t)))-1)*s*s*sin(t)*(1-sin(t))-s*dh(s*(1-cos(t))),pi/2)
 if pre=='draft':
  g=radians(2);d=h*tan(g);u=1/cos(g)
  q=2+4*(sqrt(2)-1)
  vol=h*(base-per*d/2+q*d*d/3)
  area=2*base-per*d+q*d*d+h*u*(per-q*d)
  L=l+2*d*(1-sqrt(2))
  # distances along incident faces, equal gradients on each
  th=pi/2+g; m=2*(sqrt(2)-1)*sin(g)
  # W=L+2Y+2sqrt2*tan(g)*Z so slopes 2 and m along the unit rays
  if C:
   U=s*s*sin(th)/2
   removed=U*(L+(2+m)*s/3)
   loss=2*L*s+(2+m)*s*s/2+2*sqrt(2)*u*U-2*s*sin(th/2)*(L+(2+m)*s/2)
  else:
   t=s/tan(th/2); z=pi-th;R=s/sin(th/2)
   U=t*t*sin(th)/2-s*s*(z-sin(z))/2
   moment=t*t*sin(th)/2*2*t*cos(th/2)/3-(s*s*(z-sin(z))/2*R-2*(s*sin(z/2))**3/3)
   grad=(2+m)/(2*cos(th/2))
   removed=U*L+grad*moment
   loss=2*L*t+(2+m)*t*t/2+2*sqrt(2)*u*U-s*(z*L+grad*(R*z-2*s*sin(z/2)))
 cases[name]=[op,pre,l,a,b,h,s,mode,A,B,vol,area,removed,vol-removed,area-loss,'width' if s==h else '-']
for op in ['C','F']:
 for pre in ['none','hole','after']:
  for l in [.5,1,2,4,10,50]:
   for s in ([.1,1,2,3,4,5,6,8] if l<=2 else [1,4,8]):
    add(op,pre,l,s=s,mode='detail' if s==4 and l==2 or s==2 and l==.5 else 'normal')
 for pre in ['none','hole']:
  for ang in [0,5,15,30,40,45,50,60,70,75,80]:
   # small centered hole in a 2 wide prism at zero flare and for one-sided
   for B in [0,ang]:
    add(op,pre if pre=='none' or (ang>=15 and B!=0) else 'small',A=ang,B=B)
  for A,B in [(45,-5),(60,-5),(80,-5),(70,-30),(0,-15),(-10,-10)]:
   add(op,'small' if pre=='hole' else pre,12 if min(A,B)<=-10 else 2,A,B)
  for h in [2,4,4.001,4.1,6,8,12,40,100]:
   for s in [min(1,h),min(h,4),h if h<=8 else 4]:add(op,pre,h=h,s=s)
 for pre in ['small','near','cut','bevel','round','mirror','keep','pattern','draft','support','shell','arc','arcHole']+(['cross','inside'] if op=='C' else []):
  for s in ([1,4] if pre in ['shell','near'] else [4] if pre in ['cross','inside'] else [1,4,6]):
   add(op,pre,A=0 if pre in ['support','arc','arcHole'] else 45,s=s)
 for pre,l,s in [('hole',2,4),('none',.5,2),('none',.5,4),('none',2,4)]:add(op,pre,l,s=s,mode='mesh',id=f'{op}-plain-{pre}-{l}-{s}')
for op in ['C','F']:
 for pre in ['mini','miniHole']:
  for s in [1,1.1,1.25,1.5,1.75,2,2.5,2.9]:add(op,pre,.5,h=3,s=s,mode='detail' if s==2 else 'normal')
 for x in [-10,0,5,10]:
  for s in [1,4,8]:
   if op=='F' and x<0 and s>=5:continue
   z=sqrt(400-x*x);q=pi/2+asin(x/20);base=400*q+x*z
   skin=2*base+40*(40*q+2*z)
   if op=='C':
    t=s/20;dx=x*(1-cos(t))+z*sin(t);dz=z*(1-cos(t))-x*sin(t)
    U=(s*dx+400*(t-sin(t)))/2
    shorten=2*s-hypot(dx,dz-s)
   else:
    # integrate zcircle-zfillet from cylinder contact to x
    X=x-s;Z=sqrt((20-s)**2-X*X);xt=20*X/(20-s)
    def primitive(r,v):return (v*sqrt(max(0,r*r-v*v))+r*r*asin(v/r))/2
    U=primitive(20,x)-primitive(20,xt)-Z*(x-xt)-primitive(s,s)+primitive(s,xt-X)
    shorten=z-Z+20*(asin(x/20)-asin(xt/20))-s*(pi/2-asin(X/(20-s)))
   cases[f'{op}-cyl-{x}-s{s}']=[op,'cylinder',40,x,0,40,s,'normal','-','-',40*base,skin,40*U,40*(base-U),skin-2*U-40*shorten,'-']
with open(p/'cases','w') as f:
 for name,row in cases.items():print(name,*row[:8],file=f)
cases['named']=cases['C-hole-L2-a45-b45-h12-s4']
with open(p/'truth.tsv','w') as f:
 w=csv.writer(f,delimiter='\t');w.writerow('id op pre length rightSlope leftSlope height size mode alpha beta stock skin removal V A band'.split())
 for name,row in cases.items():w.writerow([name]+row)
print(len(cases))
