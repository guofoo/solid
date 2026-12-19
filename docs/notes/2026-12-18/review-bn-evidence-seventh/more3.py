from probes3 import *
def part(w,cap=None):
 w.press('Sketch Top');w.press('Circle');w.at(0,0);w.size();w.enter('60','size');w.state('circle')
 w.press('Finish Sketch');w.press('Extrude')
 until(w.tree,lambda t:'checking exact geometry' not in t and 'volume ' in t,'volume')
 w.press('Top');w.press('Fit')
 until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'settled')
 frame=next(n['bounds'] for n in w.nodes() if n['role']=='canvas')
 w.click(frame[0]+frame[2]/2,frame[1]+frame[3]/2,dbl=True)
 w.state('inspect');w.grab('inspect')
 print([n['name'] for n in w.nodes() if n['role']=='button' and any(c.isdigit() for c in n['name'])])
 if cap:
  btn=next(n for n in w.nodes() if n['role']=='button' and cap in n['name'])
  w.hit(btn);w.state('prop')
  target=next(n for n in w.nodes() if n.get('value')==('10' if cap=='Depth' else '60') and n['bounds'][2]>0)
  w.hit(target);w.key('KeyA','logo=1')
  for c in '12.3456789':w.text(c)
  nodes=w.nodes();print('pre',[(n['name'],n['value']) for n in nodes if 'focused' in n['states']])
  assert any(n.get('value')=='12.3456789' and 'focused' in n['states'] for n in nodes)
  w.key('ReturnKey');idle(w);w.state('answered');w.grab('answer')
 w.save()
def empty(w,worker,f,act):
 prepare(w,worker)
 if f=='size':w.size()
 w.enter('0',f,None);w.key('ReturnKey');idle(w);w.state('no')
 w.key('Backspace');w.state('empty')
 if act=='retry':w.key('ReturnKey');idle(w)
 elif act=='change':
  if f=='size':w.hit(valueNode(w))
  else:w.size()
  w.state('other');w.text('9')
 elif act=='digit':w.text('9')
 w.state('after');w.save()
def standing(w,t,a):
 w.line();w.press('Dimension');w.at(25,20);w.size();w.enter(t,'size',None)
 w.at(25,12,fast=a=='burst')
 if a=='burst':w.text('7',True)
 else:
  w.state('draft')
  if a=='fit':w.press('Fit');w.state('fit');w.text('7')
  if a=='save':w.save('first');w.state('savedalready');w.text('7')
  if a=='blur':w.at(-45,-45)
  if a=='digit':w.text('7')
 w.state('end');w.save()
def reference(w):
 import sweep as sw
 sw.prepare(w,'face','refround');sw.ready(w)
 w.press('Dimension');w.size();w.enter('18','size',None);w.at(30,0);w.at(42,18)
 w.state('reference');w.save()
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='part':probe('part',None,part)
  if mode=='ref':
   import sweep as sw
   probe('roundTool',sw.stock('face','refround'),reference)
  if mode=='empty':
   for wk in [False,True]:
    for f in ['value','size']:
     for act in ['retry','change','digit','save']:probe('empty'+str(wk)+f+act,big() if wk else None,empty,wk,f,act)
  if mode=='same':
   for t in ['10','18','0','abc','1+9','010']:
    for a in ['fit','save','blur','digit','burst']:probe('same'+t+a,None,standing,t,a)
