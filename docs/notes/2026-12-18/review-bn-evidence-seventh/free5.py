from gestures5 import *
def free(w,h,op):
 start(w);w.press('Pick');w.click(704,377)
 if op=='tool':w.press('Line')
 w.state('selected')
 if not w.state('read')['value']:
  w.save();return
 w.hit(where(w,'value'));w.key('KeyA','logo=1');w.enter('44','value',None);w.rc('key','c=ReturnKey')
 if not h:stable(w);w.state('settled')
 if op=='tool':
  for j,p in enumerate([(336,695),(418,695),(418,738)]):mouse(w,'click',p,100.+j*.15)
 else:
  mouse(w,'click',(489,316),100.)
  if not h:stable(w);readextra(w,'point')
  mouse(w,'click',(1232,373),101.)
  w.rc('key','c=KeyA','logo=1')
  nums(w,'24')
 readextra(w,'early');stable(w);readextra(w,'end')
 if op=='tool':w.key('Escape')
 stable(w);w.save()
 w.press('Fit');stable(w);w.state('next')
if __name__=='__main__':
 for act in ['free','tool']:
  for h in [True,False]:probe('ordinary-'+act+str(h),twofile(),free,h,act)
