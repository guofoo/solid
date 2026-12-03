"""Review G, second pass: select a sketch of N circles on the hidden window and see whether
the window answers while it happens; then commit a dimension and act during the solve.
Hidden window, private folders, stopped with the remote client's quit."""
from pathlib import Path
import json, os, re, subprocess, sys, time, shutil

R = Path('/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG')
W = Path('/Users/edwardtan/git/solid-new/.worktrees/v017')
app, remote = W/'target/release/solid', W/'target/release/solid-remote'
timeout = int((W/'tools/gate/hang-seconds').read_text())
n = int(sys.argv[1])
label = f'select-{n}' + ('-mouse' if os.environ.get('PROBE_MOUSE') else '') + ('-noclick' if os.environ.get('PROBE_NOCLICK') else '') + ('-marks' if os.environ.get('PROBE_MARKS') else '')
here = R/'pass2'/label
shutil.rmtree(here, ignore_errors=True)
here.mkdir(parents=True)
src = json.load(open(R/'fixtures/sketch-500.solid'))
sk = src['items'][0]['sketch']
sk['points'] = [{'id': i, 'at': [5 * (i - 1), 0]} for i in range(1, n + 1)]
sk['curves'] = [{'id': i, 'number': i, 'type': 'circle', 'center': i, 'radius': 1} for i in range(1, n + 1)]
sk['constraints'] = [{'id': i, 'number': i, 'type': 'diameter', 'curve': i, 'value': 2} for i in range(1, n + 1)]
sk['outlines'] = [{'id': i, 'curves': [i]} for i in range(1, n + 1)]
sk['next_ids'] = [n + 1] * 3
dest = here/f'sketch-{n}.solid'
json.dump(src, open(dest, 'w'))
log = here/'window.log'

def until(fn, what):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        a = fn()
        if a: return a
    raise AssertionError('waiting for ' + what)

env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1',
           SOLID_DATA_DIR=str(here/'data'), SOLID_LOCK_DIR=str(here/'locks'))
f = log.open('w')
p = subprocess.Popen([app, '--remote', dest], env=env, stdout=f, stderr=f)
def rc(*a, quiet=False):
    r = subprocess.run([remote, str(p.pid), *a], capture_output=True, text=True, timeout=timeout + 30)
    if not quiet and r.returncode: raise RuntimeError((a, r.stdout, r.stderr))
    return r.stdout
def status():
    return [l.strip().split('"')[1] for l in rc('ui').splitlines() if re.search(r'static_text .* 11,789', l)]
def timed_find(q):
    t = time.monotonic(); out = rc('ui', 'find', q, quiet=True); return time.monotonic() - t, out
try:
    until(lambda: 'button "Sketch 1"' in rc('ui', quiet=True), 'Sketch 1 row')
    # Select the sketch without waiting for the press to be handled, then keep asking.
    rc('ui', 'act', 'q=role=button name="Sketch 1"', 'press')
    answers, worst, seen = 0, 0.0, set()
    t0 = time.monotonic()
    while True:
        dt, out = timed_find('q=role=button name="Edit Sketch"')
        answers += 1; worst = max(worst, dt)
        for s in status(): seen.add(s)
        if 'Edit Sketch' in out and 'disabled' not in out: break
        if answers == 1: rc('grab', 'out=' + str(here/'during-selection.png'))
        assert time.monotonic() - t0 < timeout, 'Edit Sketch never offered'
    print(f'{n}: selection: {answers} ui queries answered until Edit Sketch was offered, slowest {worst:.2f} s, '
          f'{time.monotonic() - t0:.2f} s in all; statuses seen {sorted(seen)}', flush=True)
    rc('grab', 'out=' + str(here/'selected.png'))
    t0 = time.monotonic()
    rc('ui', 'act', 'q=role=button name="Edit Sketch"', 'press', 'wait=1')
    until(lambda: 'Diameter 1 = 2 mm' in rc('ui', quiet=True), 'the dimension label')
    print(f'{n}: editor entry {time.monotonic() - t0:.2f} s', flush=True)
    if os.environ.get('PROBE_SELECT_ONLY'):
        rc('grab', 'out=' + str(here/'editor.png'))
        raise SystemExit(0)
    rc('ui', 'act', 'q=role=button name="Diameter 1 = 2 mm"', 'press', 'wait=1')
    node = rc('ui', 'find', 'role=text_field', 'nth=2')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    rc('ui', 'type', 'node=' + m[1], 't=2.5', 'from=0', f'to={len(m[2] or "")}')
    t0 = time.monotonic()
    rc('key', 'c=ReturnKey')
    # During the solve: a tree row, then a panel button (Show/hide marks? use the toolbar Fit
    # which is live, and the tree row "Sketch 1" which is held).
    dt, out = timed_find('q=role=button name="Sketch 1"')
    st = status()
    if os.environ.get('PROBE_NOCLICK'):
        pass
    elif os.environ.get('PROBE_MOUSE'):
        rc('mouse', 'k=click', 'x=86', 'y=189')
        if os.environ.get('PROBE_MARKS'):
            print('marks before:', rc('ui', 'find', 'q=name="Marks"').splitlines()[:1], flush=True)
            rc('mouse', 'k=click', 'x=581', 'y=60')
    else:
        rc('ui', 'act', 'q=role=button name="Sketch 1"', 'press')
    rc('grab', 'out=' + str(here/'during-solve.png'))
    until(lambda: any('Diameter 1 = 2.5' in s or 'Select' in s or 'Sketch 1' in s for s in status()) and 'Solving' not in ' '.join(status()), 'the answer')
    print(f'{n}: solve: ui answered in {dt:.2f} s during it; status then {st}; answered after {time.monotonic() - t0:.2f} s; status after {status()}', flush=True)
    rc('grab', 'out=' + str(here/'after-solve.png'))
    if os.environ.get('PROBE_MARKS'):
        until(lambda: 'Solving' not in ' '.join(status()) and 'marks' not in ' '.join(status()).lower() or True, 'x')
        for _ in range(5): rc('grab', 'out=' + str(here/'settle.png'))
        print('marks after:', rc('ui', 'find', 'q=name="Marks"').splitlines()[:1], 'status', status(), flush=True)
finally:
    if p.poll() is None:
        rc('quit', quiet=True)
        p.wait(timeout=timeout)
    print(n, 'exit', p.returncode, flush=True)
