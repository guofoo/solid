from math import *
from pathlib import Path
import json
r=Path(__file__).resolve().parents[1]
def integrate(f,a,b,n=4096):return (b-a)/(3*n)*(f(a)+f(b)+sum((4 if j%2 else 2)*f(a+(b-a)*j/n) for j in range(1,n)))
refs={}
for file,W,H,R in [('clamp-built.solid',50,36,10),('clamp.solid',56,40,12)]:
 t=30;h=H-14;a=1;ch=1;ds=5.5;small=2.75;big=5
 crosswall=2*pi*(small*(W-2*a-ds)+big*ds)-4*pi*small**2
 hole_volume=pi*(small**2*(W-2*a-ds)+big**2*ds)
 def end(rr):return W*H-pi*rr**2-2*a*h+a*sqrt(rr**2-a*a)+rr**2*asin(a/rr)
 def slit(rr):return h-sqrt(rr*rr-a*a)
 def arc(rr):return rr*(2*pi-2*asin(a/rr))
 def area(c):
  straight=(t-2*c)*(2*slit(R)+arc(R))
  trims=2*integrate(lambda rr:2*slit(rr)+sqrt(2)*arc(rr),R,R+c)
  return 2*end(R+c)+(2*H+2*W-2*a)*t+straight+trims
 def V(c):return (t-2*c)*end(R)+2*integrate(end,R,R+c)
 plain=W*H-pi*R*R
 series=[('the bore',plain*t,2*plain+t*(2*(W+H)+2*pi*R)),('the slit',V(0),area(0)),('the cross hole',V(0)-hole_volume,area(0)+crosswall),('the chamfer on the slit rims',V(ch)-hole_volume,area(ch)+crosswall)]
 for step,v,A in series:
  for suffix in ['',', a million out']:refs['E/'+file+': '+step+suffix]={'v':v,'area':A}
  print(file,step,v,A)
(r/'clamp-oracles.json').write_text(json.dumps(refs,indent=2))
