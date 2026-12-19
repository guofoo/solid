from taps5 import *
from all3 import target as select_all_target

def record(w,stage):
 a=w.state(stage)
 return a

def leave(w,act):
 stable(w)
 a=record(w,'after')
 if act not in ['close']:w.grab('after')
 if act.startswith('menu') or act=='popup':
  w.key('Escape');w.state('dismissed')
 if act in ['line3','line3ok']:
  w.key('Escape');stable(w);record(w,'ended')
 node=w.button('Fit')
 w.hit(node);stable(w)
 record(w,'next');w.grab('next')
 w.save()
def motion(w,held,act,text='12'):
 if act=='close':fixed(w)
 else:
  start(w);w.press('Pick')
  mouse(w,'dblclick',(704,377),80.,wait=True)
  assert record(w,'ask')['focus']=='Value'
 if act in ['predrag','fieldhold','fieldstart','fieldtouch','fieldrelease','splitdrag','timing']:w.size()
 f='size' if w.state('source')['focus']=='sketch_size' else 'value'
 size=pos(where(w,'size')); val=pos(where(w,'value'))
 line=pos(w.button('Line'));fit=pos(w.button('Fit'));name=pos(w.button('Sketch 1'))
 if act in ['orbit','pan','mousewheel','wheel','point','dragbefore','touch','touchpan','pointwheel']:w.grab('original')
 w.enter(text,f,None)
 def m(kind,p,t=100.,b=0,flags=(),wait=False):mouse(w,kind,p,t,b,wait,flags)
 if act=='predrag':m('down',size,98.,wait=True);w.state('predown')
 if act=='timing':counts=[json.loads(w.rc('uicounts'))]
 if act=='popup':m('click',(950,354),98.,1)
 else:w.rc('key','c=ReturnKey')
 if not held:
  stable(w);record(w,'received')
 if act in ['orbit','pan','mousewheel','point','splitdrag','pointwheel','touch','touchpan']:
  x,y=(489,316) if act.startswith('point') else (925,355)
  flags=['shift=1'] if act in ['pan','touchpan'] else []
  def part(k,i,dx,dy):
   if act.startswith('touch'):m('touch',(x+dx,y+dy),100.+i*.05,0,[*flags,'id=77','phase='+k],wait=not held)
   else:m(dict(start='down',stop='up',move='move')[k],(x+dx,y+dy),100.+i*.05,0,flags,wait=not held)
  part('start',0,0,0);part('move',1,11,8)
  if act in ['mousewheel','pointwheel']:m('scroll',(x+11,y+8),100.08,flags=['dy=60'])
  if act=='splitdrag':w.state('split');idle(w);w.state('withdown')
  part('move',2,22,16);part('move',3,33,24);part('stop',4,44,32)
 elif act=='predrag':
  m('move',(size[0]-48,size[1]),100.);m('up',(size[0]-48,size[1]),100.02)
 elif act in ['offbutton','onbutton','splitbutton','splitoff','onfit']:
  p=fit if act=='onfit' else line
  m('down',p)
  if act.startswith('split'):w.state('split');idle(w);record(w,'withdown')
  q=(575,167) if act in ['offbutton','splitoff'] else p
  m('move',q,100.05);m('up',q,100.09)
 elif act in ['fieldhold','fieldrelease','fieldstart','fieldtouch']:
  if act=='fieldtouch':
   m('touch',size,flags=['phase=start','id=2']);m('touch',size,100.1,flags=['phase=stop','id=2'])
  else:
   m('down',size)
   if act=='fieldrelease':w.state('split');idle(w);w.state('withdown')
   if act=='fieldstart':nums(w,'40')
   m('up',size,100.1)
  if act!='fieldstart':nums(w,'40')
 elif act=='wheel':m('scroll',(950,354),flags=['dy=50'])
 elif act.startswith('menu') or act=='popup':
  if act!='popup':m('click',(950,354),100.,1,wait=not held)
  if act=='menuwait':
   w.state('queuedmenu');stable(w);w.grab('open')
  m('click',(988,368),100.2)
 elif act=='two':
  m('click',size);w.rc('key','c=KeyA','logo=1');nums(w,'40');m('click',name,100.1)
 elif act=='twokeys':
  m('click',size);w.rc('key','c=KeyA','logo=1');nums(w,'40');m('click',val,100.1);nums(w,'5')
 elif act=='close':
  w.rc('close');w.state('early')
  ns=until(w.nodes,lambda ns:any(n['path'].endswith('.close_cancel') and n['bounds'][2]>0 for n in ns),'Cancel on requested close')
  w.hit(next(n for n in ns if n['path'].endswith('.close_cancel')))
 elif act=='timing':
  m('click',size);counts.append(json.loads(w.rc('uicounts')))
  words=[]
  def read():
   s=w.bar();words.append(s);return s
  until(read,lambda s:'Solving sketch' not in s,'end of size solve')
  counts.append(json.loads(w.rc('uicounts')))
  (w.root/'timing').write_text(json.dumps([counts,words]))
 elif act=='refocus':m('click',name)
 else:raise Exception(act)
 if act!='close':w.state('early')
 leave(w,act)

def ordinary(w,held,mode):
 start(w);w.press('Pick');w.click(704,377)
 f=w.state('single')
 node=valueNode(w);w.hit(node);w.key('KeyA','logo=1')
 w.enter('44' if mode=='line3ok' else '12','value',None)
 line=pos(w.button('Line'))
 w.rc('key','c=ReturnKey')
 if not held:stable(w);w.state('received')
 if mode.startswith('line3'):
  for j,p in enumerate([line,(470,568),(560,568),(560,606)]):mouse(w,'click',p,100.+j*.15,wait=not held)
 else:
  mouse(w,'click',(757,278),100.,wait=not held)
  if not held:stable(w);readextra(w,'point')
  mouse(w,'click',(1232,373),101.,wait=not held);w.rc('key','c=KeyA','logo=1');nums(w,'24')
 readextra(w,'early');stable(w);readextra(w,'edited')
 if mode=='point':
  w.save('first')
 leave(w,mode)

def run_group(mode):
 if mode=='shared':
  for act in ['line3','line3ok','point']:
   for held in [False,True]:probe(f'ordinary-{act}-{held}',twofile(),ordinary,held,act)
  for n in [64,200]:
   for tool in ['Line','Circle','Rectangle']:
    for by in ['ret','click']:probe(f'draw-{n}-{tool}-{by}',grow(n),drawing,tool,by)
 if mode=='select':
  for n in [64,100,200]:
   for key in ['ReturnKey','Tab']:
    for target in ['fieldcircle','fieldspace']:
     probe(f'all-{n}-{key}-{target}',heavy(n),select_all_target,'size',target,False,key)
 kinds={'motion':'orbit pan point splitdrag mousewheel pointwheel touch touchpan wheel','split':'predrag fieldhold fieldstart fieldrelease fieldtouch offbutton onbutton splitbutton splitoff onfit two twokeys','menu':'menu menuwait popup close','time':'timing','reach':'refocus offbutton two orbit','control':'orbit pan point mousewheel wheel offbutton onbutton two twokeys menu menuwait fieldhold fieldtouch'}
 if mode in kinds:
  for act in kinds[mode].split():
   for held in ([True] if act=='timing' else [False,True]):
    probe(f'{mode}-{act}-{held}',heavy(200) if act=='close' else twofile(),motion,held,act,'44' if mode=='reach' else '12')
if __name__=='__main__':
 for mode in sys.argv[1:]:run_group(mode)
