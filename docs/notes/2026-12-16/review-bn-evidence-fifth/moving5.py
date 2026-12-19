from rows5 import *
def moving(w,h,src,t):
 until(w.nodes,lambda ns:any(n['name']=='Sketch 1' for n in ns) and not any('checking exact geometry' in n['name'] and n['bounds'][2]>0 for n in ns),'pattern exact reply')
 rows(w,'ready')
 start(w);w.press('Pick');mouse(w,'dblclick',(571,335),70.,wait=True)
 rows(w,'ask')
 if w.state('field')['value']!='14':w.save();return
 if w.state('owner')['focus']!='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 loc=pos(w.button('Sketch 5'))
 w.enter(t,'value',None);w.rc('key','c=ReturnKey')
 if not h:stable(w);rows(w,'answer')
 mouse(w,'click',loc,100.)
 w.state('early');stable(w);rows(w,'after');w.press('Fit');stable(w);w.state('next');w.save()
if __name__=='__main__':
 for t in ['32','16']:
  for h in [False,True]:
   probe(f'moving-{t}-{h}',longpart(),moving,h,'pattern',t)
