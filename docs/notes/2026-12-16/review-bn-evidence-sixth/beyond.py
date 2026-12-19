from large import *
def prepare(w,worker):
 if worker:
  start(w);w.press('Dimension');w.click(784,369);w.click(750,565)
 else:w.line();w.place()
 s=w.state('initialAsk',False)
 assert s['value']=='10' and s['focus']=='Value',s
def idle(w):
 return until(w.bar,lambda b:'Solving sketch' not in b,'sketch worker answer')
def snap(w,name):
 data=w.path.read_bytes()
 (w.root/(name+'.json')).write_bytes(data)
 print(w.tag,name,[[c['value'] for c in i['sketch']['constraints'] if 'value' in c] for i in json.loads(data)['items'] if 'sketch' in i])
def savekey(w):
 w.key('KeyS','logo=1')
 until(w.bar,lambda b:'Saved' in b,'Cmd-S completed')
 w.state('cmdsaved');snap(w,'cmdsaved')
def valueNode(w):
 ns=w.nodes();return next(ns[i+1] for i,n in enumerate(ns) if n.get('text')=='Value' and n.get('role')=='static_text')
def run(w,worker,source,t,act):
 prepare(w,worker)
 if source=='size':w.size()
 w.enter(t,source,None)
 if act=='save':w.save('first')
 elif act=='cmd':savekey(w)
 elif act in ['ReturnKey','Tab','Escape','retry','reTab','redosize']:
  w.key('Tab' if act in ['Tab','reTab'] else 'ReturnKey' if act in ['retry','redosize'] else act)
  idle(w);w.state('response')
  if act in ['retry','reTab','redosize']:
   if act=='redosize':w.size();w.state('clickedSize')
   w.text('1');w.text('6');s=w.state('new')
   if s['focus'] in ['Value','sketch_size']:
    w.key('ReturnKey');idle(w);w.state('retried')
 elif act=='empty':w.at(-41,-48)
 elif act=='props':w.press('Horizontal: Line 1')
 elif act=='name':w.hit(next(n for n in w.nodes() if n['path'].endswith('.name_row.name')))
 elif act=='cmdall':
  w.key('KeyA','logo=1');w.enter('16',source)
 elif act=='flip':
  if source=='value':w.size()
  else:w.hit(valueNode(w))
  w.state('other');w.key('KeyA','logo=1');w.enter('18','value' if source=='size' else 'size',key=None)
  w.key('Tab')
 elif act=='backspace':
  w.key('KeyA','logo=1');w.key('Backspace');w.state('clear');w.key('ReturnKey')
 elif act=='new':
  w.key('KeyN','logo=1');s=w.state('new')
  assert s['pick'] or s['value'] or 'New' in s['bar'],s
 elif act=='close':
  print(w.tag,w.rc('close')[:200])
  n=until(w.nodes,lambda ns:any(n['path'].endswith('.close_cancel') and n['bounds'][2]>0 for n in ns),'Cancel on dirty window')
  w.state('asked');w.hit(next(n for n in n if n['path'].endswith('.close_cancel')))
 else:w.press(act)
 idle(w);s=w.state('after')
 if act in ['ReturnKey','Tab'] and t in ['0','abc','-3','1/0']:w.grab('refused')
 if act not in ['name','new','props','retry','reTab','redosize'] and s['focus'] not in ['Value','sketch_size']:
  w.text('9');w.state('digit')
 w.save()
def cases(mode):
 if mode=='narrow':
  for worker in [True,False]:
   for t in ['12.3456789','0.000000001']:
    for act in ['cmd','save','ReturnKey','empty']:yield worker,'value',t,act
   for f in ['size','value']:
    for act in ['ReturnKey','retry','redosize']:yield worker,f,'0',act
 if mode=='doors':
  for worker in [True,False]:
   for f in ['value','size']:
    for act in ['Line','Circle','Trim','Finish Sketch','Fit','Roll Back','Sketch 1','props','name','Undo','Escape','Tab','cmdall','flip','backspace','new','close']:
     yield worker,f,'14',act
    for t in ['-3','abc','1/0']:
     for act in ['ReturnKey','reTab']:yield worker,f,t,act
def batch(pre,mode):
 for worker,source,t,act in cases(mode):
  tag='-'.join([pre,'w' if worker else 's',source,t.replace('/','d'),act.replace(' ','')])
  try:
   with session(tag,big() if worker else None) as w:run(w,worker,source,t,act)
  except Exception:traceback.print_exc()
if __name__=='__main__':batch(sys.argv[1],sys.argv[2])
