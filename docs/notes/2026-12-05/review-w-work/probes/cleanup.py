from pathlib import Path
import re,subprocess,collections
o=Path(__file__).resolve().parents[1]
ids=set();quitids=set()
for p in (o/'windows').rglob('*.log'):
 ids.update(re.findall(r'^\[makepad-remote\] pid=(\d+)',p.read_text(errors='replace'),re.M))
for p in o.glob('*.log'):
 if p.name=='codex.log':continue
 quitids.update(re.findall(r'^quit/pgrep (\d+) ',p.read_text(errors='replace'),re.M))
ids.update(quitids);ids.update(['85281','41846'])
now=set(subprocess.run(['pgrep','-x','solid'],capture_output=True,text=True).stdout.splitlines())
owned=[]
for pid in ids & now:
 cmd=subprocess.run(['ps','-p',pid,'-o','command='],capture_output=True,text=True).stdout
 if str(o) in cmd:owned.append(pid)
assert not owned,'review window still running: '+','.join(owned)
assert not subprocess.check_output(['git','status','--short']).strip()
hash_=subprocess.check_output(['git','rev-parse','--short','HEAD'],text=True).strip()
assert hash_=='096ab411'
for f in ['crates/engine/src/exact.rs','crates/engine/src/exact/measure.rs']:assert (o/'mutation'/f).read_bytes()==Path(f).read_bytes()
checks=['The final `git status --short` was empty at detached `'+hash_+'`. No commit or product-file edit was made. The private mutation source was restored after the replays.',f'The final `pgrep -x solid` and command-path check found zero remaining review windows among {len(ids)} recorded process IDs. All manual launches used named scratch copies and the hidden GPU window.']
(o/'cleanup.log').write_text('\n\n'.join(checks)+'\n')
