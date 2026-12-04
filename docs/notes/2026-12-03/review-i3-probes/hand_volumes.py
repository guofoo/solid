from pathlib import Path
from math import pi
from decimal import Decimal as D
import os,re
o=Path(os.environ['O']);log=o/'i3logs'
r=.5;q=r*r*(1.-pi/4)
dim={'mixed':40*20*30+10*10*8-(40+10)*q,'copy':2*40*20*30-2*40*q,
'groove':pi*(144*40-4*(144-81))-4*pi*((12-r)*q+r**3/6),
'boss':40*20*30+7*pi*25-40*r*r/2-pi*(5*r*r-r**3/3)}
for k in dim:
 line=next(s for s in (log/'app-geometry').read_text().splitlines() if s.startswith('SPECIAL '+k));v=float(re.search(r'result=Ok\(\(([\d.]+), true',line)[1]);print(k,'hand',dim[k],'engine',v,'difference',v-dim[k]);assert abs(v-dim[k])<.000001
for l in (log/'digit-window').read_text().splitlines():
 if not l.startswith('WINDOW '): continue
 v=l.split();err=D(v[-1]);step=D('.001')
 while err>step/2:step*=10
 expected=(D(v[5])/step).to_integral()*step;print(v[1],'step',step,'panel',v[3],'rounded hand',expected,'agrees',D(v[3])==expected)
