from pathlib import Path
from math import *
import json
r=Path(__file__).resolve().parents[1];rows=json.loads((r/'side-truth.json').read_text())
def quad(f,a=0,b=pi/2,n=16384):return (b-a)/(3*n)*(f(a)+f(b)+sum((4 if i%2 else 2)*f(a+(b-a)*i/n) for i in range(1,n)))
def bore(radius):
 R=10;H=40
 root=lambda t:sqrt(R*R-radius**2*sin(t)**2)
 common=8*radius**2*quad(lambda t:cos(t)**2*root(t))
 outer=2*pi*R*H-8*R*radius**2*quad(lambda t:cos(t)**2/root(t))
 inner=8*radius*quad(root)
 return (2*pi*R**2+outer+inner,10*common/(4000*pi-common),[pi*R**2,outer,inner,inner/2])
for n,row in rows.items():
 v=row['v'];cand=[]
 if 'after-drill' in n:
  s=2.3;fillet=n.startswith('fillet');loss=s*s*(1-pi/4 if fillet else .5);width=s*(pi/2 if fillet else sqrt(2))
  a=5200+2*pi*s*(20-s)-2*loss+40*(width-2*s)
  d=s-s/(6*(1-pi/4)) if fillet else s/3
  c=[0,-40*loss*(10-d)/v,-40*loss*(15-d)/v]
  cand=[800,40*(20-s),1200-pi*s*s,1200-40*s-pi*s*s,2*pi*s*20,600-loss,width*40]
 elif n.startswith('shell'):
  cand=[h*w for x,y,z in [(26,22,18),(23.4,19.4,15.4)] for h,w in [(x,y),(y,z),(z,x)]]
  a=2*sum(cand);c=[0]*3
 elif 'torus-cut-x' in n:
  R=12;s=3;k=4.25;span=lambda p:2*pi-2*acos(k/p);rad=lambda t:R+s*sin(t)
  sides=quad(lambda t:s*(R+s*cos(t))*span(R+s*cos(t)),0,2*pi)
  cap=quad(lambda t:4*s*s*cos(t)**2*rad(t)/sqrt(rad(t)**2-k*k),-pi/2,pi/2)
  moment=quad(lambda t:-4*s*s*cos(t)**2*rad(t)*sqrt(rad(t)**2-k*k),-pi/2,pi/2)
  a=sides+cap;c=[moment/v,0,0];cand=[sides,cap,cap/2,sides/2]
 elif 'torus-cut-r' in n:
  R=12;s=3;k=13.2;t=acos((k-R)/s);side=4*pi*s*(R*t+s*sin(t));cut=4*pi*k*sqrt(s*s-(k-R)**2);a=side+cut;c=[0]*3;cand=[side,side/2,cut,cut/2]
 elif n.startswith(('pattern','mirror','far-')):
  multi=2 if n.startswith('mirror') else 4 if n.startswith('pattern') else 1
  a,cy,cand=bore(2.7 if multi>1 else 2);a*=multi
  if multi>1:c=[37 if multi==2 else 0,cy,58.5 if multi==4 else 0]
  else:
   x,y,z=map(radians,[17,31,-23]);c=[(cos(z)*sin(y)*sin(x)-sin(z)*cos(x))*cy,(sin(z)*sin(y)*sin(x)+cos(z)*cos(x))*cy,cos(y)*sin(x)*cy]
   c[1 if n.startswith('far-y') else 2]+=1e6
 elif n.startswith('spacing'):
  d=float(n.split('-',1)[1]);q=5;h=200
  u=pi*q*q+2*q*q*asin(d/(2*q))+d*sqrt(q*q-d*d/4)
  per=2*pi*q+4*q*asin(d/(2*q));a=2*(900-u)+4*30*h+per*h;c=[-d*u*h/(2*v),0,0];cand=[900-u,30*h,h*per/2]
 elif n=='tiny-prism':a=row['area'];c=[0]*3;cand=[.01*.012,.012*.014,.01*.014]
 elif n=='metre-plate':a=row['area'];c=[0]*3;cand=[10000*3,10000*280-pi*.4**2,3*280,2*pi*.4*3]
 else:continue
 row.update(area=a,x=c[0],y=c[1],z=c[2],face_candidates=cand)
(r/'side-ref-all.json').write_text(json.dumps(rows,indent=2))
