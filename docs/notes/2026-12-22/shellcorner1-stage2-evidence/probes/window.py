# Probe for shellcorner2 item 8 (not committed): the L with a far Hole, a Shell of 2 mm open at
# the top made by clicking, in a hidden window of the app of one tree.
#   python3 -I window.py <tree> <out folder> <stock .solid file>
# Copies the stock into <out>/part.solid, opens it hidden with private data and lock folders,
# picks the top face (z = 10) in the Front view, presses Shell, reads the volume Properties shows,
# grabs frames, presses Save (the document has its path), and quits with the remote client.
import os, re, shutil, subprocess, sys, time, math
from pathlib import Path

root, out, stock = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
HANG = int((root / 'tools/gate/hang-seconds').read_text().split()[0])
app, remote = root / 'target/release/solid', root / 'target/release/solid-remote'
out.mkdir(parents=True, exist_ok=True)
for d in ('data', 'locks'):
    (out / d).mkdir(exist_ok=True)
part = out / 'part.solid'
shutil.copyfile(stock, part)
size = (40., 40., 10.)
centre = (20., 20., 5.)


def wait(fn, what):
    end = time.monotonic() + HANG
    while time.monotonic() < end:
        v = fn()
        if v:
            return v
        time.sleep(.1)
    raise AssertionError('waited for ' + what)


log = (out / 'app.log').open('w')
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1',
           SOLID_DATA_DIR=str(out / 'data'), SOLID_LOCK_DIR=str(out / 'locks'))
p = subprocess.Popen([str(app), '--remote', str(part)], env=env, stdout=log, stderr=log)
print('pid', p.pid, flush=True)


def rc(*args):
    r = subprocess.run([str(remote), str(p.pid), *args], text=True, capture_output=True, timeout=HANG)
    r.check_returncode()
    return r.stdout


def ui():
    return rc('ui')


def press(name):
    r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    assert 'handled:' in r, (name, r)


def rect(name, role='button'):
    t = rc('ui', 'find', f'q=role={role} name="{name}"') if name else rc('ui', 'find', 'role=' + role)
    m = re.search(r' (\d+),(\d+) (\d+)x(\d+)', t)
    assert m, (name, t)
    return tuple(map(int, m.groups()))


def click(x, y):
    for k in ['move', 'click']:
        rc('mouse', 'k=' + k, 'x=' + str(round(x)), 'y=' + str(round(y)), 'shift=0', 'wait=1')


def screen(view, u, v):
    press(view)
    press('Fit')
    x, y, w, h = rect(None, 'canvas')
    half = min(math.atan(math.tan(math.radians(16)) * w / h), math.radians(16))
    scale = h * math.sin(half) / (1.08 * math.tan(math.radians(16)) * math.hypot(*size))
    return x + w / 2 + u * scale, y + h / 2 - v * scale


def volume_shown(name):
    wait(lambda: f'button "{name}"' in ui(), name)
    press(name)

    def settled():
        tree = ui()
        if 'checking exact geometry' in tree:
            return False
        m = re.search(r'\bvolume ([\d.,]+) mm3', tree)
        if m and 'approximate:' not in tree and 'about ' not in tree:
            return m[0]
    return wait(settled, name + ' volume')


status = 'not quit'
try:
    wait(lambda: subprocess.run([str(remote), str(p.pid), 'ui', 'find', 'role=canvas'], capture_output=True,
                                timeout=HANG).stdout.startswith(b'#'), 'window')
    press('Select')
    # the top face at (5, 35, 10): in the Front view u = x - 20, v = y - 20
    px, py = screen('Front', 5 - centre[0], 35 - centre[1])
    click(px, py)
    sel = ui()
    (out / 'after-pick.ui').write_text(sel)
    press('Shell')
    shown = volume_shown('Shell 1')
    print('Properties:', shown, flush=True)
    tree = ui()
    (out / 'shell.ui').write_text(tree)
    for line in tree.splitlines():
        if 'mm3' in line or 'Mass' in line or 'Wall' in line or 'thick' in line.lower():
            print('   ', line.strip()[:160], flush=True)
    rc('grab', 'out=' + str(out / 'front.png'))
    # the cavity's corner, nearer: zoom about the corner (20, 20) in the Front view
    cx, cy = screen('Front', 20 - centre[0], 20 - centre[1])
    rc('mouse', 'k=scroll', f'x={round(cx)}', f'y={round(cy)}', 'dy=-900', 'dx=0', 'wait=1')
    rc('grab', 'out=' + str(out / 'corner.png'))
    press('Save')
    wait(lambda: 'Shell' in part.read_text(), 'saved file with the Shell')
    shutil.copyfile(part, out / 'saved.solid.unchecked')
    print('saved', out / 'saved.solid.unchecked', flush=True)
finally:
    if p.poll() is None:
        try:
            rc('quit')
            p.wait(timeout=HANG)
            status = f'quit with the remote client, exit {p.returncode}'
        except Exception as e:  # the window is left for the caller to see; nothing is killed
            status = f'quit failed: {e}'
    else:
        status = f'ended by itself, exit {p.returncode}'
    print('window:', status, flush=True)
