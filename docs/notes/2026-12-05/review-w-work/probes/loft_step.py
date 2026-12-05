"""Four ruled rational Bezier patches between a horizontal circle and a square."""
from ph_sweep import pt,direct,ref,refs,arr,vec,fmt,add,plane,records,template,o
from math import *
import re
records.clear()
weights=[1,sqrt(.5),1]
def points(side,z):
 a=pi/2*side; q=4/sqrt(2)
 p=[(q,-q),(2*q,0),(q,q)] if z==0 else [(6,-6),(6,0),(6,6)]
 return [(round(x*cos(a)-y*sin(a),14),round(x*sin(a)+y*cos(a),14),z) for x,y in p]
def curve(pts):
 return add("(BOUNDED_CURVE() B_SPLINE_CURVE(2,"+refs([pt(p) for p in pts])+",.UNSPECIFIED.,.F.,.F.) B_SPLINE_CURVE_WITH_KNOTS((3,3),(0.,1.),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE("+vec(weights)+") REPRESENTATION_ITEM(''))")
def line(a,b):
 dd=direct([(y-x)/dist(a,b) for x,y in zip(a,b)]);vv=add("VECTOR('',"+ref(dd)+",1.)");return add("LINE('',"+ref(pt(a))+","+ref(vv)+")")
def edge(a,b,c):return add("EDGE_CURVE('',"+refs([a,b,c])[1:-1]+",.T.)")
def face(edges,surface,sense=True):
 oe=[add("ORIENTED_EDGE('',*,*,"+ref(e)+","+('.T.' if forward else '.F.')+")") for e,forward in edges]
 l=add("EDGE_LOOP('',"+refs(oe)+")");b=add("FACE_OUTER_BOUND('',"+ref(l)+",.T.)");return add("ADVANCED_FACE('',"+refs([b])+","+ref(surface)+","+('.T.' if sense else '.F.')+")")
v={(s,z):add("VERTEX_POINT('',"+ref(pt(points(s,z)[0]))+")") for s in range(4) for z in [0,20]}
horiz={};vertical={}
for s in range(4):
 n=(s+1)%4
 for z in [0,20]:
  pts=points(s,z);c=curve(pts) if z==0 else line(pts[0],pts[-1]);horiz[s,z]=edge(v[s,z],v[n,z],c)
 vertical[s]=edge(v[s,0],v[s,20],line(points(s,0)[0],points(s,20)[0]))
faces=[]
for s in range(4):
 n=(s+1)%4;p,q=points(s,0),points(s,20)
 net=arr([refs([pt(x),pt(y)]) for x,y in zip(p,q)])
 ww=arr([vec([w,w]) for w in weights])
 sup=add("(BOUNDED_SURFACE() B_SPLINE_SURFACE(2,1,"+net+",.UNSPECIFIED.,.F.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS((3,3),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE("+ww+") REPRESENTATION_ITEM('') SURFACE())")
 faces.append(face([(horiz[s,0],True),(vertical[n],True),(horiz[s,20],False),(vertical[s],False)],sup))
for z in [0,20]:
 faces.append(face([(horiz[s,z],z>0) for s in (range(4) if z else reversed(range(4)))],plane((0,0,z),(0,0,1),(1,0,0)),z>0))
sh=add("CLOSED_SHELL('',"+refs(faces)+")");solid=add("MANIFOLD_SOLID_BREP('circle to square NURBS loft',"+ref(sh)+")")
tail=template[template.index('#54='):].replace('replay-cone','circle-square')
tail=re.sub(r'#(\d+)',lambda m:ref(int(m[1])-53+solid),tail)
(o/'step/nurbs-loft.step').write_text(template.split('DATA;')[0]+'DATA;\n'+''.join(ref(i)+'='+s+';\n' for i,s in enumerate(records,1))+tail)
