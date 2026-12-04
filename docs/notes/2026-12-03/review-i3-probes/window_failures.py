from window_common import *
import copy
base=json.loads(Path('docs/notes/2026-12-03/by-hand-7/bracket.solid').read_text())
def make(i,name,**geometry):return dict(id=i,name=name,color=[120,140,160],rotation=[0.,0.,0.],position=[0.,0.,0.],visible=True,**geometry)
def snap(w):
 ui=w.rc('ui');rows=re.findall(r'button "([^"]*\((?:failed|waiting[^)]*|checking)\))"',ui)
 msg=next((s for s in re.findall(r'static_text "([^"]+)" 11,\d+',ui)),'')
 return rows,msg,ui
for scenario in ['first','middle','last','two','cross']:
 d=copy.deepcopy(base)
 if scenario!='cross':
  sk=d['items'][0];ss=sk['sketch'];ss['plane']='xz'
  # The square extrusion in the shipped history fixture has reusable topology without drawings to construct.
  first=json.loads(Path('demos/fixtures/history-plate.solid').read_text())['items']
  sk=next(i for i in first if 'sketch' in i);ex=next(i for i in first if 'extrude' in i)
  # The prior bracket provides a large planar plate; use a rectangular sketch below for consistent hole picks.
  def point(i,x,y): return {'id':i,'at':[x,y]}
  ss=dict(plane='xz',next_ids=[5,5,1],points=[point(n+1,x,y) for n,(x,y) in enumerate([(-48,-15),(48,-15),(48,15),(-48,15)])],curves=[{'id':n+1,'number':n+1,'type':'line','a':n+1,'b':(n+1)%4+1} for n in range(4)],outlines=[{'id':1,'curves':[1,2,3,4]}],constraints=[])
  sk=make(1,'Sketch 1',sketch=ss);ex=make(2,'Extrude 1',extrude=dict(sketch=1,height=10.,both=False,draft=0.))
  rows=[sk,ex]
  for n in range(10):
   x=-40.+8*n
   if (scenario in ['middle','two'] and n==4) or (scenario in ['last','two'] and n==9):x=140.
   rows.append(make(n+3,'Hole '+str(n+1),hole=dict(source=n+2,diameter=2.,depth=3.,at=dict(point=[x,10.,0.],normal=[0.,1.,0.]))))
  d.update(version=10,next_id=13,items=rows)
 if scenario in ['first','cross']:
  s=d['items'][0]['sketch'];s.update(points=[dict(id=1,at=[2.,3.])],curves=[],outlines=[],constraints=[],next_ids=[2,1,1])
 if scenario=='cross':
  s=copy.deepcopy(d['items'][3]);s.update(id=15,name='Satellite Sketch');s['plane_link']['separate']=True
  ex=copy.deepcopy(d['items'][4]);ex.update(id=16,name='Satellite Boss');ex['extrude']['sketch']=15;d['items'].extend([s,ex]);d['next_id']=17
 path=o/('failure-'+scenario+'.solid');path.write_text(json.dumps(d))
 with opened(path,'fails-'+scenario) as w:
  w.rc('key','c=KeyB','ctrl=1','wait=1');trace=[]
  def poll():
   rows,msg,ui=snap(w)
   if not trace or trace[-1]!=(rows,msg):trace.append((rows,msg)); print('STATE',scenario,repr(msg),rows,flush=True)
   if re.search('Could not open|could not be opened|Cannot open|Could not read|unsupported document|Invalid document',ui,re.I):raise ValueError(ui[:1450])
   if 'button "Extrude 1' not in ui and ('failed' in msg.lower() or 'invalid' in msg.lower() or 'open' in msg.lower() or 'nothing' in msg.lower()):raise ValueError(msg)
   # A completed explicit rebuild is conclusive even when the feature passed unchanged.
   if any('checking' in row for row in rows):return False
   if ('failed' in msg or 'waits for' in msg or 'Rebuilt' in msg or 'up to date' in msg.lower() or 'rebuilt' in msg.lower()) and not 'Rebuilding' in msg:
    return rows,msg
   return False
  try: print('FINAL',scenario,w.until('rebuild receipt, all checking rows settled',poll),flush=True)
  except ValueError as e:print('FIXTURE',scenario,str(e)[:300],flush=True)
