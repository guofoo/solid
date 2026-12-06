"""stepback: open a COPY of an exported STEP in the real app (hidden window, own data and lock folders),
read the status line and the selected body's volume as the window writes it, then quit.
Modelled on demos/v0.27.sh. Waits for what it can observe, up to tools/gate/hang-seconds."""
import os, re, subprocess, sys, time
from pathlib import Path
W = Path('/Users/edwardtan/git/solid-new/.worktrees/v016')
S = Path('/private/tmp/claude-501/s/283008210176/scratchpad/stepback')
HANG = int((W / 'tools/gate/hang-seconds').read_text().strip())
app, remote = W / 'target/release/solid', W / 'target/release/solid-remote'
src, row = Path(sys.argv[1]), sys.argv[2]
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1', SOLID_DATA_DIR=str(S / 'data'), SOLID_LOCK_DIR=str(S / 'locks'))
log = open(S / f'app-{src.stem}.log', 'w')
p = subprocess.Popen([app, '--remote', src], env=env, stdout=log, stderr=log)
def rc(*a):
    r = subprocess.run([remote, str(p.pid), *a], capture_output=True, text=True, timeout=HANG)
    return r.stdout if r.returncode == 0 else None
def wait(pred, what):
    deadline = time.monotonic() + HANG
    while time.monotonic() < deadline:
        if p.poll() is not None: raise SystemExit(f'app exited while waiting for {what}')
        t = rc('ui')
        if t and pred(t): return t
        time.sleep(0.5)  # polling interval only; the wait is on the observed condition
    raise SystemExit(f'waited {HANG} s for {what}')
try:
    t = wait(lambda t: 'Imported ' in t, 'the import status')
    print('STATUS', re.findall(r'Imported [^"\n]*', t)[:1])
    assert 'handled:' in rc('ui', 'act', f'q=role=button name="{row}"', 'press', 'wait=1')
    t = wait(lambda t: 'mm, volume ' in t and 'checking exact geometry' not in t, 'exact volume')
    print('VOLUME', re.findall(r'[^"\n]*volume [^"\n]*', t)[:3])
finally:
    rc('quit')
    p.wait(timeout=HANG)
    print('app exit', p.returncode)
