from gestures5 import *
from mixed4 import mix
def part():
 d=wider()
 p=json.loads(P('crates/model/tests/shown-as-tag/pattern.solid').read_text())
 d['items'].extend(p['items'][1:])
 d['next_id']=4
 s=d['items'][0]['sketch']
 for c in s['curves']:
  c.pop('drawing',None)
  if c['id']!=38:c['construction']=True
 s['outlines']=[dict(id=1,curves=[38])]
 return d
def rows(w,stage):
 ns=w.nodes()
 values=[(n['name'],n['bounds']) for n in ns if n['bounds'][0]<265 and n['bounds'][1]>120 and n['bounds'][2]>0 and n['name']]
 print(w.tag,stage,values[:25])
 (w.root/(stage+'.tree')).write_text(json.dumps(ns))
 w.grab(stage);w.state(stage)
def pattern(w,held,xy=(571,335),action='row'):
 until(w.nodes,lambda ns:any(n['name'].startswith('Sketch 1') or 'Cannot open' in n['text'] or 'Could not' in n['text'] for n in ns),'sketch row')
 rows(w,'part')
 w.press('Sketch 1');w.press('Edit Sketch');stable(w);rows(w,'before')
 w.press('Pick');mouse(w,'dblclick',xy,70.,wait=True)
 rows(w,'ask')
 if w.state('field')['value']!='14':w.save();return
 dest=next(n for n in w.nodes() if 'Linear Pattern 1' in n['name'] and n['role']=='button')
 w.enter('32','value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);rows(w,'answer')
 if action=='row':w.hit(dest,fast=True)
 w.state('early');stable(w);rows(w,'after')
 w.press('Fit');stable(w);w.state('next');w.save()
def tab_repeat(w,held):
 fixed(w)
 p=pos(where(w,'size'))
 for j,t in enumerate(['44','40','12']):
  mouse(w,'click',p,100.+j*.15,wait=not held or j==0)
  w.rc('key','c=KeyA','logo=1')
  nums(w,t)
  a=w.state('sent'+str(j))
  if j==0:assert a['size']==t
  w.rc('key','c=Tab')
  if not held:stable(w);w.state('got'+str(j))
 w.state('early');stable(w);w.state('after');w.save()
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='changelog':
   for h in [False,True]:
    for op in ['slow','fast','field']:probe('same-'+op+str(h),twofile(),label_again,h,op)
    probe('wheel'+str(h),heavy(200),play,h,'value','wheel')
    probe('repeated'+str(h),heavy(200),tab_repeat,h)
    probe('multi'+str(h),heavy(200),mix,h,'size',True)
    probe('u'+str(h),heavy(400),u,h)
  if mode=="pilot":
   probe('pattern',part(),pattern,False)
   import before5;before5.run()
   import wheel5;wheel5.run()
  if mode=='shared':run_group(mode)
