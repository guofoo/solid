"""Review G window probe G4: commit a dimension in a 500-curve sketch, press Delete and
Cmd+S before the solve answers. Is the document saved? Hidden window, private folders."""
from pathlib import Path
import hashlib, os, re, subprocess, sys, time, shutil

R = Path('/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG')
W = Path('/Users/edwardtan/git/solid-new/.worktrees/v017')
app, remote = W/'target/release/solid', W/'target/release/solid-remote'
timeout = int((W/'tools/gate/hang-seconds').read_text())
label = sys.argv[1]
here = R/'window'/label
here.mkdir(parents=True, exist_ok=True)
dest = here/'sketch-2000.solid'
shutil.copyfile(R/'fixtures/sketch-2000.solid', dest)
log = here/'window.log'
digest = lambda: hashlib.sha256(dest.read_bytes()).hexdigest()[:12]

def until(fn, what):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        a = fn()
        if a: return a
    raise AssertionError('waiting for ' + what)

env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1',
           SOLID_DATA_DIR=str(R/'data'/label), SOLID_LOCK_DIR=str(R/'locks'/label))
f = log.open('w')
p = subprocess.Popen([app, '--remote', dest], env=env, stdout=f, stderr=f)
def rc(*a, quiet=False):
    r = subprocess.run([remote, str(p.pid), *a], capture_output=True, text=True, timeout=timeout)
    if not quiet and r.returncode: raise RuntimeError((a, r.stdout, r.stderr))
    return r.stdout
def ui(): return rc('ui')
def press(name):
    r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    assert 'handled:' in r, (name, r)
def status():
    return [l.strip() for l in ui().splitlines() if re.search(r'static_text .* 11,789', l)]
try:
    until(lambda: 'button "Sketch 1"' in rc('ui', quiet=True), 'Sketch 1 row')
    before = digest()
    press('Sketch 1')
    press('Edit Sketch')
    press('Diameter 1 = 2 mm')
    node = rc('ui', 'find', 'role=text_field', 'nth=2')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    rc('ui', 'type', 'node=' + m[1], 't=2.5', 'from=0', f'to={len(m[2] or "")}')
    rc('key', 'c=ReturnKey')
    rc('key', 'c=Delete')
    rc('key', 'c=KeyS', 'logo=1')
    print('right after Return, Delete, Cmd+S:', status(), flush=True)
    until(lambda: any('Enter the dimension again' in s or 'Saved' in s or 'Diameter 1 = 2.5' in s for s in status()), 'the solve to answer')
    print('after the answer:', status(), flush=True)
    rc('grab', 'out=' + str(here/'after-answer.png'))
    title = [l.strip() for l in rc('status').splitlines()]
    print('window status:', title, flush=True)
    print('file unchanged on disk:', digest() == before, flush=True)
    rc('key', 'c=KeyS', 'logo=1')
    until(lambda: any('Saved' in s for s in status()), 'a second Save')
    print('after a second Cmd+S:', status(), 'file unchanged:', digest() == before, flush=True)
finally:
    if p.poll() is None:
        rc('quit')
        p.wait(timeout=timeout)
    print('exit', p.returncode)
