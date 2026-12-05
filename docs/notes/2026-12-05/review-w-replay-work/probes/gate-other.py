from math import *
import json,runpy
from pathlib import Path
r=Path(__file__).resolve().parents[1];g=runpy.run_path(str(r/'probes/gate-shapes.py'));rows=g['rows'];areas=g['areas'];decode=g['decode']
def add(p,v):rows['G/'+p]={'v':v}
def foot(R,s):
 # Concave quarter-round joining a cylinder to a plate. Removed quarter disc from the s×s annular corner.
 # The first moment of a quarter disc about its cylinder centreline is R+s minus 4s/(3π).
 return 2*pi*(s*s*(R+s/2) - pi*s*s/4*(R+s-4*s/(3*pi)))
for s in Path('tools/gate/volumes.txt').read_text().splitlines():
 if not s or s.startswith('#'):continue
 p,feat,*_=s.split(' | ');id=int(feat.rsplit('#',1)[1]);n=Path(p).name;it=decode(p);v=None
 if n in ['knob.solid','knob-revolve-approx.solid']:v=pi*(12.5**2*6+20**2*18)
 elif n=='bracket-slots.solid' or p=='tools/gate/parts/bracket.solid':
  A=areas(it[1]['sketch'])[0];L=it[2]['extrude']['height'];f=it[3]['fillet']['radius'];fa=f*f*(1-pi/4);v=(A+fa)*L-6*sum(areas(it[9]['sketch']))
  if p=='tools/gate/parts/bracket.solid':v+=2*(30**2/2-fa)*6-6*sum(areas(it[14]['sketch']))
 elif n=='f1.solid':
  A=areas(it[2]['sketch'])[0];v=(A+144*(1-pi/4))*80+(450-144*(1-pi/4))*10-6*pi*2.5**2
 elif p=='samples/bracket.solid':
  v=10*areas(it[1]['sketch'])[0]+25*pi*20**2-35*pi*8**2-4*10*pi*5**2+foot(20,4)-4*pi*(20-2/3)
 elif p=='tools/gate/parts/flange.solid':
  rad=sqrt(areas(it[3]['sketch'])[0]/pi);v=pi*(60**2*20+rad**2*30-20**2*50-6*(5.5**2*(20-10.8)+9**2*10.8)-4*(20+2/3)-2*(39**2-36**2))+foot(rad,3)
 elif p=='samples/plate.solid':
  forms=areas(it[1]['sketch']);v=8*(max(forms)-(sum(forms)-max(forms)))+pi*(9**2*5+5**2*9)
 elif p=='samples/handle-and-funnel.solid' and id==3:
  pp={p['id']:p['at'] for p in it[1]['sketch']['points']};seg=it[1]['sketch']['curves'];length=sum(dist(pp[c['a']],pp[c['b']]) for c in seg if c['type']=='line')+pi*dist(pp[2],pp[5])/2
  v=pi*3**2*(length+(pi/2)*pp[1][1]);add(p+'#3',v);continue
 elif p=='samples/handle-and-funnel.solid' and id==6:
  # Linear blends of equal normalized-arclength contours, right midpoint to right midpoint.
  # Eight octants; integrate twice the Green area of one mid-contour octant.
  def mixed(t):
   x=(10+6*cos(t))/2;y=(40*t/pi+6*sin(t))/2;dx=-3*sin(t);dy=20/pi+3*cos(t)
   return x*dy-y*dx
  N=8192;h=pi/(4*N);mid=4*h/3*(mixed(0)+mixed(pi/4)+sum((2 if i%2==0 else 4)*mixed(i*h) for i in range(1,N)))
  add(p+'#6',40*(400+4*mid+36*pi)/6);continue
 elif n=='bracket-session8.solid':
  v=94000+2*392*6-50-4*pi*3.3**2*10-(99+pi*4.5**2)*8+9*(1-pi/4)*68
 elif n=='pillow-h60-approx.solid':
  # The drill at y=75 starts inside its empty R20 bore and ends there, so it removes zero.
  A=areas(it[1]['sketch']);v=50*(max(A)-min(A))+2*((1-pi/4)*9*42+200*8)-2*12*(110+pi*5.5**2)-2*pi*(20+1/3)
 if v is not None:add(p,v)
(r/'gate-oracles.json').write_text(json.dumps(rows,indent=2))
for s in Path('tools/gate/volumes.txt').read_text().splitlines():
 if not s or s[0]=='#':continue
 f=s.split(' | ');n='G/'+f[0]+('#'+f[1].split('#')[1] if 'funnel' in f[0] else '')
 if n in rows and len(f)>=4:print(n,rows[n]['v'],'delta-vs-gate',rows[n]['v']-float(f[3].replace('about ','').split()[0]))
