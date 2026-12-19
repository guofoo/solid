from boundary7 import *
def earlyclose(w,f,t):
 begin(w,f,t)
 submit(w)
 print('REQUEST',w.tag,w.bar(),w.rc('close'));sample(w,'earlyclose')
 def cancel():return next((n for n in w.nodes() if n['path'].endswith('.close_cancel') and n['bounds'][2]>0 and 'offscreen' not in n['states']),None)
 node=until(cancel,bool,'close prompt')
 sample(w,'prompt');w.hit(node);stable(w);sample(w,'cancelled');saved(w)
def actual(w,f,kind):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 info=sample(w,'open')
 if f=='size':w.size()
 w.enter('44',f,None)
 target=where(w,'size')
 btn=w.button('Save')
 if kind=='cmd':key(w,'KeyS','logo=1')
 elif kind=='save':w.hit(btn,fast=True)
 else:submit(w)
 print('SENT',w.tag,w.bar())
 mouse(w,'dblclick',(448,418),103.)
 print('ACT',w.tag,w.rc('ui','act','set_value','node='+target['id'],'t=16','json=1')[:84])
 sample(w,'during');stable(w);sample(w,'reply');snap(w,'firstwrite')
 saved(w)
if os.environ['PREFIX']=='seven':
 for f in ['size','value']:
  for t in ['12','44']:probe('earlyclose-'+f+'-'+t,heavy(200),earlyclose,f,t)
for f in ['value','size']:
 for kind in ['save','cmd','return']:probe('independent-'+f+'-'+kind,twofile(),actual,f,kind)
