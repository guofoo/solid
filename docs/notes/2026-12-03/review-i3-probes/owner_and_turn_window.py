from window_common import *
import shutil
def msg(w):return [s for s in w.rc('ui','find','role=static_text').splitlines() if re.search(r' 11,\d+ ',s)]
for name in ['Loft','Sweep']:
 path=o/('owner-ui-'+name+'.solid');shutil.copy2(o/('owner-'+name+'.solid'),path)
 with opened(path,'owner-'+name) as w:
  w.press(name+' 1');w.press('Delete');print('OWNER',name,msg(w),[x['name'] for x in json.loads(w.save())['items']],flush=True)
  w.press('Undo');print('UNDO',name,[x['name'] for x in json.loads(w.save())['items']],flush=True)
path=o/'turn-sketch-again.solid';d=json.loads((o/'turn-shaft.solid').read_text());d['items']=d['items'][:3]
s=d['items'][2]['sketch'];s.pop('datums',None);s['points']=s['points'][:4];s['curves']=s['curves'][:4];s['constraints']=s['constraints'][:4];s['next_ids']=[5,5,5]
path.write_text(json.dumps(d))
with opened(path,'turn-edit') as w:
 w.press('Sketch 2');w.press('Revolve Cut');w.expect('menu_item "Horizontal axis"')
 w.rc('ui','act','q=role=menu_item name="Horizontal axis"','press','wait=1');w.expect('button "Cut 1"')
 w.press('Sketch 2');w.press('Edit Sketch');w.press('Point');w.point(24,18);print('POINT',msg(w),flush=True)
 w.press('Finish Sketch');print('AFTER',[(q['id'],q['at']) for q in json.loads(w.save())['items'][2]['sketch']['points']],flush=True)
with opened(path,'turn-reopen-edit') as w:
 w.press('Sketch 2');w.press('Edit Sketch');w.press('Point');w.point(24,18);print('REOPEN POINT',msg(w),flush=True)
 w.press('Finish Sketch');print('REOPEN AFTER',[(q['id'],q['at']) for q in json.loads(w.save())['items'][2]['sketch']['points']],flush=True)
