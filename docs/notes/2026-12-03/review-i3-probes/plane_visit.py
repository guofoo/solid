from pathlib import Path
import os
p=Path(os.environ['O'])/'probes3';exec(compile((p/'real_window.py').read_text().split('arg=os.environ')[0],'controls','exec'))
for how in ['escape','cancel','switch','delete']:
 with opened('plane-shift-'+how,(block,)) as w:
  w.press('Top');w.key('Escape');w.press('Plane');x,y=w.at(0,0)
  w.rc('mouse','k=click',f'x={x}',f'y={y}','shift=1','wait=1')
  ui=w.ui();print('HELD',how,[l.strip() for l in ui.splitlines() if 'parallel face' in l or 'Picked:' in l],flush=True)
  if 'Shift-click a parallel face' not in ui:continue
  if how=='escape':w.key('Escape')
  if how=='cancel':
   btn=next((v for v in re.findall(r'button "([^"]+)"',ui) if 'Cancel' in v),None);print('CANCEL BUTTON',btn,flush=True)
   if btn:w.press(btn)
  if how=='switch':w.press('Select')
  print('LEFT',how,[l.strip() for l in w.ui().splitlines() if 'static_text' in l and ('Picked:' in l or '11,869' in l)],flush=True)
  w.press('Delete')
  js=w.save();print('AFTER DELETE',how,[i['name'] for i in js['items']],flush=True)
