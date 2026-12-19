from more4 import *
def hits(w,when,op):
 start(w);w.press('Pick');w.click(704,377,dbl=True)
 a=readextra(w,'ask')
 if a['focus']!='Value':
  w.grab('miss');w.save();return
 src='value'
 if op.startswith('Size'):
  w.size();src='size';op=op[4:]
 w.enter('12',src,None)
 if when!='click':w.rc('key','c=ReturnKey')
 if when=='late':idle(w);readextra(w,'received')
 if op.startswith('drag'):
  for k,x,y in [('down',757,278),('move',757,286),('move',757,292),('up',757,292)]:w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'b=0')
 else:
  target=(704,377) if 'same' in op else (440,418)
  w.click(*target,dbl='two' in op,fast=True)
  if op.endswith('new'):
   for c in '35':w.text(c,True)
 readextra(w,'early');idle(w)
 until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'all input answered')
 readextra(w,'after')
 if 'new' in op or op=='drag':w.grab('result')
 w.save()
def pointU(w,held):
 start(w);w.press('Pick');w.click(757,278)
 readextra(w,'point')
 ns=w.nodes()
 entry=next(n for n in ns if n.get('value')=='20' and n['bounds'][2]>0)
 def write(t):
  w.hit(entry,fast=True);w.rc('key','c=KeyA','logo=1')
  for c in t:w.text(c,True)
 write('12');readextra(w,'typed')
 assert any(n.get('value')=='12' and 'focused' in n['states'] for n in w.nodes())
 w.rc('key','c=ReturnKey')
 if not held:idle(w);readextra(w,'received')
 write('24')
 readextra(w,'early');idle(w)
 until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'answer')
 readextra(w,'after');w.save()
if __name__=='__main__':
 for arg in sys.argv[1:]:
  if arg=='label':
   for op in ['other','othertwo','othertwonew','sametwo','sametwonew','Samesinglenew'.lower(),'Sizeothertwonew','Sizesametwonew','drag']:
    for when in ['early','late','click']:probe('label-'+when+'-'+op,twofile(),hits,when,op)
  if arg=='u':
   for h in [True,False]:probe('pointU'+str(h),heavy(200),pointU,h)
