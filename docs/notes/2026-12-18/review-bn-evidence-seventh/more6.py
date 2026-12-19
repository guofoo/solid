from edges6 import *
def redirected(w,how,refused):
 fixed(w)
 if w.state('field')['focus']!='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 w.enter('12','value',None)
 label=where(w,'value');size=where(w,'size')
 target=w.button('Sketch 1') if how=='row' else w.button('Fit') if how=='fit' else w.button('Circle')
 p=pos(w.button('Line')); key(w,'ReturnKey')
 if refused:mouse(w,'click',p,100.)
 if how in ['digit','both','key','size','just','part']:
  if how=='key':nums(w,'405')
  else:
   a=size if how=='size' else label
   print(w.tag,'TYPE',w.rc('ui','type','node='+a['id'],'t='+('34' if how=='part' else '40'),'from=0','to=2','json=1')[:100])
   if how not in ['just','size']:nums(w,'5')
 else:
  print(w.tag,'PRESS',w.rc('ui','act','press','node='+target['id'],'json=1')[:100])
  if how not in ['row','fit']:nums(w,'40')
 w.state('during');stable(w);w.state('answer');w.grab('answer')
 w.save()
def file_action(w,when):
 p=init(w,f='value')
 click=pos(w.button('Line'))
 src=w.root/'another.solid';src.write_text(json.dumps(wider()))
 key(w,'ReturnKey')
 if when=='after':mouse(w,'click',click,100.)
 print(w.tag,'DROP',w.rc('drop','path='+str(src),'x=740','y=315','wait=1'))
 if when=='before':mouse(w,'click',click,100.)
 w.state('early')
 until(w.bar,lambda s:'stays' in s or 'Refused:' in s,'refusal of 12 after the drop')
 w.state('after');w.press('Fit');stable(w);w.state('next');w.save()
def samerow(w,kind,after):
 from still5 import static_tree
 start(w);w.press('Pick');mouse(w,'dblclick',(571,335),70.,wait=True)
 if w.state('ask')['value']!='14':w.save();return
 if w.state('sender')['focus']!='Value':w.hit(where(w,'value'));w.key('KeyA','logo=1')
 node=w.button('Sketch 5');loc=pos(node)
 name=next(n for n in w.nodes() if n['path'].endswith('.name') and n.get('value')=='Sketch 1')
 w.enter('32','value',None);key(w,'ReturnKey')
 if after:stable(w);w.state('answer')
 if kind!='press':mouse(w,'click',loc,100.)
 if kind.startswith('press'):print(w.tag,w.rc('ui','act','press','node='+node['id'],'json=1')[:160])
 if kind=='rename':
  print(w.tag,w.rc('ui','type','node='+name['id'],'from=0','to=8','t=Wanted5','json=1')[:180])
  key(w,'Key4')
 w.state('early');stable(w);readextra(w,'after');w.grab('after')
 field=next((n for n in w.nodes() if 'focused' in n['states']),{})
 if field.get('value')=='Wanted5' and field['path'].endswith('.name'):w.key('ReturnKey');stable(w);w.state('renamed')
 w.save()
 print(w.tag,[(i['id'],i['name']) for i in json.loads(w.path.read_text())['items'] if 'Wanted' in i['name']])
def matrix(which):
 if which=='drop':
  for when in ['alone','before','after']:probe('drop-'+when,heavy(200),file_action,when)
 if which=='redirect':
  for how in ['key','part','digit','just','size','fit','row','circle']:
   for r in [True,False]:probe(f'a11y-{how}-{r}',heavy(200),redirected,how,r)
 if which=='rows':
  from still5 import static_tree
  for h in ['press','pressagain','rename']:
   for after in [True,False]:probe(f'a11y-tree-{h}-{after}',static_tree(),samerow,h,after)
 if which=='line':
  from clear5 import ordinary as other
  for i in range(2):
   for k in ['line3','line3ok']:
    for held in [True,False]:probe(f'ordinary-{i}-{k}-{held}',twofile(),other,held,k)
if __name__=='__main__':
 for mode in sys.argv[1:]:matrix(mode)
