from gestures5 import *
def key(w,k,*a):
 return w.rc('key','c='+k,*a)
def init(w,text='12',f='size',width=1320):
 fixed(w)
 if f=='size':w.size()
 elif w.state('active')['focus']!='Value':
  w.hit(where(w,'value'));w.key('KeyA','logo=1')
 w.enter(text,f,None)
 if width!=1320:
  result=w.rc('resize','w='+str(width),'h=820');print('WIDTH',width,result);assert 'err' not in result
  stable(w)
  a=w.state('narrow')
  assert a[f]==text
 return pos(where(w,f))
def note(w,width,t,keys):
 p=init(w,t,width=width)
 key(w,'ReturnKey')
 mouse(w,'click',(width-14,805),100.)
 if keys:nums(w,'40')
 print(w.tag,'wait',w.bar());w.grab('wait')
 w.state('during');stable(w)
 w.state('after');w.grab('after')
 mouse(w,'move',(width-18,805),102.,wait=True)
 w.state('hover');key(w,'Key4','k=up');w.state('up')
 if width!=1320:w.rc('resize','w=1320','h=820')
 else:w.rc('resize','w=1310','h=820')
 stable(w);w.state('redraw')
 mouse(w,'scroll',(910,388),103.,more=['dy=60'],wait=True);stable(w);w.state('wheel')
 w.save()
def do_click(w,act,p,fit):
 def m(k,q=fit,b=0,t=100.):mouse(w,k,q,t,b)
 def touch(i,k,q=fit,t=100.):mouse(w,'touch',q,t,more=['id='+str(i),'phase='+k])
 if act=='remote':w.rc('click','x='+str(fit[0]),'y='+str(fit[1]))
 elif act.startswith('touch'):
  touch(1,'start')
  if act=='touch2':touch(2,'start',p,100.01)
  touch(1,'move',p,100.02)
  if act in ['touchlate','touchcancel','touchlost']:w.state('mid');stable(w);w.state('beforeup')
  if act!='touchlost':touch(1,'cancel' if act=='touchcancel' else 'stop',p,100.04)
  if act=='touch2':touch(2,'stop',p,100.05)
 elif act=='outside':
  m('down',(-3,330));m('move',(315,375),t=100.05);m('up',fit,t=100.1)
 elif act=='onlyup':m('move',fit);m('up',fit)
 elif act=='top':m('click',(803,-4))
 elif act=='edge':m('click',(1319,415))
 elif act=='title':m('click',(770,1))
 elif act in ['right','middle','otherbutton']:
  m('click',(910,366),{'right':1,'middle':2,'otherbutton':3}[act])
 elif act=='noclick':pass
 elif act=='drop' or act=='dropclick':
  if act=='dropclick':m('click')
  src=w.root/'another.solid';src.write_text(json.dumps(wider()))
  print('DROP',w.rc('drop','path='+str(src),'x=740','y=315','wait=1'))
 elif act in ['late','lost','leave','mix','outlate','over','bothbuttons']:
  m('down');m('move',p,t=100.01)
  if act=='mix':touch(3,'start',p);touch(3,'cancel',p)
  if act=='bothbuttons':m('down',p,b=1,t=100.02);m('up',p,b=1,t=100.03)
  if act!='leave':w.state('mid');stable(w);w.state('beforeup')
  if act not in ['lost','over']:m('up',(-1,315) if act in ['leave','outlate'] else fit,t=100.05)
 elif act=='two':m('click');m('click',p,t=100.1)
 elif act=='hover':m('move',p)
 elif act=='wheel':m('scroll',p)
 else:m('down');m('move',p,t=100.01);m('up',fit,t=100.03)
def pointers(w,act,t):
 p=init(w,t)
 fit=pos(w.button('Fit'));key(w,'ReturnKey')
 do_click(w,act,p,fit)
 w.state('early');stable(w);a=w.state('after')
 w.grab('after')
 if act=='touchlost':
  for phase in ['start','stop']:mouse(w,'touch',fit,104.,more=['id=1','phase='+phase])
 else:mouse(w,'click',fit,104.,wait=True)
 stable(w);w.state('again')
 if act=='over':mouse(w,'up',fit,104.05)
 w.save()
def keys(w,when,what,t):
 p=init(w,t)
 fit=pos(w.button('Fit'));key(w,'ReturnKey')
 if when in ['refused','after']:mouse(w,'click',fit,100.)
 if when=='after':w.state('during');stable(w);w.state('answer')
 if what in ['KeyS','KeyZ','KeyA','KeyF']:key(w,what,'logo=1')
 elif what=='text':w.text('40',True)
 elif what=='digits':nums(w,'40')
 elif what=='repeat':key(w,'Key4','k=down')
 elif what=='split':key(w,'Key4','k=down','no_text=1')
 elif what=='prefix':nums(w,'4');mouse(w,'click',fit,100.);nums(w,'0')
 elif what=='prior':nums(w,'40');mouse(w,'click',fit,100.);nums(w,'6')
 elif what=='ime':w.rc('text','t=４０')
 elif what=='space':key(w,'Space')
 elif what=='shift':key(w,'Tab','shift=1')
 else:key(w,what)
 w.state('early');stable(w);a=w.state('after')
 if what in ['repeat','split']:
  if what=='split':w.text('4',True)
  else:key(w,'Key4','k=down')
  key(w,'Key4','k=up');stable(w);a=w.state('released')
 if what in ['KeyS','KeyZ'] and w.path.exists():snap(w,'atkey')
 w.save()
def retry(w,f,gap,count):
 p=init(w,f=f)
 key(w,'ReturnKey')
 for j in range(count):mouse(w,'click',p,100.+j*.04)
 w.state('early');stable(w);w.state('answer')
 mouse(w,'click',p,100.+gap,wait=True)
 w.state('caret');nums(w,'40');stable(w);w.state('after');w.save()
def act(w,held,f,t,mode):
 p=init(w,t,f)
 dest=pos(where(w,f),5)
 if mode=='right':p,dest=dest,p
 mouse(w,'down',p,99.,wait=True);w.state('down');key(w,'ReturnKey')
 if held=='after':stable(w);w.state('received')
 if mode!='none':mouse(w,'move',dest,100.)
 if held=='split':w.state('mid');stable(w);w.state('split')
 mouse(w,'up',dest if mode!='none' else p,100.05)
 w.state('early');stable(w);w.state('caret');nums(w,'40')
 stable(w);w.state('after');w.save()
def pending(w,dest,ordering):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 w.state('opened');w.enter('12','value',None)
 p={'point':(489,316),'label':(447,418),'row':(139,187.5),'canvas':(931,356),'self':(704,377)}[dest]
 mouse(w,'down',p,100.);a=w.state('down')
 if a['value']=='12':key(w,'ReturnKey')
 if ordering=='after':stable(w);w.state('answer')
 mouse(w,'move',(p[0]+20,p[1]+16),100.05)
 if ordering=='split':w.state('mid');stable(w);w.state('beforeup')
 mouse(w,'up',(p[0]+41,p[1]+31),100.1)
 w.state('early');stable(w);w.state('after');w.press('Fit');stable(w);w.state('again');w.save()
def tests(group):
 if group=='bars':
  for width in [1320,760,483]:
   for t in ['12','44']:
    for k in [True,False]:probe(f'note-{width}-{t}-{k}',heavy(200),note,width,t,k)
 if group=='pointer':
  for a in 'remote regular right middle otherbutton outside onlyup title edge top late leave outlate lost over bothbuttons mix two touch touch2 touchlate touchcancel touchlost hover drop dropclick'.split():
   probe('pointer-'+a,heavy(200),pointers,a,'12')
 if group=='retry':
  for f in ['size','value']:
   for gap,c in [(.1,1),(2,1),(.1,2)]:probe(f'retry-{f}-{gap}-{c}',heavy(200),retry,f,gap,c)
 if group=='keys':
  for when in ['prior','refused','after']:
   for k in 'digits text Tab shift space Escape ReturnKey KeyS KeyZ KeyA KeyF repeat split ime'.split()+(['prefix','prior'] if when=='prior' else []):
    probe(f'key-{when}-{k}',heavy(200),keys,when,k,'12')
 if group=='drag':
  for t in ['12','44']:
   for f in ['size','value']:
    for o in ['before','split','after']:
     for m in ['left','right','none']:probe(f'field-{t}-{f}-{o}-{m}',heavy(200),act,o,f,t,m)
  for d in ['point','label','self','canvas','row']:
   for o in ['before','split','after']:probe(f'pending-{d}-{o}',twofile(),pending,d,o)
if __name__=='__main__':
 for g in sys.argv[1:]:tests(g)
