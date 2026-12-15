from fixtures import *
from bclass import *
from aclass import act
def extra_a():
 a=read('m3')
 s=a['items'][0]['sketch'];s['curves'][0]['id']=5;s['next_ids'][1]=6;s['constraints'][0]['curve']=5;s['outlines'][0]['curves'][0]=5
 save(a,'lost')
 d=pattern(6)
 u=deepcopy(stack['items'][:3]);u[0]['id']=30;u[0]['name']='Box 8';u[1]['id']=31;u[1]['position'][0]=150;u[2]['id']=32;u[2]['combine']['inputs']=[30,31]
 d['items']+=u
 save(d,'P6U')
 for name in ['lost','P6U']:
  with window('A-'+name,parts/(name+'.solid')) as w:act(w,name)
 for k in [8,14,52]:
  with window('off'+str(k-2),parts/('P'+str(k)+'.solid')) as w:
   size(w,760);t=ready(w)
   w.press(next(i for i in rows(t) if i.startswith('Linear Pattern 1')))
   record(w,'select',True)
   for j in range(1,12):
    w.rc('mouse','k=scroll','x=630','y=450','dy=400','wait=1')
    t=record(w,'scroll'+str(j),True)
    if 'button "Whole body"' in t and re.search('Whole body.*? [0-9]+,[0-9]+ ',t):break
 with window('count6',parts/'P3.solid') as w:
  size(w,760);t=ready(w);w.press(next(i for i in rows(t) if i.startswith('Linear Pattern 1')))
  record(w,'before');field(w,3,'6'); record(w,'after',True,done(w))
  for wd in [1000,1320]:
   size(w,wd);record(w,'after'+str(wd),True)
def hand(tag,wd,n):
 with window(f'hand-{tag}-{wd}-{n}',parts/(tag+'.solid')) as w:
  size(w,wd);ready(w)
  w.press('Sketch Front');w.press('Circle');x=wd//2
  for i in range(n):
   a,b=x-104+45*(i%3),294+43*(i//3)
   w.click(a,b);w.click(a+8,b+7)
  w.press('Line');w.click(x-75,405);w.click(x-9,462)
  if n==6:w.click(x+31,438)
  w.key('Escape')
  record(w,'escape')
  w.press('Finish Sketch')
  record(w,'early')
  record(w,'first',True,done(w))
  w.press('Edit Sketch');w.press('Finish Sketch')
  record(w,'repeat',True,done(w))
if __name__=='__main__':
 if 'a' in sys.argv:extra_a()
 if 'b' in sys.argv:
  for tag in ['P3','P6','none','FFF']:
   for wd in [760,1000,1320]:
    for n in [1,6]:hand(tag,wd,n)
