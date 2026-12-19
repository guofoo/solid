from review import *
src=P('docs/notes/2026-12-06/by-hand-12/parts/stair.solid')
def stair():
 d=json.loads(src.read_text())
 sk=next(it for it in d['items'] if it['id']==9)['sketch']
 for i,y in enumerate([85,110]):
  a=9+2*i
  sk['points'].extend([dict(id=a,at=[8.,y]),dict(id=a+1,at=[20.,y])])
  sk['curves'].append(dict(id=7+i,number=7+i,type='line',a=a,b=a+1,drawing=True))
  sk['constraints'].append(dict(id=11+i,type='horizontal',curve=7+i))
 sk['constraints'].append(dict(id=13,number=2,type='length',curve=8,value=12.))
 sk['next_ids']=[13,9,14]
 return d
def enter(w):
 t=until(w.nodes,lambda ns:any(n['role']=='button' and n['name'].startswith('Sketch 4') for n in ns) or any('Could not open' in n['text'] for n in ns),'Sketch 4 in Stair')
 assert not any('Could not open' in n['text'] for n in t),w.bar()
 w.hit(next(n for n in t if n['role']=='button' and n['name'].startswith('Sketch 4')))
 w.press('Edit Sketch')
def observe(w,k):
 s=w.state(k,False)
 b=w.rc('ui','find','path=part_ready','json=1')
 print(w.tag,k,'pending' if 'Checking support edges' in b else 'answered' if 'Pick a support' in b else '?',s,flush=True)
 return s
def answer(w):
 return until(lambda:w.rc('ui','find','path=part_ready','json=1'),lambda s:'Pick a support edge or face' in s or 'Part references need' in s,'support edges on Sketch 4')
def go(m):
 with session(os.environ.get('PREFIX','gate')+'-'+m,stair()) as w:
  enter(w)
  observe(w,'entry');w.grab('entry')
  if m=='inspect':
   answer(w);observe(w,'ready');w.grab('ready');w.save();return
  action(w,m)
def action(w,m):
 pass
if __name__=='__main__':
 for m in sys.argv[1:]:
  try:go(m)
  except Exception:traceback.print_exc()
