from actual7 import *
from wheel5 import roll
from before5 import before
from separate6 import replay
def fixture():
 d=json.loads((D.parent.parent.parent/'opus/review-bz/app/item1-branch.solid').read_text())
 c=d['items'][-1]
 c['chamfer']['source']=4
 del c['pick_names'][0]['removed_owners']
 d['items'].insert(3,dict(id=4,name='Linear Pattern 1',pattern=dict(source=3,whole_body=False,type='linear',axis='x',spacing=30.,count=2),suppressed=False,position=c['position'],rotation=c['rotation'],color=c['color'],visible=True))
 return d
def pattern(w):
 def vol(n,name):
  stable(w)
  tree=until(w.nodes,lambda t:any('volume ' in o['text'] and 'about' not in o['text'] for o in t) and not any('checking exact' in o['text'] for o in t),'final exact volume '+str(n))
  print('PROPS',w.tag,name,[(o['name'],o['text']) for o in tree if 'volume' in o['text'] or 'edge picked' in o['text'] or 'Chamfer 1' in o['name']])
  w.state(name);w.grab(name)
  assert any('volume '+str(n)+' mm3' in o['text'] and 'about' not in o['text'] for o in tree)
 stable(w)
 print('ROWS',[(n['name'],n['text']) for n in w.nodes() if 'Pattern' in n['name'] or 'Chamfer' in n['name']])
 w.press('Chamfer 1');vol(101995,'initial')
 w.press('Linear Pattern 1');w.press('Delete');stable(w);w.state('deleted')
 w.press('Chamfer 1');vol(100995,'after')
 w.save()
def older():
 for f in ['size','value']:
  probe('two-'+f,heavy(200),replay,f,'one','prefix')
  probe('early-'+f,heavy(200),history,True,f,'row','fast')
  probe('mid-'+f,heavy(200),run,True,f,'12','insert_mid_40')
  for fast in [True,False]:probe(f'pre-{f}-{fast}',twofile(),before,True,f,14,fast)
  probe('six-'+f,heavy(200),six,f,True)
  probe('mix-'+f,heavy(200),mixed,f,'direct',True,'early')
 for t in ['12','44']:probe('wheel-'+t,twofile(),roll,True,272,t)
if __name__=='__main__':
 for f in ['value','size']:
  for route in ['button','cmd','tab']:probe('twice-'+f+'-'+route,twofile(),sized,f,route,'direct')
 probe('remove',fixture(),pattern)
 older()
