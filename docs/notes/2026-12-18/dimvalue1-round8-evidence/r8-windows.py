from fifth import *
def actual(w,field,route,second):
 start(w)
 w.press('Pick')
 mouse(w,'dblclick',(704,377),80.,wait=True)
 a=w.state('opened')
 assert a['value']=='42.059482'
 if field=='size':w.size()
 w.enter('44',field,None)
 size=where(w,'size')
 save=w.button('Save')
 if route=='button':w.hit(save,fast=True)
 else:w.rc('key','c=KeyS','logo=1')
 print('SENT',w.tag,w.bar())
 mouse(w,'dblclick',(448,418),103.)
 reply=w.rc('ui','act','set_value','node='+size['id'],'t=16','json=1')
 print('ACTION',w.tag,reply[:120])
 if second:w.rc('key','c=KeyS','logo=1')
 during=w.state('during')
 stable(w);until(w.bar,lambda b:'Saved ' in b,'first Save')
 after=w.state('answer')
 data=w.path.read_bytes()
 (w.root/'first.json').write_bytes(data)
 sk=json.loads(data)['items'][0]['sketch']
 n=[c['value'] for c in sk['constraints'] if 'value' in c]
 print('FIRST',w.tag,len(sk['curves']),n)
 w.save()
 assert 'err' in reply and 'not taken' in reply
 assert during['bar']=='Solving sketch — click and typing not taken, please try again.'
 assert after['bar'].startswith('Your click and typing while the sketch was solving were not taken. Distance 1 = 44 mm.')
 assert after['value']=='44' and after['size']=='' and 'Diameter' not in after['pick']
 assert len(sk['curves'])==200 and n==[44,2] and data==w.path.read_bytes()
for f in ['value','size']:
 for route in ['button','cmd']:
  for second in [False,True]:play('bn','two',actual,f,route,second)
