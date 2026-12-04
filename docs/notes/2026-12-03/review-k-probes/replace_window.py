# Review K, fixh4 on hidden windows: a tool open (Plane with a face picked, Box 1 selected first),
# then the document replaced by Recent, or by recovery after the remote `crash`. Then Delete,
# Undo, Escape, Plane, a click in the view, Return; Save; which rows does the new file keep?
import json, os, re, subprocess, sys, time
app, remote, work, mode = sys.argv[1:5]
HANG = 900
def item(i, name, kind, x, size=None):
    shape = {'box': dict(type='box', width=40, height=20, depth=30), 'sphere': dict(type='sphere', radius=5), 'cylinder': dict(type='cylinder', radius=5, height=10)}[kind]
    return dict(id=i, name=name, position=[x, 0, 0], rotation=[0, 0, 0], color=[140, 140, 140], visible=True, shape=shape)
def save(path, items):
    open(path, 'w').write(json.dumps(dict(format='solid-document', version=10, units='mm', next_id=len(items) + 1, items=items)))
a, b = os.path.join(work, 'a.solid'), os.path.join(work, 'b.solid')
save(a, [item(1, 'Box 1', 'box', 0)])
save(b, [item(1, 'Box 1', 'box', 0), item(2, 'Sphere 1', 'sphere', 60), item(3, 'Cylinder 1', 'cylinder', 90)])
data, locks = os.path.join(work, 'data'), os.path.join(work, 'locks')
def start(path, label):
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1', SOLID_DATA_DIR=data, SOLID_LOCK_DIR=locks)
    p = subprocess.Popen([app, '--remote', path], env=env, stdout=open(os.path.join(work, label + '.log'), 'w'), stderr=subprocess.STDOUT)
    rc = lambda *x: subprocess.run([remote, str(p.pid), *x], capture_output=True, text=True, timeout=HANG).stdout
    end = time.monotonic() + HANG
    while '3D view' not in rc('ui') or 'checking exact' in rc('ui'):
        assert time.monotonic() < end and p.poll() is None, label
        time.sleep(0.05)
    return p, rc
def wait(rc, pred, what):
    end = time.monotonic() + HANG
    while time.monotonic() < end:
        t = rc('ui')
        if pred(t): return t
        time.sleep(0.05)
    raise SystemExit('gave up: ' + what)
def press(rc, name):
    r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    assert 'handled' in r, (name, r)
def status(rc): return [l.strip()[:110] for l in rc('ui').splitlines() if '#18' in l and 'static_text' in l][:2]
def tool_open(rc):
    press(rc, 'Box 1'); press(rc, 'Top'); press(rc, 'Plane')
    node = rc('ui', 'find', 'role=canvas'); x, y, w_, h_ = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
    rc('mouse', 'k=move', f'x={x + w_ // 2}', f'y={y + h_ // 2}', 'wait=1'); rc('mouse', 'k=click', f'x={x + w_ // 2}', f'y={y + h_ // 2}', 'shift=1', 'wait=1')
    print('TOOL', [l.strip()[:100] for l in rc('ui').splitlines() if 'Picked' in l or 'parallel face' in l][:2], flush=True)
    return x + w_ // 2, y + h_ // 2
def exits(rc, centre, label, path):
    before = [i['name'] for i in json.load(open(path))['items']]
    for name, act in [('Delete', lambda: press(rc, 'Delete')), ('Undo', lambda: press(rc, 'Undo')), ('Escape', lambda: rc('key', 'c=Escape', 'wait=1')),
                      ('Plane', lambda: (press(rc, 'Plane'), rc('key', 'c=Escape', 'wait=1'))), ('click', lambda: rc('click', f'x={centre[0]}', f'y={centre[1]}', 'wait=1')),
                      ('Return', lambda: rc('key', 'c=ReturnKey', 'wait=1')), ('Delete again', lambda: press(rc, 'Delete'))]:
        act()
        print(f'{label} after {name}:', status(rc), flush=True)
    t = rc('ui')
    if '*' in (re.search(r'window "([^"]*)"', t) or [None, ''])[1]:
        press(rc, 'Save'); wait(rc, lambda t: '*' not in (re.search(r'window "([^"]*)"', t) or [None, '*'])[1], 'saved')
    print(f'{label} FILE before {before} after {[i["name"] for i in json.load(open(path))["items"]]}', flush=True)
if mode == 'import':
    step = sys.argv[5]
    p, rc = start(step, 'learn-step'); rc('quit'); p.wait(timeout=HANG)
    p, rc = start(a, 'a')
    centre = tool_open(rc)
    press(rc, 'Recent')
    t = wait(rc, lambda t: re.search(r'button "mixed\.step"', t), 'the STEP file in Recent')
    node = re.search(r'#([0-9a-f]+) button "mixed\.step"', t).group(1)
    rc('ui', 'act', f'node={node}', 'press', 'wait=1')
    wait(rc, lambda t: 'Imported' in t, 'imported')
    rows = lambda: [l.strip()[:50] for l in rc('ui').splitlines() if re.search(r'button "mixed[^"]*"', l)]
    print('IMPORT opened', status(rc), 'rows', rows(), flush=True)
    for name, act in [('Delete', lambda: press(rc, 'Delete')), ('Undo', lambda: press(rc, 'Undo')), ('Escape', lambda: rc('key', 'c=Escape', 'wait=1')),
                      ('Plane', lambda: (press(rc, 'Plane'), rc('key', 'c=Escape', 'wait=1'))), ('Return', lambda: rc('key', 'c=ReturnKey', 'wait=1')), ('Delete again', lambda: press(rc, 'Delete'))]:
        act()
        print('IMPORT after', name, status(rc)[:1], 'rows', len(rows()), flush=True)
    t = rc('ui'); print('IMPORT title', (re.search(r'window "([^"]*)"', t) or [None, ''])[1], flush=True)
    rc('quit'); time.sleep(0)
    end = time.monotonic() + HANG
    while p.poll() is None and time.monotonic() < end:
        t = rc('ui')
        q = re.search(r'#([0-9a-f]+) button "(Discard[^"]*|Quit[^"]*|Close Without Saving[^"]*)"', t)
        if q: rc('ui', 'act', f'node={q.group(1)}', 'press', 'wait=1'); print('IMPORT quit question answered with', q.group(2), flush=True)
        time.sleep(0.2)
    print('IMPORT exited', p.poll(), flush=True)
elif mode == 'recent':
    p, rc = start(b, 'learn'); rc('quit'); p.wait(timeout=HANG)
    p, rc = start(a, 'a')
    centre = tool_open(rc)
    press(rc, 'Recent')
    t = wait(rc, lambda t: re.search(r'button "b\.solid"', t), 'b.solid in Recent')
    node = re.search(r'#([0-9a-f]+) button "b\.solid"', t).group(1)
    rc('ui', 'act', f'node={node}', 'press', 'wait=1')
    wait(rc, lambda t: 'Sphere 1' in t, 'b.solid opened')
    print('RECENT opened', status(rc), flush=True)
    exits(rc, centre, 'RECENT', b)
    rc('quit'); p.wait(timeout=HANG)
else:
    p, rc = start(a, 'a')
    press(rc, 'Box')
    wait(rc, lambda t: 'button "Box 2"' in t, 'box added')
    def copies():
        found = []
        for root_, _, files in os.walk(data):
            found += [f for f in files if 'a' in f and not f.endswith('.lock')]
        return found
    before_copies = copies()
    end = time.monotonic() + HANG
    while copies() == before_copies and time.monotonic() < end: time.sleep(0.1)
    print('RECOVERY COPY', copies(), flush=True)
    centre = tool_open(rc)
    rc('crash')
    p.wait(timeout=HANG)
    print('CRASHED exit', p.returncode, flush=True)
    p, rc = start(a, 'a-again')
    t = rc('ui')
    offers = [l.strip()[:110] for l in t.splitlines() if 'ecover' in l]
    print('OFFER', offers[:4], flush=True)
    if 'Open Recovered' in t:
        centre = tool_open(rc)   # a tool open in the restarted window, on a.solid as saved
        press(rc, 'Open Recovered')
        wait(rc, lambda t: 'Box 2' in t, 'recovered')
        print('RECOVERED', status(rc), 'selection lit:', [l.strip()[:80] for l in rc('ui').splitlines() if 'Picked' in l or 'selected' in l.lower()][:3], flush=True)
        exits(rc, centre, 'RECOVER', a)
    rc('quit'); p.wait(timeout=HANG)
