from checks6 import *
def access(w,act,when):
 p=init(w,f='value')
 fit=pos(w.button('Fit'));hit=w.button('Line') if act in ['line','focus','space','return'] else where(w,'value') if act in ['set','type'] else w.button('Save') if act=='save' else w.button('Fit')
 def perform():
  if act=='type':params=['type','node='+hit['id'],'t=40','from=0','to=2']
  else:
   action='set_value' if act=='set' else 'focus' if act in ['focus','space','return'] else 'press'
   params=['act',action,'node='+hit['id']]
   if act=='set':params.append('v=40')
  answer=w.rc('ui',*params,'json=1')
  print(w.tag,'action',answer[:340])
 key(w,'ReturnKey')
 if when=='after':stable(w)
 if when=='refused':mouse(w,'click',fit,100.)
 perform()
 a=w.state('early')
 if act in ['space','return']:
  if act=='space':key(w,'Space')
  elif a['focus'] not in ['Value','sketch_size'] or a['value']=='12':key(w,'ReturnKey')
 if act in ['set','type']:nums(w,'5')
 stable(w);w.state('after')
 if act=='save':snap(w,'atkey')
 w.save()
def multi(w,order,k2='ReturnKey',text='13',retry='40'):
 p=init(w)
 key(w,'ReturnKey')
 if order=='serial':stable(w)
 nums(w,text);a=w.state('prior')
 if order=='serial':assert a['size']==text
 key(w,k2)
 if order in ['between','keys2']:
  if order=='between':mouse(w,'click',(970,361),100.)
  def read():
   v=w.state('during',False)
   return v
  until(read,lambda v:v['size']!= '12' or not 'Solving sketch' in v['bar'],'prior entry delivered')
  w.state('second')
  if order=='keys2':mouse(w,'click',(970,361),100.)
  nums(w,retry)
 elif order=='serial':
  w.state('second');nums(w,retry)
 elif order=='allkeys':nums(w,retry)
 elif order=='two':
  mouse(w,'click',(970,361),100.)
  nums(w,'8')
 w.state('early');stable(w);w.state('after');w.save()
def transfer(w,old,how,late):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 if w.state('opened')['focus']!='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 w.enter(old,'value',None)
 if how=='byclick':mouse(w,'click',(448,418),85.)
 elif how=='bybutton':mouse(w,'click',pos(w.button('Fit')),85.)
 else:key(w,'ReturnKey')
 mouse(w,'click',(888,376),100.)
 if not late:nums(w,'3')
 w.state('early');stable(w);w.state('answered')
 mouse(w,'dblclick',(448,418),103.,wait=True)
 a=w.state('second')
 if a['value']=='2' and a['focus']=='Value':
  w.enter('16','value',None);key(w,'ReturnKey');stable(w)
 w.state('after');w.save()
def exercise(group):
 if group=='access':
  for name in ['line','fit','save','type','set','focus','space','return']:
   for when in ['before','refused','after']:
    probe(f'access-{name}-{when}',heavy(200),access,name,when)
 if group=='multi':
  for s in ['13','44']:
   for o in ['between','allkeys','keys2','serial','two']:
    for k in ['ReturnKey','Tab']:probe(f'multi-{s}-{o}-{k}',heavy(200),multi,o,k,s)
 if group=='open':
  for t in ['12','44']:
   for op in ['send','bybutton','byclick']:
    for late in [False,True]:probe(f'open-{t}-{op}-{late}',twofile(),transfer,t,op,late)
if __name__=='__main__':
 for g in sys.argv[1:]:exercise(g)
