from fixtures import *
from bclass import *
from measures import status,table,node,Metric,textat,windows
def section_doc(tool):
 d=sketch(simple(),'under')
 other=deepcopy(d['items'][-1])
 other['name']='Sketch 7';other['id']=41
 if tool=='Loft':other['position'][2]=15.
 else:
  other['sketch']=dict(plane='xz',next_ids=[3,2,1],curves=[dict(id=1,number=1,type='line',a=1,b=2,drawing=True)],points=[dict(id=1,at=[14.,0.]),dict(id=2,at=[14.,20.])],constraints=[],outlines=[])
  other['position'][1]=24.
 d['items'].append(other)
 save(d,tool)
def perform_route(tool,wd):
 doc='plainmixed'
 if tool in ('Loft','Sweep'):doc=tool
 if tool=='Hole':doc='drill'
 with window(f'route-{tool.replace(" ","")}-{wd}',parts/(doc+'.solid')) as w:
  size(w,wd);ready(w);edit(w)
  record(w,'before')
  w.press(tool)
  t=record(w,'pressed')
  if opened(t) and tool in ('Loft','Sweep'):
   w.press('Sketch 7')
   t=record(w,'picked')
   if opened(t):w.key('ReturnKey')
  if opened(t) and tool=='Hole':
   w.press('Box 1')
   t=record(w,'picked')
  t=record(w,'settled',True,done(w))
  print('result',tool,wd,opened(t),status(t)[:130],flush=True)
if __name__=='__main__':
 d=sketch(simple(),'under')
 sk=d['items'][-1]['sketch'];sk['next_ids'][0]=3;sk['points'].append(dict(id=2,at=[4.,2.]))
 save(d,'drill')
 for tool in ('Loft','Sweep'):section_doc(tool)
 for tool in ('Extrude Cut','Revolve','Revolve Cut','Rib','Hole','Loft','Sweep'):
  for wd in [760,1000,1320]:perform_route(tool,wd)
