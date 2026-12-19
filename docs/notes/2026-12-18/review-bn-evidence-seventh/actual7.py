from boundary7 import *
def sized(w,mode,route,test):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 info=sample(w,'open')
 if mode=='size':w.size()
 w.enter('44',mode,None)
 size=where(w,'size')
 if route=='cmd':key(w,'KeyS','logo=1')
 elif route=='button':w.hit(w.button('Save'),fast=True)
 elif route=='tab':key(w,'Tab')
 else:submit(w)
 print('SENT',w.tag,w.bar()[:102])
 mouse(w,'dblclick',(448,418),103.)
 if test=='direct':
  print('ACT',w.rc('ui','act','set_value','node='+size['id'],'t=16','json=1')[:86])
 elif test=='click':
  w.hit(size,fast=True);nums(w,'16')
 elif test=='type':
  print('ACT',w.rc('ui','type','node='+size['id'],'t=16','json=1')[:86])
 elif test=='escape':
  key(w,'Escape');nums(w,'16')
 elif test=='clickover':
  w.hit(size,fast=True);key(w,'KeyA','logo=1');nums(w,'16')
 key(w,'KeyS','logo=1')
 sample(w,'during')
 stable(w);sample(w,'reply');snap(w,'firstwrite')
 saved(w)
for k in sys.argv[1:]:
 for f in ['value','size']:
  for route in ['cmd','button','tab']:probe('size2-'+f+'-'+route+'-'+k,twofile(),sized,f,route,k)
