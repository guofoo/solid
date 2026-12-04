from pathlib import Path
import shutil,os
o=Path(os.environ['O']);p=o/'probes3';s=(p/'replay/window_replace.py').read_text().split('def run(label):')[0].replace("d=o/'i2window'","d=o/'i3window'")
exec(compile(s,'release controls','exec'))
for cmd in ['Plane','Delete']:
 name='replace-then-'+cmd;shutil.copyfile(p/'i2window/held-good-fixture.solid',d/(name+'-fixture.solid'))
 with opened(name) as w:
  w.press('Top');w.select('Union 1');w.volume(24000+12*math.pi);select_sketch(w);button(w,['Use Pick','Replace Reference'])
  w.click(w.at(-210,30));print('PICK',cmd,[x.strip() for x in w.ui().splitlines() if 'Picked:' in x or '11,869' in x],flush=True)
  w.press(cmd)
  if cmd=='Plane':
   outcome=wait(w.ui,lambda v:'Created Plane' in v or 'choose Front' in v or 'cannot' in v or 'Select a' in v or 'plane needs' in v,'plane made or asking')
   print('PLANE', [x.strip() for x in outcome.splitlines() if '11,869' in x], [i['name'] for i in w.save()['items']],flush=True)
  else:
   print('DELETE BAR',[x.strip() for x in w.ui().splitlines() if 'what is built on' in x or '11,869' in x],flush=True)
