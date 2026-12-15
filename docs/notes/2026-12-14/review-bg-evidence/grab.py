#!/usr/bin/env python3
"""Pictures of one document in one build at one width: opened; a row selected; a sketch being
edited with its dimensions. Usage: grab.py BUILD SRC OUTDIR WIDTH SELECT_ROW SKETCH_ROW"""
import json, os, re, shutil, subprocess, sys, time
from pathlib import Path
ROOTS = {'p': '/Users/edwardtan/git/solid-new/.worktrees/new/reviewP',
         'm': '/Users/edwardtan/git/solid-new/.worktrees/v015'}
S = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewBG')
HANG = 900
build, src, out, width, selrow, skrow = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], sys.argv[5], sys.argv[6]
root = Path(ROOTS[build])
app, remote = root / 'target/release/solid', root / 'target/release/solid-remote'
out.mkdir(parents=True, exist_ok=True)
work = S / 'gwork' / build / src.stem
work.mkdir(parents=True, exist_ok=True)
doc = work / src.name
shutil.copyfile(src, doc)
data, locks = S / f'gdata-{build}', S / f'glocks-{build}'
data.mkdir(exist_ok=True); locks.mkdir(exist_ok=True)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(data), SOLID_LOCK_DIR=str(locks),
           MAKEPAD_WINDOW=f'{width}x820@1')
log = []

def rc(*args):
    r = subprocess.run([str(remote), str(proc.pid), *args], text=True, capture_output=True, timeout=HANG)
    if r.returncode != 0: raise RuntimeError(f'{args}: {r.stderr} {r.stdout}')
    return r.stdout

def quiet(label):
    deadline = time.monotonic() + HANG
    last, same = None, 0
    while time.monotonic() < deadline:
        st = json.loads(rc('settled').strip().splitlines()[-1])
        tree = rc('ui')
        busy = (not st.get('settled')) or 'checking exact geometry' in tree
        if not busy and tree == last:
            same += 1
            if same >= 3: return tree
        else: same = 0
        last = tree
        time.sleep(0.4)
    raise RuntimeError(f'{label}: not quiet')

def shot(name):
    rc('mouse', 'k=move', 'x=5', 'y=815', 'wait=1')
    t = quiet(name)
    (out / f'{name}.txt').write_text(t)
    rc('grab', f'out={out / (name + ".png")}')

def press(name, role='button'):
    r = rc('ui', 'act', f'q=role={role} name="{name}"', 'press', 'wait=1')
    if 'handled' not in r: raise RuntimeError(f'press {name}: {r}')

with (work / f'app-{width}.log').open('w') as sink:
    proc = subprocess.Popen([str(app), '--remote', str(doc)], env=env, stdout=sink, stderr=sink, cwd=str(work))
ok = True
try:
    deadline = time.monotonic() + HANG
    while True:
        if proc.poll() is not None: raise RuntimeError('exited during launch')
        r = subprocess.run([str(remote), str(proc.pid), 'ui'], text=True, capture_output=True, timeout=HANG)
        if r.returncode == 0 and '3D view' in r.stdout: break
        if time.monotonic() > deadline: raise RuntimeError('no window')
        time.sleep(0.3)
    shot(f'{width}-a-opened')
    if selrow != '-':
        press(selrow); shot(f'{width}-b-row')
    if skrow != '-':
        press(skrow); quiet('sketch row'); press('Edit Sketch'); shot(f'{width}-c-sketch')
except Exception as e:
    ok = False; log.append(str(e))
finally:
    if proc.poll() is None:
        try: rc('quit')
        except Exception as e: log.append(f'quit: {e}')
        try: proc.wait(timeout=HANG)
        except Exception: log.append('did not exit')
    print(json.dumps({'build': build, 'doc': src.name, 'width': width, 'ok': ok, 'log': log, 'exit': proc.poll()}))
