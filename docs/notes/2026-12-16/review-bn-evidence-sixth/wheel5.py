from gestures5 import *
def roll(w,held,dx,sent):
 start(w);w.press('Pick')
 mouse(w,'dblclick',(704,377),80.,wait=True)
 w.state('ask')
 if not w.state('initial-owner')['focus']=='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 w.enter(sent,'value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);w.state('received')
 mouse(w,'down',(489,316),100.)
 mouse(w,'move',(489+dx,316),100.05)
 mouse(w,'scroll',(489+dx,316),100.10,more=['dy=120'])
 mouse(w,'move',(523,351),100.15)
 mouse(w,'up',(533,362),100.20)
 w.state('early');stable(w);w.state('after');w.grab('after')
 w.press('Fit');stable(w);w.state('next');w.save()
def run():
 for sent in ['12','44']:
  for dx in [100,272,11]:
   for held in [False,True]:probe(f'wheelpoint-{sent}-{dx}-{held}',twofile(),roll,held,dx,sent)
if __name__=='__main__':run()
