from pathlib import Path
import re,subprocess,sys
r=Path(__file__).resolve().parents[1]
for ln in subprocess.check_output(['ps','-A','-o','pid=,command='],text=True).splitlines():
 m=re.fullmatch(r'\s*(\d+) (/\S+/solid) --remote (/\S+)',ln)
 if not m:continue
 pid,app,path=m.groups();p=Path(path)
 if p.name!='enclosure.solid' or p.parent.parent!=r/'windows' or p.parent.name not in ['head-verified','main-verified']:continue
 if f'[makepad-remote] pid={pid}' not in p.with_suffix('.log').read_text():continue
 rc=lambda *a:subprocess.run([Path(app).with_name('solid-remote'),pid,*a],text=True,capture_output=True).stdout
 ui=rc('ui')
 if 'button "Chamfer 1' not in ui:
  print('owned window',pid,p.parent.name,rc('mouse','k=scroll','x=160','y=680','dy=650','wait=1'),flush=True)
  print([s.strip() for s in rc('ui').splitlines() if 'Chamfer 1' in s or 'scroll_bar' in s][:3],flush=True)
