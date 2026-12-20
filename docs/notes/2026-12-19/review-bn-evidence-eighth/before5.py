from gestures5 import *
def before(w,held,f,target,fast):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 w.state('ask')
 if f=='size':w.size()
 if w.state('owner')['focus'] not in ['Value','sketch_size']:
  w.hit(where(w,f));w.key('KeyA','logo=1')
 p=pos(where(w,f));x,y,_,_=where(w,f)['bounds']
 end=(x+target,p[1]) if target else p
 w.enter('12',f,None)
 mouse(w,'down',p,98.,wait=True)
 w.state('down');w.rc('key','c=ReturnKey')
 if not held:stable(w);w.state('received')
 mouse(w,'move',end,100.);mouse(w,'up',end,100.02)
 if not fast:w.state('early');stable(w);w.state('caret')
 nums(w,'40');w.state('keys');stable(w);w.state('after');w.save()
 w.press('Line');w.state('next')
def run():
 for f in ['size','value']:
  for target in [5,14,0]:
   for fast in [False,True]:
    for held in [False,True]:
     probe(f'predrag-{f}-{target}-{fast}-{held}',twofile(),before,held,f,target,fast)
if __name__=='__main__':run()
