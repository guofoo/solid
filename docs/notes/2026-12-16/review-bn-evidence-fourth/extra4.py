from confirm4 import *
def wider():
 d=twofile();s=d['items'][0]['sketch']
 c=s['curves'][37]
 assert c['id']==38
 next(p for p in s['points'] if p['id']==c['center'])['at']=[-22.,20.]
 c['radius']=7.
 s['constraints'][-1]['value']=14.
 return d
def extra(w,held,mode):
 start(w);w.press('Pick')
 w.click(704,377,dbl=not mode.startswith('point'))
 a=w.state('ask')
 if a['focus']!='Value':
  if a['value'] is None:w.grab('miss');w.save();return
  field=valueNode(w);w.hit(field);w.key('KeyA','logo=1');w.state('ordinary')
 w.enter('12','value',None)
 if held!='click':w.rc('key','c=ReturnKey')
 if held=='late':stable(w);w.state('settled')
 if mode.startswith('point'):
  w.click(757,278,fast=True)
  if held=='late':stable(w);readextra(w,'point')
  w.click(1232,373,fast=True);w.rc('key','c=KeyA','logo=1')
  for c in '24':w.text(c,True)
 elif mode=='menu':
  w.rc('mouse','k=click','x=950','y=354','b=1','wait=1')
  w.click(989,368,fast=True)
 elif mode=='free':
  for k,x,y in [('down',489,316),('move',505,329),('move',511,331),('up',511,331)]:w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'b=0',*(['wait=1'] if held=='late' else []))
 elif mode=='mouse':
  for k,x,y in [('down',950,354),('move',967,375),('move',991,399),('up',991,399)]:w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'b=0',*(['wait=1'] if held=='late' else []))
 else:w.click(571,335,dbl=mode=='double',fast=True)
 readextra(w,'early');stable(w);readextra(w,'after');w.grab('result');w.save()
if __name__=='__main__':
 for act in sys.argv[1:]:
  for order in (['early','late','click'] if act in ['single','double'] else ['early','late']):
   probe(order+'-'+act,wider() if act in ['single','double'] else twofile(),extra,order,act)
