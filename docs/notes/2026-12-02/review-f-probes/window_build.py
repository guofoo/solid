from window_common import *
p=out/'edit-building.solid';shutil.copy(root/'tools/gate/parts/knob2.solid',p)
with opened(p,'edit') as w:
 pattern_row(w); w.expect('still being built');w.enter(6,'16');w.field(6,'16');print('edited to 16 during pending 12',flush=True)
 w.expect('still being built');w.press('Save');w.expect('Saved '+str(p));print('saved count',json.loads(p.read_text())['items'][-1]['pattern']['count'],flush=True)
 step=out/'sixteen.step'
 with (out/'step.log').open('w') as sink:
  job=subprocess.Popen([app,'--export-step',step,p],env=env,stdout=sink,stderr=sink)
  try:
   seen=[];deadline=time.monotonic()+HANG_SECONDS
   while time.monotonic()<deadline:
    t=w.ui(); seen+=re.findall(r'\bvolume ([\d.]+) mm3',t)
    if seen and 'checking exact geometry' not in t:break
   print('settled readout',seen,flush=True);assert seen and abs(float(seen[-1])-21124.2146)<.002
  finally:print('CLI export',job.wait(timeout=HANG_SECONDS),step.stat().st_size,flush=True)
 w.enter(6,'24');w.field(6,'24');w.press('Save');w.expect('Saved '+str(p));w.expect('still being built')
 print('quit during pending 24, saved count',json.loads(p.read_text())['items'][-1]['pattern']['count'],flush=True)

