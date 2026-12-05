from pathlib import Path
import subprocess as sp,re
r=Path(__file__).resolve().parents[1]
for f in (r/'logs').glob('*'):
 if f.suffix not in ('.gui','.ui'):continue
 s=f.read_text(errors='replace')
 if 'no running makepad-remote' not in s or 'quit confirmed' in s:continue
 for n in set(re.findall(r'solid-remote: (\d+): no running',s)):
  cmd=sp.run(['ps','-p',n,'-o','command='],capture_output=True,text=True).stdout.strip()
  if cmd.endswith(' --remote '+str(r/(f.stem+'.solid'))):
   print('own',n,cmd,flush=True)
   sp.run([str(Path(cmd.split(' --remote')[0]).parent/'solid-remote'),n,'quit'])
