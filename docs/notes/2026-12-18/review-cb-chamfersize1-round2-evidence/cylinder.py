import os,json,math
from pathlib import Path
P=Path(os.environ['P'])
for h in [10,-10,0]:
 doc=json.loads((P/'branch-sphere-read/sphere.solid').read_text())
 a,b,c,d=doc['items'];a.update(name='Cylinder 1',shape=dict(type='cylinder',radius=20.,height=40.))
 b.update(position=[h+80.,0.,0.]);r=math.sqrt(400-h*h)
 d['chamfer']['edges']=[[h,0.,r]]
 (P/f'cyl{h}.solid').write_text(json.dumps(doc))
 v0=40*(400*(math.pi/2+math.asin(h/20))+h*r)
 def built(f,arc):
  t=arc/20
  return v0-20*(f*(h*(1-math.cos(t))+r*math.sin(t))+400*(t-math.sin(t)))
 print('h',h,'base',v0,'Size rule',built(2,2))
 for R in (2,2*math.tan(math.acos(-h/20)/2)):
  flat=r-math.sqrt((20-R)**2-(h-R)**2); arc=20*(math.asin(h/20)-math.asin((h-R)/(20-R)))
  print('ball',R,flat,arc,built(flat,arc))
