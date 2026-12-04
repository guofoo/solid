from window_common import *
for tool in ['Revolve','Revolve Cut']:
 for mode in ['escape','switch','direct']:
  d=json.loads((o/'turn-shaft.solid').read_text());d['items']=[i for i in d['items'] if i['id']<=3]
  path=o/('visit-'+tool.replace(' ','')+'-'+mode+'.solid');path.write_text(json.dumps(d))
  with opened(path,'visit-'+tool.replace(' ','')+'-'+mode) as w:
   w.rc('key','c=Escape','wait=1');w.press(tool);w.press('Sketch 2');tree=w.rc('ui')
   print('TURN',tool,mode,[l.strip() for l in tree.splitlines() if ('static_text' in l and '11,' in l and ('axis' in l or 'Revolve' in l)) or 'menu_item' in l][-12:],flush=True)
   if mode=='escape':w.rc('key','c=Escape','wait=1')
   if mode=='switch':w.press('Select')
   w.press('Delete')
   print('RESULT',tool,mode,[i['name'] for i in json.loads(w.save())['items']],flush=True)
