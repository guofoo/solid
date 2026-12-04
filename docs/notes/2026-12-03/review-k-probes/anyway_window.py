# Review K: "Open Anyway" pressed while a tool is open, on hidden windows. Instance B holds b.solid;
# instance A (with a.solid) is told b.solid is open elsewhere, opens Plane with Box 2 selected, presses
# Open Anyway, then Delete, then Save. Which rows does b.solid keep?
import json, os, re, subprocess, sys, time
app, remote, work = sys.argv[1:4]
HANG = 900
def item(i, name, kind, x):
    shape = {'box': dict(type='box', width=10, height=10, depth=10), 'sphere': dict(type='sphere', radius=5), 'cylinder': dict(type='cylinder', radius=5, height=10)}[kind]
    return dict(id=i, name=name, position=[x, 0, 0], rotation=[0, 0, 0], color=[140, 140, 140], visible=True, shape=shape)
def save(path, items):
    open(path, 'w').write(json.dumps(dict(format='solid-document', version=10, units='mm', next_id=len(items) + 1, items=items)))
a, b = os.path.join(work, 'a.solid'), os.path.join(work, 'b.solid')
ia=[item(1, 'Cylinder 1', 'cylinder', 0), item(2, 'Box 1', 'box', 0)]; ia[0]['visible']=False; ia[1]['shape']=dict(type='box', width=40, height=20, depth=30); save(a, ia)
save(b, [item(1, 'Box 1', 'box', 0), item(2, 'Sphere 1', 'sphere', 30), item(3, 'Cylinder 1', 'cylinder', 60), item(4, 'Box 2', 'box', 90)])
locks = os.path.join(work, 'locks')
def start(path, data, label):
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1', SOLID_DATA_DIR=data, SOLID_LOCK_DIR=locks)
    p = subprocess.Popen([app, '--remote', path], env=env, stdout=open(os.path.join(work, label + '.log'), 'w'), stderr=subprocess.STDOUT)
    rc = lambda *x: subprocess.run([remote, str(p.pid), *x], capture_output=True, text=True, timeout=HANG).stdout
    end = time.monotonic() + HANG
    while '3D view' not in rc('ui'):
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
def stop(p, rc):
    rc('quit'); p.wait(timeout=HANG)
# 1. Instance A's data folder learns b.solid as a recent file.
p, rc = start(b, os.path.join(work, 'dA'), 'a-learns-b'); stop(p, rc)
# 2. Instance B holds b.solid.
pb, rcb = start(b, os.path.join(work, 'dB'), 'b-holds')
# 3. Instance A opens a.solid and asks for b.solid from Recent.
pa, rca = start(a, os.path.join(work, 'dA'), 'a')
t = rca('ui')
recent = [l for l in t.splitlines() if 'Recent' in l]
print('RECENT buttons:', recent[:3])
press(rca, 'Recent')
t = wait(rca, lambda t: 'b.solid' in t, 'b.solid in the recent list')
line = [l for l in t.splitlines() if 'b.solid' in l and 'button' in l]
print('ENTRY', line[:2])
m = re.search(r'#([0-9a-f]+) button "([^"]*b\.solid[^"]*)"', t)
rca('ui', 'act', f'node={m.group(1)}', 'press', 'wait=1')
t = wait(rca, lambda t: 'Open Anyway' in t, 'the Open Anyway bar')
print('BAR', [l.strip() for l in t.splitlines() if 'already open' in l][:1])
# 4. With the bar standing: select Box 1 in a.solid's tree, press Plane (a tool), then Open Anyway.
press(rca, 'Box 1')
press(rca, 'Top')
press(rca, 'Plane')
node = rca('ui', 'find', 'role=canvas'); x, y, w_, h_ = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
cx_, cy_ = x + w_ // 2, y + h_ // 2
rca('mouse', 'k=move', f'x={cx_}', f'y={cy_}', 'wait=1'); rca('mouse', 'k=click', f'x={cx_}', f'y={cy_}', 'shift=1', 'wait=1')
t = rca('ui'); print('AFTER PLANE', [l.strip()[:120] for l in t.splitlines() if 'Picked' in l or 'Cancel' in l or 'static_text' in l and ('face' in l or 'plane' in l.lower())][:8])
press(rca, 'Open Anyway')
t = wait(rca, lambda t: 'b.solid' in (re.search(r'window "([^"]*)"', t) or [None, ''])[1] and 'Sphere 1' in t, 'b.solid opened')
print('OPENED tree', [l.strip() for l in t.splitlines() if 'button "' in l and any(n in l for n in ('Box 1', 'Sphere 1', 'Cylinder 1', 'Box 2'))][:6])
# 5. Delete, then Save.
t = rca('ui'); print('BEFORE DELETE', [l.strip()[:90] for l in t.splitlines() if ('Cancel' in l) or ('static_text' in l and ('face' in l.lower() or 'selected' in l.lower() or 'nothing' in l.lower()))][:8])
press(rca, 'Delete')
t = rca('ui'); print('AFTER DELETE', [l.strip()[:100] for l in t.splitlines() if 'static_text' in l and ('Delete' in l or 'delete' in l)][:3], 'tree', [l.strip()[:60] for l in t.splitlines() if 'button "' in l and any(n in l for n in ('Box 1', 'Sphere 1', 'Cylinder 1', 'Box 2'))][:6])
press(rca, 'Save')
wait(rca, lambda t: '*' not in (re.search(r'window "([^"]*)"', t) or [None, '*'])[1], 'saved')
stop(pa, rca); stop(pb, rcb)
print('B.SOLID HOLDS', [i['name'] for i in json.load(open(b))['items']])
