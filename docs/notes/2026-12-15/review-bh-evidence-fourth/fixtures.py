from fieldside import *
import math
def readpart(n):
 return json.loads((Path(os.environ['M'])/'docs/notes/2026-12-14/by-hand-16-parts'/(n+'.solid.unchecked')).read_text())
from types import SimpleNamespace
holds='free origin held converted on H V own opposite equal mirror full'.split()
keys='W H RU RV PU PV K CU CV D'.split()
def fixture(key,hold):
 circle=key in ('CU','CV','D')
 vertical=key in ('H','RV','PV','CV')
 side=2 if vertical else 1
 support=hold in ('converted','on','along','both')
 doc=readpart('s4-before' if support else 'now-w-after-60')
 if support:
  doc['items']=doc['items'][:3]
  doc['next_id']=4
 item=doc['items'][-1]
 base=item['sketch']
 s=item['sketch']=dict(plane='xz',points=[],curves=[],constraints=[],outlines=[])
 def point(u,v):
  i=len(s['points'])+1
  s['points'].append(dict(id=i,at=[u,v]))
  return i
 def curve(kind,**args):
  i=len(s['curves'])+1
  s['curves'].append(dict(id=i,number=i,type=kind,**args))
  return i
 def relation(kind,**args):
  i=len(s['constraints'])+1
  if 'value' in args:args['number']=1+sum(c['type']==kind for c in s['constraints'])
  s['constraints'].append(dict(id=i,type=kind,**args))
 x,y=10,10
 w,h=40,40 if hold=='equal' else 20
 if hold in ('origin','full','converted','looseOrigin','both'):x,y=0,0
 if hold in ('on','along'):
  x,y=(20,0) if vertical^(hold=='along') else (0,15)
 if hold=='center':x,y=-20,-10
 xy=[[x,y],[x+w,y],[x+w,y+h],[x,y+h]]
 if circle:
  curve('circle',center=point(x,y),radius=10)
  s['outlines']=[dict(id=1,curves=[1])]
 else:
  for pair in xy:point(*pair)
  for i in range(4):
   curve('line',a=i+1,b=(i+1)%4+1)
   if (hold in ['H','V'] and i==int(hold=='V')) or hold not in ['H','V','loose','looseOrigin'] and (key!='K' or hold not in ['free']):
    relation(['horizontal','vertical'][i%2],curve=i+1)
  s['outlines']=[dict(id=1,curves=[1,2,3,4])]
  if key!='K':s['outlines'][0]['rectangle']=True
 if hold=='origin' or hold=='looseOrigin' or hold=='full' or hold=='center':
  anchor=1
  if hold=='center':
   anchor=point(0,0)
   relation('midpoint',point=anchor,curve=curve('line',a=1,b=3,construction=True,guide=True))
  datum=point(0,0)
  s['datums']=[datum,None,None]
  relation('fix',point=datum)
  relation('coincident',a=anchor,b=datum)
 if hold=='rim':
  pt=point(*( [10,0] if vertical else [0,10] ))
  relation('fix',point=pt)
  relation('point_on',point=pt,curve=1)
 if hold=='held':
  p=point(x,y)
  relation('fix',point=p)
  relation('coincident',a=1,b=p)
 if support:
  s['support']=base['support']
  refs=item['pick_names']
  bottom=y==0
  item['pick_names']=[refs[0],refs[1 if bottom else 3]]
  a=point(*( [100,0] if bottom else [0,0] ))
  b=point(*( [0,0] if bottom else [0,60] ))
  edge=curve('line',a=a,b=b,**({} if hold=='converted' else {'construction':True}))
  s['part_curves']=[[edge,a]]
  if hold=='converted':relation('coincident',a=1,b=b)
  else:
   relation('point_on',point=1,curve=edge)
   if hold=='both':relation('point_on',point=2,curve=edge)
 if hold in ['own','opposite','full','radius','span']:
  if circle:relation('radius' if hold=='radius' else 'diameter',curve=1,value=10 if hold=='radius' else 20)
  elif hold=='span':relation('distance',a=1,b=4 if vertical else 2,value=h if vertical else w)
  else:
   for line in ([1,2] if hold=='full' else [side+(2 if hold=='opposite' else 0)]):relation('length',curve=line,value=w if line%2 else h)
 if hold=='equal':
  if circle:
   other=curve('circle',center=point(50,y),radius=10)
   s['outlines'].append(dict(id=2,curves=[other]))
  relation('equal',a=1,b=2)
 if hold=='mirror':
  if circle:
   other=point(50,y) if not vertical else point(x,50)
   s['outlines'].append(dict(id=2,curves=[curve('circle',center=other,radius=10)]))
  else:other=4 if vertical else 2
  mid=30 if circle else y+h/2 if vertical else x+w/2
  a,b=(point(x,mid),point(x+40,mid)) if vertical else (point(mid,y),point(mid,y+20))
  axis=curve('line',a=a,b=b,construction=True)
  for i in [a,b]:relation('fix',point=i)
  relation('symmetric',a=1,b=other,curve=axis)
 s['next_ids']=[1+len(s[k]) for k in ['points','curves','constraints']]
 if support:bounds=[min(0,x-10) if circle else 0,min(0,y-10) if circle else 0,100,60,20]
 elif circle:bounds=[x-10,y-10,x+10+(40 if hold in ('equal','mirror') and not (vertical and hold=='mirror') else 0),y+10+(40 if hold=='mirror' and vertical else 0),0]
 else:bounds=[x,y,x+w,y+h,0]
 idx=dict(W=3,H=4,RU=1,RV=2,PU=1,PV=2,K=1,CU=1,CV=2,D=3)[key]
 want=dict(W=60,H=h+20,RU=x+w/2+10,RV=y+h/2+10,PU=x+8,PV=y+8,CU=x+10,CV=y+10,D=30,K='; '.join(f'{u+8 if i==0 else u},{v}' for i,(u,v) in enumerate(xy)))[key]
 if key!='K':want=str(int(want))
 picks=([(x,y)] if key.startswith('P') else [(x+10*math.cos(t),y+10*math.sin(t)) for t in [.65,-.65,2.2,0]] if circle else [(x+w,y+h*t) if vertical else (x+w*t,y) for t in [.32,.65,.8,.19]])
 return SimpleNamespace(**locals())
