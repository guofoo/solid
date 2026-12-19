from rows5 import *
def static_tree():
 a=longpart()
 a['items']=[wider()['items'][0]]+a['items'][3:]
 return a
def rename(w,held,mode):
 start(w);w.press('Pick');mouse(w,'dblclick',(571,335),70.,wait=True)
 rows(w,'ask')
 if w.state('field')['value']!='14':w.save();return
 if w.state('verify')['focus']!='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 dest=w.button('Sketch 5');loc=pos(dest)
 print(w.tag,'CLICK',loc)
 w.enter('32','value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);rows(w,'answer')
 (w.root/'instant.tree').write_text(json.dumps(w.nodes()))
 mouse(w,'click',loc,100.)
 if mode!='none':mouse(w,'scroll',loc,100.1,more=['dy=151'])
 def input_name():
  mouse(w,'click',(1232,185),101.)
  w.rc('key','c=KeyA','logo=1')
  w.text('Wanted5',True)
 if mode=='during':input_name()
 w.state('early');stable(w);rows(w,'after')
 if mode!='during':input_name();stable(w)
 rows(w,'typing')
 owner=next((n for n in w.nodes() if 'focused' in n['states']),{})
 print(w.tag,'read name',owner.get('path'),owner.get('value'))
 if owner.get('value')=='Wanted5' and owner['path'].endswith('.name'):
  w.key('ReturnKey');stable(w);w.state('renamed')
 w.press('Fit');stable(w);w.state('next');w.save()
 print(w.tag,'renamed IDs',[(i['id'],i['name']) for i in json.loads(w.path.read_text())['items'] if i['name']=='Wanted5'])
if __name__=='__main__':
 for h in [False,True]:
  for op in ['post','during','none']:probe('tree-'+op+str(h),static_tree(),rename,h,op)
