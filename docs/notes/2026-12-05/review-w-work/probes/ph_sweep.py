"""Exact STEP for the normal rectangular sweep of a polynomial cubic guide, in mm."""
from pathlib import Path
from math import *
from itertools import product
import re,json,sys
o=Path(__file__).resolve().parents[1]
def geom(t,q,z):
 return (30*(t-t**3/3)-q*2*t/(1+t*t),30*t*t+q*(1-t*t)/(1+t*t),z)
def basis(a,i):return sum(v*comb(i,k)/comb(5,k) for k,v in enumerate(a) if k<=i)
def control(i,q,z):
 # Homogeneous coordinates of x,y,z times 1+t², expressed in Bernstein degree five.
 w=basis([1,0,1],i)
 return (basis([0,30-2*q,0,20,0,-10],i)/w,basis([q,0,30-q,0,30],i)/w,z),w
def ref(v):return '#'+str(v)
def arr(v):return '('+','.join(v)+')'
def fmt(x):return format(x,'.16g') if not float(x).is_integer() else str(int(x))+'.'
def vec(v):return arr(map(fmt,v))
def refs(v):return arr(map(ref,v))
records=[]
def add(s):
 records.append(s);return len(records)
def pt(p):return add("CARTESIAN_POINT('',"+vec(p)+")")
def direct(p):return add("DIRECTION('',"+vec(p)+")")
def gd(i,j,k):return geom(i,8*j-4,10*k-5)
verts={v:add("VERTEX_POINT('',"+ref(pt(gd(*v)))+")") for v in product(range(2),repeat=3)}
def edge(v,w):
 key=tuple(sorted([v,w]))
 if key in edges:return edges[key],v==key[0]
 a,b=key
 if a[0]!=b[0]:
  controls=[control(i,8*a[1]-4,10*a[2]-5) for i in range(6)]
  pp=refs([pt(p) for p,ww in controls]);ww=vec([ww for p,ww in controls])
  c=add("(BOUNDED_CURVE() B_SPLINE_CURVE(5,"+pp+",.UNSPECIFIED.,.F.,.F.) B_SPLINE_CURVE_WITH_KNOTS((6,6),(0.,1.),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE("+ww+") REPRESENTATION_ITEM(''))")
 else:
  u=gd(*a);v1=gd(*b);length=dist(u,v1)
  dd=direct([(y-x)/length for x,y in zip(u,v1)]);vv=add("VECTOR('',"+ref(dd)+",1.)")
  c=add("LINE('',"+ref(pt(u))+","+ref(vv)+")")
 e=add("EDGE_CURVE('',"+refs((verts[a],verts[b],c))[1:-1]+",.T.)");edges[key]=e
 return e,v==key[0]
def plane(orig,n,x):
 pl=add("AXIS2_PLACEMENT_3D('',"+refs((pt(orig),direct(n),direct(x)))[1:-1]+")")
 return add("PLANE('',"+ref(pl)+")")
def support(j,hi):
 if j==0:
  t=hi
  return plane(gd(hi,0,0),((1-t*t)/(1+t*t),2*t/(1+t*t),0),(-2*t/(1+t*t),(1-t*t)/(1+t*t),0))
 if j==2:return plane(gd(0,0,hi),(0,0,1),(1,0,0))
 # Increasing z then increasing t gives normal +N, as the cyclic cube parameters demand.
 pts=[];weights=[]
 for z in [-5,5]:
  ctrl=[control(i,8*hi-4,z) for i in range(6)]
  pts.append(refs([pt(p) for p,w in ctrl]));weights.append(vec([w for p,w in ctrl]))
 return add("(BOUNDED_SURFACE() B_SPLINE_SURFACE(1,5,"+arr(pts)+",.UNSPECIFIED.,.F.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS((2,2),(6,6),(0.,1.),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE("+arr(weights)+") REPRESENTATION_ITEM('') SURFACE())")
edges={};faces=[]
for j,hi in product(range(3),range(2)):
 a=(j+1)%3;b=(j+2)%3;vs=[]
 for x,y in [(0,0),(1,0),(1,1),(0,1)]:
  v=[0]*3;v[j]=hi;v[a]=x;v[b]=y;vs.append(tuple(v))
 if not hi:vs.reverse()
 orient=[]
 for v,w in zip(vs,vs[1:]+vs[:1]):
  e,f=edge(v,w);orient.append(add("ORIENTED_EDGE('',*,*,"+ref(e)+","+('.T.' if f else '.F.')+")"))
 loop=add("EDGE_LOOP('',"+refs(orient)+")")
 bound=add("FACE_OUTER_BOUND('',"+ref(loop)+",.T.)")
 surface=support(j,hi)
 faces.append(add("ADVANCED_FACE('',"+refs([bound])+","+ref(surface)+","+('.T.' if hi else '.F.')+")"))
shell=add("CLOSED_SHELL('',"+refs(faces)+")");solid=add("MANIFOLD_SOLID_BREP('PH spline sweep',"+ref(shell)+")")
template=(o/'step/export-frustum.step').read_text();trailer=template[template.index('#54='):].replace('replay-cone','ph-spline')
trailer=re.sub(r'#(\d+)',lambda m:ref(int(m[1])-53+solid),trailer)
step=template.split('DATA;')[0]+'DATA;\n'+''.join(ref(i)+'='+s+';\n' for i,s in enumerate(records,1))+trailer
(o/'step/ph-spline.step').write_text(step)
