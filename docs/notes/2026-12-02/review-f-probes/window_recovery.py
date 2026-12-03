from window_common import *
p=out/'recovery-held.solid';shutil.copy(root/'tools/gate/parts/knob2.solid',p)
env['MAKEPAD_HAL_BACKEND']='metal';env['SOLID_DATA_DIR']=str(out/'unwritable');env['SOLID_LOCK_DIR']=str(out/'rec-locks')
rootdata=Path(env['SOLID_DATA_DIR']);rootdata.mkdir(exist_ok=True);locks=Path(env['SOLID_LOCK_DIR']);locks.mkdir(exist_ok=True)
with opened(p,'held') as w:
 pattern_row(w);[(x.chmod(0o555)) for x in [*rootdata.rglob('*'),rootdata] if x.is_dir()]
 try:
  w.enter(6,'9');w.field(6,'9')
  with (locks/'gate').open('a+') as gate:
   fcntl.flock(gate,fcntl.LOCK_EX)
   w.press('Save');w.rc('quit','native=1')
   t=w.ui();print('first quit',[l for l in t.splitlines() if 'Saving' in l or 'recovery copy' in l],flush=True)
   w.rc('quit','native=1');w.process.wait(timeout=HANG_SECONDS)
 finally:
  for x in [rootdata,*rootdata.rglob('*')]:
   if x.is_dir():x.chmod(0o755)
print('disk count',json.loads(p.read_text())['items'][-1]['pattern']['count'],'recovery files',[str(x.relative_to(rootdata)) for x in rootdata.rglob('*')],flush=True)

