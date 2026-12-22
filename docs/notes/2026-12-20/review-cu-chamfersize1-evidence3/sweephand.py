#!/usr/bin/python3
# Review CU: the Sweep (trapezoid (-8,0)(8,0)(6,10)(-6,10) in y,z along x 0..40), Fillet R=2 on the cap x=40 / bottom z=0 edge,
# Chamfer run on the slanted wall y = 8 - 0.2 z at Size S along each face (Fillet by its tangent plane):
# lateral edge (x 0..38), arc on the wall, cap edge (z 2..10, ends on the top face z=10).
import sys
from math import *
S=float(sys.argv[1]) if len(sys.argv)>1 else 1.0
def unit(v): l=sqrt(sum(x*x for x in v)); return [x/l for x in v]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
nw=unit([0,1,0.2])            # wall outward normal (y = 8 - 0.2 z)
def sec(e,n2):
    t1=unit(cross(nw,e)); t1=t1 if dot(t1,n2)<0 else [-x for x in t1]
    t2=unit(cross(n2,e)); t2=t2 if dot(t2,nw)<0 else [-x for x in t2]
    a=acos(dot(t1,t2)); return 0.5*S*S*sin(a),[(t1[i]+t2[i])*S/3 for i in range(3)]
A,_=sec([1,0,0],[0,0,-1]); lateral=A*38
e=unit([0,-0.2,1]); A2,c=sec(e,[1,0,0]); cap=A2*(10-(2+c[2]))/e[2]
def P(f): z=2-2*cos(f); return [38+2*sin(f),8-0.2*z,z]
def dP(f): return [2*cos(f),-0.4*sin(f),2*sin(f)]
def ddP(f): return [-2*sin(f),-0.4*cos(f),2*cos(f)]
n=2000; tot=0
for i in range(n+1):
    f=pi/2*i/n; d1=dP(f); sp=sqrt(dot(d1,d1)); T=[x/sp for x in d1]; d2=ddP(f)
    k=[(d2[j]-T[j]*dot(d2,T))/sp**2 for j in range(3)]
    Aa,cc=sec(T,[sin(f),0,-cos(f)])
    w=1 if i in (0,n) else (4 if i%2 else 2); tot+=w*Aa*(1-dot(k,cc))*sp
arc=tot*(pi/2/n)/3
print(f"S={S} lateral {lateral:.6f} arc {arc:.6f} cap {cap:.6f} total {lateral+arc+cap:.6f} body {5586.418875-(lateral+arc+cap):.6f}")
