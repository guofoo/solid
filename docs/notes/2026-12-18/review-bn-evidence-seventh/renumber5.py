from rows5 import *
def rename(w,held,mode):
 until(w.nodes,lambda ns:any(n['name']=='Sketch 1' for n in ns) and not any('checking exact geometry' in n['name'] and n['bounds'][2]>0 for n in ns),'pattern exact reply')
 start(w);w.press('Pick');mouse(w,'dblclick',(571,335),70.,wait=True)
 rows(w,'ask')
 if w.state('field')['value']!='14':w.save();return
 if w.state('verify')['focus']!='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 dest=w.button('Sketch 5');loc=pos(dest)
 print(w.tag,'CLICK',loc)
 w.enter('32','value',None);w.rc('key','c=ReturnKey')
 if not held:stable(w);rows(w,'answer')
 if mode=='target':loc=pos(w.button('Sketch 5'))
 (w.root/'instant.tree').write_text(json.dumps(w.nodes()))
 print('actual CLICK',loc)
 mouse(w,'click',loc,100.)
 if mode=='scroll':mouse(w,'scroll',loc,100.1,more=['dy=151'])
 def input_name():
  mouse(w,'click',(1232,185),101.)
  w.rc('key','c=KeyA','logo=1')
  w.text('Wanted5',True)
 input_name()
 w.state('early');stable(w);rows(w,'after')

 rows(w,'typing')
 owner=next((n for n in w.nodes() if 'focused' in n['states']),{})
 print(w.tag,'read name',owner.get('path'),owner.get('value'))
 if owner.get('value')=='Wanted5' and owner['path'].endswith('.name'):
  w.key('ReturnKey');stable(w);w.state('renamed')
 w.press('Fit');stable(w);w.state('next');w.save()
 print(w.tag,'renamed IDs',[(i['id'],i['name']) for i in json.loads(w.path.read_text())['items'] if i['name']=='Wanted5'])
if __name__=='__main__':
 for h in [False,True]:
  for op in ['pixel','target']:probe('tree-'+op+str(h),longpart(),rename,h,op)
