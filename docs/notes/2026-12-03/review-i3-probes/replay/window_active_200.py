import os,sys
from pathlib import Path
p=Path(os.environ['O'])/'probes2';src0=(p/'real_window.py').read_text().split('arg=os.environ')[0];exec(compile(src0,'real-window-controls','exec'))
items=[block]+[item(i,'Mirror '+str(i-1),mirror=dict(source=i-1,plane='yz',offset=0.,keep=False)) for i in range(2,201)]
from contextlib import contextmanager
@contextmanager
def canonical_window():
    window=Window();window.path=out/'200-active-canonical.solid';window.path.write_bytes((out/'200-restored.bytes').read_bytes())
    with (out/'200-active-canonical.log').open('w') as sink:
        window.process=subprocess.Popen([app,'--remote',window.path],env=env,stdout=sink,stderr=sink)
        try:
            wait(lambda:window.remote('ui'),lambda r:r.returncode==0 and '3D view' in r.stdout,'200 active features in window')
            yield window
        finally:
            if window.process.poll() is None:window.rc('quit');window.process.wait(timeout=HANG_SECONDS)
            assert window.process.returncode==0
with canonical_window() as w:
    w.save();before=w.path.read_bytes();(out/"200-canonical-before.bytes").write_bytes(before)
    u=w.ui();print('ACTIVE initial',[(k,u.count(k)) for k in ['Mirror 1','(checking)','(failed)']],flush=True)
    w.press('Box 1');w.press('Delete');w.expect('Delete 200')
    print('ACTIVE ASK',[r.strip() for r in w.ui().splitlines() if 'more, marked' in r],flush=True)
    for name in ['Top','Fit','Front','Iso']:
        w.press(name);assert 'Delete 200' in w.ui()
    w.press('Delete 200');w.save();print('ACTIVE deleted rows',len(json.loads(w.path.read_bytes())['items']),flush=True)
    w.press('Undo');w.save();print('ACTIVE undo file identical',before==w.path.read_bytes(),flush=True);(out/"200-canonical-after.bytes").write_bytes(w.path.read_bytes());print("ACTIVE payload identical",json.loads(before)==json.loads(w.path.read_bytes()),flush=True)
    w.press('Part 1');observed=wait(w.ui,lambda t:'approximate: more than 64 modelling steps' in t and '24000 mm3' in t,'terminal full-part volume');print('ACTIVE terminal', [line.strip() for line in observed.splitlines() if '24000 mm3' in line or 'modelling steps' in line],flush=True);assert before==w.path.read_bytes()

