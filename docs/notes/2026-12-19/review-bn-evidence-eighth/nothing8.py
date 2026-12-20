from number8 import *
def nothing(w,n,how):
 start(w);w.press('Pick')
 mouse(w,'dblclick',(829,489) if n==2 else (704,377),80.,wait=True)
 stable(w);sample(w,'open')
 for field in ['value','size']:
  if field=='size':
   if how=='once':break
   w.size()
   if how=='switch':break
  w.key('KeyA','logo=1');w.key('ArrowLeft');sample(w,field+'caret');w.key('Backspace')
  sample(w,field+'back')
 sample(w,'beforeexit')
 if how=='save':w.press('Save')
 elif how=='cmd':w.key('KeyS','logo=1')
 elif how=='click':w.click(910,350)
 elif how=='tab':w.key('Tab')
 elif how=='escape':w.key('Escape')
 else:w.key('ReturnKey')
 stable(w);sample(w,'answer')
 if how in ['save','cmd']:snap(w,'firstwrite')
 saved(w)
for n in [2,200]:
 for how in ['once','switch','twice','tab','click','save','cmd','escape']:
  probe('empty-'+str(n)+'-'+how,precision(n),nothing,n,how)
