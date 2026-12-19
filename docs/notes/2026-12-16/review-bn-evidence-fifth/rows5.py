from checks5 import *
from copy import deepcopy
def longpart():
 d=part()
 for j in range(4,36):
  r=deepcopy(d['items'][0])
  r['id']=j;r['name']=f'Sketch {j-2}';r['visible']=False
  # Independent later sketches, no new references
  r['sketch']=deepcopy(big()['items'][0]['sketch'])
  d['items'].append(r)
 d['next_id']=36
 return d
def scrollrow(w,held,mode):
 start(w);w.press('Pick');mouse(w,'dblclick',(571,335),70.,wait=True)
 rows(w,'ask')
 if w.state('field')['value']!='14':w.save();return
 dest=w.button('Sketch 5')
 loc=pos(dest)
 print(w.tag,'CLICK',loc)
 w.enter('32','value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);rows(w,'answer')
 if mode=='pre':mouse(w,'scroll',loc,98.,more=['dy=151'])
 mouse(w,'click',loc,100.)
 if mode=='post':mouse(w,'scroll',loc,100.1,more=['dy=151'])
 w.state('early');stable(w);rows(w,'after')
 w.press('Fit');stable(w);w.state('next');w.save()
if __name__=='__main__':
 for h in [False,True]:
  probe('pattern'+str(h),part(),pattern,h)
  for op in ['still','pre','post']:probe('many-'+op+str(h),longpart(),scrollrow,h,op)
