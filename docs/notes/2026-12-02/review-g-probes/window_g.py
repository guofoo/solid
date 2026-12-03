"""Review G window probe: turn the section through three orientations at once on the
540,288-triangle part, grab frames, and pick right away. Hidden window, private folders."""
from pathlib import Path
import os, re, subprocess, sys, time, shutil

R = Path('/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG')
W = Path('/Users/edwardtan/git/solid-new/.worktrees/v017')
app, remote = W/'target/release/solid', W/'target/release/solid-remote'
timeout = int((W/'tools/gate/hang-seconds').read_text())
label = sys.argv[1]
src = Path(sys.argv[2])
here = R/'window'/label
here.mkdir(parents=True, exist_ok=True)
dest = here/src.name
shutil.copyfile(src, dest)
log = here/'window.log'

def until(fn, what):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        a = fn()
        if a: return a
    raise AssertionError('waiting for ' + what)

env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1',
           SOLID_DATA_DIR=str(R/'data'/label), SOLID_LOCK_DIR=str(R/'locks'/label), SOLID_ENGINE='mesh')
f = log.open('w')
p = subprocess.Popen([app, '--remote', dest], env=env, stdout=f, stderr=f)
def rc(*a, quiet=False):
    r = subprocess.run([remote, str(p.pid), *a], capture_output=True, text=True, timeout=timeout)
    if not quiet and r.returncode: raise RuntimeError((a, r.stdout, r.stderr))
    return r.stdout
def ui(): return rc('ui')
def canvas():
    r = rc('ui', 'find', 'role=canvas', quiet=True)
    m = re.search(r' (\d+),(\d+) (\d+)x(\d+)', r)
    return tuple(map(int, m.groups())) if m else None
def press(name):
    r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    assert 'handled:' in r, (name, r)
def field(n, value, wait=True):
    node = rc('ui', 'find', 'role=text_field', f'nth={n}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    assert m, node
    rc('ui', 'type', 'node=' + m[1], f't={value}', 'from=0', f'to={len(m[2] or "")}')
    rc('key', 'c=ReturnKey', *(['wait=1'] if wait else []))
def status():
    return '\n'.join(l.strip() for l in ui().splitlines() if re.search(r'static_text .* 11,789|Picked:', l))
def grab(name): rc('grab', 'out=' + str(here/(name + '.png')))
try:
    until(canvas, 'canvas')
    until(lambda: 'Opened ' in ui(), 'Opened')
    press('Iso'); press('Fit')
    x, y, a, b = canvas()
    centre = (x + a / 2, y + b / 2)
    grab('0-open')
    press('Section')
    grab('1-section-on-at-once')
    field(1, '15')
    field(0, 'Top', wait=False)
    field(0, 'Right', wait=False)
    field(0, 'Top', wait=False)
    grab('2-three-turns-at-once')
    rc('mouse', 'k=click', f'x={round(centre[0])}', f'y={round(centre[1])}', 'wait=1')
    print('pick right after the turns:', status(), flush=True)
    for i in range(6):
        grab(f'3-after-{i}')
    rc('mouse', 'k=click', f'x={round(centre[0])}', f'y={round(centre[1])}', 'wait=1')
    print('pick after the frames:', status(), flush=True)
    print(rc('ui', 'find', 'role=text_field', 'nth=0'), rc('ui', 'find', 'role=text_field', 'nth=1'))
finally:
    if p.poll() is None:
        rc('quit')
        p.wait(timeout=timeout)
    print('exit', p.returncode)
