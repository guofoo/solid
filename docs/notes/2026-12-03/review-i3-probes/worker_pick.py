from window_common import *
d=json.loads((o/'turn-shift.solid').read_text());d['items']=[i for i in d['items'] if i['id']<=3];d['items'][2]['position'][0]=100.
for first in [False,True]:
 p=o/f'failed-turn-{first}.solid';p.write_text(json.dumps(d))
 with opened(p,'failed-turn-'+str(first)) as w:
  w.rc('key','c=Escape','wait=1')
  for name in (['Sketch 2','Revolve Cut'] if first else ['Revolve Cut','Sketch 2']):w.press(name)
  def received():
   tree=w.rc('ui');msg=re.findall(r'static_text "([^"]+)" 11,\d+',tree)
   if 'menu_item "Horizontal axis"' in tree:
    w.rc('ui','act','q=role=menu_item name="Horizontal axis"','press','wait=1');return False
   return msg if any(re.search('no material|does not reach|meets no part|cannot|failed',m,re.I) for m in msg) else False
  print('WORKER',first,w.until('cut refusing the outside sketch',received),flush=True)
  w.press('Delete');print('DELETE',first,[i['name'] for i in json.loads(w.save())['items']],flush=True)
