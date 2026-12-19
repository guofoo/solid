from review import *
def big():
 d=json.loads((D.parent/'fifth/windows/hand/part.solid').read_text())
 sk=d['items'][0]['sketch']
 d['version']=31
 sk['constraints']=sk['constraints'][:1];sk['points'][0]['at']=[20.,20.];sk['points'][1]['at']=[30.,20.]
 for j in range(63):
  u,v=(j%9-4)*10,(j//9-3)*10
  if v==20 and u>0:v=40
  sk['points'].append(dict(id=j+3,at=[u,v]))
  sk['curves'].append(dict(id=j+2,number=j+1,type='circle',center=j+3,radius=1.))
  sk['outlines'].append(dict(id=j+1,curves=[j+2]))
 sk['next_ids']=[66,65,2]
 return d
def start(w):
 t=until(w.nodes,lambda ns:any(n['name'].startswith('Sketch 1') or 'Cannot open' in n['text'] or 'Could not' in n['text'] for n in ns),'sketch row')
 w.press('Sketch 1');w.press('Edit Sketch')
 until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'edit checked');w.grab('big');w.state('initial')
if __name__=='__main__':
 for m in sys.argv[1:]:
  with session(os.environ.get('PREFIX','big')+'-'+m,big()) as w:
   start(w)
   if m=='view':continue
   w.press('Dimension');w.click(float(os.environ['X']),float(os.environ['Y']));w.click(750,565)
   w.state('ask')
   w.enter('0' if m=='bad' else '14',key=None)
   if m=='click':w.click(760,620)
   else:w.key('ReturnKey')
   until(w.bar,lambda bar:'Solving sketch' not in bar,'worker answer')
   w.state('after');w.grab('answered')
   if m=='next':w.text('9');w.state('digit')
   w.save()
