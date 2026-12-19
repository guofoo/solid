from rows4 import *
def label_again(w,held,mode):
 if mode=='placed':
  fixed(w)
 elif mode.startswith('tool'):
  fixed(w);w.press('Pick')
  if not w.state('pick')['value']:w.save();return
  w.hit(valueNode(w));w.key('KeyA','logo=1')
 else:
  start(w);w.press('Pick');w.click(704,377,dbl=True)
  if mode in ['field','plainother','drag']:
   w.hit(valueNode(w));w.key('KeyA','logo=1')
  elif mode=='separate':
   w.rc('mouse','k=move','x=950','y=354','wait=1')
 a=w.state('focus')
 if a['focus']!='Value':w.save();return
 w.enter('12','value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);w.state('received')
 if mode=='drag':
  for k,x,y in [('down',489,316),('move',505,329),('move',511,331),('up',511,331)]:w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'b=0')
 elif mode=='plainother':w.click(447,418,fast=True)
 else:
  w.click(704,377,dbl=True,fast=True)
  if mode in ['slow','toolslow']:w.state('during');stable(w);w.state('reopen')
  for c in '35':w.text(c,True)
 readextra(w,'early');stable(w);readextra(w,'after');w.save()
def u(w,held):
 start(w);w.press('Pick');w.click(757,278)
 readextra(w,'point')
 entry=next(n for n in w.nodes() if n.get('value')=='20' and n['bounds'][2]>0)
 w.hit(entry);w.key('KeyA','logo=1')
 w.text('1');w.text('2');readextra(w,'typed')
 assert any(n.get('value')=='12' and 'focused' in n['states'] for n in w.nodes())
 w.rc('key','c=ReturnKey')
 if not held:stable(w);readextra(w,'received')
 w.rc('key','c=KeyA','logo=1');w.text('2',True);w.text('4',True)
 readextra(w,'early');stable(w);readextra(w,'after');w.save()
if __name__=='__main__':
 for group in sys.argv[1:]:
  if group=='same':
   for op in ['slow','fast','field','plainother','drag','separate','placed','tool','toolslow']:
    for h in [False,True]:probe(('early' if h else 'late')+'-same-'+op,heavy(200) if op.startswith('tool') or op=='placed' else twofile(),label_again,h,op)
  if group=='u':
   for h in [False,True]:probe('focus-u'+str(h),heavy(400),u,h)
  if group=='multi':
   for index in range(3):
    for held in [False,True]:probe(('early' if held else 'late')+'-mix'+str(index),heavy(200),run,held,'size','44','multi_40_12')
