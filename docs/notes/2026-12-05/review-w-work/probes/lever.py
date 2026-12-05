from pathlib import Path
from math import *
import json
o=Path(__file__).resolve().parents[1]
for n in ['lever-built','lever-changed']:
 d=json.loads((o/'designer'/(n+'.solid')).read_text());items={r['id']:r for r in d['items']};s=items[1]['sketch']
 pts={p['id']:p['at'] for p in s['points']};curves={k['id']:k for k in s['curves']}
 def cross(p,q):return p[0]*q[1]-p[1]*q[0]
 integral=0;arcs=[]
 for id in s['outlines'][0]['curves']:
  c=curves[id]
  if c['type']=='line':integral+=cross(pts[c['a']],pts[c['b']]);continue
  a,b,centre=(pts[c[k]] for k in ('start','end','center'));u=[a[i]-centre[i] for i in range(2)];v=[b[i]-centre[i] for i in range(2)]
  angle=atan2(cross(u,v),u[0]*v[0]+u[1]*v[1]);angle=angle%(2*pi) if not c['clockwise'] else -((-angle)%(2*pi))
  integral+=cross(centre,[b[i]-a[i] for i in range(2)])+hypot(*u)**2*angle
  arcs.append((centre,hypot(*u)))
 A=integral/2
 R,r=[z[1] for z in arcs];L=dist(arcs[0][0],arcs[1][0]);q=(R-r)/L;theta=acos(q)
 # Convex hull of two discs: straight trapezoid plus the two outboard circular segments.
 h=sqrt(1-q*q)
 A2=(R+r)*h*L*(1-q*q)+R*R*(pi-theta+q*h)+r*r*(theta-q*h)
 # The two touching straight boundaries give a trapezoid between their tangency abscissas.
 assert abs(A-A2)<1e-5,(A,A2)
 v={};height=items[2]['extrude']['height'];v[2]=height*A
 def full_radius(i):return next(c['radius'] for c in items[i]['sketch']['curves'] if c['type']=='circle' and not c.get('construction'))
 h1,h2=(items[i]['extrude']['height'] for i in (4,7));v[5]=v[2]+(h1-height)*pi*full_radius(3)**2;v[8]=v[5]+(h2-height)*pi*full_radius(6)**2
 v[9]=v[8]-pi*h1*(items[9]['hole']['diameter']/2)**2;v[10]=v[9]-pi*h2*(items[10]['hole']['diameter']/2)**2
 slot=items[11]['sketch'];pp={c['id']:c['at'] for c in slot['points']};c1,c2=[c for c in slot['curves'] if c['type']=='arc'];r=dist(pp[c1['center']],pp[c1['start']]);slot_area=pi*r*r+2*r*dist(pp[c1['center']],pp[c2['center']]);v[13]=v[10]-slot_area*height
 print(n,'web by line/arc flux and convex hull',A,A2,'slot area',slot_area)
 for k,x in v.items():print(n,k,format(x,'.12f'))
