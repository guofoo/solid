from boundary7 import *
def send_on_save(w,source,route,test,t):
 start(w);w.press('Pick');mouse(w,'dblclick',(704,377),80.,wait=True)
 info=sample(w,'open')
 if source=='size':w.size()
 if source=='value' and (info['focus']!='Value' or info['sel']!='0..9'):
  w.hit(where(w,'value'));w.key('KeyA','logo=1')
 w.enter(t,source,None)
 save=w.button('Save')
 node=where(w,'value')
 if route=='cmd':key(w,'KeyS','logo=1')
 elif route=='button':w.hit(save,fast=True)
 else:submit(w)
 print('SENT',w.tag,w.bar()[:102])
 if test in ['other','again']:
  mouse(w,'dblclick',(448,418),103.)
  nums(w,'16')
  if test=='again':key(w,'KeyS','logo=1')
 if test=='undo':key(w,'KeyZ','logo=1')
 if test=='fit':key(w,'KeyF')
 if test=='replace':
  print('REPL',w.tag,w.rc('ui','act','replace_text','node='+node['id'],'from=0','to=2','t=34','json=1')[:90])
  nums(w,'5')
 if test=='new':mouse(w,'dblclick',(704,377),103.)
 sample(w,'during')
 stable(w);sample(w,'reply');snap(w,'firstwrite')
 saved(w)

if __name__=='__main__':
 for k in sys.argv[1:]:
  for f in ['value','size']:
   for route in ['button','cmd']:
    for t in ['44','12'] if k=='other' else ['44']:probe('cmd2-'+f+'-'+route+'-'+k+'-'+t,twofile(),send_on_save,f,route,k,t)
