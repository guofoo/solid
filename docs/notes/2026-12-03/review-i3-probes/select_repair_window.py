from pathlib import Path
import os
p=Path(os.environ['O'])/'probes3';exec(compile((p/'replace_to_plane.py').read_text().split("for cmd in")[0],'release controls','exec'))
name='select-before-repair';shutil.copy2(d/'replace-exact-Plane-fixture.solid',d/(name+'-fixture.solid'))
with opened(name) as w:
 w.press('Right');w.select('Box 1');w.volume(24000);select_sketch(w);w.click(w.at(0,0));t=w.ui()
 print('PRESELECT',[x.strip() for x in t.splitlines() if '11,869' in x or 'Picked:' in x or 'button "Use Pick"' in x],flush=True)
 if 'button "Use Pick"' in t:
  w.press('Use Pick')
  t=wait(w.ui,lambda t:any(k in t for k in ['Updated Sketch 1','Already on','cannot follow','Select a failed','needs a','needs to','picked face','Pick a flat face, then press Use Pick']),'normal select-first receipt')
  print('ANSWER',[x.strip() for x in t.splitlines() if '11,869' in x],flush=True)
  print('ATTACHMENT',[i.get('sketch',{}).get('support',i.get('pick_names')) for i in w.save()['items'] if 'sketch' in i],flush=True)
