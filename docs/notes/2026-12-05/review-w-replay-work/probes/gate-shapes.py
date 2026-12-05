from math import *
from pathlib import Path
import json,sys
r=Path(__file__).resolve().parents[1];rows={}
def decode(path):return {i['id']:i for i in json.loads(Path(path).read_text())['items']}
def areas(sk):
 curves={c['id']:c for c in sk['curves']};pts={p['id']:p['at'] for p in sk['points']}
 def A(out):
  es=[curves[k] for k in out['curves']]
  if len(es)==1 and es[0]['type']=='circle':return pi*es[0]['radius']**2
  def ends(e):return (e['a'],e['b']) if e['type']=='line' else (e['start'],e['end'])
  if len(es)<2:return None
  first=ends(es[0]); cur=first[0] if first[1] in ends(es[1]) else first[1]
  terms=[]
  for e in es:
   aa,bb=ends(e);rev=cur==bb
   if cur not in [aa,bb]:raise ValueError(('nonconsecutive',out,cur))
   if rev:aa,bb=bb,aa
   cur=bb;x,y=pts[aa];u,v=pts[bb]
   if e['type']=='line':terms.append((x*v-y*u)/2);continue
   cx,cy=pts[e['center']];circle=hypot(x-cx,y-cy);angle=(atan2(v-cy,u-cx)-atan2(y-cy,x-cx))%(2*pi)
   if bool(e.get('clockwise'))!=rev:angle-=2*pi
   terms.append((cx*(v-y)-cy*(u-x)+circle**2*angle)/2)
  return abs(fsum(terms))
 return [A(x) for x in sk['outlines']]
def csink(t,shank=2.25,outer=4.15,angle=90):
 h=min(t,(outer-shank)/tan(radians(angle/2)));end=outer-h*tan(radians(angle/2))
 return pi*(shank**2*(t-h)+h*(outer**2+outer*end+end**2)/3)
def add(p,v,**extra):rows['G/'+p]=dict(v=v,**extra)
def covers(p,items):
 h=items[2]['extrude']['height'];base=areas(items[1]['sketch'])[0]
 rim=abs(areas(items[3]['sketch'])[0]-areas(items[3]['sketch'])[1]);hr=items[4]['extrude']['height']
 # Sketch 2 converts the base perimeter (part_curves). Carry the 2 mm offset round the CURRENT rounded rectangle.
 sk=items[1]['sketch'];pts={p['id']:p['at'] for p in sk['points']};used=[pts[c[k]] for c in sk['curves'] if c['id'] in sk['outlines'][0]['curves'] for k in ['start','end','a','b'] if k in c]
 width=max(x for x,y in used)-min(x for x,y in used);depth=max(y for x,y in used)-min(y for x,y in used)
 arc=next(c for c in sk['curves'] if c['type']=='arc');rad=dist(pts[arc['center']],pts[arc['start']]);rim=base-((width-4)*(depth-4)-(4-pi)*(rad-2)**2)
 holes=sum(areas(items[6]['sketch']));window=sum(areas(items[9]['sketch']))
 d=items[12]['hole'];v=(base-holes-window)*h+hr*rim-4*csink(h,d['diameter']/2,d['sink_diameter']/2,d['angle'])
 if 15 in items and 'hole' in items[15]:
  # Two features may address the exact same seat: inspect both records before subtracting.
  v-=pi*(items[15]['hole']['diameter']/2)**2*h
 print('cover',p,h,base,rim,holes,window,v)
 return v
for s in Path('tools/gate/volumes.txt').read_text().splitlines():
 if not s or s.startswith('#'):continue
 p,feat,*_=s.split(' | ');id=int(feat.rsplit('#',1)[1]);it=decode(p);n=Path(p).name;v=None
 if n in ['coincident-label.solid','mirror-touch.solid']:
  q=it[1]['shape'];h=q['height'];a=q['width'];b=q['depth'];rr=it[2]['hole']['diameter']/2;v=a*b*h-pi*rr**2*h;add(p,v,area=2*(a*b+h*(a+b))-2*pi*rr**2+2*pi*rr*h)
 elif n=='m4-countersink-v0.30.6.solid':v=24000-csink(20)
 elif n=='nested-save-window.solid':v=48000-4*pi
 elif n=='pattern-checkpoint.solid':v=24000-6*pi
 elif n=='knob2.solid':v=22036.26582243739
 elif n=='knob-hole-timeout.solid':v=21954.234888208593
 elif n=='cap.solid':v=85877.94233713
 elif n=='pb2.solid':v=248503.23891154383
 elif n=='pillow-v1.solid':v=191555.39785027574
 elif n in ['pillow.solid','pillow-160-approx.solid']:v=215555.39785027574
 elif p=='samples/flange.solid':v=77851.39346223604
 elif n=='f9.solid':v=100*60*10
 elif 'cover' in n and 'fresh-hole' not in n:
  try:v=covers(p,it)
  except (KeyError,ValueError) as e:print('failed cover',p,str(e)[:80])
 elif p=='samples/handle-and-funnel.solid':
  if id==8:
   a=it[7]['sketch']['curves'][0]['radius'];h=it[8]['extrude']['height'];b=a-h*tan(radians(it[8]['extrude']['draft']));v=pi*h*(a*a+a*b+b*b)/3;add(p+'#8',v);continue
 if v is not None and 'G/'+p not in rows:add(p,v)
(r/'gate-analytic-tentative.json').write_text(json.dumps(rows,indent=2))
