from pathlib import Path
import os, sys, json
p=Path(os.environ['O'])/'probes3'
exec(compile((p/'replace_to_plane.py').read_text().split("for cmd in")[0],'controls','exec'))
for cmd in ['Plane','Delete']:
 name='replace-exact-'+cmd;doc=json.loads((p/'i2window/held-good-fixture.solid').read_text());doc['items']=[i for i in doc['items'] if i['id'] in [1,3]];(d/(name+'-fixture.solid')).write_text(json.dumps(doc))
 with opened(name) as w:
  w.press('Top');w.select('Box 1');w.volume(24000);select_sketch(w);button(w,['Use Pick','Replace Reference'])
  print('ASK',cmd,tree(w)[-9:],flush=True)
  for dx,dy in [(0,0),(30,20),(-30,20)]:
   x,y=w.at(dx,dy);w.rc('mouse','k=move',f'x={x}',f'y={y}','wait=1');w.click((x,y));print('HIT',[(l.strip()) for l in w.ui().splitlines() if '11,869' in l or 'Picked:' in l],flush=True)
   if 'Picked: 1 face' in w.ui():break
  w.press(cmd);ui=w.ui();print('OUTCOME',cmd,[(l.strip()) for l in ui.splitlines() if '11,869' in l or 'what is built on' in l],[i['name'] for i in w.save()['items']] if cmd=='Plane' else '',flush=True)
